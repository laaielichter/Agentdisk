<p align="center"><a href="../README.md">English</a> | <a href="README.es.md">Español</a> | <a href="README.fr.md">Français</a> | <a href="README.de.md">Deutsch</a> | <a href="README.nl.md">Nederlands</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.zh-CN.md">简体中文</a> | 日本語 | <a href="README.ko.md">한국어</a></p>
<p align="center"><sub>この翻訳は英語版 README のバージョン 0.4.2 に対応しています。</sub></p>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/"><img src="assets/social.jpg" alt="agentdisk — 不要なものを片付け、作業はそのまま。" width="1000"></a></p>
<p align="center"><img src="logo.svg" width="60" height="60" alt="agentdisk ドライブアイコン"></p>
<h1 align="center">agentdisk</h1>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/">ウェブサイト</a> · <a href="https://laaielichter.github.io/Agentdisk/#install">agentdisk を入手</a> · <a href="clients.md">エージェントを接続</a></p>
<p align="center"><b>元に戻せる、AI コーディングエージェント向けのディスク整理ツール。Claude Code、Cursor、Codex など 40 以上のエージェントがディスクに残したものを確認し、<br>次のワークツリーが収まるかを事前に調べ、作業を失わずに容量を取り戻します。</b></p>
<p align="center">
  <a href="https://github.com/laaielichter/Agentdisk/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/laaielichter/Agentdisk/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/laaielichter/Agentdisk/releases/latest"><img alt="最新リリース" src="https://img.shields.io/github/v/release/laaielichter/Agentdisk"></a>
  <a href="../LICENSE"><img alt="ライセンス: MIT または Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue"></a>
  <img alt="対応プラットフォーム: Windows、macOS、Linux" src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-informational">
  <a href="clients.md"><img alt="MCP サーバー" src="https://img.shields.io/badge/MCP-server-8A2BE2"></a>
  <a href="#対応しているエージェントとツール"><img alt="43 のエージェントとツール" src="https://img.shields.io/badge/agents%20and%20tools-43-2b7564"></a>
  <a href="https://github.com/laaielichter/Agentdisk/stargazers"><img alt="GitHub スター" src="https://img.shields.io/github/stars/laaielichter/Agentdisk?style=social"></a>
</p>
<p align="center">
  <img src="demo.gif" alt="agentdisk がエージェントのワークツリーとビルドフォルダーをスキャンし、整理プランを作成し、.env ファイルを含むワークツリーを残す理由を説明する様子" width="900">
  <br><sub>サンプルプロジェクトを使ったテスト環境での実際の出力です。</sub>
</p>

agentdisk は単一バイナリの CLI と **MCP サーバー**で、AI コーディングエージェントが残した Git ワークツリー、
チェックポイント、トランスクリプト、重複した `node_modules`、`.venv`、`target/`、`.godot/` フォルダーを探します。
*本当に*取り戻せる容量を示し、安全なものだけを元に戻せる状態で整理します。

## クイックスタート

[コマンドひとつでインストール](#インストール)してから:

```sh
agentdisk scan -p ~/Projects
```

3 つの表（エージェントとツールのデータ、ワークツリー、依存関係とビルドフォルダー）、取り戻せる容量の要約、各エージェントが自分で整理している内容が表示されます。ディスク上のものは何も変更しません。

そして、容量を取り戻したいとき:

```sh
agentdisk plan -p ~/Projects     # a plan; moves nothing
agentdisk apply <plan-id>        # you type a code; items move to quarantine
agentdisk restore <plan-id>      # changed your mind? everything goes back
```

### エージェントに先に確認させる

[MCP サーバー](#エージェントから使うmcp-サーバー)を接続すると、エージェントはディスクを埋める前に確認できます:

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

<sub>会話の例です。数値はサンプルリポジトリのもので、出力は省略しています。</sub>

### サンプルデータで試す

macOS または Linux のチェックアウトで、Git が入っていれば [`./scripts/sample-projects.sh`](https://github.com/laaielichter/agentdisk/blob/main/scripts/sample-projects.sh) を実行します。一時的なワークスペースを作り、スキャン、プラン作成、apply と restore を試すコマンドを表示します。サンプルには古い Node と Rust のビルド、新しいビルド、2 つのワークツリーが含まれます。表示された `explain` コマンドで、サンプルの `.env` を含むワークツリーが残される理由を確認できます。

特定の空き容量が必要ですか？その容量を指定してください:

```sh
agentdisk fit ~/Projects/app --worktrees 5   # will five more worktrees fit?
agentdisk plan -p ~/Projects --free 20       # plan just enough to free 20 GB, cheapest to rebuild first
```

## なぜ agentdisk なのか

- **並列エージェントの本当のコストが見える。** エージェントのワークツリーごとに `node_modules`、`.venv`、`target/`、`.godot/` があります。agentdisk はそれらをエージェント別の 1 つの表にまとめます。
- **数値を信頼できる。** ハードリンクされたファイル（pnpm、uv）は一度だけ数えられ、「取り戻せる容量」は実際に戻るバイトだけを数えます。
- **始める前に分かる。** `fit` はディスクが途中で埋まる前に、新しいワークツリーや大きなビルドが収まるかをエージェントに伝えます。
- **作業を失わずに整理できる。** 未コミットのファイル、`.env`、実行中エージェントのロック、どのブランチにもないコミットがあるワークツリーには決して触れません。トランスクリプトとメモリーは決して計画に入りません。
- **何でも元に戻せる。** 整理はまずアイテムを隔離へ移動します。削除は別の後段ステップです。
- **人間が決める。** ターミナルの前にいる人だけがプランを適用できます。AI エージェントはスキャン、説明、プラン作成だけを行います。

## インストール

Linux と macOS、サーバーやコンテナ、ARM でも:

```sh
curl -fsSL https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.sh | sh
```

Windows、PowerShell で:

```powershell
irm https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.ps1 | iex
```

スクリプトは最新リリースから 1 つのバイナリをダウンロードし、SHA-256 を確認して、あなたのユーザー用にだけインストールします
（`~/.local/bin` または `%LOCALAPPDATA%\Programs\agentdisk`）。root も Rust も不要です。
[install.sh](../scripts/install.sh) と [install.ps1](../scripts/install.ps1) の先頭に、別のフォルダー、バージョン、ミラー用の設定があります。

Node.js がある場合、何もインストールせずに: `npx @laaielichter/agentdisk scan -p ~/Projects`。npm パッケージには
同じバイナリが入っており、依存関係もインストールスクリプトもありません。

手動で: [Releases ページ](https://github.com/laaielichter/agentdisk/releases/latest)から自分のシステム用のアーカイブを取得し、
展開して `agentdisk` を `PATH` に置きます。`SHA256SUMS.txt` にチェックサムがあります。

または [Rust](https://rustup.rs) 1.82 以降でソースからビルド:

```sh
git clone https://github.com/laaielichter/agentdisk
cd agentdisk
cargo install --locked --path crates/agentdisk-cli
```

Windows のチェックアウトでは `.\scripts\install.ps1` が同じことをします。動作確認は `agentdisk --version`。

## コマンド

| コマンド | 何をするか | ディスクを変更するか |
|---|---|---|
| `scan [-p dir] [--top N] [--min-mb N] [--full-paths] [--compare file]` | エージェントとツールのデータ、ワークツリー、ビルドフォルダー、保存したスキャンからの変更。`--top` と `--min-mb` は大きい行だけを残します | いいえ |
| `explain <dir>` | そのフォルダーが何か、誰が作ったか、整理してよいか、その理由 | いいえ |
| `size <dir>` | サイズ、ディスク使用量、削除で空く容量 | いいえ |
| `advise [-p dir]` | 共有ストア（pnpm、uv）、重複、キャッシュ、Docker/WSL ディスク、エージェント設定 | いいえ |
| `fit [repo] [--worktrees N] [--need GB] [--at dir]` | 新しいワークツリー、大きなインストール、ビルドがまだ収まるか？終了コード 0 ははい、1 はいいえ | いいえ |
| `check [--path dir]` | 空き容量が少ないとき、ホームドライブや作業中のドライブ、ワークツリーが溜まったときの素早い警告（フック向け） | いいえ |
| `adapters` | どのエージェントとツールが既知で、ここで見つかったか | いいえ |
| `plan [-p dir] [--free GB] [--full-paths]` | 整理プランを保存。`--free` でその容量分だけ | プランファイルを書く |
| `plans` | 保存したプランを新しい順に、サイズと適用済みかどうかとともに表示 | いいえ |
| `plans --prune [--older-than DAYS] [--dry-run]` | 不要な保存プランファイルを削除: 空、復元済み、削除済みのプラン、および 30 日（または DAYS）より古い未適用プラン。適用済みプランは決して削除しません。`--dry-run` は表示だけ | プランファイルを削除 |
| `quarantine [--full-paths]` | 以前のクリーンアップで隔離されたアイテム（プラン ID と元のパス付き） | いいえ |
| `apply <id>` | プランのアイテムを隔離へ移動（コードの入力を求めます）。`--only 1,3` や `--skip 2` をプランのアイテム番号とともに使用。`--pick` で一覧から選択 | ファイルを移動 |
| `restore <id>` | 元に戻す | ファイルを移動 |
| `purge` | 7 日より古い隔離アイテムを削除（確認を求めます） | 削除 |
| `compact <dir>` | 読み取り中心のフォルダーに対する Windows の WOF 圧縮 | 圧縮 |
| `mcp` | stdio の MCP サーバー | いいえ |

リダイレクトやパイプをした `scan`、`plan`、`quarantine` の表はフルパスを表示します。ターミナルでもフルパスを見るには `--full-paths` を使います。

すべての読み取りコマンドに `--json` があります。[JSON 形式と例](json.md)を参照してください。
プロジェクトフォルダーを `agentdisk config --init` で一度保存します。
高速な `check` は設定されたアダプターフォルダーと警告しきい値 `min_free_gb`、
`max_worktrees`（どちらも既定値 20）も使います。CLI フラグはそれらの値を上書きします。

## 何が増えたかを見る

スナップショットを保存し、同じフォルダーの後からのスキャンと比較します:

```sh
agentdisk scan -p ./projects --json > last.json
agentdisk scan -p ./projects --compare last.json
```

Windows PowerShell 5.1 では、スナップショットを UTF-8 で保存します:

```powershell
agentdisk scan -p .\projects --json | Out-File last.json -Encoding utf8
```

比較は空き容量と合計の変化、および割り当てサイズで最も変わった 10 項目を表示します。`--json` を付けると、スクリプトが読める `changes` オブジェクトが得られます。

## 安全に整理できるもの

`config.toml` で `keep = ["{home}/Projects/*/Library"]` を使うと、フォルダーをスキャンに表示したまま整理から除外できます。プランは keep パス内のフォルダーや、keep フォルダーを移動させる親フォルダーもスキップします。相対的な keep パスはホームディレクトリからで始まります。保存されたプランは適用時に現在の keep リストを確認し直します。設定や keep パスを読めない場合、整理は候補をスキップして理由を説明します。

| 種類 | 計画に入る条件… | 決して入らない条件… |
|---|---|---|
| エージェントのワークツリー | クリーン、7 日以上アイドル、ロックなし、ブランチにコミットがある | 未コミットまたは未追跡のファイル、ビルド出力でない無視されたファイル（`.env` など）、ロック中、メインのワークツリー |
| ビルドフォルダー（[完全なリストとマーカー](build-folders.md)） | マーカーファイルがあり、Git から無視され、`build_days`（既定 14 日）の間アイドル | Git が追跡、エディターが実行中（Godot、Unity、Unreal）、すべてのファイルがハードリンクで共有 |
| エージェントのログとキャッシュ | 再生成可能とされ、`worktree_days`（既定 7 日）の間アイドル、エージェントが実行中でない | — |
| トランスクリプト、チェックポイント、メモリー、設定、モデル、SDK ダウンロード | — | **常に報告し、決して計画しない** |

ブランチは常に残されます。隔離は同じドライブにあるので、`apply` は一瞬です。

## エージェントから使う（MCP サーバー）

`agentdisk mcp` は読み取り専用ツール（`agentdisk_scan`、`agentdisk_explain`、`agentdisk_size`、
`agentdisk_advise`、`agentdisk_fit`、`agentdisk_check`、`agentdisk_quarantine`）と `agentdisk_plan` を提供します。ファイルを移動・削除する
ツールはありません。回答は既定で短く（最大 20 行）、`json: true` でコマンドラインと同じ JSON が得られます。

**Claude Code プラグイン**（MCP サーバー + スキル + セッション開始時のディスクチェック）:

```
/plugin marketplace add laaielichter/agentdisk
/plugin install agentdisk@agentdisk
```

ReversePort マーケットプレイスを使っていますか？`/plugin install agentdisk@reverseport` も使えます。プラグインは
`agentdisk` バイナリを起動するので、先に[インストール](#インストール)してください。

**Cursor、Codex、GitHub Copilot、Gemini CLI、Cline、Windsurf、Kiro、Zed、OpenCode:** [docs/clients.md](clients.md) を参照してください。

## 対応しているエージェントとツール

Claude Code · Cursor · OpenAI Codex · GitHub Copilot · Gemini CLI · Google Antigravity · Cline · Roo Code · Kilo Code ·
Windsurf · Kiro · OpenCode · Amp · Factory Droid · Aider · Zed · Continue · Crush · goose · Qwen Code · Kimi Code · Rovo Dev CLI ·
gptme · Letta Code · Claude Squad · Superset · Sculptor · Nimbalyst · Emdash · Tabnine ·
Mistral Vibe · OpenHands · OpenClaw · Hermes Agent · pi · Conductor · Vibe Kanban · Ollama · LM Studio ·
Hugging Face キャッシュ · Godot エディター · Playwright · ReversePort

それぞれは小さな TOML ファイルです。見つからない、またはパスが変わった？[アダプターを追加](adapters.md)。

## 比較

| | agentdisk | ディスク分析ツール（WizTree、dua、WinDirStat） | ビルドクリーナー（kondo、npkill） | エージェント自身の整理 |
|---|---|---|---|---|
| どのエージェントがフォルダーを作ったか分かる | はい、43 のエージェントとツール | いいえ | いいえ | 自分のものだけ |
| 安全に削除できるか分かる | はい、Git チェック付き | いいえ | ビルドフォルダーのみ | 自分のデータのみ |
| ハードリンクされたバイトを一度だけ数える | はい | 一部 | いいえ | — |
| 元に戻す | 隔離 + 復元 | いいえ | いいえ | さまざま |
| 新しいワークツリーやビルドが収まるか教える | はい、`fit` | いいえ | いいえ | いいえ |
| 必要な容量ちょうどを計画する | はい、`plan --free` | いいえ | いいえ | いいえ |
| AI エージェントから使える | MCP サーバー（読み取り + プラン）、JSON | JSON があるものも | JSON があるものも | — |
| やらないこと | GUI なし。コピーオンライトのクローンはまだ共有として数えない | | | |

## 圧縮するだけではだめな理由

圧縮はコードとビルド出力で約 1.3〜2 倍の効果があり、`.git`、画像、
音声、動画ではほとんど効果がありません。大きな無駄は重複です。`agentdisk advise` は共有ストア、
コピーオンライトのクローン、エージェント自身の上限を指摘します。`agentdisk compact` は Windows で読み取り中心のフォルダーを扱います。

## FAQ

**仕事を消しますか？** 自分では消しません。スキャンは決して書き込みません。プランは何も移動しません。`apply` は
コードを入力する必要があり、アイテムを隔離へ移動するだけです。`purge` だけが削除し、それも確認します。

**AI エージェントに整理してもらえますか？** プランを作ってコマンドを表示できます。適用するのはあなたです。

**データをどこかに送りますか？** いいえ。ローカルで動き、ネットワークコードはありません。

**なぜ「undocumented」と表示されるのですか？** 一部のエージェントはデータの保存場所を文書化していません。それらのパスは
ユーザー報告に基づき、報告のみ行われます。

## 既知の制限

- コピーオンライトのクローン（ReFS ブロッククローン、APFS クローン、Btrfs リフリンク）はまだ別の容量として数えられます。
- 「使用中」の検出: Windows は開いたフォルダーの移動を拒否します。Linux は開いているファイルを確認します。macOS はアイドル時間とエディター検出に頼ります。
- エージェントの保存パスはバージョンによって変わります。`agentdisk adapters` はあなたのマシンで見つかったものを表示します。

## 姉妹ツール

同じ作者によるローカルでオープンソースのツールで、それぞれ自前の MCP サーバーがあります。

- [**Stashpad**](https://github.com/laaielichter/stashpad): 読んで、編集して、信頼できるエージェント向けメモリー。出典と日付付きのプレーンな Markdown ファイル、および
  エージェントの書き込み用のレビューキュー。
- [**ReversePort**](https://github.com/laaielichter/reverseport): アプリ、ゲーム、バイナリ、ウェブサイトをリバースエンジニアリングし、Godot、Unity、Unreal、three.js
  および各言語へ移植。

Claude Code では 1 つのマーケットプレイスから 3 つとも取得できます: `/plugin marketplace add laaielichter/reverseport`、
続いて `/plugin install reverseport@reverseport`、`stashpad@reverseport`、`agentdisk@reverseport`。

## コントリビューション

より多くのエージェント向けのアダプターが最も歓迎されます。[CONTRIBUTING.md](../CONTRIBUTING.md) と
[docs/adapters.md](adapters.md) を参照してください。バージョンごとの変更: [CHANGELOG.md](../CHANGELOG.md)。

## プロジェクトを支援する

agentdisk が役に立ったら、GitHub で ⭐ を付けると他の人が見つけやすくなります。

貢献してくれた皆さんに感謝します: [@ViktorBystrov72](https://github.com/ViktorBystrov72)、[@dannyward630](https://github.com/dannyward630)、[@ariktadas144](https://github.com/ariktadas144)、[@Golden007-prog](https://github.com/Golden007-prog)、[@Beehtrix](https://github.com/Beehtrix)。

## ライセンス

[MIT](../LICENSE) または [Apache-2.0](../LICENSE-APACHE) のいずれかを選択できます。
