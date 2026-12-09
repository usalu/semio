//! ⌨️ Subject adapter of the terminal input decoding case: the ANSI parser, the click counter, the capability detection and the colour quantizer of `semio-ui-tui-terminal` answer every vector of the shared fixture.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the oracle adapter: Node readline, TextDecoder, the xterm control sequence model and color-convert
//! @see https://nodejs.org/api/readline.html

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_tui_core::event::{mods, Event, Key, KeypadKey, MouseButton, MouseKind};
    use semio_ui_tui_terminal::ansi::{rgb_to_ansi16, rgb_to_ansi256, AnsiParser, ClickCounter};
    use semio_ui_tui_terminal::backend::{detect_capabilities, UnicodeLevel};

    const FIXTURE: &str = "shared://⌨️input-decoding/🔣️.json";

    fn text(value: &str) -> Json {
        Json::String(value.to_string())
    }

    fn number(value: impl Into<f64>) -> Json {
        Json::Number(value.into())
    }

    fn list(items: Vec<Json>) -> Json {
        Json::Array(items)
    }

    fn record(members: Vec<(&str, Json)>) -> Json {
        Json::Object(members.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
    }

    fn strings(items: Vec<String>) -> Json {
        list(items.iter().map(|item| text(item)).collect())
    }

    fn modifiers(bits: u8) -> String {
        [(mods::CTRL, "+ctrl"), (mods::ALT, "+alt"), (mods::SHIFT, "+shift")].iter().filter(|(bit, _)| bits & bit != 0).map(|(_, name)| *name).collect()
    }

    fn key_name(key: Key) -> String {
        match key {
            Key::Char(' ') => "Space".into(),
            Key::Char('+') => "Plus".into(),
            Key::Char(found) => found.to_string(),
            Key::F(number) => format!("F{number}"),
            Key::Keypad(KeypadKey::Digit(digit)) => format!("Keypad{digit}"),
            Key::Keypad(other) => format!("Keypad{other:?}"),
            other => format!("{other:?}"),
        }
    }

    fn button(found: MouseButton) -> &'static str {
        match found {
            MouseButton::Left => "left",
            MouseButton::Middle => "middle",
            MouseButton::Right => "right",
        }
    }

    fn project(event: &Event) -> String {
        match event {
            Event::Key(key) => format!("key:{}{}", key_name(key.key), modifiers(key.mods)),
            Event::Paste(pasted) => format!("paste:{pasted}"),
            Event::FocusGained => "focus:gained".into(),
            Event::FocusLost => "focus:lost".into(),
            Event::Mouse(mouse) => {
                let head = match mouse.kind {
                    MouseKind::Down(pressed) => format!("mouse:down:{}", button(pressed)),
                    MouseKind::Up(released) => format!("mouse:up:{}", button(released)),
                    MouseKind::Drag(dragged) => format!("mouse:drag:{}", button(dragged)),
                    MouseKind::Move => "mouse:move".into(),
                    MouseKind::Scroll { dx, dy } => format!("mouse:scroll:{dx},{dy}"),
                };
                format!("{head}@{},{}#{}{}", mouse.pos.x, mouse.pos.y, mouse.clicks, modifiers(mouse.mods))
            }
            other => format!("unprojected:{other:?}"),
        }
    }

    fn decode(input: &str, expire: bool, bytewise: bool) -> (Vec<String>, bool) {
        let mut parser = AnsiParser::new();
        let mut events = Vec::new();
        if bytewise {
            for byte in input.as_bytes() {
                parser.feed(std::slice::from_ref(byte), &mut events);
            }
        } else {
            parser.feed(input.as_bytes(), &mut events);
        }
        if expire {
            parser.expire(&mut events);
        }
        (events.iter().map(project).collect(), parser.pending_timeout().is_some())
    }

    fn supported_by(row: &Json, oracle: &str) -> bool {
        row.array("oracle").iter().any(|item| matches!(item, Json::String(found) if found == oracle))
    }

    fn decoded(ctx: &Context<'_>, oracle: Option<&str>) -> Result<Outcome, String> {
        let rows = ctx.input_json(FIXTURE)?.array("decoding");
        let projected = rows
            .iter()
            .filter(|row| oracle.map_or(true, |name| supported_by(row, name)))
            .map(|row| {
                let (input, expire) = (row.str("input"), matches!(row.get("expire"), Some(Json::Bool(true))));
                let (whole, pending) = decode(&input, expire, false);
                let (bytewise, _) = decode(&input, expire, true);
                record(vec![("id", text(&row.str("id"))), ("whole", strings(whole)), ("bytewise", strings(bytewise)), ("pending", Json::Bool(pending))])
            })
            .collect();
        Ok(Outcome::projection(list(projected)))
    }

    pub fn key_sequences(ctx: &Context<'_>) -> Result<Outcome, String> {
        decoded(ctx, Some("readline"))
    }

    pub fn pointer_reports(ctx: &Context<'_>) -> Result<Outcome, String> {
        decoded(ctx, Some("spec"))
    }

    pub fn bracketed_paste(ctx: &Context<'_>) -> Result<Outcome, String> {
        decoded(ctx, Some("textdecoder"))
    }

    pub fn decoding_vectors(ctx: &Context<'_>) -> Result<Outcome, String> {
        decoded(ctx, None)
    }

    pub fn click_counting(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = ctx.input_json(FIXTURE)?.array("clicks");
        let projected = rows
            .iter()
            .map(|row| {
                let mut parser = AnsiParser::new();
                let mut counter = ClickCounter::default();
                let mut projected = Vec::new();
                for chunk in row.array("chunks") {
                    let mut events = Vec::new();
                    parser.feed(chunk.str("input").as_bytes(), &mut events);
                    let at = match chunk.get("at") {
                        Some(Json::Number(found)) => *found as u64,
                        _ => 0,
                    };
                    counter.stamp_all(&mut events, at);
                    projected.extend(events.iter().map(project));
                }
                record(vec![("id", text(&row.str("id"))), ("events", strings(projected))])
            })
            .collect();
        Ok(Outcome::projection(list(projected)))
    }

    pub fn capabilities(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = ctx.input_json(FIXTURE)?.array("capabilities");
        let projected = rows
            .iter()
            .map(|row| {
                let pairs: Vec<(String, String)> = match row.get("env") {
                    Some(Json::Object(entries)) => entries.iter().map(|(name, value)| (name.clone(), if let Json::String(found) = value { found.clone() } else { String::new() })).collect(),
                    _ => Vec::new(),
                };
                let windows = matches!(row.get("windows"), Some(Json::Bool(true)));
                let found = detect_capabilities(&|name| pairs.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone()), windows);
                record(vec![
                    ("id", text(&row.str("id"))),
                    ("color", text(&format!("{:?}", found.color))),
                    ("unicode", text(if found.unicode == UnicodeLevel::Full { "Full" } else { "Ascii" })),
                    ("synchronized_output", Json::Bool(found.synchronized_output)),
                ])
            })
            .collect();
        Ok(Outcome::projection(list(projected)))
    }

    pub fn colour_quantization(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = ctx.input_json(FIXTURE)?.array("quantization");
        let projected = rows
            .iter()
            .map(|row| {
                let channels: Vec<u8> = row.array("rgb").iter().map(|channel| if let Json::Number(found) = channel { *found as u8 } else { 0 }).collect();
                record(vec![
                    ("rgb", list(channels.iter().map(|channel| number(*channel)).collect())),
                    ("ansi256", number(rgb_to_ansi256(channels[0], channels[1], channels[2]))),
                    ("ansi16", number(rgb_to_ansi16(channels[0], channels[1], channels[2]))),
                ])
            })
            .collect();
        Ok(Outcome::projection(list(projected)))
    }
}

/// 🧪️ Subject role only — the oracle is Node readline, TextDecoder, the xterm model and color-convert in `🟦️.ts`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("key-sequences", subject::key_sequences)
        .subject("pointer-reports", subject::pointer_reports)
        .subject("bracketed-paste", subject::bracketed_paste)
        .subject("decoding-vectors", subject::decoding_vectors)
        .subject("click-counting", subject::click_counting)
        .subject("capabilities", subject::capabilities)
        .subject("colour-quantization", subject::colour_quantization);
    built
}
