# Mudanças

## Em desenvolvimento

- Fechamento da composição IME documentado: texto vazio com `cursor: None`.
- Índices de `cursor` em bytes, sempre em fronteiras UTF-8 de `text`.
- Testes de texto Unicode, composição, colagem e erro de clipboard.
- CI com Rust 1.92 e Rust estável.
- `Router`, `Shortcut`, `Bindings::from_shortcuts`, `Bindings::entries`.
- `FromStr` e `Display` para `Chord`; feature opcional `serde`.

## 0.1.0

Use `Event::Key` para atalhos e `Event::Text` para texto confirmado. `Composition` representa a edição IME, `Paste` a colagem, `ClipboardError` o erro de clipboard e `DroppedFile` um arquivo arrastado para a interface.

[Histórico completo no repositório](https://github.com/Rats-Software-Nest/rats-input/blob/develop/CHANGELOG.md).
