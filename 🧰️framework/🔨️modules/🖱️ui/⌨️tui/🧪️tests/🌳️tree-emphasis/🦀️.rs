//! 🌳️ Subject adapter of the tree emphasis case: the Tree element of the terminal ui answers every scenario through its public API and hands its palette and glyphs to the oracle as raw bytes.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py — the oracle adapter, which rasterizes the colour planes with Pillow
//! @see https://pillow.readthedocs.io/en/stable/reference/ImageDraw.html

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_styling::appearance::AppearanceName;
    use semio_ui_tui_core::cell::{attr, Cell, CellBuffer};
    use semio_ui_tui_core::event::{Key, KeyEvent};
    use semio_ui_tui_core::geometry::{Pos, Rect, Size};
    use semio_ui_tui_core::signal::WidgetSignal;
    use semio_ui_tui_core::theme::{Glyph, GlyphSet, Rgb, Role, Surface, Theme};
    use semio_ui_tui_widgets::tree::{paint_tree, tree_on_key, tree_set_hover, TreeItem, TreeState};

    const FIXTURE: &str = "shared://🌳️tree-emphasis/🔣️.json";
    const WIDTH: u16 = 20;
    const APPEARANCES: [(&str, AppearanceName); 2] = [("dark", AppearanceName::Dark), ("light", AppearanceName::Light)];
    const GLYPHS: [(&str, GlyphSet); 2] = [("unicode", GlyphSet::Unicode), ("ascii", GlyphSet::Ascii)];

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

    fn colour(value: Rgb) -> Json {
        list(value.iter().map(|channel| number(*channel)).collect())
    }

    fn int(value: Option<&Json>) -> usize {
        match value {
            Some(Json::Number(found)) => *found as usize,
            _ => 0,
        }
    }

    fn optional(value: Option<&Json>) -> Option<usize> {
        match value {
            Some(Json::Number(found)) => Some(*found as usize),
            _ => None,
        }
    }

    fn string(value: &Json) -> String {
        match value {
            Json::String(found) => found.clone(),
            _ => String::new(),
        }
    }

    fn index(value: Option<usize>) -> Json {
        value.map(|found| number(found as f64)).unwrap_or(Json::Null)
    }

    fn with_raw(raw: Json, projection: Json) -> Result<Outcome, String> {
        Ok(Outcome::with_raw(raw.to_string().into_bytes(), projection))
    }

    fn themed(appearance: AppearanceName, glyphs: GlyphSet) -> Theme {
        let mut theme = Theme::new(appearance);
        theme.set_glyphs(glyphs);
        theme
    }

    fn palette(theme: &Theme) -> Json {
        record(vec![
            ("foreground", colour(theme.role(Role::Foreground))),
            ("muted", colour(theme.role(Role::MutedForeground))),
            ("emphasized", colour(theme.role(Role::BorderEmphasized))),
            ("normal", colour(theme.role(Role::BorderNormal))),
            ("active", colour(theme.role(Role::ActiveForeground))),
            ("backgroundActive", colour(theme.role(Role::ActiveBase))),
            ("backgroundHover", colour(theme.role(Role::HoverInteractive))),
            ("backgroundWindow", colour(theme.surface(Surface::Window))),
        ])
    }

    fn glyph_of(theme: &Theme, glyph: Glyph) -> String {
        theme.glyphs.glyph(glyph).chars().next().map(String::from).unwrap_or_default()
    }

    fn glyphs(theme: &Theme) -> Json {
        record(vec![("collapsed", text(&glyph_of(theme, Glyph::Collapsed))), ("expanded", text(&glyph_of(theme, Glyph::Expanded))), ("track", text(&glyph_of(theme, Glyph::ScrollTrack)))])
    }

    fn tree_of(document: &Json) -> TreeState {
        TreeState::new(
            document
                .array("items")
                .iter()
                .enumerate()
                .map(|(id, item)| {
                    let pair = if let Json::Array(pair) = item { pair.clone() } else { Vec::new() };
                    TreeItem::new(id.to_string(), pair.first().map(string).unwrap_or_default(), int(pair.get(1)) as u16)
                })
                .collect(),
        )
    }

    fn blank(width: u16, height: u16) -> CellBuffer {
        CellBuffer::new(Size { width, height }, Cell::blank([0; 3], [0; 3]))
    }

    struct Painted {
        tree: TreeState,
        buffer: CellBuffer,
        height: u16,
    }

    fn paint_case(document: &Json, case: &Json, theme: &Theme) -> Painted {
        let mut tree = tree_of(document);
        tree.filterable = false;
        for item in case.array("expanded") {
            tree.set_expanded(int(Some(&item)), true);
        }
        tree.set_query(&case.str("query"));
        tree.select_item(int(case.get("selected")));
        let hover = optional(case.get("hover")).and_then(|item| tree.position_of(item));
        tree.view.set_hover(hover);
        let height = case.array("rows").len() as u16;
        let mut buffer = blank(WIDTH, height);
        paint_tree(&tree, theme, Rect::new(0, 0, WIDTH, height), &mut buffer, true);
        Painted { tree, buffer, height }
    }

    fn cell(buffer: &CellBuffer, x: u16, y: u16) -> Result<&Cell, String> {
        buffer.get(x, y).ok_or_else(|| format!("cell {x},{y} is outside the buffer"))
    }

    fn row_facts(painted: &Painted, y: u16) -> Result<(usize, u16), String> {
        let item = painted.tree.row_item(usize::from(y)).ok_or_else(|| format!("row {y} shows no item"))?;
        let depth = painted.tree.item(item).ok_or_else(|| format!("item {item} is unknown"))?.depth;
        Ok((item, depth * 2))
    }

    fn plane(painted: &Painted, pick: impl Fn(&Cell) -> Rgb) -> Result<Json, String> {
        let mut rows = Vec::new();
        for y in 0..painted.height {
            let mut row = Vec::new();
            for x in 0..WIDTH {
                row.push(colour(pick(cell(&painted.buffer, x, y)?)));
            }
            rows.push(list(row));
        }
        Ok(list(rows))
    }

    pub fn paint_tree_path(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let name = ctx.row()?.to_string();
        let case = document.array("cases").into_iter().find(|case| case.str("name") == name).ok_or_else(|| format!("case {name} is not in the fixture"))?;
        let mut raw = Vec::new();
        let mut projection = Vec::new();
        for (appearance, kind) in APPEARANCES {
            for (set_name, set) in GLYPHS {
                let theme = themed(kind, set);
                let painted = paint_case(&document, &case, &theme);
                let (mut items, mut markers, mut guides, mut bold) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
                for y in 0..painted.height {
                    let (item, indent) = row_facts(&painted, y)?;
                    items.push(number(item as f64));
                    markers.push(text(&cell(&painted.buffer, indent, y)?.ch.to_string()));
                    guides.push(list((0..indent).filter(|x| x % 2 == 0).map(|x| cell(&painted.buffer, x, y).map(|found| text(&found.ch.to_string()))).collect::<Result<Vec<_>, String>>()?));
                    bold.push(list(vec![Json::Bool(cell(&painted.buffer, indent, y)?.attrs & attr::BOLD != 0), Json::Bool(cell(&painted.buffer, indent + 2, y)?.attrs & attr::BOLD != 0)]));
                }
                raw.push(record(vec![("appearance", text(appearance)), ("glyphs", text(set_name)), ("palette", palette(&theme)), ("glyphSet", glyphs(&theme))]));
                projection.push(record(vec![
                    ("appearance", text(appearance)),
                    ("glyphs", text(set_name)),
                    ("items", list(items)),
                    ("markers", list(markers)),
                    ("guides", list(guides)),
                    ("bold", list(bold)),
                    ("fg", plane(&painted, |found| found.fg)?),
                    ("bg", plane(&painted, |found| found.bg)?),
                ]));
            }
        }
        with_raw(list(raw), list(projection))
    }

    pub fn expanded_folder_hover(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let case = document.array("cases").into_iter().find(|case| case.str("name") == "expanded-folder").ok_or("case expanded-folder is not in the fixture")?;
        let mut raw = Vec::new();
        let mut projection = Vec::new();
        for (appearance, kind) in APPEARANCES {
            let theme = themed(kind, GlyphSet::Unicode);
            let painted = paint_case(&document, &case, &theme);
            let mut rows = Vec::new();
            for y in 0..painted.height {
                let (item, indent) = row_facts(&painted, y)?;
                let guides = (0..indent).filter(|x| x % 2 == 0).map(|x| cell(&painted.buffer, x, y).map(|found| colour(found.fg))).collect::<Result<Vec<_>, String>>()?;
                rows.push(record(vec![
                    ("item", number(item as f64)),
                    ("label", colour(cell(&painted.buffer, indent + 2, y)?.fg)),
                    ("marker", colour(cell(&painted.buffer, indent, y)?.fg)),
                    ("guides", list(guides)),
                    ("background", colour(cell(&painted.buffer, indent + 2, y)?.bg)),
                ]));
            }
            raw.push(record(vec![("appearance", text(appearance)), ("palette", palette(&theme))]));
            projection.push(record(vec![("appearance", text(appearance)), ("rows", list(rows))]));
        }
        with_raw(list(raw), list(projection))
    }

    pub fn bold_when_colors_equal(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let mut projection = Vec::new();
        for (appearance, kind) in APPEARANCES {
            let theme = Theme::new(kind);
            for (selected, focused) in [(1usize, true), (1, false), (6, true), (6, false)] {
                let mut tree = tree_of(&document);
                tree.filterable = false;
                tree.expand_to_depth(3);
                tree.select_item(selected);
                let hover = tree.position_of(2);
                tree.view.set_hover(hover);
                let mut buffer = blank(WIDTH, 8);
                paint_tree(&tree, &theme, Rect::new(0, 0, WIDTH, 8), &mut buffer, focused);
                let mut rows = Vec::new();
                for item in 0..tree.len() {
                    let indent = tree.item(item).ok_or_else(|| format!("item {item} is unknown"))?.depth * 2;
                    let y = item as u16;
                    rows.push(list(vec![Json::Bool(cell(&buffer, indent, y)?.attrs == attr::BOLD), Json::Bool(cell(&buffer, indent + 2, y)?.attrs == attr::BOLD)]));
                }
                projection.push(record(vec![("appearance", text(appearance)), ("selected", number(selected as f64)), ("focused", Json::Bool(focused)), ("bold", list(rows))]));
            }
        }
        Ok(Outcome::projection(list(projection)))
    }

    fn pointer_step(changed: bool, tree: &TreeState) -> Vec<(&'static str, Json)> {
        vec![("changed", Json::Bool(changed)), ("hover", index(tree.view.hover()))]
    }

    pub fn rebuild_hover(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let theme = Theme::new(AppearanceName::Dark);
        let mut tree = tree_of(&document);
        tree.expand_to_depth(3);
        let hover = tree.position_of(2);
        tree.view.set_hover(hover);
        tree.set_expanded(1, false);
        let after_collapse = tree.view.hover();
        let hover = tree.position_of(4);
        tree.view.set_hover(hover);
        tree.set_query("OtherLeaf");
        let after_filter = tree.view.hover();

        let mut tree = tree_of(&document);
        tree.expand_to_depth(3);
        let rect = Rect::new(0, 0, WIDTH, 9);
        let mut buffer = blank(WIDTH, 9);
        paint_tree(&tree, &theme, rect, &mut buffer, true);
        let changed = tree_set_hover(&mut tree, rect, Some(Pos { x: 6, y: 3 }));
        let first = pointer_step(changed, &tree);
        let changed = tree_set_hover(&mut tree, rect, Some(Pos { x: 6, y: 8 }));
        paint_tree(&tree, &theme, rect, &mut buffer, true);
        let second = vec![
            ("changed", Json::Bool(changed)),
            ("labelForeground", Json::Bool(cell(&buffer, 4, 2)?.fg == theme.role(Role::Foreground))),
            ("guideEmphasized", Json::Bool(cell(&buffer, 2, 7)?.fg == theme.role(Role::BorderEmphasized))),
        ];
        let changed = tree_set_hover(&mut tree, rect, Some(Pos { x: 0, y: 0 }));
        let gutter = pointer_step(changed, &tree);
        tree.set_expanded(0, false);
        let changed = tree_set_hover(&mut tree, rect, Some(Pos { x: 6, y: 8 }));
        let collapsed = pointer_step(changed, &tree);
        let short = Rect::new(0, 0, WIDTH, 2);
        paint_tree(&tree, &theme, short, &mut buffer, true);
        tree.view.set_hover(Some(0));
        let changed = tree_set_hover(&mut tree, short, Some(Pos { x: 19, y: 1 }));
        let scrollbar = pointer_step(changed, &tree);
        Ok(Outcome::projection(record(vec![
            ("rebuild", record(vec![("afterCollapse", index(after_collapse)), ("afterFilter", index(after_filter))])),
            ("pointer", record(vec![("first", record(first)), ("second", record(second)), ("gutter", record(gutter)), ("collapsed", record(collapsed)), ("scrollbar", record(scrollbar))])),
        ])))
    }

    fn key_signal(tree: &mut TreeState, key: Key) -> Json {
        match tree_on_key(tree, &KeyEvent { key, mods: 0 }) {
            Some(WidgetSignal::SelectionChanged(item)) => text(&format!("selection-changed:{item}")),
            Some(_) => text("other"),
            None => text("none"),
        }
    }

    pub fn clip_nested_tree(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let mut tree = tree_of(&document);
        tree.filterable = false;
        tree.expand_to_depth(3);
        tree.select_item(2);
        let hover = tree.position_of(2);
        tree.view.set_hover(hover);
        let theme = Theme::new(AppearanceName::Dark);
        let sentinel = Cell::blank([11, 22, 33], [44, 55, 66]);
        let mut buffer = CellBuffer::new(Size { width: 8, height: 5 }, sentinel);
        let rect = Rect::new(2, 1, 3, 2);
        paint_tree(&tree, &theme, rect, &mut buffer, false);
        let top = tree.view.top();
        let guide = cell(&buffer, 2, 2)?.fg == theme.role(Role::BorderEmphasized);
        let mut outside = true;
        for y in 0..buffer.size.height {
            for x in 0..buffer.size.width {
                if !rect.contains(Pos { x, y }) && *cell(&buffer, x, y)? != sentinel {
                    outside = false;
                }
            }
        }
        let mut wide = CellBuffer::new(Size { width: 20, height: 8 }, sentinel);
        paint_tree(&tree, &theme, Rect::new(0, 0, 20, 8), &mut wide, false);
        let label = cell(&wide, 6, 2)?;
        let label_facts = record(vec![
            ("foreground", Json::Bool(label.fg == theme.role(Role::Foreground))),
            ("window", Json::Bool(label.bg == theme.surface(Surface::Window))),
            ("bold", Json::Bool(label.attrs == attr::BOLD)),
        ]);
        let keys = list(vec![key_signal(&mut tree, Key::Left), key_signal(&mut tree, Key::Right)]);
        Ok(Outcome::projection(record(vec![
            ("clip", record(vec![("top", number(top as f64)), ("guideEmphasized", Json::Bool(guide)), ("outsideUntouched", Json::Bool(outside)), ("label", label_facts), ("keys", keys)])),
        ])))
    }
}

/// 🧪️ Subject role only — the oracle is Pillow in `🐍️.py`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("paint-tree-path", subject::paint_tree_path)
        .subject("expanded-folder-hover", subject::expanded_folder_hover)
        .subject("bold-when-colors-equal", subject::bold_when_colors_equal)
        .subject("rebuild-hover", subject::rebuild_hover)
        .subject("clip-nested-tree", subject::clip_nested_tree);
    built
}
