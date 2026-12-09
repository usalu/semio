//! 📟️ Subject adapter of the terminal screen grid: the VT screen of `semio-ui-tui-vt` is fed every byte stream of the shared fixture and shows its rows and its cursor.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py — the oracle adapter: pyte

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_tui_core::geometry::Size;
    use semio_ui_tui_vt::VtScreen;

    const CASES: &str = "shared://⌨️tui-terminal-streams/🔣️.json";

    /// 🔢️ A whole-number member of a case.
    fn whole(case: &Json, member: &str) -> u16 {
        if let Some(Json::Number(found)) = case.get(member) { *found as u16 } else { 0 }
    }

    /// 📜️ The rows of a screen, trailing blanks trimmed.
    fn rows(screen: &VtScreen) -> Vec<Json> {
        (0..screen.size.height).map(|y| Json::String((0..screen.size.width).filter_map(|x| screen.cell_at(x, y)).filter(|cell| cell.width != 0).map(|cell| cell.ch).collect::<String>().trim_end().to_string())).collect()
    }

    /// 📟️ The screen every shared stream leaves behind; a case that pins no cursor ends in a pending wrap and shows none.
    pub fn screens(ctx: &Context<'_>) -> Result<Outcome, String> {
        let cases = ctx.input_json(CASES)?.array("cases");
        let projected = cases
            .iter()
            .map(|case| {
                let mut screen = VtScreen::new(Size { width: whole(case, "cols"), height: whole(case, "rows") }, 100);
                screen.feed(case.str("stream").as_bytes());
                let cursor = if matches!(case.get("cursor"), Some(Json::Array(_))) { Json::Array(vec![Json::Number(f64::from(screen.cursor.x)), Json::Number(f64::from(screen.cursor.y))]) } else { Json::Null };
                (case.str("id"), Json::Object(vec![("rows".into(), Json::Array(rows(&screen))), ("cursor".into(), cursor)]))
            })
            .collect();
        Ok(Outcome::projection(Json::Object(projected)))
    }
}

/// 🧪️ Subject role only — the oracle is pyte in `🐍️.py`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built.subject("streams-reproduce-pyte-screens", subject::screens);
    built
}
