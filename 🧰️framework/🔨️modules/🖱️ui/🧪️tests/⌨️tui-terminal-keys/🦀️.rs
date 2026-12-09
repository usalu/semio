//! ⌨️ Subject adapter of the terminal key bytes: the key, keypad and focus encoders of `semio-ui-tui-vt` answer every case of the shared fixture with the bytes a child reads.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py — the oracle adapter: the ncurses terminfo entry xterm-256color read with `infocmp`

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_tui_core::event::{mods, Key, KeyEvent, KeypadKey};
    use semio_ui_tui_vt::encode::{encode_focus, encode_key, encode_keypad, InputModes};

    const CASES: &str = "shared://⌨️tui-terminal-keys/🔣️.json";

    /// 🔤️ The names a case lists under one member.
    fn names(case: &Json, member: &str) -> Vec<String> {
        case.array(member).iter().filter_map(|item| if let Json::String(found) = item { Some(found.clone()) } else { None }).collect()
    }

    /// 🎛️ The child modes a case holds in force.
    fn modes(case: &Json) -> InputModes {
        let named = names(case, "modes");
        InputModes { app_cursor: named.iter().any(|name| name == "app_cursor"), app_keypad: named.iter().any(|name| name == "app_keypad"), focus_reporting: named.iter().any(|name| name == "focus_reporting"), ..InputModes::default() }
    }

    /// ⇧ The modifier bits a case holds down.
    fn modifiers(case: &Json) -> Result<u8, String> {
        names(case, "mods").iter().try_fold(0, |bits, name| match name.as_str() {
            "shift" => Ok(bits | mods::SHIFT),
            "alt" => Ok(bits | mods::ALT),
            "ctrl" => Ok(bits | mods::CTRL),
            other => Err(format!("unknown modifier {other}")),
        })
    }

    /// 🗝️ The key a name spells.
    fn key(name: &str) -> Result<Key, String> {
        Ok(match name {
            "Up" => Key::Up,
            "Down" => Key::Down,
            "Left" => Key::Left,
            "Right" => Key::Right,
            "Home" => Key::Home,
            "End" => Key::End,
            "Insert" => Key::Insert,
            "Delete" => Key::Delete,
            "PageUp" => Key::PageUp,
            "PageDown" => Key::PageDown,
            "Backspace" => Key::Backspace,
            "BackTab" => Key::BackTab,
            function if function.starts_with('F') && function[1..].chars().all(|digit| digit.is_ascii_digit()) => Key::F(function[1..].parse().map_err(|error| format!("{name}: {error}"))?),
            other => return Err(format!("unknown key {other}")),
        })
    }

    /// 🔢️ The keypad key a name spells.
    fn keypad(name: &str) -> Result<KeypadKey, String> {
        Ok(match name {
            "Plus" => KeypadKey::Plus,
            "Minus" => KeypadKey::Minus,
            "Multiply" => KeypadKey::Multiply,
            "Divide" => KeypadKey::Divide,
            "Decimal" => KeypadKey::Decimal,
            "Enter" => KeypadKey::Enter,
            "Separator" => KeypadKey::Separator,
            digit => KeypadKey::Digit(digit.trim_start_matches("Digit").parse().map_err(|error| format!("{name}: {error}"))?),
        })
    }

    /// 📤️ The bytes the encoder writes for one case.
    fn encoded(case: &Json) -> Result<Vec<u8>, String> {
        let (named, held, child) = (case.str("key"), modifiers(case)?, modes(case));
        match named.as_str() {
            "FocusGained" => encode_focus(true, &child).ok_or_else(|| "focus reporting is off".to_string()),
            "FocusLost" => encode_focus(false, &child).ok_or_else(|| "focus reporting is off".to_string()),
            pad if pad.starts_with("Keypad") => Ok(encode_keypad(keypad(&pad["Keypad".len()..])?, held, &child)),
            other => encode_key(&KeyEvent { key: key(other)?, mods: held }, &child).ok_or_else(|| format!("{other} has no spelling")),
        }
    }

    /// 🔑️ The bytes of every capability the shared cases name.
    pub fn keys(ctx: &Context<'_>) -> Result<Outcome, String> {
        let cases = ctx.input_json(CASES)?.array("cases");
        let projected = cases.iter().map(|case| Ok((case.str("capability"), Json::Array(encoded(case)?.into_iter().map(|byte| Json::Number(f64::from(byte))).collect())))).collect::<Result<Vec<_>, String>>()?;
        Ok(Outcome::projection(Json::Object(projected)))
    }
}

/// 🧪️ Subject role only — the oracle is the ncurses terminfo entry in `🐍️.py`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built.subject("keys-encode-to-terminfo-bytes", subject::keys);
    built
}
