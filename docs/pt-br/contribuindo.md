# Como contribuir com o OITO2 UI Platform

🌐 **Idioma:** [English](../../CONTRIBUTING.md) · Português

Obrigado pelo interesse no OITO2 UI Platform. Este guia cobre o ambiente de desenvolvimento, as regras que toda mudança segue e como as versões são publicadas.

## Onde as mudanças começam

A [especificação do OITO2 UI](https://github.com/oito2/oito2_ui/tree/main/spec) é a fonte da verdade de toda regra do `oito2_ui_core`. Um desktop novo, uma configuração nova ou um fallback diferente mudam primeiro lá, com os vetores de conformidade, e só então são portados para cá. Bugs nos leitores, nos observadores e na API Rust são corrigidos diretamente neste repositório.

## Ambiente de desenvolvimento

- Rust pelo `rustup`: o `rust-toolchain.toml` fixa a 1.99.0 com `rustfmt` e `clippy`. A MSRV é 1.90.
- Linux: `libglib2.0-dev` e `pkg-config` (ou o equivalente da sua distribuição), mais o `dbus` para o `dbus-run-session`.
- [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) para a verificação de licenças e advisories.

```bash
git clone https://github.com/oito2/oito2_ui_platform.git
cd oito2_ui_platform
rustup toolchain install 1.90 --profile minimal
cargo install cargo-deny --locked
```

## Organização do repositório

| Caminho | Conteúdo |
|---|---|
| `crates/oito2_ui_core/` | Tipos e regras puros; `tests/conformance.rs` e `tests/compose.rs`; os vetores de conformidade em `tests/vectors/` |
| `crates/oito2_ui_platform/` | Leitores por plataforma (`src/linux/`, `src/windows/`, `src/macos/`), o observador (`src/watcher.rs`), `examples/print_settings.rs` |
| `tools/` | `sync-conformance.sh`, que copia os vetores de conformidade |
| `.github/workflows/` | `ci.yml`, `conformance.yml`, `release.yml` |
| `deny.toml` | Licenças aceitas, advisories ignorados e origens permitidas |
| `docs/` | Esta documentação, em inglês (`en/`) e português (`pt-br/`) |

## Verificações

Rode todas antes de abrir um pull request; o CI roda as mesmas no Linux, Windows e macOS.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked
cargo deny check
dbus-run-session -- cargo test --workspace --all-features --locked   # Linux; plain `cargo test` elsewhere
cargo test --workspace --no-default-features --locked
cargo +1.90 check --workspace --all-targets --all-features --locked
```

## Regras de código

- **Cabeçalho de licença.** Todo arquivo `.rs` escrito à mão começa com o cabeçalho GPL-3.0 usado em `crates/*/src/lib.rs` ("Copyright (C) 2026  OITO2").
- **Comentários em inglês**, descrevendo o que o código faz.
- **Documentação.** Todo item público tem rustdoc (`#![deny(missing_docs)]`).
- **Lints.** `unsafe_code` é proibido no workspace; os lints `unwrap_used`, `panic` e `todo` do clippy são negados (relaxados nos testes pelo `clippy.toml`). O `oito2_ui_platform` declara os mesmos lints com `unsafe_code = "deny"`, e só `src/macos/watch.rs` permite código unsafe, cada bloco com um comentário `// SAFETY:`.
- **Contrato JSON.** A saída `serde` continua idêntica à que os plugins do oito2_ui_svelte enviam. Campos novos são opcionais e aditivos; todo tipo com contrato `serde` tem teste de serialização.
- **Armazenamentos do Linux** passam pelo GIO (`gio`/`glib` 0.18, a linha do crate `gtk` que o Tauri usa) e pelo portal de configurações via `gio::DBusConnection`: sem subprocesso `gsettings` e sem `zbus`.

## Vetores de conformidade

`crates/*/tests/vectors/` guardam uma cópia dos vetores de uma versão da especificação, indicada em `crates/oito2_ui_core/tests/vectors/source.json`; nunca os edite à mão. Para passar a outra versão, rode o script com um clone do [oito2_ui](https://github.com/oito2/oito2_ui) e a tag, porte as mudanças e rode as verificações:

```bash
tools/sync-conformance.sh ../oito2_ui v0.10.0
```

Veja [Conformidade](architecture/conformance.md) para as suítes e o workflow.

## Testes manuais

O CI não consegue trocar o tema de um desktop, então os leitores e observadores também são verificados à mão. Rode:

```bash
cargo run -p oito2_ui_platform --example print_settings --features watch
```

| SO | Mude com o exemplo rodando | Esperado |
|---|---|---|
| Linux (família GNOME) | Layout dos botões da janela, destaque, estilo claro/escuro, alto contraste | Um bloco `--- changed ---` por mudança, com os valores novos |
| Linux (KDE, Xfce, COSMIC) | Botões da barra de título, destaque, esquema de cores | Igual |
| Windows | Cor de destaque, modo do app (claro/escuro), tema de contraste | Igual |
| macOS | Destaque, aparência, "Aumentar contraste" | O exemplo imprime os valores atuais; as mudanças só chegam dentro de um app que roda o run loop principal (veja [Como o OITO2 UI Platform funciona](concepts/how-oito2_ui_platform-works.md)) |

## Pull requests

- Um assunto por pull request, com testes para o comportamento alterado.
- Atualize o `CHANGELOG.md` do crate em `[Unreleased]` para mudanças visíveis ao usuário, e a documentação em inglês e português.
- Preencha o modelo de pull request.
- O código é contribuído sob a GPL-3.0-or-later ([LICENSE](../../LICENSE)) e a documentação sob a CC BY-SA 4.0 ([LICENSE-DOCS](../../LICENSE-DOCS)).

Informe um problema de segurança em particular, como descreve a [Política de Segurança](seguranca.md), nunca em uma issue ou pull request.

## Publicação de versões

Os dois crates compartilham a versão do workspace (`[workspace.package] version` no `Cargo.toml`). Enquanto uma versão está em pré-lançamento (`X.Y.Z-alpha.N`), o `oito2_ui_platform` depende da versão exata do `oito2_ui_core`. Só os administradores do repositório podem criar, mover ou apagar tags `v*`, e uma versão publicada é imutável: nem os arquivos nem a tag dela podem mudar, então uma versão com problema é corrigida com uma versão nova.

1. Defina a nova versão no `Cargo.toml` (`[workspace.package]` e a entrada `oito2_ui_core` de `[workspace.dependencies]`), rode `cargo check --workspace` para atualizar o `Cargo.lock`, troque a versão nos READMEs e em `docs/`, mova a seção `[Unreleased]` de cada `CHANGELOG.md` para a versão com a data e faça o commit na `main`.
2. Crie a tag no commit e envie a tag:

   ```bash
   git tag -a vX.Y.Z -m "Release X.Y.Z"
   git push origin vX.Y.Z
   ```

3. O workflow **Release** confere se a tag é igual à versão do workspace e se o commit dela está na `main`, publica no crates.io, por trusted publishing, os crates cuja versão ainda não está lá, depois que um mantenedor aprova o ambiente `release`, e cria um rascunho de GitHub Release com as seções dos changelogs, marcado como pré-lançamento em uma versão `X.Y.Z-alpha.N`. Publique o rascunho depois de revisá-lo.

O trusted publishing só pode ser configurado para um crate que já existe no crates.io, então a primeira versão de um crate novo é publicada à mão, antes do envio da tag:

1. Crie um token de API do crates.io de curta duração, com os escopos `publish-new` e `publish-update`, e rode `cargo login`.
2. Publique em ordem de dependência, a partir do commit da versão:

   ```bash
   cargo publish -p oito2_ui_core --locked
   cargo publish -p oito2_ui_platform --locked
   ```

3. Revogue o token. Na página de cada crate no crates.io, adicione um trusted publisher (*Settings → Trusted Publishing*): owner `oito2`, repositório `oito2_ui_platform`, workflow `release.yml`, ambiente `release`. O repositório no GitHub precisa de um ambiente `release`.
4. Envie a tag como no passo 2 acima: o workflow encontra a versão já publicada, pula a publicação e cria o rascunho da versão.
