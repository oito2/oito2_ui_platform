🌐 [English](../../en/architecture/composition.md) | **Português** | 🏠 [Índice](../index.md)

---

# Regras de composição

`SystemSettings::compose(&raw, platform)`, em `crates/oito2_ui_core/src/system_settings.rs`, aplica as regras de configurações do sistema da [especificação do OITO2 UI](https://github.com/oito2/oito2_ui/tree/main/spec). Os casos são testados em `crates/oito2_ui_core/tests/compose.rs`.

## Ambiente de desktop

Só no Linux nativo (`platform.is_linux() && platform.is_desktop_native()`); `None` nos demais. `DesktopEnvironment::detect` confere cada entrada, separada por dois-pontos, de `XDG_CURRENT_DESKTOP` em ordem, depois `DESKTOP_SESSION`, ignorando maiúsculas e espaços nas pontas:

| Nomes | Ambiente |
|---|---|
| `gnome`, `gnome-classic`, `gnome-xorg`, `gnome-wayland` | `Gnome` |
| `kde`, `plasma`, `plasmawayland`, `plasmax11` | `Kde` |
| `xfce`, `xfce4`, `xubuntu` | `Xfce` |
| `budgie`, `budgie-desktop` | `Budgie` |
| `cosmic` | `Cosmic` |
| `x-cinnamon`, `cinnamon`, `cinnamon2d` | `Cinnamon` |
| `mate` | `Mate` |
| `lxqt`, `lubuntu` | `Lxqt` |
| `pantheon` | `Pantheon` |
| `unity`, `unity7` | `Unity` |
| qualquer outro | `Unknown` |

## Estilo dos controles da janela

`WindowControlStyle::resolve(platform, desktop)`: `None` na web e em sistemas touch; `Windows` no Windows; `Macos` no macOS; no Linux, `Breeze` para o KDE, `Xfwm` para o Xfce, `Cosmic` para o COSMIC e `Gnome` para todos os outros desktops.

## Layout dos botões

| Desktop | Fonte | Quando ausente |
|---|---|---|
| KDE | `ButtonsOnLeft`/`ButtonsOnRight` do `kwinrc` (`I` minimizar, `A` maximizar, `X` fechar) | `MS` / `HIAX` |
| Xfce | `button_layout` do `xfwm4.xml` (`H`, `M`, `C`; `\|` marca o título) | `O\|SHMC` |
| COSMIC | flags `show_minimize` e `show_maximize`; fechar sempre aparece | o botão aparece |
| Cinnamon | `org.cinnamon.desktop.wm.preferences button-layout` | padrão do estilo |
| MATE | `org.mate.Marco.general button-layout` | padrão do estilo |
| GNOME, Budgie, Pantheon, Unity, LXQt, desconhecido | `org.gnome.desktop.wm.preferences button-layout` | padrão do estilo |

Em todos os formatos, entradas desconhecidas são ignoradas, cada botão fica só na primeira posição em que aparece, e só as duas primeiras partes em torno do separador contam (`minimize:maximize:close` dá trailing `[maximize]`). O padrão do estilo é minimizar, maximizar e fechar no fim, exceto fechar, minimizar e maximizar no início para `macos` e nenhum botão para `none`.

## Cor de destaque

- **Linux, primeiro:** o `accent-color` do portal de configurações (`raw.system_accent`).
- **KDE, sem destaque do portal:** `AccentColor` do `kdeglobals` (`r,g,b`, guardado como `#RRGGBB`).
- **GNOME, sem destaque do portal:** `org.gnome.desktop.interface accent-color`, quando é um dos nove nomes da paleta (`blue` `#3584E4`, `teal` `#2190A4`, `green` `#3A944A`, `yellow` `#C88800`, `orange` `#ED5B00`, `red` `#E62D42`, `pink` `#D56199`, `purple` `#9141AC`, `slate` `#6F8396`).
- **Demais desktops Linux:** nenhum armazenamento próprio. Eles podem instalar o schema do GNOME sem usá-lo, então a chave dele não é lida lá.
- **Linux, por último:** o destaque do tema do toolkit do app (`raw.toolkit_accent`), como a cor de seleção do GTK. Os leitores o deixam `None`; um app que tem um toolkit o define antes de compor.
- **Outras plataformas:** o destaque do sistema (`raw.system_accent`).

## Alto contraste

`raw.system_high_contrast`, ou no Linux:

- **KDE:** um esquema de cores do `kdeglobals` cujo nome contém "contrast".
- **Demais desktops:** `org.gnome.desktop.a11y.interface high-contrast`, ou um tema GTK cujo nome contém "highcontrast".

## Esquema de cores

`raw.color_scheme` (o portal no Linux, a aparência do sistema nos demais). No Linux, quando é `None`:

| Desktop | Fallback |
|---|---|
| KDE | `Dark` quando o esquema de cores do `kdeglobals` (ou, sem ele, o pacote de look-and-feel) contém "dark" |
| COSMIC | a flag `is_dark` |
| Xfce, LXQt | nenhum: só o portal |
| Todos os outros desktops | `org.gnome.desktop.interface color-scheme`: `prefer-dark` ou `prefer-light` |

## Movimento reduzido

No Linux, verdadeiro quando alguma fonte pede, falso quando uma fonte não pede, `None` quando nenhuma está disponível:

| Desktop | Fontes além do portal (`raw.system_reduce_motion`) |
|---|---|
| Família GNOME e desconhecido | `org.gnome.desktop.interface enable-animations` desligado; `org.gnome.desktop.a11y.interface reduced-motion` em `reduce` (`no-preference` não pede) |
| Cinnamon | `org.cinnamon.desktop.interface enable-animations` ou `org.cinnamon desktop-effects-workspace` desligado |
| MATE | `org.mate.interface enable-animations` ou `gtk-enable-animations` desligado |
| KDE | `AnimationDurationFactor` do `kdeglobals` igual a 0 (sem o fator vale a velocidade padrão do KDE, então o KDE nunca é `None`) |
| Xfce, LXQt, COSMIC | nenhuma: só o portal |

No Windows e no macOS nativos: verdadeiro quando `raw.system_reduce_motion` é verdadeiro, `None` caso contrário. Nos demais (sistemas de toque e web): `raw.system_reduce_motion`, ou falso quando nada é informado.

## Escala de texto

No Linux:

| Desktop | Fonte |
|---|---|
| Família GNOME e desconhecido | `org.gnome.desktop.interface text-scaling-factor`, quando maior que 0 |
| Cinnamon | `org.cinnamon.desktop.interface text-scaling-factor`, quando maior que 0 |
| MATE | `org.mate.font-rendering dpi` / 96 (`None` enquanto é 0, o DPI automático) |
| KDE | 1.0 numa sessão Wayland (`XDG_SESSION_TYPE`); no X11, `forceFontDPI` do `kcmfonts` / 96 (1.0 enquanto não é forçado) |
| Xfce | `Xft/DPI` do `xsettings.xml` / 96 (1.0 sem ele, `None` para o DPI automático) |
| COSMIC, LXQt | `None` |

Nos demais: `raw.system_text_scale_factor`. O fator é a preferência do desktop como lida; um toolkit pode já aplicá-la ao texto que desenha, então cada consumidor decide como usá-la.

## Tamanho do cursor

No Linux, em pixels lógicos; tamanhos 0 ou menores são o padrão do tema de cursor e viram `None`:

| Desktop | Fonte |
|---|---|
| Família GNOME e desconhecido | `org.gnome.desktop.interface cursor-size` |
| Cinnamon | `org.cinnamon.desktop.interface cursor-size` |
| MATE | `org.mate.peripherals-mouse cursor-size` |
| KDE | `cursorSize` do `kcminputrc` (24 sem ele) |
| Xfce | `Gtk/CursorThemeSize` do `xsettings.xml` |
| COSMIC | `com.system76.CosmicComp/v1/cursor_size` |
| LXQt | `cursor_size` do `lxqt/session.conf` |

Nos demais: `None`.

## Arredondamento e densidade

Só do COSMIC; `None` nos demais desktops e plataformas.

| `radius_m` do tema ativo do COSMIC | `roundness` |
|---|---|
| a menos de 0,5 de 16 | `Round` |
| a menos de 0,5 de 8 | `SlightlyRound` |
| qualquer outro número | `Square` |
| ausente | `None` |

`density` é o `Compact`, `Standard` ou `Spacious` de `com.system76.CosmicTk/v1/interface_density`; qualquer outro conteúdo vira `None`.
