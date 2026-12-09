//! 🖼️ Subject adapter of the window contour case: the chrome of `semio-ui-tui-frame` paints every declared window into a cell buffer and reports the glyphs, colour roles, surfaces and chip geometry it painted.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py — the oracle adapter, which derives the same projection from the declared geometry with networkx
//! @see ../🧫️fixtures/🖼️window-contour/🔣️.json

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_styling::appearance::AppearanceName;
    use semio_ui_tui_core::cell::{Cell, CellBuffer};
    use semio_ui_tui_core::docking::WindowStackCorner;
    use semio_ui_tui_core::geometry::{Rect, Size};
    use semio_ui_tui_core::theme::{Role, Surface, Theme};
    use semio_ui_tui_frame::chrome::{window_chip_layout, ChromeMode, ChromeState, TabKind, WindowStackTabState, WindowState};
    use std::collections::{BTreeMap, BTreeSet, VecDeque};

    const FIXTURE: &str = "shared://🖼️window-contour/🔣️.json";
    const APPEARANCES: [(&str, AppearanceName); 2] = [("dark", AppearanceName::Dark), ("light", AppearanceName::Light)];
    const ROLES: [(&str, Role); 3] = [("emphasized", Role::BorderEmphasized), ("active", Role::ActiveBase), ("normal", Role::BorderNormal)];
    const UP: u8 = 1;
    const RIGHT: u8 = 2;
    const DOWN: u8 = 4;
    const LEFT: u8 = 8;
    static NULL: Json = Json::Null;

    type Point = (u16, u16);

    struct Observed {
        mode: &'static str,
        painted: bool,
        rows: Vec<String>,
        components: usize,
        chips_inside: bool,
        geometry: Vec<(u16, String, u16)>,
        roles: Vec<String>,
        surfaces: Vec<String>,
    }

    fn text(value: &str) -> Json {
        Json::String(value.to_string())
    }

    fn number(value: f64) -> Json {
        Json::Number(value)
    }

    fn list(items: Vec<Json>) -> Json {
        Json::Array(items)
    }

    fn strings(items: &[String]) -> Json {
        list(items.iter().map(|item| text(item)).collect())
    }

    fn record(members: Vec<(&str, Json)>) -> Json {
        Json::Object(members.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
    }

    fn member<'a>(value: &'a Json, key: &str) -> &'a Json {
        value.get(key).unwrap_or(&NULL)
    }

    fn items(value: &Json) -> &[Json] {
        match value {
            Json::Array(found) => found,
            _ => &[],
        }
    }

    fn word<'a>(value: &'a Json, key: &str) -> &'a str {
        match member(value, key) {
            Json::String(found) => found,
            _ => "",
        }
    }

    fn whole(value: &Json, key: &str) -> u16 {
        match member(value, key) {
            Json::Number(found) => *found as u16,
            _ => 0,
        }
    }

    fn flag(value: &Json, key: &str) -> bool {
        matches!(member(value, key), Json::Bool(true))
    }

    fn corner(name: &str) -> WindowStackCorner {
        match name {
            "top-right" => WindowStackCorner::TopRight,
            "bottom-left" => WindowStackCorner::BottomLeft,
            "bottom-right" => WindowStackCorner::BottomRight,
            _ => WindowStackCorner::TopLeft,
        }
    }

    fn mask(ch: char) -> u8 {
        match ch {
            '─' | '━' => LEFT | RIGHT,
            '│' | '┃' => UP | DOWN,
            '┌' | '┏' => RIGHT | DOWN,
            '┐' | '┓' => LEFT | DOWN,
            '└' | '┗' => RIGHT | UP,
            '┘' | '┛' => LEFT | UP,
            '├' | '┣' => UP | DOWN | RIGHT,
            '┤' | '┫' => UP | DOWN | LEFT,
            '┬' | '┳' => LEFT | RIGHT | DOWN,
            '┴' | '┻' => LEFT | RIGHT | UP,
            '┼' | '╋' => UP | RIGHT | DOWN | LEFT,
            _ => 0,
        }
    }

    fn glyph(directions: u8) -> char {
        match directions {
            0 => '·',
            m if m == UP | DOWN => '│',
            m if m == LEFT | RIGHT => '─',
            m if m == RIGHT | DOWN => '┌',
            m if m == LEFT | DOWN => '┐',
            m if m == RIGHT | UP => '└',
            m if m == LEFT | UP => '┘',
            m if m == UP | DOWN | RIGHT => '├',
            m if m == UP | DOWN | LEFT => '┤',
            m if m == LEFT | RIGHT | DOWN => '┬',
            m if m == LEFT | RIGHT | UP => '┴',
            15 => '┼',
            _ => '?',
        }
    }

    fn is_top(mode: &str, tab: &Json) -> bool {
        mode == "compact" || word(tab, "corner").starts_with("top")
    }

    fn components(graph: &BTreeMap<Point, u8>) -> usize {
        let mut seen: BTreeSet<Point> = BTreeSet::new();
        let mut found = 0;
        for &start in graph.keys() {
            if !seen.insert(start) {
                continue;
            }
            found += 1;
            let mut queue = VecDeque::from([start]);
            while let Some((x, y)) = queue.pop_front() {
                for (bit, dx, dy, reciprocal) in [(UP, 0, -1, DOWN), (RIGHT, 1, 0, LEFT), (DOWN, 0, 1, UP), (LEFT, -1, 0, RIGHT)] {
                    if graph[&(x, y)] & bit == 0 {
                        continue;
                    }
                    let neighbor = ((i32::from(x) + dx) as u16, (i32::from(y) + dy) as u16);
                    if graph.get(&neighbor).is_some_and(|directions| directions & reciprocal != 0) && seen.insert(neighbor) {
                        queue.push_back(neighbor);
                    }
                }
            }
        }
        found
    }

    fn observe(case: &Json, appearance: AppearanceName) -> Observed {
        let theme = Theme::new(appearance);
        let name = word(case, "name");
        let (size, tabs) = (items(member(case, "size")), items(member(case, "tabs")));
        let (columns, height) = (match &size[0] { Json::Number(found) => *found as u16, _ => 0 }, match &size[1] { Json::Number(found) => *found as u16, _ => 0 });
        let mode = word(case, "mode");
        let rendered = match member(case, "rendered") {
            Json::Array(found) => found.as_slice(),
            _ => tabs,
        };
        let mut state = WindowState::new("host").with_stack_tab_states(tabs.iter().map(|tab| WindowStackTabState::new(word(tab, "label"), corner(word(tab, "corner")))).collect(), whole(case, "active") as usize);
        state.focused = flag(case, "focused");
        state.closable = false;
        state.maximizable = false;
        state.compact = name == "explicit-compact";
        let rect = Rect::new(0, 0, columns, height);
        let layout = window_chip_layout(&state, rect);
        let layout_mode = match layout.mode {
            ChromeMode::Full => "full",
            ChromeMode::Compact => "compact",
            _ => "flat",
        };
        let mut geometry = Vec::new();
        let mut chips_inside = true;
        if layout_mode != "flat" {
            for group in &layout.groups {
                for tab in &group.tabs {
                    let label = match tab.kind {
                        TabKind::Tab => format!("tab:{}", tab.index),
                        TabKind::OverflowPrev(_) => "prev".to_string(),
                        TabKind::OverflowNext(_) => "next".to_string(),
                        _ => "other".to_string(),
                    };
                    geometry.push((tab.x, label, tab.interior_width + 2));
                    let chip = layout.chip_rect(group.corner, tab, rect);
                    chips_inside &= chip.x + chip.width <= columns && chip.y > 0 && chip.y + 1 < height;
                }
            }
        }
        geometry.sort();
        let sentinel = Cell { ch: '.', fg: [1, 2, 3], bg: [4, 5, 6], attrs: 0, width: 1 };
        let mut actual = CellBuffer::new(Size { width: columns, height }, sentinel);
        ChromeState::Window(Box::new(state)).paint_emphasized(&theme, rect, &mut actual, flag(case, "emphasized"));
        let drawn = mode != "flat";
        let mut captions: BTreeSet<Point> = BTreeSet::new();
        let mut covered: BTreeSet<Point> = BTreeSet::new();
        let mut walls: BTreeSet<Point> = BTreeSet::new();
        let mut chip_rows: BTreeSet<u16> = BTreeSet::new();
        for tab in rendered.iter().filter(|_| drawn) {
            let (x, end) = (whole(tab, "x"), whole(tab, "x") + whole(tab, "width") - 1);
            let row = if is_top(mode, tab) { 1 } else { height - 2 };
            chip_rows.insert(row);
            captions.extend((x + 1..end).map(|column| (column, row)));
            covered.extend((x..=end).map(|column| (column, row)));
            walls.extend([(x, row), (end, row)]);
        }
        let mut painted = true;
        let mut rows = Vec::new();
        let mut graph: BTreeMap<Point, u8> = BTreeMap::new();
        for y in 0..height {
            let mut row = String::new();
            for x in 0..columns {
                let cell = actual.get(x, y).copied().unwrap_or(sentinel);
                painted &= cell != sentinel;
                if captions.contains(&(x, y)) {
                    row.push('?');
                    continue;
                }
                let directions = mask(cell.ch);
                if directions != 0 {
                    graph.insert((x, y), directions);
                }
                row.push(glyph(directions));
            }
            rows.push(row);
        }
        let mut roles = Vec::new();
        let mut cells: Vec<Point> = graph.keys().copied().collect();
        cells.sort_by_key(|&(x, y)| (y, x));
        for (x, y) in cells {
            let fg = actual.get(x, y).map_or([0, 0, 0], |cell| cell.fg);
            roles.push(format!("{x},{y}:{}", ROLES.iter().find(|(_, role)| theme.role(*role) == fg).map_or("unknown", |(label, _)| *label)));
        }
        let mut surfaces = Vec::new();
        for &y in &chip_rows {
            for x in 1..columns.saturating_sub(1) {
                if y == 0 || y + 1 >= height || walls.contains(&(x, y)) {
                    continue;
                }
                let cell = actual.get(x, y).copied().unwrap_or(sentinel);
                let found = if covered.contains(&(x, y)) {
                    if cell.bg == theme.surface(Surface::Pane) { "pane" } else { "other" }
                } else if cell.ch == ' ' && cell.bg == theme.surface(Surface::Window) {
                    "content"
                } else {
                    "other"
                };
                surfaces.push(format!("{x},{y}:{found}"));
            }
        }
        Observed { mode: layout_mode, painted, rows, components: components(&graph), chips_inside, geometry, roles, surfaces }
    }

    fn project(ctx: &Context<'_>, describe: &dyn Fn(&Observed) -> Vec<(&'static str, Json)>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let mut projection = Vec::new();
        for (appearance, name) in APPEARANCES {
            for case in items(member(&document, "cases")) {
                let observed = observe(case, name);
                let mut members = vec![("name", text(word(case, "name"))), ("appearance", text(appearance))];
                members.extend(describe(&observed));
                projection.push(record(members));
            }
        }
        Ok(Outcome::projection(list(projection)))
    }

    pub fn box_outline(ctx: &Context<'_>) -> Result<Outcome, String> {
        project(ctx, &|observed| {
            let column = |index: usize| observed.rows.iter().map(|row| row.chars().nth(index).unwrap_or(' ')).collect::<String>();
            let last = observed.rows.first().map_or(0, |row| row.chars().count().saturating_sub(1));
            let edges = vec![observed.rows.first().cloned().unwrap_or_default(), observed.rows.last().cloned().unwrap_or_default(), column(0), column(last)];
            vec![("painted", Json::Bool(observed.painted)), ("edges", strings(&edges))]
        })
    }

    pub fn chips_inside(ctx: &Context<'_>) -> Result<Outcome, String> {
        project(ctx, &|observed| {
            let geometry = observed.geometry.iter().map(|(x, label, width)| record(vec![("label", text(label)), ("x", number(f64::from(*x))), ("width", number(f64::from(*width)))])).collect();
            vec![("mode", text(observed.mode)), ("geometry", list(geometry)), ("inside", Json::Bool(observed.chips_inside)), ("roles", strings(&observed.roles))]
        })
    }

    pub fn chip_row_surfaces(ctx: &Context<'_>) -> Result<Outcome, String> {
        project(ctx, &|observed| vec![("surfaces", strings(&observed.surfaces))])
    }

    pub fn junctions(ctx: &Context<'_>) -> Result<Outcome, String> {
        project(ctx, &|observed| vec![("rows", strings(&observed.rows)), ("components", number(observed.components as f64))])
    }
}

/// 🧪️ Subject role only — the oracle is networkx in `🐍️.py`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("box-outline", subject::box_outline)
        .subject("chips-inside", subject::chips_inside)
        .subject("chip-row-surfaces", subject::chip_row_surfaces)
        .subject("junctions", subject::junctions);
    built
}
