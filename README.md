# rats-input

Teclado, mouse, foco, redimensionamento, texto, IME, colagem, clipboard,
arquivos soltos e atalhos por contexto. A aplicação gerencia o tempo limite de
sequências e sua configuração.

## Contrato de eventos

- `Event::Key`: tecla lógica com modificadores, usada para atalhos.
- `Event::Text`: texto confirmado, usado para inserir conteúdo.
- `Event::Composition`: edição IME em andamento. `cursor` é um intervalo em
  bytes, em fronteiras UTF-8 de `text`. Texto vazio com `cursor: None` encerra
  a composição.
- `Event::Paste`: conteúdo colado, sem alterações.
- `Event::ClipboardError`: falha do clipboard informada pelo backend.
- `Event::DroppedFile`, `Event::Mouse`, `Event::Resize`, `Event::Focus` e
  `Event::Close`.

## Atalhos

`Bindings` registra sequências de `Chord` por contexto e rejeita sequências
vazias, duplicadas ou que sejam prefixo de outra. `Bindings::entries` lista os
atalhos de um contexto e `Bindings::from_shortcuts` monta a tabela a partir de
registros `Shortcut`, inteira ou nenhuma.

`Chord` implementa `FromStr` e `Display` com nomes como `Ctrl+Shift+x`,
`Alt+Plus`, `F12`, `Esc` e `Space`. Teclas de um caractere preservam a
capitalização (`Shift+X` vira `Key::Char('X')`).

`Router` empilha contextos (global, painéis e modais), resolve sequências com
tempo limite e lista os atalhos efetivamente disponíveis para a ajuda.

## Features

- `serde`: serializa `Chord` como nome e `Shortcut` como registro de
  configuração. Desativada por padrão.

## Desenvolvimento

Requer Rust 1.92 ou posterior. Em um checkout integrado, mantenha os
repositórios irmãos no mesmo diretório.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features --jobs 5 -- -D warnings
cargo test --locked --all-features --jobs 5
cargo doc --locked --no-deps --jobs 5
```

A documentação completa fica em `docs/` (Sphinx com MyST e Rustdoc).
