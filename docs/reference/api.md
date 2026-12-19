# Referência Rust

<a href="../rustdoc/rats_input/index.html">Abrir Rustdoc</a>.

## Eventos

| Variante | Significado |
| --- | --- |
| `Event::Key(Chord, KeyState)` | Tecla lógica com modificadores. Use para atalhos. |
| `Event::Text(String)` | Texto confirmado. Use para inserir conteúdo. |
| `Event::Composition { text, cursor }` | Edição IME em andamento. |
| `Event::Paste(String)` | Conteúdo colado, sem alterações. |
| `Event::ClipboardError(String)` | Falha do clipboard informada pelo backend. |
| `Event::DroppedFile(PathBuf)` | Arquivo arrastado e solto sobre a interface. |
| `Event::Mouse { action, column, row, modifiers }` | Mouse em coordenadas de célula. |
| `Event::Resize { columns, rows }` | Novo tamanho da área. |
| `Event::Focus(bool)` | Ganho ou perda de foco. |
| `Event::Close` | Pedido de fechamento. |

## Composição IME

- `text` substitui a composição anterior por inteiro.
- `cursor` é `(início, fim)` em bytes, em fronteiras UTF-8, com
  `início <= fim <= text.len()`. Leia o trecho com `str::get`.
- Texto vazio com `cursor: None` encerra a composição. O texto confirmado chega
  depois como `Event::Text`.

## Atalhos

`Bindings<T>` guarda sequências de `Chord` por contexto. `bind` rejeita
sequências vazias, duplicadas ou que sejam prefixo de outra, com
`BindingError`. `resolve` devolve `Match::Action`, `Match::Prefix` ou
`Match::None`.
