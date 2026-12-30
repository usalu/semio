//! 🗣️ The worked steps of a catalogue row in English and German: numbers carry the decimal sign of the language, clause and table numbers stay as printed.

use semio_s_plugin_norm_compliance::{german_number, LocalizedCopy};
use std::fmt::Display;

/// 🗣️ The language a text is being written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tongue {
    En,
    De,
}

impl Tongue {
    /// 🔢️ A number with the decimal sign of the language.
    pub fn n(self, number: impl Display) -> String {
        match self {
            Self::En => number.to_string(),
            Self::De => german_number(number),
        }
    }

    pub fn say<'a>(self, en: &'a str, de: &'a str) -> &'a str {
        match self {
            Self::En => en,
            Self::De => de,
        }
    }

    pub fn of(self, copy: &LocalizedCopy) -> &str {
        self.say(&copy.en, &copy.de)
    }
}

/// ✍️ One text written once per language.
pub fn written(write: impl Fn(Tongue) -> String) -> LocalizedCopy {
    LocalizedCopy::new(write(Tongue::En), write(Tongue::De))
}
