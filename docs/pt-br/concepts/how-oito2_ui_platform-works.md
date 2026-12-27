🌐 [English](../../en/concepts/how-oito2_ui_platform-works.md) | **Português** | 🏠 [Índice](../index.md)

---

# Como o OITO2 UI Platform funciona

```text
system stores ──read──▶ RawSettings ──compose(platform)──▶ SystemSettings
      │                     ▲
      └──change──▶ watcher ─┘ (debounce, read again, deduplicate, callback)
```

## 1. Leitura: `RawSettings`

Um leitor coleta os valores como o sistema os guarda, sem decidir nada:

- **Linux** — `XDG_CURRENT_DESKTOP`, `DESKTOP_SESSION` e `XDG_SESSION_TYPE`; as chaves GSettings dos schemas do GNOME, Cinnamon e MATE; os arquivos de configuração do KDE, Xfce, COSMIC e LXQt em `XDG_CONFIG_HOME`; as chaves `accent-color`, `contrast`, `color-scheme` e `reduced-motion` do portal de configurações.
- **Windows** — as cores de destaque e de fundo, a chave de animações e a escala de texto do `UISettings`, e a flag de alto contraste do `AccessibilitySettings`.
- **macOS** — `NSColor.controlAccentColor`, as preferências "Aumentar contraste" e "Reduzir movimento" e o user default `AppleInterfaceStyle`.

O resultado é um `RawSettings`. Veja [Fontes das configurações](../reference/settings-sources.md) para cada chave.

## 2. Composição: `SystemSettings`

`SystemSettings::compose(&raw, platform)` aplica as regras do oito2_ui:

1. No Linux nativo, o ambiente de desktop é detectado pelas variáveis de sessão.
2. O estilo dos controles da janela segue a plataforma e o desktop (Breeze no KDE, Xfwm no Xfce, COSMIC no COSMIC, GNOME nos demais desktops Linux, os estilos do Windows e do macOS nesses sistemas, nenhum na web e em sistemas touch).
3. O layout dos botões vem do armazenamento do próprio desktop, ou do padrão do estilo.
4. O destaque e o esquema de cores vêm primeiro do portal de configurações, depois do armazenamento do desktop; o alto contraste vem do valor do sistema ou do armazenamento do desktop. Cada desktop tem seus próprios fallbacks.
5. O movimento reduzido, a escala de texto e o tamanho do cursor vêm do armazenamento do desktop ou do valor do sistema; o arredondamento e a densidade vêm só do COSMIC.

`SystemSettings::fallback(platform, desktop)` dá o mesmo resultado sem nada lido. Veja [Regras de composição](../architecture/composition.md).

## 3. Observação

`watch(callback)` inicia duas threads:

- uma **thread da plataforma**, que escuta as notificações de mudança do sistema — sinais do GSettings, monitores de arquivo e o sinal do portal no Linux; eventos do `UISettings` e do `AccessibilitySettings` no Windows; observadores de notificação no macOS — e só avisa que "algo mudou";
- uma **thread emissora**, que primeiro lê as configurações e chama o callback com elas; depois, a cada aviso, espera 150 ms sem novos avisos, lê as configurações de novo, compara com as últimas e chama o callback só quando elas diferem.

Descartar o `SettingsWatcher` retornado para as duas threads. Veja [Observadores](../architecture/watchers.md).

### De onde vêm as mudanças, por plataforma

| SO | O que precisa do aplicativo |
|---|---|
| Linux | Nada: o observador roda o próprio contexto principal do GLib |
| Windows | Nada: o Windows Runtime dispara os eventos em threads próprias |
| macOS | Um run loop principal em execução, que todo aplicativo AppKit tem |
