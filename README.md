# Games-Shelf

Aplicativo desktop em **Rust + Tauri 2** para reunir jogos da **Steam**, **Epic Games**, **GOG**, **Recomps** e jogos adicionados manualmente em uma única interface leve, com suporte a controle de Xbox.

## Funcionalidades

- **Biblioteca unificada:** Steam, Epic Games, GOG, **Recomps** e jogos manuais (`.exe`/pasta) em grade de capas com moldura física por plataforma e detecção de duplicados.
- **Modo foco em jogo (zero consumo jogando):** ao clicar em **Jogar**, a janela fecha e encerra todos os processos do WebView2 (ficando só 1 processo Rust em `~1,5 MB` / `0%` CPU / `0%` GPU). Quando você fecha o jogo, a janela **reabre automaticamente** no último jogo selecionado.
- **Bandeja zero-WebView (`~1,5 MB`):** fechar no `X` (ou iniciar com `--bandeja`) destrói o WebView2 e mantém apenas o ícone da bandeja + contador de tempo (`1` processo). Clique no ícone da bandeja ou abra o `.exe` novamente para reabrir a janela instantaneamente.
- **RAM e CPU ultra-otimizadas:**
  - Downscaler nativo de imagens em Rust com cache em disco (`%APPDATA%\biblioteca-jogos-thumbs`), preservando GIF/APNG/WebP animados intactos.
  - Controle nativo `ICoreWebView2_19::SetMemoryUsageTargetLevel(LOW)` e trim automático da árvore de processos.
  - Paginação progressiva (`IntersectionObserver`) na grade de jogos, aba Notícias e Promoções, com descarte de DOM em abas ocultas.
  - Encerramento automático do `AudioService` após 10s ocioso.
  - Resultado típico em uso: `~10–48 MB` de RAM ativa (`0%` CPU em repouso) e `~1–2 MB` na bandeja/jogando.
- **Suporte completo a Recomps (moldura Rubi/Retrô):**
  - Pastas monitoradas com scan automático (**⚙ > Adicionar jogo > Pastas de Recomps**).
  - Catálogo embutido (Zelda *Ocarina of Time* / *Majora's Mask* Recompiled, Ship of Harkinian, 2Ship2Harkinian, Star Fox 64 Recompiled, Sonic Unleashed Recompiled, Goemon 64 Recompiled, Mario Kart 64 / SpaghettiKart, Super Mario 64, Banjo-Kazooie, OpenGOAL Jak 1–3, Perfect Dark e outros) + detecção heurística.
  - Arrastar `.exe` ou pasta inteira detecta e cadastra automaticamente como `Recomp`, com conversão 1-clique **Manual ↔ Recomp**.
  - **17 logos oficiais de console em dark-glass** (`N64`, `PS1`, `Dreamcast`, `PS2`, `GameCube`, `Xbox`, `Xbox 360`, `PS3`, `Wii`, `Wii U`, `PS Vita`, `3DS`, `PS4`, `Xbox One`, `Switch`, `Switch 2`, `PC Port`) editáveis no painel direito.
  - Seletor **Trocar .exe** no painel direito para apontar direto ao executável do jogo (pulando launchers).
  - **Capas automáticas em 3 níveis:** SteamGridDB (via API Key) → arquivo local (`cover.png` / `capa.png` / `folder.jpg`) → botão **Trocar arte**.
  - **Extras no painel direito:** atalho **Pasta mods/**, link para página de mods da comunidade (Thunderstore/GameBanana) e aviso de última release no GitHub.
- **Modos de jogo automáticos (sem chave de API):** detecção automática de **Single-player**, **Co-op** e **Multiplayer** (com filtro na barra superior e pills coloridas no painel direito), usando cache local em `%APPDATA%\biblioteca-jogos-modos.json`.
- **Jogos instalados e não instalados:**
  - **Steam:** detecta instalados via `libraryfolders.vdf` / `appmanifest_*.acf` e lista todos os jogos comprados via Steam Web API.
  - **Epic Games:** detecta instalados via manifestos `.item` / `.egstore` / `LauncherInstalled.dat` e lista toda a biblioteca comprada + horas jogadas via login OAuth.
  - **GOG:** lista toda a biblioteca comprada via login OAuth (não precisa ter o GOG Galaxy instalado).
- **Tempo de jogo e resumo do mês:**
  - Importa horas registradas pela Steam (`localconfig.vdf` / API) e pela Epic (`playtime`).
  - Monitora processos abertos para jogos fora da Steam e guarda o histórico em `%APPDATA%\biblioteca-jogos-sessoes.json`.
  - Aba **Resumo do mês** mostra os jogos e horas registradas no mês atual.
- **Trocar arte (SteamGridDB / Busca Web / Ctrl+V / Arquivo):**
  - Substitua **capa** (600x900), **hero** e **logo** direto pela API do **SteamGridDB**, pela nova aba **Busca Web**, por URL (`https://`), colando direto com **Ctrl+V**, ou pelo botão **📁 Arquivo**.
  - Botão **Sem logo** para ocultar apenas a logo de um jogo (mantendo capa e hero).
- **Painel de detalhes (Liquid Glass):** capa, hero, logo, tempo jogado, espaço em disco, status, modo de jogo, notas Steam/Metacritic, **HowLongToBeat**, trailer integrado, conquistas (Steam, Epic e GOG), desenvolvedora, data de lançamento, última notícia, botão **Jogar / Instalar**, **Fixar no topo**, **Trocar arte**, **Nexus Mods** e botão de abrir pasta local.
- **Coleções e status:** barra horizontal de coleções personalizadas (ex.: `Favoritos`) e status por jogo (`Jogando`, `Zerado`, `Na fila`, `Abandonei`).
- **Notícias (layout 3 colunas):** busca notícias de **toda a biblioteca** (instalados e não instalados) em ondas progressivas com cache em disco instantâneo, filtro **Toda a biblioteca / Apenas instalados**, filtro de idioma PT/EN e linha do tempo separada por dias (últimos 7 dias) e semanas.
- **Promoções:** aba com ofertas da Steam deduplicadas e destaque (★) para jogos da sua lista de desejos.
- **Configurações e armazenamento:** tela separada com menu lateral (**Conta**, **Aparência**, **Adicionar jogo**, **Armazenamento** por disco).
- **Personalização:** 9 paletas de cores (incluindo tema claro), fonte Barlow, efeito Liquid Glass/paralaxe, micro-interações fluidas (com opção **Reduzir animações**), sons de navegação **Sci-Fi Cinema (FM)** com controle de volume e modo tela cheia (`⛶`).
- **Controle de Xbox:**
  - `Direcional`: navegar
  - `A`: jogar / ler notícia
  - `B`: voltar / fechar modal
  - `X`: alternar ordenação
  - `Y`: alternar filtro de launcher
  - `LB` / `RB`: trocar de aba
  - `View`: alternar tela cheia

## Como instalar e executar

1. Baixe `Games-Shelf-windows-v0.22.0.zip` na aba **Releases**.
2. Extraia os dois arquivos (`biblioteca-jogos.exe` e `WebView2Loader.dll`) na **mesma pasta**.
3. Abra `biblioteca-jogos.exe`.
   - Caso o Windows exiba o aviso do SmartScreen (o executável não possui assinatura digital), clique em **Mais informações > Executar assim mesmo**.

## Como adicionar jogos manualmente e Recomps

- **Arrastar e soltar (mais fácil):** arraste o arquivo `.exe` **ou a pasta inteira** do jogo para qualquer lugar da janela. Recomps conhecidos são classificados automaticamente na moldura **Recomp**; o espaço em disco é medido automaticamente.
- **Pastas monitoradas de Recomps:** em **⚙ > Adicionar jogo > Pastas de Recomps**, adicione pastas como `A:\Recomps`. Todas as subpastas são escaneadas automaticamente ao abrir ou clicar em **Refresh**.
- **Pelo menu:** **⚙ > Adicionar jogo**, escolha **Manual** ou **Recomp**, informe o caminho do `.exe` ou pasta e clique em **Adicionar**.
- **Conversão / renomear / remover:** no painel direito você pode converter entre **Manual** e **Recomp** com 1 clique, trocar o selo do console, escolher o `.exe` direto (pulando launchers), renomear ou remover da biblioteca.

## Como conectar as contas dos launchers

Abra o app e clique no botão **⚙ (Configurações) > Conta**.

### Steam
1. Acesse `https://steamcommunity.com/dev/apikey` e faça login na sua conta Steam.
2. Em **Nome do domínio**, digite `localhost`, aceite os termos e clique em **Registrar** (pode pedir confirmação no app Steam Guard).
3. Copie a chave de 32 caracteres.
4. Cole no campo **Chave da Steam Web API** no app e clique em **Salvar e atualizar**.

> A conta Steam não pode ser limitada (precisa ter gasto pelo menos US$ 5 na loja) para gerar a chave. Nunca compartilhe sua chave.

### Epic Games
1. Clique em **Entrar** ao lado de **Epic Games**.
2. Faça login normalmente na janela que abrir. O app salva o `refresh_token` no **Cofre de Credenciais do Windows**.
3. **Se a janela não redirecionar sozinha:**
   - Clique no link **abra o login no navegador**.
   - Faça login na Epic.
   - Copie o texto inteiro da página final (JSON) ou apenas o valor de `authorizationCode`.
   - Cole no campo **Código de autorização da Epic** e clique em **Usar código**.

### GOG (sem precisar do GOG Galaxy)
1. Clique em **Entrar** ao lado de **GOG**.
2. Faça login na janela que abrir. O app salva o `refresh_token` no **Cofre de Credenciais do Windows** e passa a listar todos os jogos comprados com capas e metadados.

> Para desconectar Epic ou GOG, clique em **Sair** ao lado da respectiva loja.

### SteamGridDB (Trocar arte)
1. Crie uma conta gratuita em `https://www.steamgriddb.com`.
2. Acesse **Preferences > API** e gere sua **API Key**.
3. No **Games-Shelf**, abra **⚙ (Configurações) > Conta**.
4. Cole a chave no campo **Chave da API do SteamGridDB** e clique em **Salvar chave SteamGridDB**.
5. Selecione qualquer jogo na biblioteca e clique em **Trocar arte** no painel direito:
   - Escolha a aba **Capa**, **Hero** ou **Logo**.
   - Use **SteamGridDB**, **Busca Web**, **Ctrl+V** ou **📁 Arquivo** para aplicar uma nova arte.
   - Use **Sem logo** para ocultar somente a logo padrão mantendo capa e hero.
   - Clique em **Restaurar padrão** para remover as artes personalizadas daquele jogo.

## Segurança e dados locais

- **Tokens da Epic e GOG e chave da SteamGridDB:** armazenados no **Cofre de Credenciais do Windows** (via crate `keyring`), não em texto puro.
- **Artes personalizadas:** `%APPDATA%\biblioteca-jogos-artes.json` (e cópias locais em `%APPDATA%\biblioteca-jogos-artes\`)
- **Cache de miniaturas otimizadas:** `%APPDATA%\biblioteca-jogos-thumbs\` (limpeza automática > 500 arquivos)
- **Cache de modos de jogo:** `%APPDATA%\biblioteca-jogos-modos.json`
- **Cache de notícias:** `%APPDATA%\biblioteca-jogos-noticias-cache.json`
- **Histórico de sessões:** `%APPDATA%\biblioteca-jogos-sessoes.json`

## Como compilar a partir do código-fonte

O projeto já inclui o workflow [`.github/workflows/build.yml`](.github/workflows/build.yml) para compilar no GitHub Actions em `windows-latest`.

Localmente (com Rust e Visual Studio Build Tools instalados):

```bash
cd src-tauri
cargo build --release
```

O executável será gerado em `src-tauri/target/release/biblioteca-jogos.exe`.
