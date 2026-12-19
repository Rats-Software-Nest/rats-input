use crate::{Chord, Key, Modifiers};
use std::{fmt, str::FromStr};

/// Nome de combinação que não pôde ser interpretado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidChord;

impl fmt::Display for InvalidChord {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("combinação de teclas inválida")
    }
}

impl std::error::Error for InvalidChord {}

/// Lê nomes como `Ctrl+Shift+x`, `Alt+Plus`, `F12`, `Esc`, `Space` ou `é`.
///
/// Modificadores e nomes de teclas especiais não diferenciam maiúsculas.
/// Uma tecla de um caractere preserva a capitalização, para casar com o
/// `Key::Char` que os backends emitem: `Shift+X` vira `Key::Char('X')`.
/// Teclas de função vão de `F1` a `F24`.
impl FromStr for Chord {
    type Err = InvalidChord;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut parts = value.split('+').map(str::trim);
        let key = parts.next_back().ok_or(InvalidChord)?;
        let mut modifiers = Modifiers::default();
        for prefix in parts {
            let flag = match prefix.to_ascii_lowercase().as_str() {
                "ctrl" => &mut modifiers.control,
                "alt" => &mut modifiers.alt,
                "shift" => &mut modifiers.shift,
                "super" => &mut modifiers.super_key,
                _ => return Err(InvalidChord),
            };
            if std::mem::replace(flag, true) {
                return Err(InvalidChord);
            }
        }
        let name = key.to_ascii_lowercase();
        let key = match name.as_str() {
            "esc" => Key::Escape,
            "enter" => Key::Enter,
            "tab" => Key::Tab,
            "backspace" => Key::Backspace,
            "delete" => Key::Delete,
            "insert" => Key::Insert,
            "up" => Key::Up,
            "down" => Key::Down,
            "left" => Key::Left,
            "right" => Key::Right,
            "home" => Key::Home,
            "end" => Key::End,
            "pageup" => Key::PageUp,
            "pagedown" => Key::PageDown,
            "space" => Key::Char(' '),
            "plus" => Key::Char('+'),
            _ if name.starts_with('f') && name.len() > 1 => match name[1..].parse() {
                Ok(number @ 1..=24) => Key::Function(number),
                _ => return Err(InvalidChord),
            },
            _ => {
                let mut chars = key.chars();
                let ch = chars.next().ok_or(InvalidChord)?;
                if chars.next().is_some() || ch.is_control() {
                    return Err(InvalidChord);
                }
                Key::Char(ch)
            }
        };
        Ok(Self { key, modifiers })
    }
}

/// Escreve o nome canônico, que [`FromStr`] lê de volta.
impl fmt::Display for Chord {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (active, name) in [
            (self.modifiers.control, "Ctrl+"),
            (self.modifiers.alt, "Alt+"),
            (self.modifiers.shift, "Shift+"),
            (self.modifiers.super_key, "Super+"),
        ] {
            if active {
                out.write_str(name)?;
            }
        }
        out.write_str(match self.key {
            Key::Escape => "Esc",
            Key::Enter => "Enter",
            Key::Tab => "Tab",
            Key::Backspace => "Backspace",
            Key::Delete => "Delete",
            Key::Insert => "Insert",
            Key::Up => "Up",
            Key::Down => "Down",
            Key::Left => "Left",
            Key::Right => "Right",
            Key::Home => "Home",
            Key::End => "End",
            Key::PageUp => "PageUp",
            Key::PageDown => "PageDown",
            Key::Char(' ') => "Space",
            Key::Char('+') => "Plus",
            Key::Char(ch) => return write!(out, "{ch}"),
            Key::Function(key) => return write!(out, "F{key}"),
        })
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Chord {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Chord {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = <String as serde::Deserialize>::deserialize(deserializer)?;
        value.parse().map_err(serde::de::Error::custom)
    }
}

/// Registro de atalho que a aplicação pode carregar da sua configuração.
///
/// Com a feature `serde`, `keys` é lido e escrito como lista de nomes, por
/// exemplo `["g", "g"]` ou `["Ctrl+s"]`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Shortcut<T> {
    pub context: String,
    pub keys: Vec<Chord>,
    pub command: T,
}

impl<T> crate::Bindings<T> {
    /// Monta a tabela inteira ou nenhuma, rejeitando sequências vazias,
    /// duplicadas ou ambíguas.
    pub fn from_shortcuts(
        records: impl IntoIterator<Item = Shortcut<T>>,
    ) -> Result<Self, crate::BindingError> {
        let mut bindings = Self::default();
        for record in records {
            bindings.bind(&record.context, record.keys, record.command)?;
        }
        Ok(bindings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BindingError, Bindings, Match};

    #[test]
    fn shortcut_names_can_be_saved_and_read_as_strings() {
        for name in [
            "Ctrl+Shift+x",
            "Shift+X",
            "Alt+Plus",
            "F1",
            "F24",
            "Esc",
            "Space",
            "é",
            "É",
            "Ctrl+Alt+Shift+Super+PageDown",
        ] {
            let chord: Chord = name.parse().unwrap();
            assert_eq!(chord.to_string(), name);
            assert_eq!(chord.to_string().parse::<Chord>(), Ok(chord));
        }
        for invalid in [
            "Ctrl+Ctrl+a",
            "Ctrl+",
            "",
            "F0",
            "F25",
            "Fx",
            "ab",
            "Hyper+a",
            "\u{7}",
        ] {
            assert_eq!(invalid.parse::<Chord>(), Err(InvalidChord), "{invalid}");
        }
    }

    #[test]
    fn names_are_case_insensitive_but_characters_keep_their_case() {
        let parsed: Chord = "ctrl+SHIFT+pageup".parse().unwrap();
        assert_eq!(parsed.key, Key::PageUp);
        assert!(parsed.modifiers.control && parsed.modifiers.shift);
        assert_eq!("Shift+X".parse::<Chord>().unwrap().key, Key::Char('X'));
        assert_eq!("x".parse::<Chord>().unwrap().key, Key::Char('x'));
        assert_eq!(" Ctrl + s ".parse::<Chord>().unwrap().to_string(), "Ctrl+s");
    }

    #[test]
    fn from_shortcuts_is_atomic() {
        let record = |context: &str, keys: &[&str], command| Shortcut {
            context: context.into(),
            keys: keys.iter().map(|key| key.parse().unwrap()).collect(),
            command,
        };
        let bindings = Bindings::from_shortcuts([
            record("editor", &["g", "g"], 1),
            record("editor", &["Ctrl+s"], 2),
            record("menu", &["g"], 3),
        ])
        .unwrap();
        let g: Chord = "g".parse().unwrap();
        assert_eq!(bindings.resolve("editor", &[g, g]), Match::Action(&1));
        assert_eq!(bindings.resolve("menu", &[g]), Match::Action(&3));
        assert_eq!(bindings.entries("editor").count(), 2);

        let conflict = Bindings::from_shortcuts([
            record("editor", &["g", "g"], 1),
            record("editor", &["g"], 2),
        ]);
        assert!(matches!(conflict, Err(BindingError)));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn shortcuts_round_trip_through_serde() {
        use serde::de::IntoDeserializer;
        use serde::de::value::{Error, SeqDeserializer};

        let names = ["Ctrl+s", "g"];
        let keys: Vec<Chord> = serde::Deserialize::deserialize(SeqDeserializer::<_, Error>::new(
            names.iter().map(|name| (*name).into_deserializer()),
        ))
        .unwrap();
        assert_eq!(keys[0].to_string(), "Ctrl+s");
        let invalid: Result<Chord, Error> =
            serde::Deserialize::deserialize("F0".into_deserializer());
        assert!(invalid.is_err());
    }
}
