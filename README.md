# Games-Shelf

Launcher desktop em **Rust + Tauri 2** que reúne **Steam**, **Epic Games**, **GOG**, **Recomps** e jogos manuais em uma única estante leve — com suporte a controle de Xbox.

<p align="center">
  <img src="docs/screenshots/biblioteca.png" alt="Biblioteca principal do Games-Shelf" width="100%">
</p>

## Capturas de tela

| Recomps (moldura Rubi + logo do console) | Notícias (3 colunas) |
| :---: | :---: |
| ![Recomps](docs/screenshots/recomp.png) | ![Notícias](docs/screenshots/noticias.png) |

<p align="center">
  <img src="docs/screenshots/promocoes.png" alt="Aba Promoções com destaque para lista de desejos" width="82%">
</p>

## Principais recursos

- **Biblioteca unificada:** capas com moldura física por loja (`Steam`, `Epic`, `GOG`, `Recomp`, `Manual`), coleções, status, notas Steam/Metacritic, **HowLongToBeat**, trailer integrado, **Nexus Mods** e conquistas.
- **Recomps:** scan automático de pastas, catálogo embutido, 17 logos de console em dark-glass (`N64` até `PS4`, `Xbox One`, `Switch` e `Switch 2`), atalho `mods/` e seletor **Trocar .exe**.
- **Trocar arte:** capa, hero e logo via **SteamGridDB**, **Busca Web**, **Ctrl+V** ou arquivo local — com opção **Sem logo**.
- **Notícias e Promoções:** notícias de toda a biblioteca (instalados e não instalados) em linha do tempo por dias/semanas e ofertas da Steam com destaque (`★`) para a wishlist.
- **Modos de jogo:** filtro e badges automáticos de **Single-player**, **Co-op** e **Multiplayer** (sem chave de API).
- **Ultra-leve:** downscaler nativo em Rust + cache de miniaturas, **`~10–48 MB`** de RAM em uso (`0%` CPU ocioso) e **`~1,5 MB`** (`1` processo) na bandeja ou **enquanto você joga** — a janela fecha ao clicar em **Jogar** e reabre sozinha ao fechar o jogo.
- **Controle de Xbox e áudio:** navegação completa por gamepad e sons **Sci-Fi Cinema (FM)** com controle de volume.

## Instalação rápida

1. Baixe **`Games-Shelf-windows-v0.22.0.zip`** na aba [**Releases**](../../releases/latest).
2. Extraia `biblioteca-jogos.exe` e `WebView2Loader.dll` na **mesma pasta**.
3. Execute `biblioteca-jogos.exe` (no SmartScreen: **Mais informações > Executar assim mesmo**).

> Para adicionar jogos manuais ou Recomps, basta **arrastar o `.exe` ou a pasta** para dentro da janela.

<details>
<summary><b>Configurar contas (Steam, Epic, GOG e SteamGridDB)</b></summary>

Abra **⚙ Configurações > Conta**:

- **Steam:** gere uma chave em `https://steamcommunity.com/dev/apikey` (domínio `localhost`) e cole em **Chave da Steam Web API**.
- **Epic Games:** clique em **Entrar**. Se o redirecionamento falhar, abra o link no navegador, copie o JSON final (ou `authorizationCode`) e cole em **Código de autorização da Epic**.
- **GOG:** clique em **Entrar** (não precisa do GOG Galaxy instalado).
- **SteamGridDB (opcional):** gere sua API Key em `steamgriddb.com > Preferences > API` e cole em **Chave da API do SteamGridDB**.

Tokens e chaves ficam salvos no **Cofre de Credenciais do Windows**.

</details>

<details>
<summary><b>Controles (Xbox)</b></summary>

| Botão | Ação |
| :--- | :--- |
| `D-pad` | Navegar |
| `A` / `B` | Jogar / Voltar |
| `X` / `Y` | Ordenar / Filtro |
| `LB` / `RB` | Trocar de aba |
| `View` | Tela cheia |

</details>

## Compilar do código-fonte

```bash
cd src-tauri
cargo build --release
```

O executável é gerado em `src-tauri/target/release/biblioteca-jogos.exe`.
