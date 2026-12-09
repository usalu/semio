//! ⌨️ Subject adapter of the controls case: the ANSI parser of the terminal UI crate, the keymap spelling and the footer hint fitting of the dashboard keys answer the shared vectors in the projection shapes of the Node readline, Ajv and Bun width oracle.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the oracle adapter, whose projections these are
//! @see ../../🖥️terminal/⌨️keys/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_repo_dashboard_preferences::keymap::{KeySpec, Keymap, Scope};
    use semio_framework_repo_dashboard_terminal_keys::{fit_hints, spec_of};
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_tui_core::event::{mods, Event, Key, KeyEvent};
    use semio_ui_tui_frame::chrome::KeyHint;
    use semio_ui_tui_terminal::ansi::AnsiParser;

    const CONTROLS: &str = "shared://⌨️controls/🔣️.json";
    const FOOTER: &str = "shared://⌨️footer-hints/🔣️.json";

    /// 🔤️ A text value.
    fn text(value: &str) -> Json { Json::String(value.to_string()) }

    /// 🗂️ An object of members in the order given.
    fn object(members: Vec<(&str, Json)>) -> Json { Json::Object(members.into_iter().map(|(name, value)| (name.to_string(), value)).collect()) }

    /// 📚️ The members of an array value.
    fn list(value: Option<&Json>) -> Vec<Json> { if let Some(Json::Array(items)) = value { items.clone() } else { Vec::new() } }

    /// 📟️ The key events the terminal parser decodes from the bytes of the vectors.
    fn decoded(ctx: &Context<'_>) -> Result<Vec<KeyEvent>, String> {
        let vectors = ctx.input_json(CONTROLS)?;
        let bytes: Vec<u8> = list(vectors.get("bytes")).iter().map(|byte| if let Json::Number(number) = byte { *number as u8 } else { 0 }).collect();
        let mut parser = AnsiParser::new();
        let mut events = Vec::new();
        parser.feed(&bytes, &mut events);
        Ok(events.into_iter().filter_map(|event| if let Event::Key(key) = event { Some(key) } else { None }).collect())
    }

    /// 🔑️ The character a key event types and whether Ctrl was held.
    fn character(event: &KeyEvent) -> Json {
        let typed = if let Key::Char(character) = event.key { character.to_string() } else { String::new() };
        object(vec![("key", text(&typed)), ("ctrl", Json::Bool(event.mods & mods::CTRL != 0))])
    }

    /// ⌨️ Ctrl B opens the controls and p opens the optional settings.
    pub fn leader_key_opens_settings(ctx: &Context<'_>) -> Result<Outcome, String> {
        let events = decoded(ctx)?;
        let specs: Vec<KeySpec> = events.iter().filter_map(spec_of).collect();
        let keymap = Keymap::defaults();
        let first = specs.first().ok_or("the vectors decode to no key")?;
        let second = specs.get(1).ok_or("the vectors decode to one key")?;
        Ok(Outcome::projection(object(vec![
            ("events", Json::Array(events.iter().map(character).collect())),
            ("specs", Json::Array(specs.iter().map(|spec| text(&spec.to_string())).collect())),
            ("prefixFirst", Json::Bool(keymap.is_prefix(first))),
            ("afterPrefix", keymap.resolve(Scope::Prefix, second).map_or(Json::Null, text)),
        ])))
    }

    /// 🌍️ A character beyond ASCII survives decoding without a control modifier.
    pub fn unicode_survives_decoding(ctx: &Context<'_>) -> Result<Outcome, String> {
        let wide: Vec<Json> = decoded(ctx)?.iter().filter(|event| matches!(event.key, Key::Char(character) if !character.is_ascii())).map(character).collect();
        Ok(Outcome::projection(object(vec![("wide", Json::Array(wide))])))
    }

    /// 📏️ How many leading hints stay beside a notice, for every shared case.
    pub fn notice_takes_room_from_hints(ctx: &Context<'_>) -> Result<Outcome, String> {
        let fixture = ctx.input_json(FOOTER)?;
        let hints: Vec<KeyHint> = list(fixture.get("hints")).iter().map(|hint| KeyHint { key: hint.str("key"), label: hint.str("label") }).collect();
        let mut kept = Vec::new();
        let mut wide = false;
        for row in list(fixture.get("cases")) {
            let notice = row.str("notice");
            let width = if let Some(Json::Number(width)) = row.get("width") { *width as u16 } else { 0 };
            let cells = semio_ui_tui_core::text::display_width(&notice);
            wide |= usize::from(cells) != notice.chars().count();
            let fitted = fit_hints(hints.clone(), width, cells);
            if !fitted.iter().zip(&hints).all(|(fit, wanted)| fit.key == wanted.key && fit.label == wanted.label) { return Err(format!("{}: the leading hints do not stay in order", row.str("name"))); }
            kept.push((row.str("name"), Json::Number(fitted.len() as f64)));
        }
        Ok(Outcome::projection(object(vec![("wide", Json::Bool(wide)), ("kept", Json::Object(kept))])))
    }
}

/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("leader-key-opens-settings", subject::leader_key_opens_settings)
        .subject("unicode-survives-decoding", subject::unicode_survives_decoding)
        .subject("notice-takes-room-from-hints", subject::notice_takes_room_from_hints);
    built
}
