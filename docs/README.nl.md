<p align="center"><a href="../README.md">English</a> | <a href="README.es.md">Español</a> | <a href="README.fr.md">Français</a> | <a href="README.de.md">Deutsch</a> | Nederlands | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a></p>
<p align="center"><sub>Deze vertaling hoort bij versie 0.4.2 van de Engelse README.</sub></p>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/"><img src="assets/social.jpg" alt="agentdisk — ruim rommel op, houd je werk." width="1000"></a></p>
<p align="center"><img src="logo.svg" width="60" height="60" alt="agentdisk schijf-pictogram"></p>
<h1 align="center">agentdisk</h1>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/">Website</a> · <a href="https://laaielichter.github.io/Agentdisk/#install">agentdisk downloaden</a> · <a href="clients.md">Sluit je agent aan</a></p>
<p align="center"><b>Schijfopruiming voor AI-codeeragents, met ongedaan maken. Zie wat Claude Code, Cursor, Codex en 40 andere op je schijf hebben achtergelaten,<br>controleer of de volgende worktrees er nog bij passen, en krijg je ruimte terug zonder werk te verliezen.</b></p>
<p align="center">
  <a href="https://github.com/laaielichter/Agentdisk/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/laaielichter/Agentdisk/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/laaielichter/Agentdisk/releases/latest"><img alt="Nieuwste versie" src="https://img.shields.io/github/v/release/laaielichter/Agentdisk"></a>
  <a href="../LICENSE"><img alt="Licentie: MIT of Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue"></a>
  <img alt="Platforms: Windows, macOS, Linux" src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-informational">
  <a href="clients.md"><img alt="MCP-server" src="https://img.shields.io/badge/MCP-server-8A2BE2"></a>
  <a href="#ondersteunde-agents-en-tools"><img alt="43 agents en tools" src="https://img.shields.io/badge/agents%20and%20tools-43-2b7564"></a>
  <a href="https://github.com/laaielichter/Agentdisk/stargazers"><img alt="GitHub-sterren" src="https://img.shields.io/github/stars/laaielichter/Agentdisk?style=social"></a>
</p>
<p align="center">
  <img src="demo.gif" alt="agentdisk scant agent-worktrees en buildmappen, maakt een opruimplan en legt uit waarom een worktree met een .env-bestand wordt bewaard" width="900">
  <br><sub>Echte uitvoer op een testcomputer met voorbeeldprojecten.</sub>
</p>

agentdisk is een CLI met één binary en een **MCP-server** die de git-worktrees, checkpoints,
transcripten en dubbele `node_modules`-, `.venv`-, `target/`- en `.godot/`-mappen vindt die AI-codeeragents
achterlaten. Het laat zien wat *echt* terug te halen is en ruimt alleen veilige dingen op, met ongedaan maken.

## Snelstart

[Installeer het met één commando](#installatie) en daarna:

```sh
agentdisk scan -p ~/Projects
```

Je krijgt drie tabellen (gegevens van agents en tools, worktrees, afhankelijkheids- en buildmappen), een samenvatting van wat terug te halen is, en wat elke agent zelf al opruimt. Er verandert niets op schijf.

Dan, als je ruimte terug wilt:

```sh
agentdisk plan -p ~/Projects     # a plan; moves nothing
agentdisk apply <plan-id>        # you type a code; items move to quarantine
agentdisk restore <plan-id>      # changed your mind? everything goes back
```

### Laat je agent eerst vragen

Met de [MCP-server](#gebruik-vanuit-je-agent-mcp-server) verbonden kan een agent controleren voordat de schijf vol raakt:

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

<sub>Een voorbeeldgesprek; de getallen komen uit een voorbeeldrepository en de uitvoer is ingekort.</sub>

### Probeer het met voorbeeldgegevens

Voer in een checkout op macOS of Linux [`./scripts/sample-projects.sh`](https://github.com/laaielichter/agentdisk/blob/main/scripts/sample-projects.sh) uit met Git geïnstalleerd. Het maakt een tijdelijke werkruimte en toont commando's om te scannen, te plannen en apply en restore in je terminal te proberen. Het voorbeeld bevat oude Node- en Rust-builds, een recente build en twee worktrees. Gebruik het getoonde `explain`-commando om te zien waarom de worktree met een voorbeeld-`.env` wordt bewaard.

Ruimte nodig voor iets specifieks? Vraag er precies om:

```sh
agentdisk fit ~/Projects/app --worktrees 5   # will five more worktrees fit?
agentdisk plan -p ~/Projects --free 20       # plan just enough to free 20 GB, cheapest to rebuild first
```

## Waarom agentdisk?

- **Zie de echte kosten van parallelle agents.** Elke agent-worktree krijgt zijn eigen `node_modules`, `.venv`, `target/` of `.godot/`. agentdisk zet ze in één tabel, per agent.
- **Vertrouw de getallen.** Hard gelinkte bestanden (pnpm, uv) worden één keer geteld, en "terug te halen" telt alleen bytes die echt vrijkomen.
- **Weet het voordat je begint.** `fit` vertelt een agent of nieuwe worktrees of een grote build er nog bij passen, voordat de schijf halverwege vol raakt.
- **Ruim op zonder werk te verliezen.** Worktrees met niet-gecommitte bestanden, een `.env`, een lock van een draaiende agent of commits op geen enkele branch worden nooit aangeraakt. Transcripten en herinneringen komen nooit in een plan.
- **Maak alles ongedaan.** Opruimen verplaatst items eerst naar de quarantaine; verwijderen is een aparte, latere stap.
- **De mens houdt de leiding.** Alleen een persoon aan een terminal kan een plan toepassen. AI-agents kunnen scannen, uitleggen en plannen, niet meer.

## Installatie

Linux en macOS, ook op servers, in containers en op ARM:

```sh
curl -fsSL https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.sh | sh
```

Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.ps1 | iex
```

Het script downloadt één binary van de nieuwste release, controleert de SHA-256 en installeert het alleen voor je gebruiker
(`~/.local/bin` of `%LOCALAPPDATA%\Programs\agentdisk`). Het heeft geen root en geen Rust nodig. Bovenaan
[install.sh](../scripts/install.sh) en [install.ps1](../scripts/install.ps1) staan de instellingen voor een andere map,
versie of mirror.

Met Node.js, zonder eerst iets te installeren: `npx @laaielichter/agentdisk scan -p ~/Projects`. Het npm-pakket bevat
dezelfde binaries en heeft geen afhankelijkheden en geen installatiescript.

Handmatig: pak het archief voor je systeem van de
[Releases-pagina](https://github.com/laaielichter/agentdisk/releases/latest), pak het uit en zet
`agentdisk` in je `PATH`. `SHA256SUMS.txt` bevat de checksums.

Of bouw uit broncode met [Rust](https://rustup.rs) 1.82 of nieuwer:

```sh
git clone https://github.com/laaielichter/agentdisk
cd agentdisk
cargo install --locked --path crates/agentdisk-cli
```

In een checkout op Windows doet `.\scripts\install.ps1` hetzelfde. Controleer of het werkt: `agentdisk --version`

## Commando's

| Commando | Wat het doet | Verandert het de schijf? |
|---|---|---|
| `scan [-p dir] [--top N] [--min-mb N] [--full-paths] [--compare file]` | Gegevens van agents en tools, worktrees, buildmappen en wijzigingen sinds een opgeslagen scan. `--top` en `--min-mb` houden alleen de grootste rijen | Nee |
| `explain <dir>` | Wat een map is, wie hem maakte, mag hij opgeruimd worden en waarom | Nee |
| `size <dir>` | Grootte, grootte op schijf, vrijgekomen ruimte bij verwijderen | Nee |
| `advise [-p dir]` | Gedeelde opslag (pnpm, uv), duplicaten, caches, Docker-/WSL-schijven, agent-instellingen | Nee |
| `fit [repo] [--worktrees N] [--need GB] [--at dir]` | Passen nieuwe worktrees, een grote installatie of een build er nog bij? Exitcode 0 ja, 1 nee | Nee |
| `check [--path dir]` | Snelle waarschuwing bij weinig ruimte, op de homeschijf en de schijf waar je werkt, of als worktrees zich opstapelen (voor hooks) | Nee |
| `adapters` | Welke agents en tools bekend zijn en hier zijn gevonden | Nee |
| `plan [-p dir] [--free GB] [--full-paths]` | Slaat een opruimplan op; met `--free` alleen genoeg voor die ruimte | Schrijft een planbestand |
| `plans` | Opgeslagen plannen, nieuwste eerst, met grootte en of ze zijn toegepast | Nee |
| `plans --prune [--older-than DAYS] [--dry-run]` | Verwijdert opgeslagen planbestanden die niemand nodig heeft: lege, herstelde en geleegde plannen, en nooit-toegepaste plannen ouder dan 30 dagen (of DAYS). Nooit een toegepast plan. `--dry-run` toont ze alleen | Verwijdert planbestanden |
| `quarantine [--full-paths]` | Items in quarantaine van eerdere opruimacties, met plan-id en oorspronkelijk pad | Nee |
| `apply <id>` | Verplaatst planitems naar de quarantaine (vraagt om een code). Gebruik `--only 1,3` of `--skip 2` met de itemnummers uit het plan, of `--pick` om uit een lijst te kiezen | Verplaatst bestanden |
| `restore <id>` | Zet ze terug | Verplaatst bestanden |
| `purge` | Verwijdert items in quarantaine ouder dan 7 dagen (vraagt jou) | Verwijdert |
| `compact <dir>` | Windows WOF-compressie voor mappen die vooral worden gelezen | Comprimeert |
| `mcp` | MCP-server op stdio | Nee |

Omgeleide en via een pijp doorgestuurde `scan`-, `plan`- en `quarantine`-tabellen tonen volledige paden. Gebruik `--full-paths` om de volledige paden ook in een terminal te zien.

Elk leescommando heeft `--json`. Zie de [JSON-formaten en voorbeelden](json.md).
Sla je projectmap één keer op met `agentdisk config --init`.
De snelle `check` gebruikt ook de geconfigureerde adaptermappen en de waarschuwingslimieten `min_free_gb` en
`max_worktrees` (beide standaard 20). De CLI-opties overschrijven die limieten.

## Zie wat er groeide

Sla een snapshot op en vergelijk een latere scan van dezelfde mappen:

```sh
agentdisk scan -p ./projects --json > last.json
agentdisk scan -p ./projects --compare last.json
```

Met Windows PowerShell 5.1 sla je de snapshot op als UTF-8:

```powershell
agentdisk scan -p .\projects --json | Out-File last.json -Encoding utf8
```

De vergelijking toont wijzigingen in vrije ruimte en totalen, plus de tien grootste itemwijzigingen op toegewezen grootte. Voeg `--json` toe voor een `changes`-object dat scripts kunnen lezen.

## Wat veilig is om op te ruimen

Gebruik `keep = ["{home}/Projects/*/Library"]` in `config.toml` om mappen zichtbaar in scans te houden en buiten opruiming. Plannen slaan ook mappen binnen een keep-pad over en bovenliggende mappen die een keep-map zouden verplaatsen. Relatieve keep-paden beginnen in de homedirectory. Een opgeslagen plan controleert de huidige keep-lijst opnieuw bij toepassen. Als de configuratie of een keep-pad niet gelezen kan worden, slaat opruiming de kandidaten over en legt uit waarom.

| Soort | In het plan wanneer… | Nooit wanneer… |
|---|---|---|
| Agent-worktrees | schoon, 7+ dagen inactief, niet vergrendeld, commits op een branch | niet-gecommitte of niet-getrackte bestanden, genegeerde bestanden die geen build-uitvoer zijn (zoals `.env`), vergrendeld, hoofd-worktree |
| Buildmappen ([volledige lijst en markeringen](build-folders.md)) | markeringsbestand aanwezig, door git genegeerd, inactief voor `build_days` (standaard 14 dagen) | door git getrackt, de editor draait (Godot, Unity, Unreal), alle bestanden gedeeld via hardlinks |
| Agent-logs en caches | gemarkeerd als regenereerbaar, inactief voor `worktree_days` (standaard 7 dagen), agent draait niet | — |
| Transcripten, checkpoints, herinneringen, instellingen, modellen, SDK-downloads | — | **altijd gemeld, nooit gepland** |

Branches worden altijd bewaard. De quarantaine staat op dezelfde schijf, dus `apply` is direct.

## Gebruik vanuit je agent (MCP-server)

`agentdisk mcp` biedt alleen-lezen tools (`agentdisk_scan`, `agentdisk_explain`, `agentdisk_size`,
`agentdisk_advise`, `agentdisk_fit`, `agentdisk_check`, `agentdisk_quarantine`) plus `agentdisk_plan`. Er is geen
tool om bestanden te verplaatsen of te verwijderen. Antwoorden zijn standaard kort (de 20 grootste rijen), en `json: true` geeft dezelfde
JSON als de opdrachtregel.

**Claude Code-plugin** (MCP-server + skill + schijfcontrole bij sessiestart):

```
/plugin marketplace add laaielichter/agentdisk
/plugin install agentdisk@agentdisk
```

Gebruik je al de ReversePort-marketplace? `/plugin install agentdisk@reverseport` werkt ook. De plugin start
de `agentdisk`-binary, dus [installeer het](#installatie) eerst.

**Cursor, Codex, GitHub Copilot, Gemini CLI, Cline, Windsurf, Kiro, Zed, OpenCode:** zie [docs/clients.md](clients.md).

## Ondersteunde agents en tools

Claude Code · Cursor · OpenAI Codex · GitHub Copilot · Gemini CLI · Google Antigravity · Cline · Roo Code · Kilo Code ·
Windsurf · Kiro · OpenCode · Amp · Factory Droid · Aider · Zed · Continue · Crush · goose · Qwen Code · Kimi Code · Rovo Dev CLI ·
gptme · Letta Code · Claude Squad · Superset · Sculptor · Nimbalyst · Emdash · Tabnine ·
Mistral Vibe · OpenHands · OpenClaw · Hermes Agent · pi · Conductor · Vibe Kanban · Ollama · LM Studio ·
Hugging Face-cache · Godot-editor · Playwright · ReversePort

Elk is een klein TOML-bestand. Ontbreekt er een, of is een pad veranderd? [Voeg een adapter toe](adapters.md).

## Hoe het zich verhoudt

| | agentdisk | Schijfanalyzers (WizTree, dua, WinDirStat) | Build-cleaners (kondo, npkill) | Eigen opruiming van agents |
|---|---|---|---|---|
| Weet welke agent een map maakte | Ja, 43 agents en tools | Nee | Nee | Alleen de eigen |
| Weet wat veilig te verwijderen is | Ja, met git-controles | Nee | Alleen buildmappen | Alleen eigen gegevens |
| Telt hard gelinkte bytes één keer | Ja | Sommige | Nee | — |
| Ongedaan maken | Quarantaine + herstellen | Nee | Nee | Verschilt |
| Zegt of nieuwe worktrees of een build passen | Ja, `fit` | Nee | Nee | Nee |
| Plant precies genoeg voor de ruimte die je nodig hebt | Ja, `plan --free` | Nee | Nee | Nee |
| Bruikbaar door AI-agents | MCP-server (alleen lezen + plannen), JSON | Sommige hebben JSON | Sommige hebben JSON | — |
| Wat het niet doet | Geen GUI; telt copy-on-write-klonen nog niet als gedeeld | | | |

## Waarom niet gewoon comprimeren?

Compressie levert ongeveer 1,3–2x op code en build-uitvoer en bijna niets op `.git`, afbeeldingen,
audio en video. De grote verspilling is duplicatie. `agentdisk advise` wijst op gedeelde opslag,
copy-on-write-klonen en de eigen limieten van agents; `agentdisk compact` behandelt mappen die vooral gelezen worden op Windows.

## FAQ

**Verwijdert het mijn werk?** Niet vanzelf. Scans schrijven nooit. Een plan verplaatst niets. `apply` vraagt jou
een code in te typen en verplaatst alleen items naar de quarantaine. Alleen `purge` verwijdert, en dat vraagt ook.

**Kan mijn AI-agent voor mij opruimen?** Het kan een plan maken en je het commando tonen. Toepassen doe je zelf.

**Stuurt het gegevens ergens heen?** Nee. Het draait lokaal en heeft geen netwerkcode.

**Waarom staat iets als "undocumented"?** Sommige agents documenteren niet waar ze gegevens bewaren. Die paden
komen uit gebruikersrapporten en worden alleen gemeld.

## Bekende beperkingen

- Copy-on-write-klonen (ReFS-blokklonen, APFS-klonen, Btrfs-reflinks) tellen nog als aparte ruimte.
- Detectie van "in gebruik": Windows weigert open mappen te verplaatsen; Linux controleert open bestanden; macOS vertrouwt op inactiviteitstijd en editordetectie.
- Opslagpaden van agents veranderen tussen versies; `agentdisk adapters` toont wat op jouw machine is gevonden.

## Zuster-tools

Van dezelfde auteur; lokaal, open source, elk met een eigen MCP-server.

- [**Stashpad**](https://github.com/laaielichter/stashpad): geheugen voor agents dat je kunt lezen, bewerken en vertrouwen. Eenvoudige Markdown-bestanden met een bron en datums, en een
  reviewwachtrij voor schrijfacties van agents.
- [**ReversePort**](https://github.com/laaielichter/reverseport): reverse-engineer apps, games, binaries en websites en port ze tussen Godot, Unity, Unreal, three.js
  en talen.

In Claude Code haal je alle drie uit één marketplace: `/plugin marketplace add laaielichter/reverseport`,
daarna `/plugin install reverseport@reverseport`, `stashpad@reverseport` of `agentdisk@reverseport`.

## Bijdragen

Adapters voor meer agents zijn de meest welkome hulp. Zie [CONTRIBUTING.md](../CONTRIBUTING.md) en
[docs/adapters.md](adapters.md). Wijzigingen per versie: [CHANGELOG.md](../CHANGELOG.md).

## Steun het project

Als agentdisk nuttig is, helpt een ⭐ op GitHub anderen het te vinden.

Dank aan iedereen die heeft bijgedragen: [@ViktorBystrov72](https://github.com/ViktorBystrov72), [@dannyward630](https://github.com/dannyward630), [@ariktadas144](https://github.com/ariktadas144), [@Golden007-prog](https://github.com/Golden007-prog) en [@Beehtrix](https://github.com/Beehtrix).

## Licentie

Gelicenseerd onder [MIT](../LICENSE) of [Apache-2.0](../LICENSE-APACHE), naar keuze.
