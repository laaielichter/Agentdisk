<p align="center"><a href="../README.md">English</a> | <a href="README.es.md">Español</a> | <a href="README.fr.md">Français</a> | Deutsch | <a href="README.nl.md">Nederlands</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a></p>
<p align="center"><sub>Diese Übersetzung bezieht sich auf Version 0.4.2 der englischen README.</sub></p>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/"><img src="assets/social.jpg" alt="agentdisk — Ballast weg, Arbeit bleibt." width="1000"></a></p>
<p align="center"><img src="logo.svg" width="60" height="60" alt="agentdisk Laufwerkssymbol"></p>
<h1 align="center">agentdisk</h1>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/">Website</a> · <a href="https://laaielichter.github.io/Agentdisk/#install">agentdisk holen</a> · <a href="clients.md">Agent verbinden</a></p>
<p align="center"><b>Festplatten-Aufräumen für KI-Coding-Agents, mit Undo. Sieh, was Claude Code, Cursor, Codex und 40 weitere auf deiner Platte hinterlassen haben,<br>prüfe, ob die nächsten Worktrees noch passen, und hol dir deinen Platz zurück, ohne Arbeit zu verlieren.</b></p>
<p align="center">
  <a href="https://github.com/laaielichter/Agentdisk/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/laaielichter/Agentdisk/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/laaielichter/Agentdisk/releases/latest"><img alt="Neueste Version" src="https://img.shields.io/github/v/release/laaielichter/Agentdisk"></a>
  <a href="../LICENSE"><img alt="Lizenz: MIT oder Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue"></a>
  <img alt="Plattformen: Windows, macOS, Linux" src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-informational">
  <a href="clients.md"><img alt="MCP-Server" src="https://img.shields.io/badge/MCP-server-8A2BE2"></a>
  <a href="#unterstützte-agents-und-tools"><img alt="43 Agents und Tools" src="https://img.shields.io/badge/agents%20and%20tools-43-2b7564"></a>
  <a href="https://github.com/laaielichter/Agentdisk/stargazers"><img alt="GitHub-Sterne" src="https://img.shields.io/github/stars/laaielichter/Agentdisk?style=social"></a>
</p>
<p align="center">
  <img src="demo.gif" alt="agentdisk scannt Agent-Worktrees und Build-Ordner, erstellt einen Aufräumplan und erklärt, warum ein Worktree mit einer .env-Datei behalten wird" width="900">
  <br><sub>Echte Ausgabe auf einem Testrechner mit Beispielprojekten.</sub>
</p>

agentdisk ist eine Einzelbinary-CLI und ein **MCP-Server**, der die Git-Worktrees, Checkpoints,
Transkripte und doppelten `node_modules`-, `.venv`-, `target/`- und `.godot/`-Ordner findet, die KI-Coding-
Agents hinterlassen. Es zeigt, wie viel *wirklich* zurückgeholt werden kann, und räumt nur auf, was sicher ist, mit Undo.

## Schnellstart

[Installiere es mit einem Befehl](#installation) und dann:

```sh
agentdisk scan -p ~/Projects
```

Du bekommst drei Tabellen (Agenten- und Tool-Daten, Worktrees, Abhängigkeits- und Build-Ordner), eine Zusammenfassung, was zurückgeholt werden kann, und was jeder Agent schon selbst aufräumt. Auf der Platte ändert sich nichts.

Dann, wenn du Platz zurück willst:

```sh
agentdisk plan -p ~/Projects     # a plan; moves nothing
agentdisk apply <plan-id>        # you type a code; items move to quarantine
agentdisk restore <plan-id>      # changed your mind? everything goes back
```

### Deinen Agent erst fragen lassen

Wenn der [MCP-Server](#nutzung-aus-deinem-agent-mcp-server) verbunden ist, kann ein Agent prüfen, bevor er die Platte füllt:

```text
You     Start 40 agents on this repo, each in its own worktree.

Agent   agentdisk_fit { "path": ".", "worktrees": 40 }

        agentdisk fit: NO, it does not fit
          One worktree:  1.42 GiB (28.62 MiB files, 1.40 GiB dependencies and build output)
          Needed:        57.00 GiB for 40 worktree(s)
          Room for:      26 worktree(s)
        Free 19.69 GiB first: agentdisk plan -p <projects folder> --free 20

Agent   There is room for 26 now. I can prepare a plan that frees 20 GB. You approve it in your terminal.
```

<sub>Ein Beispielgespräch; die Zahlen stammen aus einem Beispiel-Repository und die Ausgabe ist gekürzt.</sub>

### Auf Beispieldaten ausprobieren

Führe in einem Checkout auf macOS oder Linux [`./scripts/sample-projects.sh`](https://github.com/laaielichter/agentdisk/blob/main/scripts/sample-projects.sh) mit installiertem Git aus. Es legt einen temporären Arbeitsbereich an und zeigt Befehle zum Scannen, Planen und Ausprobieren von apply und restore in deinem Terminal. Das Beispiel enthält alte Node- und Rust-Builds, einen aktuellen Build und zwei Worktrees. Mit dem angezeigten `explain`-Befehl siehst du, warum der Worktree mit einer Beispieldatei `.env` behalten wird.

Brauchst du Platz für etwas Bestimmtes? Frag genau danach:

```sh
agentdisk fit ~/Projects/app --worktrees 5   # will five more worktrees fit?
agentdisk plan -p ~/Projects --free 20       # plan just enough to free 20 GB, cheapest to rebuild first
```

## Warum agentdisk?

- **Sieh die echten Kosten paralleler Agents.** Jeder Agent-Worktree bekommt sein eigenes `node_modules`, `.venv`, `target/` oder `.godot/`. agentdisk bringt sie in eine Tabelle, pro Agent.
- **Vertrau den Zahlen.** Hardlink-Dateien (pnpm, uv) werden einmal gezählt, und „rückholbar“ zählt nur Bytes, die wirklich zurückkommen.
- **Weiß es, bevor du startest.** `fit` sagt einem Agent, ob neue Worktrees oder ein großer Build noch passen, bevor die Platte mittendrin voll wird.
- **Aufräumen ohne Arbeitsverlust.** Worktrees mit nicht committeten Dateien, einer `.env`, einem Lock eines laufenden Agents oder Commits auf keinem Branch werden nie angefasst. Transkripte und Memories werden nie geplant.
- **Alles rückgängig machen.** Aufräumen verschiebt Elemente zuerst in Quarantäne; Löschen ist ein separater, späterer Schritt.
- **Der Mensch entscheidet.** Nur eine Person an einem Terminal kann einen Plan anwenden. KI-Agents können scannen, erklären und planen, mehr nicht.

## Installation

Linux und macOS, auch auf Servern, in Containern und auf ARM:

```sh
curl -fsSL https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.sh | sh
```

Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.ps1 | iex
```

Das Skript lädt ein Binary aus der neuesten Version herunter, prüft seine SHA-256 und installiert es nur für deinen Benutzer
(`~/.local/bin` oder `%LOCALAPPDATA%\Programs\agentdisk`). Es braucht kein Root und kein Rust. Der Anfang von
[install.sh](../scripts/install.sh) und [install.ps1](../scripts/install.ps1) listet die Einstellungen für einen anderen Ordner,
eine andere Version oder einen Mirror auf.

Mit Node.js, ohne vorher etwas zu installieren: `npx @laaielichter/agentdisk scan -p ~/Projects`. Das npm-Paket enthält
dieselben Binaries und hat keine Abhängigkeiten und kein Installationsskript.

Von Hand: Nimm das Archiv für dein System von der
[Releases-Seite](https://github.com/laaielichter/Agentdisk/releases/latest), entpacke es und lege
`agentdisk` in deinen `PATH`. `SHA256SUMS.txt` listet die Prüfsummen.

Oder baue aus dem Quellcode mit [Rust](https://rustup.rs) 1.82 oder neuer:

```sh
git clone https://github.com/laaielichter/agentdisk
cd agentdisk
cargo install --locked --path crates/agentdisk-cli
```

In einem Checkout unter Windows macht `.\scripts\install.ps1` dasselbe. Prüfe, ob es funktioniert: `agentdisk --version`

## Befehle

| Befehl | Was er tut | Ändert er die Platte? |
|---|---|---|
| `scan [-p dir] [--top N] [--min-mb N] [--full-paths] [--compare file]` | Agenten- und Tool-Daten, Worktrees, Build-Ordner und Änderungen seit einem gespeicherten Scan. `--top` und `--min-mb` behalten nur die größten Zeilen | Nein |
| `explain <dir>` | Was ein Ordner ist, wer ihn erstellt hat, darf er aufgeräumt werden und warum | Nein |
| `size <dir>` | Größe, Größe auf der Platte, Freigabe beim Löschen | Nein |
| `advise [-p dir]` | Gemeinsame Stores (pnpm, uv), Duplikate, Caches, Docker-/WSL-Disks, Agent-Einstellungen | Nein |
| `fit [repo] [--worktrees N] [--need GB] [--at dir]` | Passen neue Worktrees, eine große Installation oder ein Build noch? Exit-Code 0 ja, 1 nein | Nein |
| `check [--path dir]` | Schnelle Warnung bei wenig Platz, auf dem Home-Laufwerk und dem Laufwerk, auf dem du arbeitest, oder wenn Worktrees sich stapeln (für Hooks) | Nein |
| `adapters` | Welche Agents und Tools bekannt sind und hier gefunden werden | Nein |
| `plan [-p dir] [--free GB] [--full-paths]` | Speichert einen Aufräumplan; mit `--free` genau so viel für diesen Platz | Schreibt eine Plandatei |
| `plans` | Gespeicherte Pläne, neueste zuerst, mit Größe und ob sie angewendet wurden | Nein |
| `plans --prune [--older-than DAYS] [--dry-run]` | Entfernt gespeicherte Plandateien, die niemand braucht: leere, wiederhergestellte und bereinigte Pläne und nie angewendete Pläne älter als 30 Tage (oder DAYS). Nie einen angewendeten Plan. `--dry-run` listet sie nur auf | Löscht Plandateien |
| `quarantine [--full-paths]` | Quarantäne-Elemente früherer Aufräumaktionen, mit Plan-ID und ursprünglichem Pfad | Nein |
| `apply <id>` | Verschiebt Planelemente in Quarantäne (fragt nach einem Code). Nutze `--only 1,3` oder `--skip 2` mit den Elementnummern aus dem Plan, oder `--pick`, um aus einer Liste zu wählen | Verschiebt Dateien |
| `restore <id>` | Bringt sie zurück | Verschiebt Dateien |
| `purge` | Löscht Elemente in Quarantäne, die älter als 7 Tage sind (fragt dich) | Löscht |
| `compact <dir>` | Windows-WOF-Komprimierung für überwiegend gelesene Ordner | Komprimiert |
| `mcp` | MCP-Server auf stdio | Nein |

Umgeleitete und gepipete `scan`-, `plan`- und `quarantine`-Tabellen zeigen volle Pfade. Nutze `--full-paths`, um die vollen Pfade auch in einem Terminal zu sehen.

Jeder Lesebefehl hat `--json`. Siehe die [JSON-Formate und Beispiele](json.md).
Speichere deinen Projektordner einmal mit `agentdisk config --init`.
Das schnelle `check` nutzt auch die konfigurierten Adapter-Ordner und die Warnlimits `min_free_gb` und
`max_worktrees` (beide standardmäßig 20). Seine CLI-Flags überschreiben diese Limits.

## Sieh, was gewachsen ist

Speichere einen Snapshot und vergleiche einen späteren Scan derselben Ordner:

```sh
agentdisk scan -p ./projects --json > last.json
agentdisk scan -p ./projects --compare last.json
```

Mit Windows PowerShell 5.1 speichere den Snapshot als UTF-8:

```powershell
agentdisk scan -p .\projects --json | Out-File last.json -Encoding utf8
```

Der Vergleich zeigt Änderungen am freien Platz und an den Summen, plus die zehn größten Änderungen nach zugewiesener Größe. Mit `--json` gibt es ein `changes`-Objekt, das Skripte lesen können.

## Was sicher zu löschen ist

Nutze `keep = ["{home}/Projects/*/Library"]` in `config.toml`, um Ordner in Scans sichtbar zu lassen und vom Aufräumen auszuschließen. Pläne überspringen auch Ordner innerhalb eines geschützten Pfads und übergeordnete Ordner, die einen geschützten Ordner verschieben würden. Relative keep-Pfade beginnen im Home-Verzeichnis. Ein gespeicherter Plan prüft die aktuelle keep-Liste beim Anwenden erneut. Wenn die Konfiguration oder ein keep-Pfad nicht gelesen werden kann, überspringt das Aufräumen die Kandidaten und erklärt warum.

| Art | Wird geplant, wenn… | Nie, wenn… |
|---|---|---|
| Agent-Worktrees | sauber, 7+ Tage inaktiv, ungesperrt, Commits auf einem Branch | uncommittete oder untracked Dateien, ignorierte Dateien, die kein Build-Output sind (wie `.env`), gesperrt, Haupt-Worktree |
| Build-Ordner ([vollständige Liste und Marker](build-folders.md)) | Markdatei vorhanden, von Git ignoriert, inaktiv für `build_days` (14 Tage standardmäßig) | von Git verfolgt, sein Editor läuft (Godot, Unity, Unreal), alle Dateien über Hardlinks geteilt |
| Agent-Logs und -Caches | als regenerierbar markiert, inaktiv für `worktree_days` (7 Tage standardmäßig), Agent läuft nicht | — |
| Transkripte, Checkpoints, Memories, Einstellungen, Modelle, SDK-Downloads | — | **immer gemeldet, nie geplant** |

Branches werden immer behalten. Die Quarantäne liegt auf demselben Laufwerk, deshalb ist `apply` sofort.

## Nutzung aus deinem Agent (MCP-Server)

`agentdisk mcp` bietet schreibgeschützte Tools (`agentdisk_scan`, `agentdisk_explain`, `agentdisk_size`,
`agentdisk_advise`, `agentdisk_fit`, `agentdisk_check`, `agentdisk_quarantine`) plus `agentdisk_plan`. Es gibt kein
Tool zum Verschieben oder Löschen von Dateien. Antworten sind standardmäßig kurz (die 20 größten Zeilen), und `json: true` gibt dasselbe
JSON wie die Kommandozeile.

**Claude-Code-Plugin** (MCP-Server + Skill + Plattenprüfung beim Session-Start):

```
/plugin marketplace add laaielichter/agentdisk
/plugin install agentdisk@agentdisk
```

Nutzt du den ReversePort-Marketplace schon? `/plugin install agentdisk@reverseport` funktioniert auch. Das Plugin startet
das Binary `agentdisk`, also [installiere es](#installation) zuerst.

**Cursor, Codex, GitHub Copilot, Gemini CLI, Cline, Windsurf, Kiro, Zed, OpenCode:** siehe [docs/clients.md](clients.md).

## Unterstützte Agents und Tools

Claude Code · Cursor · OpenAI Codex · GitHub Copilot · Gemini CLI · Google Antigravity · Cline · Roo Code · Kilo Code ·
Windsurf · Kiro · OpenCode · Amp · Factory Droid · Aider · Zed · Continue · Crush · goose · Qwen Code · Kimi Code · Rovo Dev CLI ·
gptme · Letta Code · Claude Squad · Superset · Sculptor · Nimbalyst · Emdash · Tabnine ·
Mistral Vibe · OpenHands · OpenClaw · Hermes Agent · pi · Conductor · Vibe Kanban · Ollama · LM Studio ·
Hugging-Face-Cache · Godot-Editor · Playwright · ReversePort

Jeder ist eine kleine TOML-Datei. Fehlt einer, oder hat sich ein Pfad geändert? [Adapter hinzufügen](adapters.md).

## Wie es im Vergleich abschneidet

| | agentdisk | Festplattenanalysen (WizTree, dua, WinDirStat) | Build-Cleaner (kondo, npkill) | Aufräumen der Agenten selbst |
|---|---|---|---|---|
| Weiß, welcher Agent einen Ordner erstellt hat | Ja, 43 Agents und Tools | Nein | Nein | Nur der eigene |
| Weiß, was sicher zu löschen ist | Ja, mit Git-Prüfungen | Nein | Nur Build-Ordner | Nur eigene Daten |
| Zählt hardlinkte Bytes einmal | Ja | Manche | Nein | — |
| Undo | Quarantäne + Wiederherstellen | Nein | Nein | Unterschiedlich |
| Sagt, ob neue Worktrees oder ein Build passen | Ja, `fit` | Nein | Nein | Nein |
| Plant genau genug für den Platz, den du brauchst | Ja, `plan --free` | Nein | Nein | Nein |
| Nutzbar von KI-Agents | MCP-Server (nur lesen + planen), JSON | Manche haben JSON | Manche haben JSON | — |
| Was es nicht tut | Keine GUI; zählt Copy-on-Write-Klone noch nicht als geteilt | | | |

## Warum nicht einfach komprimieren?

Komprimierung bringt etwa 1,3–2x auf Code und Build-Output und fast nichts bei `.git`, Bildern,
Audio und Video. Der große Abfall ist die Dopplung. `agentdisk advise` zeigt auf gemeinsame Stores,
Copy-on-Write-Klone und die eigenen Grenzen der Agents; `agentdisk compact` kümmert sich um überwiegend gelesene Ordner unter Windows.

## FAQ

**Löscht es meine Arbeit?** Nicht von selbst. Scans schreiben nie. Ein Plan bewegt nichts. `apply` braucht dich,
um einen Code einzutippen, und verschiebt nur Elemente in Quarantäne. Nur `purge` löscht, und auch das fragt dich.

**Kann mein KI-Agent für mich aufräumen?** Er kann einen Plan erstellen und dir den Befehl zeigen. Ihn anzuwenden ist deine Sache.

**Sendet es Daten irgendwohin?** Nein. Es läuft lokal und hat keinen Netzwerkcode.

**Warum ist etwas „undocumented“?** Manche Agents dokumentieren nicht, wo sie Daten speichern. Diese Pfade
kommen aus Nutzerberichten und werden nur gemeldet.

## Bekannte Grenzen

- Copy-on-Write-Klone (ReFS-Block-Kloning, APFS-Klone, Btrfs-Reflinks) werden noch als separater Platz gezählt.
- „In Verwendung“-Erkennung: Windows verweigert das Verschieben offener Ordner; Linux prüft offene Dateien; macOS verlässt sich auf Inaktivitätszeit und Editor-Erkennung.
- Speicherpfade von Agents ändern sich zwischen Versionen; `agentdisk adapters` zeigt, was auf deiner Maschine gefunden wurde.

## Schwester-Tools

Vom selben Autor; lokal, Open Source, jedes mit eigenem MCP-Server.

- [**Stashpad**](https://github.com/laaielichter/stashpad): Memory für Agents, das du lesen, bearbeiten und dem du vertrauen kannst. Einfache Markdown-Dateien mit Quelle und Daten, und eine
  Review-Warteschlange für Agent-Schreibvorgänge.
- [**ReversePort**](https://github.com/laaielichter/reverseport): Apps, Spiele, Binaries und Websites reverse engineeren und zwischen Godot, Unity, Unreal, three.js
  und Sprachen portieren.

In Claude Code bekommst du alle drei aus einem Marketplace: `/plugin marketplace add laaielichter/reverseport`,
dann `/plugin install reverseport@reverseport`, `stashpad@reverseport` oder `agentdisk@reverseport`.

## Mitmachen

Adapter für mehr Agents sind die willkommensste Hilfe. Siehe [CONTRIBUTING.md](../CONTRIBUTING.md) und
[docs/adapters.md](adapters.md). Änderungen pro Version: [CHANGELOG.md](../CHANGELOG.md).

## Das Projekt unterstützen

Wenn agentdisk dir hilft, hilft ein ⭐ auf GitHub anderen, es zu finden.

Danke an alle, die beigetragen haben: [@ViktorBystrov72](https://github.com/ViktorBystrov72), [@dannyward630](https://github.com/dannyward630), [@ariktadas144](https://github.com/ariktadas144), [@Golden007-prog](https://github.com/Golden007-prog) und [@Beehtrix](https://github.com/Beehtrix).

## Lizenz

Lizenziert unter entweder [MIT](../LICENSE) oder [Apache-2.0](../LICENSE-APACHE), nach deiner Wahl.
