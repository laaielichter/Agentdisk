<p align="center"><a href="../README.md">English</a> | <a href="README.es.md">Español</a> | <a href="README.fr.md">Français</a> | <a href="README.de.md">Deutsch</a> | <a href="README.nl.md">Nederlands</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.ja.md">日本語</a> | 한국어</p>
<p align="center"><sub>이 번역은 영어 README 0.4.2 버전을 기준으로 합니다.</sub></p>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/"><img src="assets/social.jpg" alt="agentdisk — 불필요한 것은 지우고, 작업은 그대로." width="1000"></a></p>
<p align="center"><img src="logo.svg" width="60" height="60" alt="agentdisk 드라이브 아이콘"></p>
<h1 align="center">agentdisk</h1>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/">웹사이트</a> · <a href="https://laaielichter.github.io/Agentdisk/#install">agentdisk 받기</a> · <a href="clients.md">에이전트 연결</a></p>
<p align="center"><b>AI 코딩 에이전트를 위한 되돌릴 수 있는 디스크 정리 도구. Claude Code, Cursor, Codex 등 40개 이상의 에이전트가 디스크에 남긴 것을 확인하고,<br>다음 워크트리가 들어갈 공간이 있는지 미리 확인하며, 작업을 잃지 않고 공간을 되찾으세요.</b></p>
<p align="center">
  <a href="https://github.com/laaielichter/Agentdisk/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/laaielichter/Agentdisk/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/laaielichter/Agentdisk/releases/latest"><img alt="최신 릴리스" src="https://img.shields.io/github/v/release/laaielichter/Agentdisk"></a>
  <a href="../LICENSE"><img alt="라이선스: MIT 또는 Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue"></a>
  <img alt="플랫폼: Windows, macOS, Linux" src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-informational">
  <a href="clients.md"><img alt="MCP 서버" src="https://img.shields.io/badge/MCP-server-8A2BE2"></a>
  <a href="#지원되는-에이전트와-도구"><img alt="43개 에이전트와 도구" src="https://img.shields.io/badge/agents%20and%20tools-43-2b7564"></a>
  <a href="https://github.com/laaielichter/Agentdisk/stargazers"><img alt="GitHub 스타" src="https://img.shields.io/github/stars/laaielichter/Agentdisk?style=social"></a>
</p>
<p align="center">
  <img src="demo.gif" alt="agentdisk가 에이전트 워크트리와 빌드 폴더를 스캔하고, 정리 계획을 만들며, .env 파일이 있는 워크트리를 남기는 이유를 설명하는 화면" width="900">
  <br><sub>샘플 프로젝트가 있는 테스트 머신에서 실제로 실행한 출력입니다.</sub>
</p>

agentdisk는 단일 바이너리 CLI이자 **MCP 서버**로, AI 코딩 에이전트가 남긴 Git 워크트리,
체크포인트, 트랜스크립트, 중복된 `node_modules`, `.venv`, `target/`, `.godot/` 폴더를 찾습니다.
*실제로* 되찾을 수 있는 공간이 얼마인지 보여주고, 안전한 것만 되돌릴 수 있게 정리합니다.

## 빠른 시작

[한 줄 명령으로 설치](#설치)한 다음:

```sh
agentdisk scan -p ~/Projects
```

세 개의 표(에이전트와 도구 데이터, 워크트리, 종속성 및 빌드 폴더), 되찾을 수 있는 공간 요약, 각 에이전트가 스스로 정리하는 내용이 나옵니다. 디스크의 어떤 것도 바꾸지 않습니다.

그리고 공간을 되찾고 싶다면:

```sh
agentdisk plan -p ~/Projects     # a plan; moves nothing
agentdisk apply <plan-id>        # you type a code; items move to quarantine
agentdisk restore <plan-id>      # changed your mind? everything goes back
```

### 에이전트가 먼저 묻게 하기

[MCP 서버](#에이전트에서-사용mcp-서버)를 연결하면 에이전트가 디스크를 채우기 전에 확인할 수 있습니다:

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

<sub>예시 대화이며, 숫자는 샘플 저장소에서 나온 값이고 출력은 줄인 것입니다.</sub>

### 샘플 데이터로 시험하기

macOS 또는 Linux 체크아웃에서 Git이 설치되어 있다면 [`./scripts/sample-projects.sh`](https://github.com/laaielichter/agentdisk/blob/main/scripts/sample-projects.sh)를 실행하세요. 임시 작업 공간을 만들고 스캔, 계획, apply와 restore를 시험할 명령을 출력합니다. 샘플에는 오래된 Node와 Rust 빌드, 최신 빌드, 워크트리 두 개가 있습니다. 출력된 `explain` 명령으로 샘플 `.env`가 있는 워크트리를 왜 남기는지 볼 수 있습니다.

특정한 공간이 필요하신가요? 정확히 그만큼을 요청하세요:

```sh
agentdisk fit ~/Projects/app --worktrees 5   # will five more worktrees fit?
agentdisk plan -p ~/Projects --free 20       # plan just enough to free 20 GB, cheapest to rebuild first
```

## 왜 agentdisk인가요?

- **병렬 에이전트의 실제 비용을 봅니다.** 에이전트 워크트리마다 자체 `node_modules`, `.venv`, `target/`, `.godot/`가 있습니다. agentdisk는 이를 에이전트별로 한 표에 모읍니다.
- **숫자를 믿을 수 있습니다.** 하드 링크된 파일(pnpm, uv)은 한 번만 세고, "되찾을 수 있는 공간"은 실제로 돌아오는 바이트만 셉니다.
- **시작하기 전에 압니다.** `fit`은 디스크가 중간에 가득 차기 전에 새 워크트리나 큰 빌드가 들어갈 수 있는지 에이전트에 알려줍니다.
- **작업을 잃지 않고 정리합니다.** 커밋되지 않은 파일, `.env`, 실행 중인 에이전트의 잠금, 어떤 브랜치에도 없는 커밋이 있는 워크트리는 절대 건드리지 않습니다. 트랜스크립트와 메모리는 계획에 절대 넣지 않습니다.
- **무엇이든 되돌립니다.** 정리는 먼저 항목을 격리소로 옮깁니다. 삭제는 별개의 나중 단계입니다.
- **사람이 결정합니다.** 터미널 앞의 사람만 계획을 적용할 수 있습니다. AI 에이전트는 스캔, 설명, 계획만 할 수 있습니다.

## 설치

Linux와 macOS, 서버와 컨테이너, ARM에서도:

```sh
curl -fsSL https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.sh | sh
```

Windows, PowerShell에서:

```powershell
irm https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.ps1 | iex
```

스크립트는 최신 릴리스에서 바이너리 하나를 내려받아 SHA-256을 확인하고 사용자 본인만을 위해 설치합니다
(`~/.local/bin` 또는 `%LOCALAPPDATA%\Programs\agentdisk`). root도 Rust도 필요 없습니다.
[install.sh](../scripts/install.sh)와 [install.ps1](../scripts/install.ps1) 상단에 다른 폴더, 버전, 미러 설정이 있습니다.

Node.js가 있으면 아무것도 설치하지 않고: `npx @laaielichter/agentdisk scan -p ~/Projects`. npm 패키지에는
같은 바이너리가 들어 있고 의존성이나 설치 스크립트가 없습니다.

직접: [Releases 페이지](https://github.com/laaielichter/agentdisk/releases/latest)에서 시스템용 압축 파일을 받아
압축을 풀고 `agentdisk`를 `PATH`에 넣습니다. `SHA256SUMS.txt`에 체크섬이 있습니다.

또는 [Rust](https://rustup.rs) 1.82 이상으로 소스에서 빌드:

```sh
git clone https://github.com/laaielichter/agentdisk
cd agentdisk
cargo install --locked --path crates/agentdisk-cli
```

Windows 체크아웃에서는 `.\scripts\install.ps1`이 같은 일을 합니다. 확인: `agentdisk --version`

## 명령

| 명령 | 하는 일 | 디스크를 바꾸나요? |
|---|---|---|
| `scan [-p dir] [--top N] [--min-mb N] [--full-paths] [--compare file]` | 에이전트와 도구 데이터, 워크트리, 빌드 폴더, 저장한 스캔 이후의 변경. `--top`과 `--min-mb`는 큰 행만 남김 | 아니요 |
| `explain <dir>` | 폴더가 무엇인지, 누가 만들었는지, 정리해도 되는지와 이유 | 아니요 |
| `size <dir>` | 크기, 디스크 사용량, 삭제 시 확보 공간 | 아니요 |
| `advise [-p dir]` | 공유 저장소(pnpm, uv), 중복, 캐시, Docker/WSL 디스크, 에이전트 설정 | 아니요 |
| `fit [repo] [--worktrees N] [--need GB] [--at dir]` | 새 워크트리, 큰 설치, 빌드가 들어갈 수 있나요? 종료 코드 0 예, 1 아니요 | 아니요 |
| `check [--path dir]` | 공간이 적을 때, 홈 드라이브와 작업 드라이브, 워크트리가 쌓일 때 빠른 경고(훅용) | 아니요 |
| `adapters` | 어떤 에이전트와 도구를 알고 있으며 여기서 찾았는지 | 아니요 |
| `plan [-p dir] [--free GB] [--full-paths]` | 정리 계획 저장. `--free`면 그 공간만큼 | 계획 파일 작성 |
| `plans` | 저장된 계획을 최신순으로 크기와 적용 여부와 함께 표시 | 아니요 |
| `plans --prune [--older-than DAYS] [--dry-run]` | 필요 없는 저장 계획 파일 제거: 빈 것, 복원 및 삭제된 것, 30일(또는 DAYS)보다 오래된 미적용 계획. 적용된 계획은 절대 아님. `--dry-run`은 목록만 | 계획 파일 삭제 |
| `quarantine [--full-paths]` | 이전 정리에서 격리된 항목(계획 ID와 원래 경로 포함) | 아니요 |
| `apply <id>` | 계획 항목을 격리소로 이동(코드 입력 요청). 계획의 항목 번호와 함께 `--only 1,3` 또는 `--skip 2` 사용, 목록에서 고르려면 `--pick` | 파일 이동 |
| `restore <id>` | 되돌리기 | 파일 이동 |
| `purge` | 7일보다 오래된 격리 항목 삭제(확인 요청) | 삭제 |
| `compact <dir>` | 주로 읽는 폴더용 Windows WOF 압축 | 압축 |
| `mcp` | stdio 기반 MCP 서버 | 아니요 |

리다이렉션하거나 파이프한 `scan`, `plan`, `quarantine` 표는 전체 경로를 보여줍니다. 터미널에서도 전체 경로를 보려면 `--full-paths`를 사용하세요.

모든 읽기 명령에 `--json`이 있습니다. [JSON 형식과 예시](json.md)를 보세요.
프로젝트 폴더를 `agentdisk config --init`으로 한 번 저장하세요.
빠른 `check`는 설정된 어댑터 폴더와 경고 한도 `min_free_gb`,
`max_worktrees`(둘 다 기본값 20)도 사용합니다. CLI 플래그가 이 한도를 덮어씁니다.

## 무엇이 늘었는지 보기

스냅샷을 저장하고 같은 폴더의 나중 스캔과 비교:

```sh
agentdisk scan -p ./projects --json > last.json
agentdisk scan -p ./projects --compare last.json
```

Windows PowerShell 5.1에서는 스냅샷을 UTF-8로 저장하세요:

```powershell
agentdisk scan -p .\projects --json | Out-File last.json -Encoding utf8
```

비교는 사용 가능한 공간과 합계의 변화, 할당 크기 기준으로 가장 많이 바뀐 항목 10개를 보여줍니다. `--json`을 붙이면 스크립트가 읽을 수 있는 `changes` 객체가 나옵니다.

## 안전하게 정리할 수 있는 것

`config.toml`에서 `keep = ["{home}/Projects/*/Library"]`를 쓰면 폴더를 스캔에 보이게 두고 정리에서 제외합니다. 계획은 keep 경로 안의 폴더와 keep 폴더를 옮기게 될 상위 폴더도 건너뜁니다. 상대 keep 경로는 홈 디렉터리에서 시작합니다. 저장된 계획은 적용할 때 현재 keep 목록을 다시 확인합니다. 설정이나 keep 경로를 읽을 수 없으면 정리는 후보를 건너뛰고 이유를 설명합니다.

| 종류 | 계획에 들어가는 경우… | 절대 안 들어가는 경우… |
|---|---|---|
| 에이전트 워크트리 | 깨끗함, 7일 이상 유휴, 잠금 없음, 브랜치에 커밋 있음 | 커밋되지 않았거나 추적되지 않은 파일, 빌드 출력이 아닌 무시된 파일(`.env` 등), 잠김, 메인 워크트리 |
| 빌드 폴더([전체 목록과 마커](build-folders.md)) | 마커 파일 있음, Git이 무시함, `build_days`(기본 14일) 동안 유휴 | Git이 추적함, 편집기가 실행 중(Godot, Unity, Unreal), 모든 파일이 하드 링크로 공유됨 |
| 에이전트 로그와 캐시 | 재생성 가능으로 표시됨, `worktree_days`(기본 7일) 동안 유휴, 에이전트가 실행 중 아님 | — |
| 트랜스크립트, 체크포인트, 메모리, 설정, 모델, SDK 다운로드 | — | **항상 보고, 절대 계획하지 않음** |

브랜치는 항상 남습니다. 격리소는 같은 드라이브에 있어 `apply`는 즉시입니다.

## 에이전트에서 사용(MCP 서버)

`agentdisk mcp`는 읽기 전용 도구(`agentdisk_scan`, `agentdisk_explain`, `agentdisk_size`,
`agentdisk_advise`, `agentdisk_fit`, `agentdisk_check`, `agentdisk_quarantine`)와 `agentdisk_plan`을 제공합니다. 파일을 옮기거나 삭제하는
도구는 없습니다. 답변은 기본적으로 짧으며(최대 20행), `json: true`는 명령줄과 같은 JSON을 돌려줍니다.

**Claude Code 플러그인**(MCP 서버 + 스킬 + 세션 시작 시 디스크 확인):

```
/plugin marketplace add laaielichter/agentdisk
/plugin install agentdisk@agentdisk
```

ReversePort 마켓플레이스를 이미 쓰시나요? `/plugin install agentdisk@reverseport`도 작동합니다. 플러그인은
`agentdisk` 바이너리를 시작하므로 먼저 [설치](#설치)하세요.

**Cursor, Codex, GitHub Copilot, Gemini CLI, Cline, Windsurf, Kiro, Zed, OpenCode:** [docs/clients.md](clients.md)를 참고하세요.

## 지원되는 에이전트와 도구

Claude Code · Cursor · OpenAI Codex · GitHub Copilot · Gemini CLI · Google Antigravity · Cline · Roo Code · Kilo Code ·
Windsurf · Kiro · OpenCode · Amp · Factory Droid · Aider · Zed · Continue · Crush · goose · Qwen Code · Kimi Code · Rovo Dev CLI ·
gptme · Letta Code · Claude Squad · Superset · Sculptor · Nimbalyst · Emdash · Tabnine ·
Mistral Vibe · OpenHands · OpenClaw · Hermes Agent · pi · Conductor · Vibe Kanban · Ollama · LM Studio ·
Hugging Face 캐시 · Godot 편집기 · Playwright · ReversePort

각각 작은 TOML 파일입니다. 빠진 것이 있거나 경로가 바뀌었나요? [어댑터 추가](adapters.md).

## 비교

| | agentdisk | 디스크 분석기(WizTree, dua, WinDirStat) | 빌드 클리너(kondo, npkill) | 에이전트 자체 정리 |
|---|---|---|---|---|
| 어떤 에이전트가 폴더를 만들었는지 앎 | 예, 43개 에이전트와 도구 | 아니요 | 아니요 | 자기 것만 |
| 안전하게 삭제할 수 있는지 앎 | 예, Git 확인 포함 | 아니요 | 빌드 폴더만 | 자기 데이터만 |
| 하드 링크된 바이트를 한 번만 셈 | 예 | 일부 | 아니요 | — |
| 되돌리기 | 격리 + 복원 | 아니요 | 아니요 | 다양함 |
| 새 워크트리나 빌드가 들어갈 수 있는지 알려줌 | 예, `fit` | 아니요 | 아니요 | 아니요 |
| 필요한 만큼만 계획함 | 예, `plan --free` | 아니요 | 아니요 | 아니요 |
| AI 에이전트에서 사용 가능 | MCP 서버(읽기 + 계획), JSON | 일부는 JSON | 일부는 JSON | — |
| 하지 않는 일 | GUI 없음. 쓰기 시 복사 클론은 아직 공유로 세지 않음 | | | |

## 그냥 압축하면 안 되나요?

압축은 코드와 빌드 출력에서 약 1.3~2배 효과가 있고 `.git`, 이미지,
오디오, 비디오에서는 거의 효과가 없습니다. 큰 낭비는 중복입니다. `agentdisk advise`는 공유 저장소,
쓰기 시 복사 클론, 에이전트 자체 한도를 알려줍니다. `agentdisk compact`는 Windows에서 주로 읽는 폴더를 처리합니다.

## FAQ

**내 작업을 삭제하나요?** 스스로는 하지 않습니다. 스캔은 절대 쓰지 않습니다. 계획은 아무것도 옮기지 않습니다. `apply`는
코드를 직접 입력해야 하고 항목을 격리소로 옮기기만 합니다. `purge`만 삭제하며, 그것도 확인을 요청합니다.

**AI 에이전트가 대신 정리할 수 있나요?** 계획을 만들고 명령을 보여줄 수 있습니다. 적용은 직접 합니다.

**데이터를 어디로 보내나요?** 아니요. 로컬에서 실행되고 네트워크 코드가 없습니다.

**왜 "undocumented"라고 표시되나요?** 일부 에이전트는 데이터 저장 위치를 문서화하지 않습니다. 그 경로는
사용자 보고에서 나오며 보고만 됩니다.

## 알려진 한계

- 쓰기 시 복사 클론(ReFS 블록 클론, APFS 클론, Btrfs 리플링크)은 아직 별도 공간으로 셉니다.
- "사용 중" 감지: Windows는 열린 폴더 이동을 거부합니다. Linux는 열린 파일을 확인합니다. macOS는 유휴 시간과 편집기 감지에 의존합니다.
- 에이전트 저장 경로는 버전마다 바뀝니다. `agentdisk adapters`는 내 컴퓨터에서 찾은 것을 보여줍니다.

## 자매 도구

같은 작성자의 로컬 오픈 소스 도구이며 각각 자체 MCP 서버가 있습니다.

- [**Stashpad**](https://github.com/laaielichter/stashpad): 읽고 편집하고 신뢰할 수 있는 에이전트 메모리. 출처와 날짜가 있는 일반 Markdown 파일과
  에이전트 쓰기를 위한 검토 대기열.
- [**ReversePort**](https://github.com/laaielichter/reverseport): 앱, 게임, 바이너리, 웹사이트를 리버스 엔지니어링해 Godot, Unity, Unreal, three.js
  및 여러 언어로 포팅.

Claude Code에서는 하나의 마켓플레이스로 셋 다 받을 수 있습니다: `/plugin marketplace add laaielichter/reverseport`,
그다음 `/plugin install reverseport@reverseport`, `stashpad@reverseport`, `agentdisk@reverseport`.

## 기여하기

더 많은 에이전트용 어댑터가 가장 환영받습니다. [CONTRIBUTING.md](../CONTRIBUTING.md)와
[docs/adapters.md](adapters.md)를 보세요. 버전별 변경: [CHANGELOG.md](../CHANGELOG.md).

## 프로젝트 지원하기

agentdisk가 도움이 된다면 GitHub에서 ⭐를 눌러 다른 사람이 찾기 쉽게 해 주세요.

기여해 주신 모든 분께 감사합니다: [@ViktorBystrov72](https://github.com/ViktorBystrov72), [@dannyward630](https://github.com/dannyward630), [@ariktadas144](https://github.com/ariktadas144), [@Golden007-prog](https://github.com/Golden007-prog), [@Beehtrix](https://github.com/Beehtrix).

## 라이선스

[MIT](../LICENSE) 또는 [Apache-2.0](../LICENSE-APACHE) 중 선택해 사용할 수 있습니다.
