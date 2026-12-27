🌐 [English](../../en/architecture/conformance.md) | **Português** | 🏠 [Índice](../index.md)

---

# Conformidade

A [especificação do OITO2 UI](https://github.com/oito2/oito2_ui/tree/main/spec) define as regras de plataforma, janela e cor e traz vetores de conformidade: entradas e o resultado que toda implementação deve dar para elas. O `oito2_ui_core` roda as suítes das regras que implementa.

`crates/oito2_ui_core/tests/vectors/` guarda uma cópia dessas suítes, tirada de uma versão da especificação, o `index.json` dela e o `source.json`, com o repositório, a tag e o commit da cópia.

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

A especificação não tem vetores para a composição das configurações lidas do sistema nem para a decoração da janela. Essas regras são testadas em `tests/compose.rs` e em `src/decoration_mode.rs`.

## Como atualizar os vetores

`tools/sync-conformance.sh` copia as suítes de um clone do [oito2_ui](https://github.com/oito2/oito2_ui):

```bash
tools/sync-conformance.sh ../oito2_ui v0.8.1
```

## Workflow

`.github/workflows/conformance.yml` confere, a cada push e pull request, se a cópia é igual à versão que ela indica. Toda segunda-feira às 06:00 UTC, e sob demanda, ele também compara as suítes com a versão mais nova: uma falha aí significa que uma regra mudou, então copie os vetores novos e porte a mudança.
