# Documentação do OITO2 UI Platform

🌐 [English](../en/index.md) | **Português** | 🏠 [Voltar ao README](leiame.md)

O OITO2 UI Platform guarda as regras de plataforma compartilhadas pelo lado Rust do oito2: `oito2_ui_core` (tipos e regras puros) e `oito2_ui_platform` (leitores e observadores das configurações do sistema no Linux, Windows e macOS). Estas páginas explicam como usar os crates, como funcionam e como são construídos.

## 🚀 Primeiros passos

- [Instalação](getting-started/installation.md) — requisitos por sistema operacional, como adicionar os crates, como compilar a partir do código.
- [Início rápido](getting-started/quickstart.md) — ler, compor e observar as configurações em poucas linhas.

## 🧠 Conceitos

- [Por que o OITO2 UI Platform](concepts/why-oito2_ui_platform.md) — o problema que os crates resolvem e para quem são.
- [Como o OITO2 UI Platform funciona](concepts/how-oito2_ui_platform-works.md) — dos armazenamentos do sistema ao `SystemSettings`.
- [Arquitetura](concepts/architecture.md) — fluxo de dados, organização, dependências e decisões de projeto.
- [Glossário](concepts/glossary.md) — os termos usados nestas páginas.

## 🏗️ Arquitetura

- [Regras de composição](architecture/composition.md) — como o `compose` transforma valores brutos em configurações, por desktop.
- [Leitores](architecture/readers.md) — como os armazenamentos de cada plataforma são lidos.
- [Observadores](architecture/watchers.md) — threads, debounce, deduplicação e parada.
- [Conformidade](architecture/conformance.md) — os vetores da especificação, os testes e o workflow.

## 📖 Guias

- [Migração](guides/migration.md) — do `oito2_foundation` e do `oito2_settings` para estes crates.
- [Exemplos de integração](guides/workflows/examples.md) — um plugin Tauri, um canal para um loop de eventos, JSON para um webview.

## 📚 Referência

- [API](reference/api.md) — todo item público dos dois crates e suas features.
- [Contrato JSON](reference/json-contract.md) — o formato `serde` de cada tipo.
- [Fontes das configurações](reference/settings-sources.md) — cada chave, arquivo e API lidos, por plataforma.

## 🛠️ Solução de problemas

- [Problemas comuns](troubleshooting/common-issues.md) — erros de compilação, valores ausentes e mudanças não informadas.
