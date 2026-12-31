<p align="center"><a href="../README.md">English</a> | <a href="README.es.md">Español</a> | Français | <a href="README.de.md">Deutsch</a> | <a href="README.nl.md">Nederlands</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a></p>
<p align="center"><sub>Cette traduction correspond à la version 0.4.2 du README en anglais.</sub></p>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/"><img src="assets/social.jpg" alt="agentdisk : faites le tri, gardez le travail." width="1000"></a></p>
<p align="center"><img src="logo.svg" width="60" height="60" alt="icône de disque agentdisk"></p>
<h1 align="center">agentdisk</h1>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/">Site web</a> · <a href="https://laaielichter.github.io/Agentdisk/#install">Installer agentdisk</a> · <a href="clients.md">Connecter votre agent</a></p>
<p align="center"><b>Le rapport honnête de l'espace disque pour les agents de programmation IA : voyez ce que Claude Code, Cursor, Codex et d'autres laissent sur votre disque, vérifiez si les prochains worktrees tiennent, et récupérez votre espace sans perdre de travail.</b></p>
<p align="center">
  <a href="../LICENSE"><img alt="Licence : MIT ou Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue"></a>
  <img alt="Plateformes : Windows, macOS, Linux" src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-informational">
  <img alt="Serveur MCP" src="https://img.shields.io/badge/MCP-server-8A2BE2">
</p>

agentdisk est une CLI en un seul binaire et un **serveur MCP** qui trouve les worktrees Git, les points de contrôle, les transcriptions et les dossiers `node_modules`, `.venv`, `target/` et `.godot/` en double que laissent les agents de programmation IA. Il montre ce qui est *vraiment* récupérable et ne nettoie que ce qui est sûr, avec annulation.

## Démarrage rapide

```sh
agentdisk scan -p ~/Projects
```

Vous obtenez trois tableaux (données des agents et outils, worktrees, dossiers de dépendances et de compilation), un résumé de l'espace récupérable et ce que chaque agent nettoie déjà lui-même. Rien ne change sur le disque.

Ensuite, si vous voulez récupérer de l'espace :

```sh
agentdisk plan -p ~/Projects     # un plan ; ne déplace rien
agentdisk apply <plan-id>        # vous saisissez un code ; les éléments vont en quarantaine
agentdisk restore <plan-id>      # vous changez d'avis ? tout revient
```

Besoin de place pour quelque chose de précis ? Demandez exactement cela :

```sh
agentdisk fit ~/Projects/app --worktrees 5   # cinq worktrees de plus tiendront-ils ?
agentdisk plan -p ~/Projects --free 20       # un plan juste pour libérer 20 Go, du moins cher à reconstruire au plus cher
```

## Pourquoi agentdisk ?

- **Connaissez le coût réel des agents en parallèle.** Chaque worktree d'agent a son propre `node_modules`, `.venv`, `target/` ou `.godot/`. agentdisk les réunit dans un tableau, par agent.
- **Faites confiance aux chiffres.** Les fichiers liés physiquement (pnpm, uv) sont comptés une fois, et « récupérable » ne compte que les octets qui reviennent vraiment.
- **Sachez avant de commencer.** `fit` dit à un agent si de nouveaux worktrees ou une grosse compilation tiendront, avant que le disque ne se remplisse à moitié.
- **Nettoyez sans perdre de travail.** Les worktrees avec des fichiers non validés, un fichier `.env`, un verrou d'un agent en cours ou des commits qui ne sont sur aucune branche ne sont jamais touchés. Les transcriptions et les mémoires ne sont jamais planifiées.
- **Annulez tout.** Le nettoyage déplace d'abord les éléments en quarantaine ; la suppression est une étape ultérieure et séparée.
- **La personne garde le contrôle.** Seule une personne à un terminal peut appliquer un plan. Les agents IA peuvent analyser, expliquer et planifier, rien de plus.

## Installation

Linux et macOS, aussi sur les serveurs, dans les conteneurs et sur ARM :

```sh
curl -fsSL https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.sh | sh
```

Windows, dans PowerShell :

```powershell
irm https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.ps1 | iex
```

Le script télécharge un binaire de la dernière version, vérifie son SHA-256 et l'installe pour votre utilisateur seulement (`~/.local/bin`, ou `%LOCALAPPDATA%\Programs\agentdisk`). Il n'a besoin ni de root ni de Rust.

Avec Node.js, sans rien installer d'abord : `npx @laaielichter/agentdisk scan -p ~/Projects`

À la main : prenez l'archive de votre système sur la [page des versions](https://github.com/laaielichter/agentdisk/releases/latest), décompressez-la et placez `agentdisk` dans votre `PATH`. `SHA256SUMS.txt` contient les sommes de vérification.

Ou compilez depuis les sources avec [Rust](https://rustup.rs) 1.82 ou plus récent :

```sh
git clone https://github.com/laaielichter/agentdisk
cd agentdisk
cargo install --locked --path crates/agentdisk-cli
```

## Commandes

| Commande | Ce qu'elle fait | Modifie le disque ? |
|---|---|---|
| `scan [-p dir] [--top N] [--min-mb N] [--compare fichier]` | Données des agents et outils, worktrees, dossiers de compilation et changements depuis un scan enregistré | Non |
| `explain <dir>` | Ce qu'est un dossier, qui l'a créé, s'il peut être nettoyé et pourquoi | Non |
| `size <dir>` | Taille, taille sur le disque, espace libéré si supprimé | Non |
| `advise [-p dir]` | Stockages partagés (pnpm, uv), doublons, caches, disques Docker/WSL et réglages des agents | Non |
| `fit [repo] [--worktrees N] [--need GB] [--at dir]` | De nouveaux worktrees, une grosse installation ou une compilation tiendront-ils ? Code de sortie 0 oui, 1 non | Non |
| `check [--path dir]` | Alerte rapide quand l'espace est bas ou que les worktrees s'accumulent (pour les hooks) | Non |
| `adapters` | Quels agents et outils sont connus et trouvés ici | Non |
| `plan [-p dir] [--free GB]` | Enregistre un plan de nettoyage ; avec `--free`, juste assez pour cet espace | Écrit un fichier de plan |
| `plans` | Plans enregistrés, du plus récent au plus ancien, avec taille et état d'application | Non |
| `quarantine [--full-paths]` | Éléments en quarantaine des nettoyages précédents, avec leur id de plan et chemin d’origine | Non |
| `apply <id>` | Déplace les éléments du plan en quarantaine (demande un code). Utilisez `--pick` pour choisir dans une liste | Déplace des fichiers |
| `restore <id>` | Les remet à leur place | Déplace des fichiers |
| `purge` | Supprime les éléments en quarantaine depuis plus de 7 jours (vous le demande) | Supprime |
| `compact <dir>` | Compression WOF de Windows pour les dossiers lus souvent | Compresse |
| `mcp` | Serveur MCP sur stdio | Non |

Toutes les commandes en lecture seule acceptent `--json`. Enregistrez une fois votre dossier de projets avec `agentdisk config --init`.

## Ce qui peut être nettoyé sans risque

| Type | Planifié quand… | Jamais quand… |
|---|---|---|
| Worktrees d'agents | propres, inactifs depuis au moins 7 jours, déverrouillés, avec des commits sur une branche | fichiers non validés ou non suivis, fichiers ignorés qui ne sont pas des sorties de compilation (comme `.env`), verrouillés, worktree principal |
| Dossiers de compilation ([liste complète et marqueurs](build-folders.md)) | fichier marqueur présent, ignoré par Git, inactif depuis `build_days` (14 jours par défaut) | suivi par Git, éditeur en cours d'exécution (Godot, Unity, Unreal), tous les fichiers partagés par liens physiques |
| Journaux et caches d'agents | marqués régénérables, inactifs depuis `worktree_days` (7 jours par défaut), agent arrêté | — |
| Transcriptions, points de contrôle, mémoires, réglages, modèles, téléchargements SDK | — | **toujours signalés, jamais planifiés** |

Les branches sont toujours conservées. La quarantaine est sur le même disque, donc `apply` est instantané.

## Utilisation depuis votre agent (serveur MCP)

`agentdisk mcp` offre des outils en lecture seule (`agentdisk_scan`, `agentdisk_explain`, `agentdisk_size`, `agentdisk_advise`, `agentdisk_fit`, `agentdisk_check`, `agentdisk_quarantine`) plus `agentdisk_plan`. Il n'existe aucun outil pour déplacer ou supprimer des fichiers.

**Plugin Claude Code** (serveur MCP, compétence et vérification du disque au démarrage d'une session) :

```
/plugin marketplace add laaielichter/agentdisk
/plugin install agentdisk@agentdisk
```

Le plugin démarre le binaire `agentdisk`, donc [installez-le](#installation) d'abord.

**Cursor, Codex, GitHub Copilot, Gemini CLI, Cline, Windsurf, Kiro, Zed, OpenCode :** voir [docs/clients.md](clients.md).

## Agents et outils pris en charge

Claude Code · Cursor · OpenAI Codex · GitHub Copilot · Gemini CLI · Google Antigravity · Cline · Roo Code · Kilo Code · Windsurf · Kiro · OpenCode · Amp · Factory Droid · Aider · Zed · Continue · Crush · goose · Qwen Code · Kimi Code · Rovo Dev CLI · gptme · Letta Code · Claude Squad · Superset · Sculptor · Nimbalyst · Emdash · Tabnine · Mistral Vibe · OpenHands · OpenClaw · Hermes Agent · pi · Conductor · Vibe Kanban · Ollama · LM Studio · cache Hugging Face · éditeur Godot · Playwright · ReversePort

Chacun est un petit fichier TOML. Il en manque un, ou un chemin a changé ? [Ajoutez un adaptateur](adapters.md).

## FAQ

**Va-t-il supprimer mon travail ?** Pas tout seul. Les scans n'écrivent jamais. Un plan ne déplace rien. `apply` vous demande de saisir un code et ne fait que déplacer les éléments en quarantaine. Seul `purge` supprime, et il demande aussi.

**Mon agent IA peut-il nettoyer pour moi ?** Il peut créer un plan et vous montrer la commande. C'est à vous de l'appliquer.

**Envoie-t-il des données quelque part ?** Non. Il s'exécute localement et ne contient pas de code réseau.

## Limites connues

- Les clones copy-on-write (clonage de blocs ReFS, clones APFS, reflinks Btrfs) sont encore comptés comme espace séparé.
- Détection d'utilisation : Windows refuse de déplacer des dossiers ouverts ; Linux vérifie les fichiers ouverts ; macOS se fie au temps d'inactivité et à la détection de l'éditeur.
- Les chemins de stockage des agents changent entre versions ; `agentdisk adapters` montre ce qui a été trouvé sur votre machine.
