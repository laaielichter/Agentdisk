<p align="center"><a href="../README.md">English</a> | <a href="README.es.md">Español</a> | <a href="README.fr.md">Français</a> | <a href="README.de.md">Deutsch</a> | <a href="README.nl.md">Nederlands</a> | Português (Brasil) | <a href="README.zh-CN.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a></p>
<p align="center"><sub>Esta tradução corresponde à versão 0.4.2 do README em inglês.</sub></p>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/"><img src="assets/social.jpg" alt="agentdisk — limpe a bagunça, mantenha o trabalho." width="1000"></a></p>
<p align="center"><img src="logo.svg" width="60" height="60" alt="ícone de disco do agentdisk"></p>
<h1 align="center">agentdisk</h1>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/">Site</a> · <a href="https://laaielichter.github.io/Agentdisk/#install">Obter agentdisk</a> · <a href="clients.md">Conecte seu agente</a></p>
<p align="center"><b>Limpeza de disco para agentes de programação com IA, com desfazer. Veja o que Claude Code, Cursor, Codex e mais 40 deixaram no seu disco,<br>verifique se as próximas worktrees ainda cabem e recupere seu espaço sem perder trabalho.</b></p>
<p align="center">
  <a href="https://github.com/laaielichter/Agentdisk/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/laaielichter/Agentdisk/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/laaielichter/Agentdisk/releases/latest"><img alt="Última versão" src="https://img.shields.io/github/v/release/laaielichter/Agentdisk"></a>
  <a href="../LICENSE"><img alt="Licença: MIT ou Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue"></a>
  <img alt="Plataformas: Windows, macOS, Linux" src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-informational">
  <a href="clients.md"><img alt="Servidor MCP" src="https://img.shields.io/badge/MCP-server-8A2BE2"></a>
  <a href="#agentes-e-ferramentas-compatíveis"><img alt="43 agentes e ferramentas" src="https://img.shields.io/badge/agents%20and%20tools-43-2b7564"></a>
  <a href="https://github.com/laaielichter/Agentdisk/stargazers"><img alt="Estrelas no GitHub" src="https://img.shields.io/github/stars/laaielichter/Agentdisk?style=social"></a>
</p>
<p align="center">
  <img src="demo.gif" alt="agentdisk analisando worktrees de agentes e pastas de build, criando um plano de limpeza e explicando por que mantém uma worktree com um arquivo .env" width="900">
  <br><sub>Saída real em uma máquina de teste com projetos de exemplo.</sub>
</p>

agentdisk é uma CLI de binário único e um **servidor MCP** que encontra as worktrees do Git, checkpoints,
transcrições e pastas duplicadas de `node_modules`, `.venv`, `target/` e `.godot/` que os agentes de programação com IA
deixam para trás. Ele mostra o que *realmente* pode ser recuperado e limpa apenas o que é seguro, com desfazer.

## Início rápido

[Instale com um comando](#instalação) e depois:

```sh
agentdisk scan -p ~/Projects
```

Você recebe três tabelas (dados de agentes e ferramentas, worktrees, pastas de dependências e build), um resumo do que pode ser recuperado e o que cada agente já limpa sozinho. Nada é alterado no disco.

Então, se quiser espaço de volta:

```sh
agentdisk plan -p ~/Projects     # a plan; moves nothing
agentdisk apply <plan-id>        # you type a code; items move to quarantine
agentdisk restore <plan-id>      # changed your mind? everything goes back
```

### Deixe seu agente perguntar primeiro

Com o [servidor MCP](#use-pelo-seu-agente-servidor-mcp) conectado, um agente pode verificar antes de encher o disco:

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

<sub>Uma conversa de exemplo; os números vêm de um repositório de amostra e a saída foi encurtada.</sub>

### Experimente com dados de exemplo

Em um checkout no macOS ou Linux, execute [`./scripts/sample-projects.sh`](https://github.com/laaielichter/agentdisk/blob/main/scripts/sample-projects.sh) com o Git instalado. Ele cria um espaço de trabalho temporário e mostra comandos para escanear, planejar e testar apply e restore no seu terminal. A amostra inclui builds antigos de Node e Rust, um build recente e duas worktrees. Use o comando `explain` exibido para ver por que a worktree com um `.env` de exemplo é mantida.

Precisa de espaço para algo específico? Peça exatamente isso:

```sh
agentdisk fit ~/Projects/app --worktrees 5   # will five more worktrees fit?
agentdisk plan -p ~/Projects --free 20       # plan just enough to free 20 GB, cheapest to rebuild first
```

## Por que agentdisk?

- **Veja o custo real dos agentes em paralelo.** Cada worktree de agente tem seu próprio `node_modules`, `.venv`, `target/` ou `.godot/`. O agentdisk coloca tudo em uma tabela, por agente.
- **Confie nos números.** Arquivos com hardlink (pnpm, uv) são contados uma vez, e "recuperável" conta apenas os bytes que realmente voltam.
- **Saiba antes de começar.** `fit` diz a um agente se novas worktrees ou um build grande ainda cabem, antes de o disco encher no meio.
- **Limpe sem perder trabalho.** Worktrees com arquivos não confirmados, um `.env`, um bloqueio de um agente em execução ou commits em nenhuma branch nunca são tocadas. Transcrições e memórias nunca entram no plano.
- **Desfaça qualquer coisa.** A limpeza primeiro move os itens para a quarentena; a exclusão é um passo separado e posterior.
- **O ser humano manda.** Só uma pessoa no terminal pode aplicar um plano. Agentes de IA podem escanear, explicar e planejar, nada mais.

## Instalação

Linux e macOS, também em servidores, contêineres e ARM:

```sh
curl -fsSL https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.sh | sh
```

Windows, no PowerShell:

```powershell
irm https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.ps1 | iex
```

O script baixa um binário da última versão, confere seu SHA-256 e o instala só para o seu usuário
(`~/.local/bin` ou `%LOCALAPPDATA%\Programs\agentdisk`). Não precisa de root nem de Rust. O topo de
[install.sh](../scripts/install.sh) e [install.ps1](../scripts/install.ps1) lista as configurações para outra pasta,
versão ou espelho.

Com Node.js, sem instalar nada antes: `npx @laaielichter/agentdisk scan -p ~/Projects`. O pacote npm contém os
mesmos binários e não tem dependências nem script de instalação.

À mão: pegue o arquivo do seu sistema na
[página de Releases](https://github.com/laaielichter/agentdisk/releases/latest), descompacte e coloque
`agentdisk` no seu `PATH`. `SHA256SUMS.txt` lista as somas de verificação.

Ou compile do código-fonte com [Rust](https://rustup.rs) 1.82 ou mais recente:

```sh
git clone https://github.com/laaielichter/agentdisk
cd agentdisk
cargo install --locked --path crates/agentdisk-cli
```

Em um checkout no Windows, `.\scripts\install.ps1` faz o mesmo. Verifique se funciona: `agentdisk --version`

## Comandos

| Comando | O que faz | Altera o disco? |
|---|---|---|
| `scan [-p dir] [--top N] [--min-mb N] [--full-paths] [--compare file]` | Dados de agentes e ferramentas, worktrees, pastas de build e mudanças desde um scan salvo. `--top` e `--min-mb` mantêm só as maiores linhas | Não |
| `explain <dir>` | O que é uma pasta, quem a criou, se pode ser limpa e por quê | Não |
| `size <dir>` | Tamanho, tamanho no disco e espaço liberado se apagada | Não |
| `advise [-p dir]` | Armazenamentos compartilhados (pnpm, uv), duplicatas, caches, discos de Docker/WSL, configurações de agentes | Não |
| `fit [repo] [--worktrees N] [--need GB] [--at dir]` | Novas worktrees, uma instalação grande ou um build ainda cabem? Código de saída 0 sim, 1 não | Não |
| `check [--path dir]` | Aviso rápido quando o espaço está baixo, na unidade inicial e na unidade em que você trabalha, ou quando worktrees se acumulam (para hooks) | Não |
| `adapters` | Quais agentes e ferramentas são conhecidos e encontrados aqui | Não |
| `plan [-p dir] [--free GB] [--full-paths]` | Salva um plano de limpeza; com `--free`, só o suficiente para esse espaço | Escreve um arquivo de plano |
| `plans` | Planos salvos, mais recentes primeiro, com tamanho e se foram aplicados | Não |
| `plans --prune [--older-than DAYS] [--dry-run]` | Remove arquivos de plano que ninguém precisa: planos vazios, restaurados e limpos, e planos nunca aplicados com mais de 30 dias (ou DAYS). Nunca um plano aplicado. `--dry-run` só lista | Apaga arquivos de plano |
| `quarantine [--full-paths]` | Itens em quarentena de limpezas anteriores, com id do plano e caminho original | Não |
| `apply <id>` | Move os itens do plano para a quarentena (pede um código). Use `--only 1,3` ou `--skip 2` com os números dos itens do plano, ou `--pick` para escolher em uma lista | Move arquivos |
| `restore <id>` | Devolve os itens | Move arquivos |
| `purge` | Apaga itens em quarentena com mais de 7 dias (pergunta a você) | Apaga |
| `compact <dir>` | Compressão WOF do Windows para pastas lidas com frequência | Comprime |
| `mcp` | Servidor MCP em stdio | Não |

Tabelas de `scan`, `plan` e `quarantine` redirecionadas ou em pipe mostram caminhos completos. Use `--full-paths` para ver os caminhos completos também no terminal.

Todo comando de leitura tem `--json`. Veja os [formatos JSON e exemplos](json.md).
Salve sua pasta de projetos uma vez com `agentdisk config --init`.
O `check` rápido também usa as pastas de adaptadores configuradas e os limites de aviso `min_free_gb` e
`max_worktrees` (ambos com padrão 20). As opções da CLI substituem esses limites.

## Veja o que cresceu

Salve um snapshot e compare um scan posterior das mesmas pastas:

```sh
agentdisk scan -p ./projects --json > last.json
agentdisk scan -p ./projects --compare last.json
```

No Windows PowerShell 5.1, salve o snapshot como UTF-8:

```powershell
agentdisk scan -p .\projects --json | Out-File last.json -Encoding utf8
```

A comparação mostra mudanças no espaço livre e nos totais, além dos dez maiores itens que mudaram por tamanho alocado. Adicione `--json` para um objeto `changes` que os scripts podem ler.

## O que é seguro limpar

Use `keep = ["{home}/Projects/*/Library"]` no `config.toml` para manter pastas visíveis nos scans e fora da limpeza. Os planos também pulam pastas dentro de um caminho protegido e pastas pai que moveriam uma pasta protegida. Caminhos relativos de keep começam no diretório inicial. Um plano salvo confere a lista atual de keep de novo ao ser aplicado. Se a configuração ou um caminho de keep não puder ser lido, a limpeza pula os candidatos e explica por quê.

| Tipo | Entra no plano quando… | Nunca quando… |
|---|---|---|
| Worktrees de agentes | limpa, ociosa há 7+ dias, desbloqueada, commits em uma branch | arquivos não confirmados ou não rastreados, arquivos ignorados que não são saída de build (como `.env`), travada, worktree principal |
| Pastas de build ([lista completa e marcadores](build-folders.md)) | arquivo marcador presente, ignorada pelo Git, ociosa por `build_days` (14 dias por padrão) | rastreada pelo Git, seu editor está aberto (Godot, Unity, Unreal), todos os arquivos compartilhados por hardlinks |
| Logs e caches de agentes | marcados como regeneráveis, ociosos por `worktree_days` (7 dias por padrão), agente não está rodando | — |
| Transcrições, checkpoints, memórias, configurações, modelos, downloads de SDK | — | **sempre relatados, nunca planejados** |

Branches são sempre mantidas. A quarentena fica na mesma unidade, então `apply` é instantâneo.

## Use pelo seu agente (servidor MCP)

`agentdisk mcp` oferece ferramentas somente leitura (`agentdisk_scan`, `agentdisk_explain`, `agentdisk_size`,
`agentdisk_advise`, `agentdisk_fit`, `agentdisk_check`, `agentdisk_quarantine`) e `agentdisk_plan`. Não há
ferramenta para mover ou apagar arquivos. As respostas são curtas por padrão (as 20 maiores linhas), e `json: true` dá o mesmo
JSON da linha de comando.

**Plugin do Claude Code** (servidor MCP + skill + verificação de disco ao iniciar uma sessão):

```
/plugin marketplace add laaielichter/agentdisk
/plugin install agentdisk@agentdisk
```

Já usa o marketplace ReversePort? `/plugin install agentdisk@reverseport` também funciona. O plugin inicia
o binário `agentdisk`, então [instale-o](#instalação) primeiro.

**Cursor, Codex, GitHub Copilot, Gemini CLI, Cline, Windsurf, Kiro, Zed, OpenCode:** veja [docs/clients.md](clients.md).

## Agentes e ferramentas compatíveis

Claude Code · Cursor · OpenAI Codex · GitHub Copilot · Gemini CLI · Google Antigravity · Cline · Roo Code · Kilo Code ·
Windsurf · Kiro · OpenCode · Amp · Factory Droid · Aider · Zed · Continue · Crush · goose · Qwen Code · Kimi Code · Rovo Dev CLI ·
gptme · Letta Code · Claude Squad · Superset · Sculptor · Nimbalyst · Emdash · Tabnine ·
Mistral Vibe · OpenHands · OpenClaw · Hermes Agent · pi · Conductor · Vibe Kanban · Ollama · LM Studio ·
cache do Hugging Face · editor Godot · Playwright · ReversePort

Cada um é um pequeno arquivo TOML. Faltou algum ou o caminho mudou? [Adicione um adaptador](adapters.md).

## Como se compara

| | agentdisk | Analisadores de disco (WizTree, dua, WinDirStat) | Limpadores de build (kondo, npkill) | Limpeza própria dos agentes |
|---|---|---|---|---|
| Sabe qual agente criou a pasta | Sim, 43 agentes e ferramentas | Não | Não | Só o próprio |
| Sabe o que é seguro apagar | Sim, com checagens de Git | Não | Só pastas de build | Só os próprios dados |
| Conta bytes com hardlink uma vez | Sim | Alguns | Não | — |
| Desfazer | Quarentena + restauração | Não | Não | Varia |
| Diz se novas worktrees ou um build cabem | Sim, `fit` | Não | Não | Não |
| Planeja só o necessário para o espaço que você precisa | Sim, `plan --free` | Não | Não | Não |
| Pode ser usado por agentes de IA | Servidor MCP (somente leitura + plano), JSON | Alguns têm JSON | Alguns têm JSON | — |
| O que não faz | Sem GUI; ainda conta clones copy-on-write como separados | | | |

## Por que não só comprimir?

A compressão rende cerca de 1,3–2x em código e saída de build e quase nada em `.git`, imagens,
áudio e vídeo. O grande desperdício é a duplicação. `agentdisk advise` aponta armazenamentos compartilhados,
clones copy-on-write e os próprios limites dos agentes; `agentdisk compact` cuida das pastas muito lidas no Windows.

## Perguntas frequentes

**Vai apagar meu trabalho?** Não por conta própria. Scans nunca escrevem. Um plano não move nada. `apply` precisa que você
digite um código e só move itens para a quarentena. Só `purge` apaga, e também pergunta.

**Meu agente de IA pode limpar por mim?** Pode criar um plano e mostrar o comando. Aplicar é com você.

**Envia dados para algum lugar?** Não. Roda localmente e não tem código de rede.

**Por que algo aparece como "undocumented"?** Alguns agentes não documentam onde guardam os dados. Esses caminhos
vêm de relatos de usuários e são apenas relatados.

## Limites conhecidos

- Clones copy-on-write (clonagem de blocos ReFS, clones APFS, reflinks Btrfs) ainda contam como espaço separado.
- Detecção de "em uso": o Windows se recusa a mover pastas abertas; o Linux verifica arquivos abertos; o macOS depende de tempo ocioso e detecção de editor.
- Os caminhos de armazenamento dos agentes mudam entre versões; `agentdisk adapters` mostra o que foi encontrado na sua máquina.

## Ferramentas irmãs

Do mesmo autor; locais, de código aberto, cada uma com seu próprio servidor MCP.

- [**Stashpad**](https://github.com/laaielichter/stashpad): memória para agentes que você pode ler, editar e confiar. Arquivos Markdown simples com uma fonte e datas, e uma
  fila de revisão para escritas de agentes.
- [**ReversePort**](https://github.com/laaielichter/reverseport): engenharia reversa de apps, jogos, binários e sites e porte entre Godot, Unity, Unreal, three.js
  e linguagens.

No Claude Code você pega os três em um marketplace: `/plugin marketplace add laaielichter/reverseport`,
depois `/plugin install reverseport@reverseport`, `stashpad@reverseport` ou `agentdisk@reverseport`.

## Contribuindo

Adaptadores para mais agentes são a ajuda mais bem-vinda. Veja [CONTRIBUTING.md](../CONTRIBUTING.md) e
[docs/adapters.md](adapters.md). Mudanças por versão: [CHANGELOG.md](../CHANGELOG.md).

## Apoie o projeto

Se o agentdisk for útil, uma ⭐ no GitHub ajuda outras pessoas a encontrá-lo.

Obrigado a todos que contribuíram: [@ViktorBystrov72](https://github.com/ViktorBystrov72), [@dannyward630](https://github.com/dannyward630), [@ariktadas144](https://github.com/ariktadas144), [@Golden007-prog](https://github.com/Golden007-prog) e [@Beehtrix](https://github.com/Beehtrix).

## Licença

Licenciado sob [MIT](../LICENSE) ou [Apache-2.0](../LICENSE-APACHE), à sua escolha.
