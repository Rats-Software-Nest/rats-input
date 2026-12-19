//! Eventos em coordenadas de célula e atalhos por contexto.

use std::collections::HashMap;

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
    Text(String),
    /// Composição IME em andamento e intervalo de seleção em bytes.
    Composition {
        text: String,
        cursor: Option<(usize, usize)>,
    },
    Paste(String),
    ClipboardError(String),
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
}
