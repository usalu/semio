//! 🚦️ Subject adapter of the status roles case: the theme of `semio-ui-tui-core` answers every scenario and hands its colour pairs and glyphs to the oracle as raw bytes.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the oracle adapter, which measures the raw pairs and glyphs with colord and string-width
//! @see https://github.com/omgovich/colord

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_styling::appearance::AppearanceName;
    use semio_ui_tui_core::text::display_width;
    use semio_ui_tui_core::theme::{contrast, luminance, Glyph, GlyphSet, Role, Status, Surface, Theme};

    const FIXTURE: &str = "shared://🚦️status-roles/🔣️.json";
    const APPEARANCES: [(&str, AppearanceName); 2] = [("dark", AppearanceName::Dark), ("light", AppearanceName::Light)];
    const STATUSES: [(&str, Status); 7] = [("waiting", Status::Waiting), ("running", Status::Running), ("success", Status::Success), ("failure", Status::Failure), ("fault", Status::Fault), ("warning", Status::Warning), ("info", Status::Info)];
    const GLYPHS: [(&str, Glyph); 21] = [
        ("ellipsis", Glyph::Ellipsis), ("close", Glyph::Close), ("maximize", Glyph::Maximize), ("new-tab", Glyph::NewTab), ("check", Glyph::Check), ("cross", Glyph::Cross), ("fault", Glyph::Fault), ("waiting", Glyph::Waiting), ("warning", Glyph::Warning), ("info", Glyph::Info), ("collapsed", Glyph::Collapsed),
        ("expanded", Glyph::Expanded), ("prompt", Glyph::Prompt), ("previous-option", Glyph::PreviousOption), ("next-option", Glyph::NextOption), ("bar-full", Glyph::BarFull), ("bar-empty", Glyph::BarEmpty), ("scroll-track", Glyph::ScrollTrack), ("scroll-thumb", Glyph::ScrollThumb), ("toggle-on", Glyph::ToggleOn), ("toggle-off", Glyph::ToggleOff),
    ];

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

    fn colour(value: [u8; 3]) -> Json {
        list(value.iter().map(|channel| number(*channel)).collect())
    }

    fn round(value: f32) -> f64 {
        (f64::from(value) * 100.0).round() / 100.0
    }

    fn with_raw(raw: &Json, projection: Json) -> Result<Outcome, String> {
        Ok(Outcome::with_raw(raw.to_string().into_bytes(), projection))
    }

    fn role_of(name: &str) -> Role {
        match name {
            "foreground" => Role::Foreground,
            "muted" => Role::MutedForeground,
            "accent" => Role::Accent,
            "success" => Role::Success,
            "warning" => Role::Warning,
            "danger" => Role::Danger,
            "info" => Role::Info,
            "accent-pair" => Role::AccentForeground,
            "active-pair" => Role::ActiveForeground,
            _ => Role::Foreground,
        }
    }

    fn surface_of(name: &str) -> Surface {
        match name {
            "window" => Surface::Window,
            "pane" => Surface::Pane,
            "panel" => Surface::Panel,
            "dialog" => Surface::Dialog,
            "menu" => Surface::Menu,
            _ => Surface::Base,
        }
    }

    fn role_name(role: Role) -> &'static str {
        match role {
            Role::MutedForeground => "muted-foreground",
            Role::Accent => "accent",
            Role::Success => "success",
            Role::Warning => "warning",
            Role::Danger => "danger",
            Role::Info => "info",
            _ => "other",
        }
    }

    fn pair_rows(pairs: &[(String, [u8; 3], [u8; 3], f64)]) -> (Json, Json) {
        let raw = list(pairs.iter().map(|(id, fg, bg, minimum)| record(vec![("id", text(id)), ("fg", colour(*fg)), ("bg", colour(*bg)), ("minimum", number(*minimum))])).collect());
        let projection = list(
            pairs
                .iter()
                .map(|(id, fg, bg, minimum)| {
                    let ratio = round(contrast(*fg, *bg));
                    record(vec![("id", text(id)), ("fg", colour(*fg)), ("bg", colour(*bg)), ("ratio", number(ratio)), ("meets", Json::Bool(ratio >= *minimum))])
                })
                .collect(),
        );
        (raw, projection)
    }

    pub fn status_contrast(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let mut pairs = Vec::new();
        for (appearance, name) in APPEARANCES {
            let theme = Theme::new(name);
            for role in document.array("statusRoles") {
                for surface in document.array("surfaces") {
                    let (Json::String(role), Json::String(surface)) = (&role, &surface) else { continue };
                    pairs.push((format!("{appearance}-{role}-{surface}"), theme.role(role_of(role)), theme.surface(surface_of(surface)), 4.5));
                }
            }
        }
        let (raw, projection) = pair_rows(&pairs);
        with_raw(&raw, projection)
    }

    pub fn status_roles_distinct(_: &Context<'_>) -> Result<Outcome, String> {
        let mut raw = Vec::new();
        let mut projection = Vec::new();
        for (appearance, name) in APPEARANCES {
            let theme = Theme::new(name);
            let colours = [Role::Success, Role::Warning, Role::Danger, Role::Info].map(|role| theme.role(role));
            let distinct = colours.iter().enumerate().all(|(index, found)| !colours[index + 1..].contains(found));
            raw.push(record(vec![("appearance", text(appearance)), ("colours", list(colours.iter().map(|found| colour(*found)).collect()))]));
            projection.push(record(vec![("appearance", text(appearance)), ("distinct", Json::Bool(distinct))]));
        }
        with_raw(&list(raw), list(projection))
    }

    pub fn reference_contrast(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let channels = |value: &Json, key: &str| -> [u8; 3] {
            let items = value.array(key);
            let pick = |index: usize| match items.get(index) {
                Some(Json::Number(found)) => *found as u8,
                _ => 0,
            };
            [pick(0), pick(1), pick(2)]
        };
        let pairs: Vec<(String, [u8; 3], [u8; 3], f64)> = document.array("references").iter().map(|row| (row.str("id"), channels(row, "foreground"), channels(row, "background"), 0.0)).collect();
        let (raw, rows) = pair_rows(&pairs);
        let projection = record(vec![("pairs", rows), ("luminance", record(vec![("white", number(round(luminance([255, 255, 255])))), ("black", number(round(luminance([0, 0, 0]))))]))]);
        with_raw(&raw, projection)
    }

    pub fn text_contrast(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let mut pairs = Vec::new();
        for (appearance, name) in APPEARANCES {
            let theme = Theme::new(name);
            for row in document.array("contrast") {
                let (role, surface) = (row.str("role"), row.str("surface"));
                let minimum = match row.get("minimum") {
                    Some(Json::Number(found)) => *found,
                    _ => 4.5,
                };
                let background = match (role.as_str(), surface.as_str()) {
                    ("accent-pair", "role") => theme.role(Role::Accent),
                    ("active-pair", "role") => theme.role(Role::ActiveBase),
                    ("hover-pair", "role") => theme.role(Role::HoverInteractive),
                    _ => theme.surface(surface_of(&surface)),
                };
                let foreground = if role == "hover-pair" { theme.role(Role::Foreground) } else { theme.role(role_of(&role)) };
                pairs.push((format!("{appearance}-{}", row.str("id")), foreground, background, minimum));
            }
        }
        let (raw, projection) = pair_rows(&pairs);
        with_raw(&raw, projection)
    }

    pub fn glyph_cells(_: &Context<'_>) -> Result<Outcome, String> {
        let sets = [("unicode", GlyphSet::Unicode), ("ascii", GlyphSet::Ascii)];
        let mut found: Vec<(String, &'static str)> = Vec::new();
        for (set_name, set) in sets {
            for (status, value) in STATUSES {
                for tick in 0..8u64 {
                    found.push((format!("{set_name}-status-{status}-{tick}"), value.glyph(set, tick)));
                }
            }
            for (name, glyph) in GLYPHS {
                found.push((format!("{set_name}-symbol-{name}"), set.glyph(glyph)));
            }
        }
        let raw = list(found.iter().map(|(id, glyph)| record(vec![("id", text(id)), ("glyph", text(glyph))])).collect());
        let projection = list(
            found
                .iter()
                .map(|(id, glyph)| record(vec![("id", text(id)), ("glyph", text(glyph)), ("cells", number(display_width(glyph))), ("printable", Json::Bool(glyph.chars().all(|scalar| (' '..='~').contains(&scalar))))]))
                .collect(),
        );
        with_raw(&raw, projection)
    }

    pub fn running_spinner(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let still = document.get("spinner").map(|spinner| spinner.str("still")).unwrap_or_default();
        let frames = |set: GlyphSet| list((0..8u64).map(|tick| text(Status::Running.glyph(set, tick))).collect());
        let held = list((0..8u64).map(|tick| text(if still == "success" { Status::Success.glyph(GlyphSet::Unicode, tick) } else { "" })).collect());
        let projection = record(vec![("unicode", frames(GlyphSet::Unicode)), ("ascii", frames(GlyphSet::Ascii)), ("still", held)]);
        with_raw(&projection, projection.clone())
    }

    pub fn status_table(_: &Context<'_>) -> Result<Outcome, String> {
        let rows = STATUSES.iter().filter(|(name, _)| *name != "running").map(|(name, status)| record(vec![("status", text(name)), ("role", text(role_name(status.role()))), ("glyph", text(status.glyph(GlyphSet::Unicode, 0)))])).collect::<Vec<_>>();
        let running = record(vec![("status", text("running")), ("role", text(role_name(Status::Running.role()))), ("glyph", text(Status::Running.glyph(GlyphSet::Unicode, 0)))]);
        let projection = list(rows.into_iter().chain(std::iter::once(running)).collect());
        with_raw(&projection, projection.clone())
    }

    pub fn appearance_switch(_: &Context<'_>) -> Result<Outcome, String> {
        let mut theme = Theme::new(AppearanceName::Dark);
        theme.set_glyphs(GlyphSet::Ascii);
        theme.set_appearance(AppearanceName::Light);
        let projection = record(vec![
            ("glyphs", text(if theme.glyphs == GlyphSet::Ascii { "ascii" } else { "unicode" })),
            ("appearance", text(if theme.appearance == AppearanceName::Light { "light" } else { "dark" })),
            ("ellipsis", text(theme.glyphs.ellipsis())),
        ]);
        with_raw(&projection, projection.clone())
    }
}

/// 🧪️ Subject role only — the oracle is colord and string-width in `🟦️.ts`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("status-contrast", subject::status_contrast)
        .subject("status-roles-distinct", subject::status_roles_distinct)
        .subject("reference-contrast", subject::reference_contrast)
        .subject("text-contrast", subject::text_contrast)
        .subject("glyph-cells", subject::glyph_cells)
        .subject("running-spinner", subject::running_spinner)
        .subject("status-table", subject::status_table)
        .subject("appearance-switch", subject::appearance_switch);
    built
}
