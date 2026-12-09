//! 🖱️ Subject adapter of the terminal pointer reports: the mouse encoder of `semio-ui-tui-vt` writes the report a child that asked for tracking reads, for every case of the shared fixture.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py — the oracle adapter: prompt_toolkit's decode tables

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_tui_core::event::{mods, MouseButton, MouseEvent, MouseKind};
    use semio_ui_tui_core::geometry::Pos;
    use semio_ui_tui_vt::encode::{encode_mouse, InputModes, MouseEncoding, MouseReporting};

    const CASES: &str = "shared://⌨️tui-terminal-mouse/🔣️.json";

    /// 🔤️ The names a case lists under one member.
    fn names(case: &Json, member: &str) -> Vec<String> {
        case.array(member).iter().filter_map(|item| if let Json::String(found) = item { Some(found.clone()) } else { None }).collect()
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

    /// 🎚️ The child modes a case holds in force.
    fn child(case: &Json) -> Result<InputModes, String> {
        let mouse = match case.str("reporting").as_str() {
            "off" => MouseReporting::Off,
            "click" => MouseReporting::Click,
            "press" => MouseReporting::Press,
            "drag" => MouseReporting::Drag,
            "motion" => MouseReporting::Motion,
            other => return Err(format!("unknown reporting {other}")),
        };
        let mouse_encoding = match case.str("encoding").as_str() {
            "sgr" => MouseEncoding::Sgr,
            "x10" => MouseEncoding::X10,
            "urxvt" => MouseEncoding::Urxvt,
            "utf8" => MouseEncoding::Utf8,
            other => return Err(format!("unknown encoding {other}")),
        };
        Ok(InputModes { mouse, mouse_encoding, ..InputModes::default() })
    }

    /// 🖱️ The pointer event a case makes.
    fn pointer(case: &Json) -> Result<MouseEvent, String> {
        let button = match case.str("button").as_str() {
            "left" => MouseButton::Left,
            "middle" => MouseButton::Middle,
            _ => MouseButton::Right,
        };
        let kind = match case.str("kind").as_str() {
            "down" => MouseKind::Down(button),
            "up" => MouseKind::Up(button),
            "drag" => MouseKind::Drag(button),
            "move" => MouseKind::Move,
            "wheel_up" => MouseKind::Scroll { dx: 0, dy: -1 },
            "wheel_down" => MouseKind::Scroll { dx: 0, dy: 1 },
            other => return Err(format!("unknown kind {other}")),
        };
        Ok(MouseEvent { kind, pos: Pos { x: 0, y: 0 }, mods: modifiers(case)?, clicks: 1 })
    }

    /// 📍️ The pane-local cell a case points at.
    fn cell(case: &Json) -> Pos {
        let at = |member: &str| if let Some(Json::Number(found)) = case.get(member) { *found as u16 } else { 0 };
        Pos { x: at("x"), y: at("y") }
    }

    /// 🔢️ A number member as JSON.
    fn number(case: &Json, member: &str) -> Json {
        case.get(member).cloned().unwrap_or(Json::Null)
    }

    /// 🧾️ The event a case was made from, in the vocabulary prompt_toolkit's decode is projected to.
    fn event(case: &Json) -> Json {
        let button = case.get("button").cloned().unwrap_or(Json::Null);
        let mods = ["shift", "alt", "ctrl"].iter().filter(|name| names(case, "mods").iter().any(|held| held == *name)).map(|name| Json::String((*name).to_string())).collect();
        Json::Object(vec![("kind".into(), case.get("kind").cloned().unwrap_or(Json::Null)), ("button".into(), button), ("mods".into(), Json::Array(mods)), ("x".into(), number(case, "x")), ("y".into(), number(case, "y"))])
    }

    /// 📤️ The reports the encoder writes for every shared case, next to the event the report is meant to decode to.
    pub fn reports(ctx: &Context<'_>) -> Result<Outcome, String> {
        let cases = ctx.input_json(CASES)?.array("cases");
        let projected = cases
            .iter()
            .enumerate()
            .map(|(index, case)| {
                let written = encode_mouse(&pointer(case)?, cell(case), &child(case)?);
                let decodes = matches!(case.get("decodes"), Some(Json::Bool(true)));
                let bytes = Json::Array(written.into_iter().map(|byte| Json::Number(f64::from(byte))).collect());
                Ok((format!("{index:03}"), Json::Object(vec![("bytes".into(), bytes), ("event".into(), if decodes { event(case) } else { Json::Null })])))
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Outcome::projection(Json::Object(projected)))
    }
}

/// 🧪️ Subject role only — the oracle is prompt_toolkit in `🐍️.py`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built.subject("pointer-reports-round-trip", subject::reports);
    built
}
