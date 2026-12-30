# Games-Shelf

Aplicativo desktop em **Rust + Tauri** para reunir jogos da **Steam**, **Epic Games**, **GOG** e jogos adicionados manualmente em uma única interface, com suporte a controle de Xbox.

## Funcionalidades

- **Biblioteca unificada:** Steam, Epic Games, GOG, **Recomps** e jogos manuais (`.exe`/pasta) em grade de capas com moldura física por plataforma e detecção de duplicados.
- **Suporte completo a Recomps (moldura Rubi/Retrô):**
  - Pastas monitoradas com scan automático (**⚙ > Adicionar jogo > Pastas de Recomps**).
  - Catálogo embutido (Zelda *Ocarina of Time* / *Majora's Mask* Recompiled, Ship of Harkinian, 2Ship2Harkinian, Star Fox 64 Recompiled, Sonic Unleashed Recompiled, Goemon 64 Recompiled, Mario Kart 64 / SpaghettiKart, Super Mario 64, Banjo-Kazooie, OpenGOAL Jak 1–3, Perfect Dark e outros) + detecção heurística.
  - Arrastar `.exe` ou pasta inteira detecta e cadastra automaticamente como `Recomp`, com conversão 1-clique **Manual ↔ Recomp**.
  - **Selo limpo do console original** (`N64`, `Xbox 360`, `PS2`, etc.) editável no painel direito.
  - **Capas automáticas em 3 níveis:** SteamGridDB (via API Key) → arquivo local (`cover.png` / `capa.png` / `folder.jpg`) → botão **Trocar arte**.
  - **Extras no painel direito:** atalho **Pasta mods/**, link para página de mods da comunidade (Thunderstore/GameBanana) e aviso de última release no GitHub.
- **Jogos instalados e não instalados:**
  - **Steam:** detecta instalados via `libraryfolders.vdf` / `appmanifest_*.acf` e lista todos os jogos comprados via Steam Web API.
  - **Epic Games:** detecta instalados via manifestos `.item` / `.egstore` e lista toda a biblioteca comprada + horas jogadas via login OAuth.
  - **GOG:** lista toda a biblioteca comprada via login OAuth (não precisa ter o GOG Galaxy instalado).
- **Tempo de jogo e resumo do mês:**
  - Importa horas registradas pela Steam (`localconfig.vdf` / API) e pela Epic (`playtime`).
  - Monitora processos abertos para jogos fora da Steam e guarda o histórico em `%APPDATA%\biblioteca-jogos-sessoes.json`.
  - Aba **Resumo do mês** mostra os jogos e horas registradas no mês atual.
- **Trocar arte (SteamGridDB / local):** botão **Trocar arte** no painel do jogo para substituir **capa** (600x900), **hero** e **logo** direto pela API do SteamGridDB, por URL (`https://`) ou por arquivo local (`.png`, `.jpg`, `.webp`, `.gif`).
- **Painel de detalhes:** capa, hero, logo, tempo jogado, espaço em disco, status, conquistas da Steam, desenvolvedora, data de lançamento, última notícia, botão **Jogar / Instalar**, **Trocar arte** e botão de abrir pasta local.
- **Coleções e status:** barra horizontal de coleções personalizadas (ex.: `Favoritos`) e status por jogo (`Jogando`, `Zerado`, `Na fila`, `Abandonei`).
- **Notícias:** anúncios oficiais da Steam filtrados para português e inglês.
- **Promoções:** aba com ofertas da Steam e destaque (★) para jogos da sua lista de desejos.
- **Configurações e armazenamento:** tela separada com menu lateral (**Conta**, **Aparência**, **Adicionar jogo**, **Armazenamento** por disco).
- **Personalização:** 9 paletas de cores (incluindo tema claro), fonte Barlow, efeito glass/paralaxe, micro-interações fluidas (com opção **Reduzir animações**), sons de navegação **Sci-Fi Cinema (FM)** com controle de volume e modo tela cheia (`⛶`).
- **Bandeja do sistema:** fechar a janela esconde o app na bandeja (clique com o botão direito > **Sair** para encerrar) e opção de iniciar com o Windows.
- **Controle de Xbox:**
  - `Direcional`: navegar
  - `A`: jogar / ler notícia
  - `X`: alternar ordenação
  - `Y`: alternar filtro de launcher
  - `LB` / `RB`: trocar de aba
  - `View`: alternar tela cheia

## Como instalar e executar

1. Baixe `Games-Shelf-windows-v0.21.0.zip` na aba **Releases**.
2. Extraia os dois arquivos (`biblioteca-jogos.exe` e `WebView2Loader.dll`) na **mesma pasta**.
3. Abra `biblioteca-jogos.exe`.
   - Caso o Windows exiba o aviso do SmartScreen (o executável não possui assinatura digital), clique em **Mais informações > Executar assim mesmo**.

## Como adicionar jogos manualmente e Recomps

- **Arrastar e soltar (mais fácil):** arraste o arquivo `.exe` **ou a pasta inteira** do jogo para qualquer lugar da janela. Recomps conhecidos são classificados automaticamente na moldura **Recomp**; o espaço em disco é medido automaticamente.
- **Pastas monitoradas de Recomps:** em **⚙ > Adicionar jogo > Pastas de Recomps**, adicione pastas como `A:\Recomps`. Todas as subpastas são escaneadas automaticamente ao abrir ou clicar em **Refresh**.
- **Pelo menu:** **⚙ > Adicionar jogo**, escolha **Manual** ou **Recomp**, informe o caminho do `.exe` ou pasta e clique em **Adicionar**.
- **Conversão / renomear / remover:** no painel direito você pode converter entre **Manual** e **Recomp** com 1 clique, trocar o selo do console, renomear ou remover da biblioteca.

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
   - Selecione o jogo certo nos resultados da SteamGridDB e clique na imagem desejada para aplicar.
   - Sem chave (ou para imagens próprias), você também pode colar uma URL `https://` ou o caminho de um arquivo local (`.png`, `.jpg`, `.webp`, `.gif`) e clicar em **Aplicar**.
   - Clique em **Restaurar padrão** para remover as artes personalizadas daquele jogo.

## Segurança e dados locais

- **Tokens da Epic e GOG e chave da SteamGridDB:** armazenados no **Cofre de Credenciais do Windows** (via crate `keyring`), não em texto puro.
- **Artes personalizadas:** `%APPDATA%\biblioteca-jogos-artes.json` (e cópias locais em `%APPDATA%\biblioteca-jogos-artes\`)
- **Cache de capas e metadados:** `%APPDATA%\biblioteca-jogos-meta.json`
- **Histórico de sessões:** `%APPDATA%\biblioteca-jogos-sessoes.json`

## Como compilar a partir do código-fonte

O projeto já inclui o workflow [`.github/workflows/build.yml`](.github/workflows/build.yml) para compilar no GitHub Actions em `windows-latest`.

Localmente (com Rust e Visual Studio Build Tools instalados):

```bash
cd src-tauri
cargo build --release
```

O executável será gerado em `src-tauri/target/release/biblioteca-jogos.exe`.
