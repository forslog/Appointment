#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(not(target_os = "windows"))]
compile_error!("Appointment Native is a Windows-only application.");

pub mod booking_mapper;
pub mod credential_vault;
pub mod database;
pub mod domain;
pub mod p2p;
pub mod p2p_discovery;
pub mod supabase_auth;
pub mod supabase_sync;
mod win32;
mod winhttp;

fn main() {
    let data_dir = match application_data_dir() {
        Ok(path) => path,
        Err(error) => {
            win32::show_error(&format!(
                "Local data directory initialization failed:\n{error}"
            ));
            std::process::exit(1);
        }
    };
    let database = match initialize_local_database(&data_dir) {
        Ok(database) => database,
        Err(error) => {
            win32::show_error(&format!("Local database initialization failed:\n{error}"));
            std::process::exit(1);
        }
    };
    let node_id = match initialize_node_identity(&data_dir) {
        Ok(node_id) => node_id,
        Err(error) => {
            win32::show_error(&format!(
                "LAN node identity initialization failed:\n{error}"
            ));
            std::process::exit(1);
        }
    };
    if let Err(error) = win32::run(database, node_id) {
        win32::show_error(&error);
        std::process::exit(1);
    }
}

const DATA_ROOT_DIRECTORY: &str = "Forslog";
const LEGACY_DATA_ROOT_DIRECTORY: &str = "Connacri";
const APPLICATION_DIRECTORY: &str = "Appointment";

fn application_data_dir() -> Result<std::path::PathBuf, String> {
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| "Windows LOCALAPPDATA environment variable is unavailable".to_string())?;
    application_data_dir_in(std::path::Path::new(&local_app_data))
}

fn application_data_dir_in(local_app_data: &std::path::Path) -> Result<std::path::PathBuf, String> {
    migrate_legacy_data_dir(local_app_data)?;
    let data_dir = local_app_data
        .join(DATA_ROOT_DIRECTORY)
        .join(APPLICATION_DIRECTORY);
    std::fs::create_dir_all(&data_dir)
        .map_err(|error| format!("Cannot create local data directory: {error}"))?;
    Ok(data_dir)
}

/// Moves data written by releases published under the legacy publisher name so
/// upgrades keep the same SQLite database, installation identity and P2P state.
fn migrate_legacy_data_dir(local_app_data: &std::path::Path) -> Result<(), String> {
    let legacy_dir = local_app_data
        .join(LEGACY_DATA_ROOT_DIRECTORY)
        .join(APPLICATION_DIRECTORY);
    let data_dir = local_app_data
        .join(DATA_ROOT_DIRECTORY)
        .join(APPLICATION_DIRECTORY);
    if data_dir.exists() || !legacy_dir.exists() {
        return Ok(());
    }
    std::fs::create_dir_all(local_app_data.join(DATA_ROOT_DIRECTORY))
        .map_err(|error| format!("Cannot create local data root during migration: {error}"))?;
    match std::fs::rename(&legacy_dir, &data_dir) {
        Ok(()) => {}
        Err(rename_error) => {
            copy_directory(&legacy_dir, &data_dir).map_err(|copy_error| {
                format!(
                    "Cannot migrate the legacy local data directory ({rename_error}); the fallback copy failed: {copy_error}"
                )
            })?;
        }
    }
    let _ = std::fs::remove_dir(local_app_data.join(LEGACY_DATA_ROOT_DIRECTORY));
    Ok(())
}

fn copy_directory(source: &std::path::Path, destination: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(destination)?;
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        let target = destination.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_directory(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn initialize_local_database(data_dir: &std::path::Path) -> Result<database::PmsDatabase, String> {
    let database_path = data_dir.join("appointment.sqlite3");
    database::PmsDatabase::open(&database_path)
        .map_err(|error| format!("Cannot initialize SQLite database: {error}"))
}

/// Persist an installation identity; it is public discovery metadata, not a credential.
fn initialize_node_identity(data_dir: &std::path::Path) -> Result<String, String> {
    use std::io::Write as _;

    let identity_path = data_dir.join("p2p-node-id");
    match std::fs::read_to_string(&identity_path) {
        Ok(value) => {
            let normalized = uuid::Uuid::parse_str(value.trim())
                .map_err(|_| "Stored P2P node identity is not a valid UUID.".to_string())?;
            return Ok(normalized.hyphenated().to_string());
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("Cannot read P2P node identity: {error}")),
    }

    let identity = uuid::Uuid::new_v4().hyphenated().to_string();
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&identity_path)
    {
        Ok(mut file) => {
            file.write_all(identity.as_bytes())
                .map_err(|error| format!("Cannot persist P2P node identity: {error}"))?;
            file.sync_all()
                .map_err(|error| format!("Cannot flush P2P node identity: {error}"))?;
            Ok(identity)
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let value = std::fs::read_to_string(&identity_path).map_err(|read_error| {
                format!("Cannot read concurrently created P2P identity: {read_error}")
            })?;
            let normalized = uuid::Uuid::parse_str(value.trim())
                .map_err(|_| "Concurrently created P2P node identity is invalid.".to_string())?;
            Ok(normalized.hyphenated().to_string())
        }
        Err(error) => Err(format!("Cannot create P2P node identity: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p2p_installation_identity_is_stable_across_initializations() {
        let directory = tempfile::tempdir().unwrap();
        let first = initialize_node_identity(directory.path()).unwrap();
        let second = initialize_node_identity(directory.path()).unwrap();

        assert_eq!(first, second);
        assert_eq!(
            uuid::Uuid::parse_str(&first)
                .unwrap()
                .hyphenated()
                .to_string(),
            first
        );
    }

    #[test]
    fn legacy_data_directory_is_migrated_before_first_use() {
        let local_app_data = tempfile::tempdir().unwrap();
        let legacy_dir = local_app_data
            .path()
            .join(LEGACY_DATA_ROOT_DIRECTORY)
            .join(APPLICATION_DIRECTORY);
        std::fs::create_dir_all(&legacy_dir).unwrap();
        std::fs::write(legacy_dir.join("appointment.sqlite3"), b"legacy-data").unwrap();

        let data_dir = application_data_dir_in(local_app_data.path()).unwrap();

        assert_eq!(
            data_dir,
            local_app_data
                .path()
                .join(DATA_ROOT_DIRECTORY)
                .join(APPLICATION_DIRECTORY)
        );
        assert_eq!(
            std::fs::read(data_dir.join("appointment.sqlite3")).unwrap(),
            b"legacy-data"
        );
        assert!(!legacy_dir.exists());
    }

    #[test]
    fn existing_data_directory_wins_over_legacy_directory() {
        let local_app_data = tempfile::tempdir().unwrap();
        let legacy_dir = local_app_data
            .path()
            .join(LEGACY_DATA_ROOT_DIRECTORY)
            .join(APPLICATION_DIRECTORY);
        let data_dir = local_app_data
            .path()
            .join(DATA_ROOT_DIRECTORY)
            .join(APPLICATION_DIRECTORY);
        std::fs::create_dir_all(&legacy_dir).unwrap();
        std::fs::write(legacy_dir.join("appointment.sqlite3"), b"legacy-data").unwrap();
        std::fs::create_dir_all(&data_dir).unwrap();
        std::fs::write(data_dir.join("appointment.sqlite3"), b"current-data").unwrap();

        let resolved = application_data_dir_in(local_app_data.path()).unwrap();

        assert_eq!(resolved, data_dir);
        assert_eq!(
            std::fs::read(resolved.join("appointment.sqlite3")).unwrap(),
            b"current-data"
        );
    }
}
