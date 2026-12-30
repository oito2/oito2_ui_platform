🌐 [English](../../en/getting-started/installation.md) | **Português** | 🏠 [Índice](../index.md)

---

# Instalação

## Requisitos

| SO | Situação | Versão mínima | Dependências em tempo de execução |
|---|---|---|---|
| Linux | Suportado | Qualquer distribuição com GLib 2.56+ | `libglib2.0-0` (GIO); um barramento de sessão D-Bus e o `xdg-desktop-portal` para os valores do portal |
| Windows | Suportado | Windows 10 | — |
| macOS | Suportado | macOS 10.14 | — |

- **Rust 1.90** ou mais novo. Dentro de um clone, o `rustup` instala o toolchain 1.99.0 fixado em `rust-toolchain.toml`.
- **`oito2_ui_core`** não precisa de mais nada em nenhum sistema.
- **`oito2_ui_platform` no Linux** liga o GLib e o GIO pelo `pkg-config`, então a compilação precisa dos arquivos de desenvolvimento deles.

### Dependências de compilação no Linux

| Distribuição | Comando |
|---|---|
| Debian, Ubuntu | `sudo apt install libglib2.0-dev pkg-config` |
| Fedora | `sudo dnf install glib2-devel pkgconf-pkg-config` |

Windows e macOS não precisam de pacote de sistema.

## Como adicionar os crates

```bash
# Readers, watcher and the re-exported foundation (oito2_ui_platform::foundation)
cargo add oito2_ui_platform@=0.10.0-alpha.1 --features watch

# Only the pure rules
cargo add oito2_ui_core@=0.10.0-alpha.1
```

Ou no `Cargo.toml`:

```toml
[dependencies]
oito2_ui_platform = { version = "=0.10.0-alpha.1", features = ["watch"] }
```

A 0.10.0 está em pré-lançamento: a API ainda pode mudar de uma alpha para a outra, então fixe a versão exata com `=`. Até a 1.0.0, a versão minor é a da especificação do [OITO2 UI](https://github.com/oito2/oito2_ui) que os crates implementam.

Estes crates substituem o `oito2_foundation` (agora `oito2_ui_core`) e o `oito2_settings` (agora `oito2_ui_platform`), publicados até a 0.2.0: veja [Migração](../guides/migration.md).

### Features

| Crate | Feature | Padrão | Efeito |
|---|---|---|---|
| `oito2_ui_core` | `serde` | sim | (De)serialização JSON dos tipos das configurações (`Color` não tem) |
| `oito2_ui_platform` | `serde` | sim | (De)serialização JSON; ativa `oito2_ui_core/serde` |
| `oito2_ui_platform` | `watch` | não | `watch` e `SettingsWatcher` |

### A partir do Git

Para acompanhar o repositório em vez de uma versão publicada:

```toml
[dependencies]
oito2_ui_platform = { git = "https://github.com/oito2/oito2_ui_platform", features = ["watch"] }
```

## Compilar a partir do código

```bash
git clone https://github.com/oito2/oito2_ui_platform.git
cd oito2_ui_platform
cargo build --workspace --all-features
cargo run -p oito2_ui_platform --example print_settings --features watch
```

O exemplo imprime os valores brutos e as configurações compostas da máquina, e depois cada mudança até você apertar Ctrl+C. No macOS ele só imprime os valores atuais: as mudanças chegam pelo run loop principal de um aplicativo, que um exemplo de linha de comando não roda.

## Desinstalação

Os crates não instalam nada no sistema: remova-os do `Cargo.toml` (`cargo remove oito2_ui_platform`).
