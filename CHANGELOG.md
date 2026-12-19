# Histórico

## Em desenvolvimento

- Documenta o fechamento da composição IME (texto vazio com `cursor: None`) e
  exige índices de cursor em fronteiras UTF-8.
- Documenta `Event::Text`, `Event::Paste`, `Event::ClipboardError` e
  `Event::DroppedFile`.
- Adiciona testes de texto Unicode, composição, colagem e erro de clipboard.
- Valida o crate com Rust 1.92 no CI, além do Rust estável.

## 0.1.0

Teclado, mouse, foco, redimensionamento e atalhos por contexto. Eventos de
texto confirmado (`Event::Text`), composição IME (`Event::Composition`),
colagem (`Event::Paste`), erro de clipboard (`Event::ClipboardError`) e arquivo
solto (`Event::DroppedFile`). A aplicação gerencia o tempo limite de sequências
e sua configuração.
