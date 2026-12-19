//! Eventos em coordenadas de célula e atalhos por contexto.

use std::collections::HashMap;

mod routing;
mod shortcut;
pub use routing::{Route, Router};
pub use shortcut::{InvalidChord, Shortcut};

/// Teclas lógicas comuns aos backends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Char(char),
    Escape,
    Enter,
    Tab,
    Backspace,
    Delete,
    Insert,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Function(u8),
}

/// Estado de modificadores de uma tecla ou do mouse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Modifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub super_key: bool,
}

/// Combinação de tecla lógica com modificadores.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Chord {
    pub key: Key,
    pub modifiers: Modifiers,
}

/// Fase de uma tecla.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyState {
    Press,
    Repeat,
    Release,
}

/// Botões principais do mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Middle,
    Right,
}

/// Ação do mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouse {
    Press(Button),
    Release(Button),
    Drag(Button),
    Move,
    Scroll { horizontal: i8, vertical: i8 },
}

/// Entrada comum para aplicações.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Key(Chord, KeyState),
    Mouse {
        action: Mouse,
        column: u16,
        row: u16,
        modifiers: Modifiers,
    },
    Resize {
        columns: u16,
        rows: u16,
    },
    /// Texto confirmado, preservando a capitalização e todos os caracteres.
    ///
    /// Use este evento para inserir texto. Atalhos chegam como [`Event::Key`].
    /// Um mesmo gesto pode gerar os dois eventos; o consumidor decide qual
    /// deles trata.
    Text(String),
    /// Composição IME em andamento.
    ///
    /// `text` é o texto provisório completo e substitui a composição anterior.
    /// `cursor` é o intervalo `(início, fim)` em bytes dentro de `text`, ou
    /// `None` quando o frontend não informa cursor. Os dois índices caem em
    /// fronteiras de caractere UTF-8 e respeitam `início <= fim <= text.len()`;
    /// mesmo assim, leia o trecho com [`str::get`], que nunca entra em pânico.
    ///
    /// `text` vazio com `cursor` igual a `None` encerra a composição sem
    /// inserir nada. O texto confirmado chega depois como [`Event::Text`].
    Composition {
        text: String,
        cursor: Option<(usize, usize)>,
    },
    /// Conteúdo colado, entregue sem alterações, inclusive quebras de linha.
    Paste(String),
    /// Falha ao ler ou escrever o clipboard, com a mensagem do backend.
    ClipboardError(String),
    /// Arquivo arrastado e solto sobre a interface.
    DroppedFile(std::path::PathBuf),
    Focus(bool),
    Close,
}

/// Um atalho vazio ou que conflita por igualdade ou prefixo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BindingError;

impl std::fmt::Display for BindingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("sequência vazia ou conflitante")
    }
}

impl std::error::Error for BindingError {}

/// Sequências registradas por contexto.
pub struct Bindings<T>(HashMap<String, HashMap<Vec<Chord>, T>>);

impl<T> Default for Bindings<T> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

/// Resultado da consulta de uma sequência parcial ou completa.
#[derive(Debug, PartialEq, Eq)]
pub enum Match<'a, T> {
    None,
    Prefix,
    Action(&'a T),
}

impl<T> Bindings<T> {
    pub fn bind(&mut self, context: &str, keys: Vec<Chord>, action: T) -> Result<(), BindingError> {
        let entries = self.0.entry(context.into()).or_default();
        if keys.is_empty()
            || entries
                .keys()
                .any(|k| k.starts_with(&keys) || keys.starts_with(k))
        {
            return Err(BindingError);
        }
        entries.insert(keys, action);
        Ok(())
    }

    /// Enumera os atalhos de um contexto, em ordem arbitrária, para ajuda e
    /// descoberta de comandos.
    pub fn entries(&self, context: &str) -> impl Iterator<Item = (&[Chord], &T)> {
        self.0
            .get(context)
            .into_iter()
            .flatten()
            .map(|(keys, action)| (keys.as_slice(), action))
    }

    pub fn resolve(&self, context: &str, keys: &[Chord]) -> Match<'_, T> {
        let Some(entries) = self.0.get(context) else {
            return Match::None;
        };
        if let Some(action) = entries.get(keys) {
            Match::Action(action)
        } else if !keys.is_empty() && entries.keys().any(|k| k.starts_with(keys)) {
            Match::Prefix
        } else {
            Match::None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_sequences_and_rejects_prefix_conflicts() {
        let key = Chord {
            key: Key::Char('g'),
            modifiers: Modifiers::default(),
        };
        let mut bindings = Bindings::default();
        bindings.bind("editor", vec![key, key], 42).unwrap();
        assert_eq!(bindings.resolve("editor", &[key]), Match::Prefix);
        assert_eq!(bindings.resolve("editor", &[key, key]), Match::Action(&42));
        assert_eq!(bindings.bind("editor", vec![key], 3), Err(BindingError));
        assert_eq!(bindings.resolve("menu", &[key]), Match::None);
    }

    #[test]
    fn text_preserves_unicode_and_is_distinct_from_shortcuts() {
        for value in ["Ação", "É", "日本語", "🐀 rats", "a\u{301}"] {
            let Event::Text(text) = Event::Text(value.into()) else {
                unreachable!()
            };
            assert_eq!(text, value);
            assert_eq!(text.chars().count(), value.chars().count());
        }
        let key = Event::Key(
            Chord {
                key: Key::Char('a'),
                modifiers: Modifiers::default(),
            },
            KeyState::Press,
        );
        assert_ne!(key, Event::Text("a".into()));
    }

    #[test]
    fn composition_cursor_reads_utf8_boundaries_and_empty_text_ends_it() {
        let text = String::from("にほん");
        let middle = "に".len();
        let event = Event::Composition {
            text: text.clone(),
            cursor: Some((middle, middle + "ほ".len())),
        };
        let Event::Composition {
            text,
            cursor: Some((start, end)),
        } = &event
        else {
            unreachable!()
        };
        assert!(text.is_char_boundary(*start) && text.is_char_boundary(*end));
        assert_eq!(text.get(*start..*end), Some("ほ"));
        // Um índice fora de fronteira não derruba o consumidor que usa `get`.
        assert_eq!(text.get(1..*end), None);

        let end_of_composition = Event::Composition {
            text: String::new(),
            cursor: None,
        };
        assert!(matches!(
            end_of_composition,
            Event::Composition { ref text, cursor: None } if text.is_empty()
        ));
    }

    #[test]
    fn paste_and_clipboard_errors_keep_their_payload() {
        let pasted = "linha 1\r\nlinha 2\n\tfim 🐀";
        assert_eq!(
            Event::Paste(pasted.into()),
            Event::Paste(String::from(pasted))
        );
        assert_ne!(Event::Paste(pasted.into()), Event::Text(pasted.into()));

        let error = Event::ClipboardError("clipboard indisponível".into());
        let Event::ClipboardError(message) = &error else {
            unreachable!()
        };
        assert_eq!(message, "clipboard indisponível");
        assert_eq!(error.clone(), error);
    }

    #[test]
    fn binding_error_is_a_standard_error() {
        let error: Box<dyn std::error::Error> = Box::new(BindingError);
        assert_eq!(error.to_string(), "sequência vazia ou conflitante");
    }
}
