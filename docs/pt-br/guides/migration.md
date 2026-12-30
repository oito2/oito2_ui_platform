🌐 [English](../../en/guides/migration.md) | **Português** | 🏠 [Índice](../index.md)

---

# Migração do `oito2_foundation` e do `oito2_settings`

O `oito2_ui_core` substitui o `oito2_foundation`, e o `oito2_ui_platform` substitui o `oito2_settings`. Os crates antigos param na 0.2.0; os novos começam na 0.8.0-alpha.1, e a versão minor deles é a da especificação do [OITO2 UI](https://github.com/oito2/oito2_ui) que eles implementam. Este guia parte da 0.2.0; se você está na 0.1.x, leia também [a última seção](#para-quem-vem-da-01x).

## 1. Troque as dependências

| Antes | Agora |
|---|---|
| `oito2_foundation` | `oito2_ui_core` |
| `oito2_settings` | `oito2_ui_platform` |

```toml
[dependencies]
oito2_ui_platform = { version = "=0.10.0-alpha.1", features = ["watch"] }
```

- Fixe a versão exata com `=`: o Cargo trata uma alpha como compatível com a seguinte, mas a API pode mudar entre elas.
- As features mantêm os nomes (`serde`, ativa por padrão, e `watch`).
- A feature `serde` exige o `serde` 1.0.230 ou mais novo. Se o `Cargo.lock` tiver um mais antigo, rode `cargo update -p serde`.
- A licença é GPL-3.0-or-later; antes era GPL-3.0-only.

Depois troque os caminhos: `oito2_foundation::` vira `oito2_ui_core::`, e `oito2_settings::` vira `oito2_ui_platform::`. O crate puro continua reexportado como `oito2_ui_platform::foundation`.

## 2. Renomeie os tipos

Dois nomes agora pertencem a outros tipos, então renomeie-os antes de tudo:

| Antes | Agora | O nome antigo agora é |
|---|---|---|
| `Density` (`Pointer`, `Touch`) | `InputDensity` | `Density` (`Compact`, `Standard`, `Spacious`): a densidade da interface |
| `Platform::density` | `Platform::input_density` | — |
| `DecorationMode` (`Native`, `Undecorated`, `GtkHeaderless`) | `WindowFrame` | `DecorationMode` (`Auto`, `ClientSide`, `ServerSide`): quem desenha a barra de título |
| `ParseDecorationModeError` | `ParseWindowFrameError` | — |

Os nomes no JSON de `InputDensity` e `WindowFrame` são os que os tipos antigos tinham. A mensagem de `ParseWindowFrameError` começa com "window frame".

## 3. Tire a primeira leitura em volta do `watch`

O `watch` informava só as mudanças. Agora ele também chama o callback uma vez ao iniciar, com as configurações atuais, então o app não precisa lê-las antes:

```rust,no_run
use oito2_ui_platform::{Platform, SystemSettings};

fn main() -> Result<(), oito2_ui_platform::Error> {
    let apply = |settings: SystemSettings| println!("{settings:?}");
    let watcher = oito2_ui_platform::watch(move |raw| {
        apply(SystemSettings::compose(raw, Platform::current()));
    });
    // Without a watcher there is no first callback: read once.
    let _watcher = match watcher {
        Ok(watcher) => Some(watcher),
        Err(_) => {
            apply(oito2_ui_platform::read_system_settings());
            None
        }
    };
    std::thread::park();
    Ok(())
}
```

- O `watch` retorna sem esperar essa primeira leitura, então não precisa de uma thread própria para manter a interface respondendo.
- Quem passa a escutar depois, como um webview, pode perder o primeiro callback e continua pedindo as configurações uma vez.

## 4. Confira os valores que mudaram

- **`reduce_motion`** é `None` em vez de `Some(false)` no Windows e no macOS quando o usuário não pede movimento reduzido, e `Some(false)` em vez de `None` nos sistemas de toque e na web quando nada é informado. Compare com `Some(true)`, ou use `unwrap_or(false)`.
- **`SystemSettings`** ganha `roundness` e `density`, lidos do COSMIC e `None` nos demais.
- **`RawSettings`** ganha `toolkit_accent`, que os leitores deixam `None`: um app com tema de toolkit o define antes do `compose`. `ConfigValues` ganha `cosmic_radius_m` e `cosmic_interface_density`.
- **O JSON** ganha os campos opcionais correspondentes: `roundness`, `density`, `toolkitAccent`, `cosmicRadiusM` e `cosmicInterfaceDensity`. Um JSON sem eles continua carregando.

## 5. Use o que é novo

- `DecorationMode::Auto.resolve(platform, desktop)` diz se é o app ou o sistema que desenha a barra de título.
- O módulo `contrast` dá a razão de contraste entre duas cores, texto preto ou branco para um fundo e uma cor ajustada até atingir uma razão.
- `Color::from_f32` e `Color::to_f32` convertem as cores de toolkits que guardam os canais em `f32`.

Veja os [exemplos de integração](workflows/examples.md) e a [referência da API](../reference/api.md).

## Para quem vem da 0.1.x

A 0.2.0 trouxe estas mudanças, que também se aplicam:

- A maioria dos enums e structs é `#[non_exhaustive]`: um `match` precisa de um braço `_`, e uma struct é criada pelo construtor e tem os campos atribuídos depois. Veja [Tipos não exaustivos](../reference/api.md#tipos-não-exaustivos).
- `SystemSettings`, `RawSettings` e `SettingValue` não implementam mais `Eq`, só `PartialEq`.
- `SettingValue` ganha `Int` e `Double`, e `SystemSettings` ganha `reduce_motion`, `text_scale_factor` e `cursor_size`.
- No Linux, o destaque do portal vence o do desktop, e a chave de destaque do GNOME só é lida no GNOME.

Os changelogs listam tudo: [`oito2_ui_core`](../../../crates/oito2_ui_core/CHANGELOG.md) e [`oito2_ui_platform`](../../../crates/oito2_ui_platform/CHANGELOG.md).
