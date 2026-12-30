🌐 [English](../../en/architecture/conformance.md) | **Português** | 🏠 [Índice](../index.md)

---

# Conformidade

A [especificação do OITO2 UI](https://github.com/oito2/oito2_ui/tree/main/spec) define as regras de plataforma, janela e cor e traz vetores de conformidade: entradas e o resultado que toda implementação deve dar para elas. O `oito2_ui_core` roda as suítes das regras puras, e o `oito2_ui_platform`, a que parte do conteúdo dos armazenamentos do sistema.

`crates/oito2_ui_core/tests/vectors/` e `crates/oito2_ui_platform/tests/vectors/` guardam uma cópia dessas suítes, tirada de uma versão da especificação. A primeira também tem o `index.json` dela e o `source.json`, com o repositório, a tag e o commit das duas cópias.

## Testes

`crates/oito2_ui_core/tests/conformance.rs` roda todos os casos:

| Suíte | Casos | Conferido contra |
|---|---|---|
| `color/contrast-ensure` | 96 | `contrast::ensure` |
| `color/contrast-ratio` | 297 | `contrast::ratio`, com tolerância de 1e-9 |
| `color/foreground-for` | 27 | `contrast::foreground_for` |
| `platform/desktop-environment` | 24 | `DesktopEnvironment::detect` |
| `platform/platform-flags` | 12 | as flags de `Platform` |
| `platform/system-settings-fallback` | 24 | `SystemSettings::fallback`, campo a campo e como JSON |
| `window/button-layout-gnome` | 10 | `WindowButtonLayout::parse_gnome` |
| `window/button-layout-kde` | 5 | `WindowButtonLayout::parse_kde` |
| `window/button-layout-xfwm` | 7 | `WindowButtonLayout::parse_xfwm` |
| `window/button-layout-default` | 7 | `WindowButtonLayout::default_for` |
| `window/control-style` | 144 | `WindowControlStyle::resolve` |

Ele também confere se a versão minor do crate é a da especificação.

`crates/oito2_ui_platform/src/linux/conformance.rs` roda no Linux os 108 casos de `platform/system-settings`: os arquivos de configuração de cada caso passam pelos leitores de arquivos, os valores do portal, pela análise da resposta do portal, e o resultado, por `SystemSettings::compose`. O barramento de sessão, o GSettings e os leitores do Windows e do macOS não participam.

A especificação não tem vetores para a decoração da janela; essa regra é testada em `src/decoration_mode.rs`. O `tests/compose.rs` tem mais casos da composição.

## Como atualizar os vetores

`tools/sync-conformance.sh` copia as suítes de um clone do [oito2_ui](https://github.com/oito2/oito2_ui):

```bash
tools/sync-conformance.sh ../oito2_ui v0.10.0
```

## Workflow

`.github/workflows/conformance.yml` confere, a cada push e pull request, se as cópias são iguais à versão que elas indicam. Toda segunda-feira às 06:00 UTC, e sob demanda, ele também compara as suítes com a versão mais nova: uma falha aí significa que uma regra mudou, então copie os vetores novos e porte a mudança.
