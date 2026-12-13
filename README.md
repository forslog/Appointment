<div align="center">

<img src="./docs/assets/appointment-pms-banner.svg" width="100%" alt="Appointment PMS — Hotel and Resort Management" />

<a href="https://github.com/forslog/Appointment">
  <img src="https://readme-typing-svg.demolab.com?font=Plus+Jakarta+Sans&weight=600&size=20&duration=2800&pause=900&color=2563EB&center=true&vCenter=true&width=760&lines=Planifier+les+s%C3%A9jours+avec+une+timeline+Gantt;Piloter+les+op%C3%A9rations+h%C3%B4teli%C3%A8res+au+m%C3%AAme+endroit;G%C3%A9rer+les+r%C3%A9servations%2C+les+%C3%A9quipes+et+les+revenus;Connecter+les+serrures+proUSB+et+les+cartes+clients" alt="Animated Appointment PMS feature highlights" />
</a>

<br />

[![Build & Deploy](https://img.shields.io/github/actions/workflow/status/forslog/Appointment/release-and-deploy.yml?branch=main&label=build%20%26%20deploy&logo=githubactions)](https://github.com/forslog/Appointment/actions/workflows/release-and-deploy.yml)
[![Version](https://img.shields.io/github/v/release/forslog/Appointment?logo=semver)](https://github.com/forslog/Appointment/releases)
[![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=111827)](https://react.dev/)
[![TypeScript](https://img.shields.io/badge/TypeScript-7-3178C6?logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
[![Vite](https://img.shields.io/badge/Vite-8-646CFF?logo=vite&logoColor=white)](https://vite.dev/)
[![Capacitor](https://img.shields.io/badge/Capacitor-8-119EFF?logo=capacitor&logoColor=white)](https://capacitorjs.com/)
[![Languages](https://img.shields.io/badge/Languages-FR%20%7C%20EN%20%7C%20AR-0F766E)](https://github.com/forslog/Appointment)

**Un PMS hôtelier et resort conçu pour centraliser les réservations et les opérations quotidiennes.**

[Application Web](https://forslog.github.io/Appointment/) · [Téléchargements](https://github.com/forslog/Appointment/releases) · [Signaler un problème](https://github.com/forslog/Appointment/issues)

</div>

---

## Présentation

**Appointment PMS** est une application de gestion hôtelière (Property Management System) orientée **hôtels, résidences et resorts**. Elle rassemble dans une interface unique le planning des chambres et unités, le suivi des séjours, les opérations de réception, la facturation et les tâches d'exploitation.

L'interface est construite avec React 19 et TypeScript. Elle fonctionne comme application web et s'appuie sur Capacitor pour la cible Android. Une chaîne GitHub Actions est également configurée pour construire et publier les artefacts Web, Android et Windows.

> **Périmètre actuel :** les domaines métier actifs dans le code sont Hôtel et Resort. Les modules de canaux OTA et de serrures proUSB disposent d'interfaces et de fonctionnalités dédiées ; la présence d'un module ne signifie pas qu'un fournisseur externe ou un service cloud est automatiquement connecté.

## Aperçu des modules

| Module | Ce qu'il permet de faire |
|---|---|
| **Planning Gantt** | Visualiser les réservations sur une timeline, naviguer par date, ajuster le zoom et consulter les unités disponibles. |
| **Réservations & séjours** | Créer, modifier et suivre les dossiers clients, les dates, les occupants, les statuts et les paiements. |
| **Établissements & ressources** | Organiser les chambres et unités par établissement, domaine et catégorie. |
| **Housekeeping** | Suivre les états des chambres : propre, en nettoyage, sale ou hors service. |
| **Facturation & devis** | Préparer les documents commerciaux et suivre les montants, acomptes, soldes et moyens de paiement. |
| **Analytics & rapports** | Consulter les indicateurs de réservation et les vues de reporting disponibles dans l'application. |
| **Tâches opérationnelles** | Organiser les tâches des équipes, les statuts et les sous-tâches de service. |
| **Stock & équipements** | Gérer les articles, les quantités et les mouvements de stock. |
| **Tarification dynamique** | Définir et appliquer des tarifs par type de ressource et par date. |
| **Channel Manager** | Accéder à l'espace de gestion des canaux et aux outils de configuration/visualisation des échanges OTA et iCal. Les connexions réelles dépendent des intégrations effectivement configurées. |
| **Serrures proUSB** | Utiliser les fonctions dédiées aux encodeurs compatibles, aux cartes et à l'import/analyse de données CardLock MDB. L'encodeur physique est identifié automatiquement (numéro `Reader_000016` et machine code `5012 14D2`) via la commande `IniCard` mode 2. |

## Fonctionnalités transversales

- **Multi-établissements** : sélection et gestion du contexte de l'établissement.
- **Rôles applicatifs** : manager, réceptionniste, personnel et client, avec navigation adaptée au rôle et au domaine.
- **Multilingue** : français, anglais et arabe, avec prise en charge RTL pour l'arabe.
- **Thème clair et sombre**.
- **Expérience mobile** : navigation adaptée aux petits écrans et fiche de réservation tactile.
- **QR** : génération/affichage de pass et lecture via les vues dédiées.
- **Mode hors ligne** : indicateur de connectivité et persistance locale via IndexedDB avec mécanisme de repli local.
- **Retour audio et haptique** pour certaines interactions.
- **Exports** : génération de documents PDF et export iCalendar (.ics) selon les modules.

### Design system

L'interface partage un design system unique défini dans [`src/index.css`](./src/index.css) : jetons sémantiques (couleurs, rayons, ombres, espacements, durées, courbes `--ease-*`, échelle de `z-index`), primitives d'interaction (press instantané, focus visible, cibles tactiles ≥ 44 px) et animations de montage pour les menus, modales, tiroirs et toasts. Chaque écran apparaît en fondu au changement de vue (`pms-fade`), les panneaux de dialogue et leurs voiles sont animés par `pms-modal` / `pms-modal-backdrop`, les résultats surgissent avec `pms-pop` et les feuilles mobiles montent avec `pms-slide-up` ; ces animations restent sur le compositeur (`opacity`, `scale`, `translate`) et sont neutralisées sous `prefers-reduced-motion`. Les états de survol ne s'appliquent que sur pointeur fin (`hover: hover`), jamais au doigt. La barre supérieure et la navigation utilisent des matériaux translucides (`backdrop-filter`) désactivés automatiquement sous `prefers-reduced-transparency` et `prefers-contrast`. La mise en page est mobile-first et edge-to-edge (`viewport-fit=cover`, encoches et barres de gestes), avec une typographie à approche par taille, des chiffres tabulaires dans les tableaux et un repli statique sous `prefers-reduced-motion`. Les écrans héritent du fond `pms-canvas` de la coque applicative : ils ne redéclarent pas leur propre couleur de fond. Les nouveaux composants doivent réutiliser ces jetons et primitives plutôt que réintroduire des valeurs ou des animations ad hoc.

## Architecture technique

| Couche | Technologies |
|---|---|
| Interface | React 19, TypeScript, Tailwind CSS 4 |
| Build & développement | Vite 8 |
| Visualisation | Composants SVG React (aucune bibliothèque de graphiques) |
| Animations UI | CSS uniquement (jetons et animations `pms-*` dans `src/index.css`) |
| Icônes | Lucide React |
| Stockage local | IndexedDB via le module IndexedDB, avec fallback local |
| Mobile Android | Capacitor 8 |
| Serrures & données cartes | WebHID / USB, `mdb-reader`, QR Code |
| Qualité | TypeScript, tests Node.js, contrôle de parité i18n |
| Livraison | GitHub Actions, GitHub Pages, artefacts Android et Windows |

### Chargement et performance

La coque applicative (`TopBar`, `Sidebar`, planning et légende) est chargée
immédiatement ; les autres écrans et modales sont découpés par `React.lazy` et chargés à la
demande (`Suspense` + indicateur `pms-view-loading`). La fiche de réservation et les dialogues
d'impression sont eux aussi montés uniquement à l'ouverture. Le bundle initial reste ainsi autour de **≈ 208 kB gzip**
(contre 494 kB auparavant), et les dépendances lourdes (`jspdf`, `html2canvas`, génération de
QR) ne sont téléchargées qu'au premier usage. Voir [docs/ARCHITECTURE.md](./docs/ARCHITECTURE.md).

### État des données et synchronisation

Appointment PMS est **offline-first** : IndexedDB reste la source de vérité locale. Le projet Supabase distant utilise PostgreSQL 17 et expose 21 tables publiques, toutes avec RLS activé (état vérifié le 27-11-2026). Le moteur de synchronisation push/pull est livré et déclenché par l'application (mutations Outbox, reprise au focus, invalidations Realtime, watchdog périodique et synchronisation manuelle). Ses dispatchers couvrent 11 entités, mais la couverture CRUD reste incomplète : factures et tarifs dynamiques ne sont pas envoyés, et certains modules (Channel Manager, Spa, audit) restent locaux ou partiels. Le P2P LAN livré ne fait que découvrir les pairs ; il ne transporte pas encore les événements métier et n'est pas prêt pour le multi-appareils en production. Un statut réseau ou une présence de pair ne prouve jamais la synchronisation ni l'exclusivité des réservations. Voir [le plan Supabase/P2P](./docs/SUPABASE_SYNC_PLAN.md) et [l'audit CRUD](./docs/CRUD_SYNC_AUDIT.md).

### Import de la base proUSB CardLock

L'import de `CardLock.mdb` est une lecture de la base historique proUSB. Les bâtiments proviennent de `BuildingInfo` et les chambres de `RoomInfo` ; les séjours `GuestInfo` ne sont associés qu'à une chambre existante avec une référence bâtiment/étage/numéro non ambiguë et des dates valides. Les cartes (`CardInfo`, `Dai`), les ouvertures (`RecordOpen`), les opérateurs et les journaux sont des domaines distincts. Les chambres de démonstration sont écartées lors d'un import réel ; aucune chambre, aucun étage ni aucun tarif par défaut ne doit être inventé. `BldNo = 0` et `FlrNo = 0` sont des identifiants valides ; si `RoomNo` est vide, le parseur examine `RomID2` puis `RomID`. Consultez [l'analyse du schéma CardLock](./docs/CARDLOCK_DATABASE_ANALYSIS.md), le [tutoriel d'import détaillé](./docs/PROUSB_MDB_IMPORT_GUIDE.md) et le tutoriel intégré au Centre d'aide.

## Outils IA de développement

Le dépôt fournit une configuration MCP Supabase project-scoped en lecture seule pour les assistants de développement. Consultez [docs/SUPABASE_MCP.md](./docs/SUPABASE_MCP.md) pour connecter ChatGPT ou un IDE compatible et installer facultativement les Agent Skills Supabase.

## Démarrage rapide

### Prérequis

- Node.js 22 recommandé
- npm
- Android Studio + Android SDK uniquement pour compiler la cible Android

### Installation

```bash
git clone https://github.com/forslog/Appointment.git
cd Appointment
npm install
```

### Développement

```bash
npm run dev
```

Vite démarre le serveur sur le port **3000**.

### Vérification et build

```bash
# Vérification TypeScript
npm run lint

# Tests automatisés
npm test

# Parité des traductions fr / en / ar
npm run i18n:check

# Build de production
npm run build

# Prévisualisation du build
npm run preview
```

### Android

Le projet utilise Capacitor. Après le build Web, synchronisez les ressources puis ouvrez le projet Android :

```bash
npm run build
npx cap sync android
npx cap open android
```

La signature de production dépend des secrets et variables configurés dans GitHub Actions. Ne placez jamais de clés privées ou de mots de passe de signature dans le dépôt.

## Déploiement et téléchargements

- **Web** : [ouvrir Appointment PMS](https://forslog.github.io/Appointment/)
- **Android / Windows** : consulter la [page des Releases](https://github.com/forslog/Appointment/releases).
- **CI/CD** : suivre les [workflows GitHub Actions](https://github.com/forslog/Appointment/actions).

Les artefacts de release utilisent le préfixe `Appointment-PMS` et la version du tag, par exemple `Appointment-PMS-vX.Y.Z.apk`, `Appointment-PMS-vX.Y.Z.aab` et `Appointment-PMS-Setup-vX.Y.Z.exe`. Le package Android historique `com.planning.oran` reste inchangé pour préserver l'identité de l'application déjà publiée sur Google Play.

## Confidentialité et sécurité

- Les données de réservation et les informations personnelles doivent être traitées comme des données sensibles.
- Ne commitez jamais de secrets, clés privées, mots de passe ou fichiers de données clients.
- Les clés privilégiées ne doivent jamais être intégrées dans le bundle Web ou l'application mobile.
- Consultez la [politique de confidentialité](https://forslog.github.io/Appointment/privacy/) et la [procédure de suppression de compte](https://forslog.github.io/Appointment/delete-account/).

## Documentation du dépôt

- [Guide utilisateur complet — installation, mono/multi-postes et modules métier](./docs/USER_GUIDE_FR.md)

- [Contrat et consignes de développement](./AGENTS.md)
- [Architecture applicative](./docs/ARCHITECTURE.md)
- [Politique d'archivage et rétention des réservations](./docs/ARCHIVE_POLICY.md)
- [Internationalisation et RTL](./docs/I18N.md)
- [Inventaire des données et conformité Play / RGPD](./docs/COMPLIANCE.md)
- [Scorecard de santé engineering](./docs/HEALTH.md)
- [Plan de synchronisation Supabase](./docs/SUPABASE_SYNC_PLAN.md)
- [Release, signature et déploiement](./docs/RELEASE.md)
- [Bootstrap propriétaire (keystore, secrets, Play, Firebase)](./docs/ci/OWNER-BOOTSTRAP.md)
- [Qualité avancée optionnelle (E2E, Lighthouse, CodeQL)](./docs/ci/QUALITY-ADVANCED.md)
- [Analyse des tables et relations CardLock.mdb](./docs/CARDLOCK_DATABASE_ANALYSIS.md)
- [Tutoriel d'import CardLock.mdb](./docs/PROUSB_MDB_IMPORT_GUIDE.md)
- [Spécification du système proUSB](./docs/PROUSB_SPECIFICATION.md)
- [Guide des cartes](./README_CARDS.md)
- [Cartes système](./README_SYSTEM_CARD.md)
- [Journal des modifications](./CHANGELOG.md)

## Contribution

Les contributions et retours sont les bienvenus. Pour signaler un bug ou proposer une amélioration, ouvrez une [issue](https://github.com/forslog/Appointment/issues) en précisant les étapes pour reproduire le problème, le résultat attendu et le résultat obtenu.

---

<div align="center">

**Appointment PMS — Simplifier la gestion, fluidifier les séjours.**

<a href="https://github.com/forslog/Appointment">GitHub Repository</a> · <a href="https://github.com/forslog/Appointment/releases">Releases</a>

<img src="https://capsule-render.vercel.app/api?type=waving&color=0:06B6D4,55:1D4ED8,100:0F172A&height=100&section=footer" width="100%" alt="" />

</div>
