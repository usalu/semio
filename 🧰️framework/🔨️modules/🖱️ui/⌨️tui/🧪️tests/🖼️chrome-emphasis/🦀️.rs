//! 🖼️ Subject adapter of the chrome emphasis case: the window chrome and the engine of the terminal ui answer every scenario through their public API and hand the chip geometry and the theme palette to the oracle as raw bytes.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py — the oracle adapter, which rasterizes the outlines with Pillow
//! @see https://pillow.readthedocs.io/en/stable/reference/ImageDraw.html

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use std::collections::{BTreeMap, BTreeSet};

    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_styling::appearance::AppearanceName;
    use semio_ui_tui_core::cell::{Cell, CellBuffer};
    use semio_ui_tui_core::docking::WindowStackCorner;
    use semio_ui_tui_core::event::{Event, MouseEvent, MouseKind};
    use semio_ui_tui_core::geometry::{Pos, Rect, Size};
    use semio_ui_tui_core::theme::{Rgb, Role, Surface, Theme};
    use semio_ui_tui_engine::Tui;
    use semio_ui_tui_frame::chrome::{shell, window_chip_layout, ChromeState, FooterState, NavbarState, TabKind, WindowHit, WindowStackTabState, WindowState};
    use semio_ui_tui_frame::layout::{create_default_layout, Axis, Constraint, Dimension};
    use semio_ui_tui_frame::scene::{Node, NodeContent, NodeId};
    use semio_ui_tui_widgets::widget::{TabsState, WidgetState};

    const FIXTURE: &str = "shared://🖼️chrome-emphasis/🔣️.json";
    const LINEAGE: &str = "shared://🖼️chrome-emphasis/🧵️lineage/🔣️.json";
    const CORNERS: [(&str, WindowStackCorner); 4] = [("top-left", WindowStackCorner::TopLeft), ("top-right", WindowStackCorner::TopRight), ("bottom-left", WindowStackCorner::BottomLeft), ("bottom-right", WindowStackCorner::BottomRight)];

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

    fn with_raw(raw: Json, projection: Json) -> Result<Outcome, String> {
        Ok(Outcome::with_raw(raw.to_string().into_bytes(), projection))
    }

    fn ensure(ok: bool, message: impl Into<String>) -> Result<(), String> {
        if ok {
            Ok(())
        } else {
            Err(message.into())
        }
    }

    fn corner_of(name: &str) -> Result<WindowStackCorner, String> {
        CORNERS.iter().find(|(known, _)| *known == name).map(|(_, corner)| *corner).ok_or_else(|| format!("unknown corner {name}"))
    }

    fn palette(theme: &Theme) -> Json {
        record(vec![
            ("normal", colour(theme.role(Role::BorderNormal))),
            ("active", colour(theme.role(Role::ActiveBase))),
            ("emphasized", colour(theme.role(Role::BorderEmphasized))),
            ("hover", colour(theme.role(Role::HoverInteractive))),
            ("pane", colour(theme.surface(Surface::Pane))),
            ("foreground", colour(theme.role(Role::Foreground))),
            ("muted", colour(theme.role(Role::MutedForeground))),
        ])
    }

    fn border_role(theme: &Theme, found: Rgb) -> &'static str {
        if found == theme.role(Role::BorderEmphasized) {
            "emphasized"
        } else if found == theme.role(Role::ActiveBase) {
            "active"
        } else if found == theme.role(Role::BorderNormal) {
            "normal"
        } else {
            "other"
        }
    }

    fn painted(state: WindowState, width: u16, height: u16, theme: &Theme) -> CellBuffer {
        let rect = Rect::new(0, 0, width, height);
        let mut buffer = CellBuffer::new(Size { width, height }, Cell::blank([0, 0, 0], theme.surface(Surface::Base)));
        ChromeState::Window(Box::new(state)).paint(theme, rect, &mut buffer);
        buffer
    }

    fn chips(state: &WindowState, rect: Rect) -> Vec<(usize, u16, u16)> {
        window_chip_layout(state, rect).groups.iter().flat_map(|group| &group.tabs).filter(|tab| tab.kind == TabKind::Tab).map(|tab| (tab.index, tab.x, tab.interior_width)).collect()
    }

    fn chip_rows(tabs: &[(usize, u16, u16)]) -> Json {
        list(tabs.iter().map(|(index, x, interior)| record(vec![("index", number(*index as f64)), ("x", number(*x)), ("interior", number(*interior))])).collect())
    }

    pub fn active_chip_outline(ctx: &Context<'_>) -> Result<Outcome, String> {
        let corner_name = ctx.row()?.to_string();
        let corner = corner_of(&corner_name)?;
        let document = ctx.input_json(FIXTURE)?;
        let size = document.array("size");
        let (width, height) = (int(size.first()) as u16, int(size.get(1)) as u16);
        let labels: Vec<String> = document.array("labels").iter().map(string).collect();
        let theme = Theme::new(AppearanceName::Dark);
        let (outer_y, text_y) = if corner.is_top() { (0, 1) } else { (height - 1, height - 2) };
        let mut raw = Vec::new();
        let mut projection = Vec::new();
        for focused in [false, true] {
            for (case_index, case) in document.array("cases").iter().enumerate() {
                let active = int(case.get("active"));
                let hover = optional(case.get("hover"));
                let mut state = WindowState::new("host").with_stack_tab_states(labels.iter().map(|label| WindowStackTabState::new(label.as_str(), corner)).collect(), active);
                state.focused = focused;
                state.hover = hover.map(WindowHit::Tab);
                let rect = Rect::new(0, 0, width, height);
                let tabs = chips(&state, rect);
                let buffer = painted(state, width, height, &theme);
                let mut outline = BTreeSet::new();
                let mut interior = BTreeMap::new();
                for (_, x, inside) in &tabs {
                    for at in *x..*x + *inside + 2 {
                        outline.insert((outer_y, at));
                    }
                    for wall in [*x, *x + *inside + 1] {
                        outline.insert((text_y, wall));
                    }
                    for at in *x + 1..*x + *inside + 1 {
                        let cell = buffer.get(at, text_y).ok_or("interior cell")?;
                        interior.insert(at, (cell.fg, cell.bg));
                    }
                }
                let cells = outline.iter().map(|(y, x)| buffer.get(*x, *y).map(|cell| list(vec![number(*x), number(*y), colour(cell.fg)])).ok_or_else(|| format!("outline cell {x},{y}"))).collect::<Result<Vec<_>, _>>()?;
                let inside = interior.iter().map(|(x, (fg, bg))| list(vec![number(*x), colour(*fg), colour(*bg)])).collect();
                raw.push(record(vec![
                    ("focused", Json::Bool(focused)),
                    ("case", number(case_index as f64)),
                    ("width", number(width)),
                    ("height", number(height)),
                    ("outerY", number(outer_y)),
                    ("textY", number(text_y)),
                    ("tabs", chip_rows(&tabs)),
                    ("palette", palette(&theme)),
                ]));
                projection.push(record(vec![("focused", Json::Bool(focused)), ("case", number(case_index as f64)), ("outline", list(cells)), ("interior", list(inside))]));
            }
        }
        with_raw(list(raw), list(projection))
    }

    fn wall_roles(buffer: &CellBuffer, theme: &Theme, y: u16, tabs: &[(usize, u16, u16)]) -> Result<Json, String> {
        let role_at = |x: u16| buffer.get(x, y).map(|cell| text(border_role(theme, cell.fg))).ok_or_else(|| format!("wall cell {x},{y}"));
        let rows = tabs.iter().map(|(_, x, interior)| Ok(list(vec![role_at(*x)?, role_at(*x + *interior + 1)?]))).collect::<Result<Vec<_>, String>>()?;
        Ok(list(rows))
    }

    pub fn compact_hover_walls(_: &Context<'_>) -> Result<Outcome, String> {
        let theme = Theme::new(AppearanceName::Dark);
        let mut raw = Vec::new();
        let mut projection = Vec::new();
        for active in 0..3usize {
            for hover in [None, Some(0usize), Some(1), Some(2)] {
                let mut state = WindowState::new("host").with_stack_tabs(vec!["first".into(), "second".into(), "third".into()], active);
                state.compact = true;
                state.hover = hover.map(WindowHit::Tab);
                let rect = Rect::new(0, 0, 64, 8);
                let layout = window_chip_layout(&state, rect);
                let tabs: Vec<(usize, u16, u16)> = layout.groups[0].tabs.iter().map(|tab| (tab.index, tab.x, tab.interior_width)).collect();
                let buffer = painted(state, 64, 8, &theme);
                let hover_json = hover.map(|index| number(index as f64)).unwrap_or(Json::Null);
                raw.push(record(vec![("active", number(active as f64)), ("hover", hover_json.clone()), ("tabs", chip_rows(&tabs))]));
                projection.push(record(vec![("active", number(active as f64)), ("hover", hover_json), ("walls", wall_roles(&buffer, &theme, 1, &tabs)?)]));
            }
        }
        with_raw(list(raw), list(projection))
    }

    pub fn shared_wall(_: &Context<'_>) -> Result<Outcome, String> {
        let theme = Theme::new(AppearanceName::Dark);
        let mut projection = Vec::new();
        for (name, corner) in CORNERS {
            for active in [0usize, 1] {
                let mut state = WindowState::new("host").with_stack_tab_states(vec![WindowStackTabState::new("first", corner), WindowStackTabState::new("second", corner)], active);
                state.hover = Some(WindowHit::Tab(1 - active));
                let rect = Rect::new(0, 0, 64, 12);
                let layout = window_chip_layout(&state, rect);
                let tabs = &layout.groups[0].tabs;
                let wall = tabs[0].x + tabs[0].interior_width + 1;
                let adjacent = wall == tabs[1].x;
                let buffer = painted(state, 64, 12, &theme);
                let (outer, middle) = if corner.is_top() { (0, 1) } else { (11, 10) };
                let cell = |y: u16| buffer.get(wall, y).ok_or_else(|| format!("wall cell {wall},{y}"));
                let (outer_cell, middle_cell) = (cell(outer)?, cell(middle)?);
                projection.push(record(vec![
                    ("corner", text(name)),
                    ("active", number(active as f64)),
                    ("adjacent", Json::Bool(adjacent)),
                    ("glyphs", list(vec![text(&outer_cell.ch.to_string()), text(&middle_cell.ch.to_string())])),
                    ("colours", list(vec![text(border_role(&theme, outer_cell.fg)), text(border_role(&theme, middle_cell.fg))])),
                ]));
            }
        }
        Ok(Outcome::projection(list(projection)))
    }

    struct Rig {
        tui: Tui,
        window: NodeId,
        navbar: NodeId,
        footer: NodeId,
        children: Vec<NodeId>,
    }

    fn rig() -> Rig {
        let mut tui = Tui::new(Size { width: 80, height: 24 }, Theme::new(AppearanceName::Dark));
        let layout = create_default_layout(&["window".into()], Axis::Horizontal, None, None);
        let mut built = shell(&mut tui.scene, NavbarState { left: vec![], center: vec![], right: vec![] }, FooterState { hints: vec![], status: String::new() }, &layout);
        let window = built.windows[0].1;
        let mut children = Vec::new();
        for parent in [window, window, built.navbar, built.footer] {
            let child = tui.scene.add(parent, Node::new(NodeContent::Widget(WidgetState::Tabs(TabsState::new(vec!["a".into(), "b".into()], 0)))));
            tui.scene.node_mut(child).set_constraint(Constraint { width: Dimension::Cells(8), height: Dimension::Cells(1), ..Default::default() });
            children.push(child);
        }
        built.remount(&mut tui.scene, &layout);
        tui.render_full();
        Rig { tui, window, navbar: built.navbar, footer: built.footer, children }
    }

    fn move_to(pos: Pos) -> Event {
        Event::Mouse(MouseEvent { kind: MouseKind::Move, pos, mods: 0, clicks: 1 })
    }

    impl Rig {
        fn border(&self, frame: NodeId) -> Pos {
            let rect = self.tui.scene.rect(frame);
            if frame == self.window {
                Pos { x: rect.x, y: rect.y + rect.height - 2 }
            } else if frame == self.navbar {
                Pos { x: rect.x + rect.width - 1, y: rect.y + rect.height - 1 }
            } else {
                Pos { x: rect.x + rect.width - 1, y: rect.y }
            }
        }

        fn role(&self, frame: NodeId) -> Json {
            let at = self.border(frame);
            let found = self.tui.frame().get(at.x, at.y).map(|cell| cell.fg).unwrap_or([0, 0, 0]);
            text(border_role(&self.tui.theme, found))
        }

        fn over_child(&mut self, index: usize) {
            let rect = self.tui.scene.rect(self.children[index]);
            self.tui.dispatch(&move_to(Pos { x: rect.x + 1, y: rect.y }));
        }

        fn over_body(&mut self) -> Rect {
            let rect = self.tui.scene.rect(self.window);
            self.tui.dispatch(&move_to(Pos { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 }));
            rect
        }

        fn row(&self, id: &str, frames: [Option<NodeId>; 3], stale: bool) -> Json {
            let role = |frame: Option<NodeId>| frame.map(|node| self.role(node)).unwrap_or(Json::Null);
            record(vec![("id", text(id)), ("window", role(frames[0])), ("navbar", role(frames[1])), ("footer", role(frames[2])), ("staleHover", Json::Bool(stale))])
        }
    }

    pub fn ancestor_lineage(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vectors = ctx.input_json(LINEAGE)?;
        ensure(!vectors.array("transitions").is_empty(), "the lineage vectors list no transition")?;
        let mut rig = rig();
        let mut rows = Vec::new();
        rig.tui.capture(Some(rig.children[3]));
        rig.over_child(0);
        ensure(rig.tui.hovered() == Some(rig.children[0]), "capture must not move the hover identity")?;
        rig.tui.capture(None);
        let all = [Some(rig.window), Some(rig.navbar), Some(rig.footer)];
        for (index, id) in ["descendant", "sibling", "navbar", "footer"].into_iter().enumerate() {
            rig.over_child(index);
            ensure(rig.tui.hovered() == Some(rig.children[index]), format!("{id}: hover is the nearest interactive node"))?;
            rig.tui.render();
            rows.push(rig.row(id, all, false));
            ensure(rig.tui.render().0.is_empty(), format!("{id}: a settled hover paints nothing"))?;
        }
        let window = Some(rig.window);
        let body = rig.over_body();
        rig.tui.render();
        rows.push(rig.row("empty-body", [window, None, None], false));
        rig.tui.dispatch(&Event::FocusLost);
        rig.tui.render();
        rows.push(rig.row("focus-lost", [window, None, None], false));
        rig.tui.dispatch(&Event::FocusGained);
        rig.over_child(0);
        rig.tui.render();
        rig.tui.scene.reparent(rig.children[0], rig.navbar);
        rig.tui.render();
        let stale = rig.tui.hovered() == Some(rig.children[0]);
        rows.push(rig.row("reparented", [window, None, None], stale));
        rig.over_child(1);
        rig.tui.render();
        rig.tui.scene.remove(rig.children[1]);
        rig.tui.render();
        let stale = rig.tui.hovered() == Some(rig.children[1]);
        rows.push(rig.row("removed", [window, None, None], stale));
        rig.tui.dispatch(&move_to(Pos { x: body.x + body.width / 2, y: body.y + body.height / 2 }));
        rig.tui.render();
        let overlay = rig.tui.open_menu(Pos { x: body.x + 4, y: body.y + 4 }, vec![]);
        rig.tui.render();
        rows.push(rig.row("overlay", [window, None, None], false));
        rig.tui.close_overlay(overlay);
        rig.tui.render();
        rows.push(rig.row("overlay-closed", [window, None, None], false));
        rig.tui.dispatch(&move_to(Pos { x: body.x + body.width / 2, y: body.y + body.height / 2 }));
        rig.tui.render();
        rig.tui.scene.node_mut(rig.window).set_visible(false);
        rig.tui.render();
        let stale = rig.tui.hovered() == Some(rig.window);
        rows.push(rig.row("hidden", [None, None, None], stale));
        Ok(Outcome::projection(list(rows)))
    }
}

/// 🧪️ Subject role only — the oracle is Pillow in `🐍️.py`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("active-chip-outline", subject::active_chip_outline)
        .subject("ancestor-lineage", subject::ancestor_lineage)
        .subject("compact-hover-walls", subject::compact_hover_walls)
        .subject("shared-wall", subject::shared_wall);
    built
}
