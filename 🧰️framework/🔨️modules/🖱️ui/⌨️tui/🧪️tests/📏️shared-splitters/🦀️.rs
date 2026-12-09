//! 📏️ Subject adapter of the shared splitters case: the window layout, the mounted scene and the engine of the terminal ui answer every scenario through their public API.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py — the oracle adapter, which splits the extents with numpy
//! @see https://numpy.org/doc/stable/reference/generated/numpy.array_split.html

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_styling::appearance::AppearanceName;
    use semio_ui_tui_core::event::{Event, Key, KeyEvent, MouseButton, MouseEvent, MouseKind};
    use semio_ui_tui_core::geometry::{Pos, Rect, Size};
    use semio_ui_tui_core::signal::WidgetSignal;
    use semio_ui_tui_core::theme::{Role, Theme};
    use semio_ui_tui_engine::Tui;
    use semio_ui_tui_frame::chrome::{mount_window_layout, shell, ChromeState, FooterState, NavbarState, Shell, WindowState};
    use semio_ui_tui_frame::layout::{activate_stack_tab, create_default_layout, push_window_to_stack, resize_split, solve, solve_window_layout, window_node, Axis, Constraint, Direction, WindowLayout};
    use semio_ui_tui_frame::scene::{Node, NodeContent, NodeId, Scene};
    use semio_ui_tui_widgets::widget::{ListState, WidgetState};

    const FIXTURE: &str = "shared://📏️shared-splitters/🔣️.json";
    const VECTORS: &str = "shared://📏️shared-splitters/🧵️vectors/🔣️.json";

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

    fn int(value: Option<&Json>) -> usize {
        match value {
            Some(Json::Number(found)) => *found as usize,
            _ => 0,
        }
    }

    fn mouse(kind: MouseKind, x: u16, y: u16) -> Event {
        Event::Mouse(MouseEvent { kind, pos: Pos { x, y }, mods: 0, clicks: 1 })
    }

    fn arrow(key: Key) -> Event {
        Event::Key(KeyEvent { key, mods: 0 })
    }

    fn two_stacks() -> (Tui, Shell, WindowLayout, Vec<NodeId>) {
        let mut tui = Tui::new(Size { width: 80, height: 40 }, Theme::new(AppearanceName::Dark));
        let mut layout = create_default_layout(&["w1".into(), "w2".into()], Axis::Horizontal, None, Some(&["alpha".into(), "delta".into()]));
        for (id, title) in [("w3", "beta"), ("w4", "gamma")] {
            push_window_to_stack(&mut layout, "w1", window_node(id.into(), Some(title.into()), None));
        }
        activate_stack_tab(&mut layout, "w1");
        let mut built = shell(&mut tui.scene, NavbarState { left: vec![], center: vec![], right: vec![] }, FooterState { hints: vec![], status: String::new() }, &layout);
        let canvas = built.canvas;
        for id in ["w3", "w4"] {
            let node = tui.scene.add(canvas, Node::new(NodeContent::Chrome(ChromeState::Window(Box::new(WindowState::new(id))))));
            built.windows.push((id.into(), node));
        }
        built.remount(&mut tui.scene, &layout);
        tui.render_full();
        let windows = built.windows.iter().map(|(_, node)| *node).collect();
        (tui, built, layout, windows)
    }

    fn axis_of(tui: &Tui, windows: &[NodeId]) -> Result<NodeId, String> {
        tui.scene.node(windows[0]).parent().and_then(|parent| tui.scene.node(parent).parent()).ok_or_else(|| "the stack has no axis".to_string())
    }

    fn drag_delta(signals: &[(NodeId, WidgetSignal)], axis: NodeId) -> Json {
        match signals {
            [(node, WidgetSignal::SplitterDragged { path, delta })] if *node == axis => record(vec![("path", list(path.iter().map(|step| number(*step as f64)).collect())), ("delta", number(*delta))]),
            _ => Json::Null,
        }
    }

    pub fn shared_edge_geometry(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let mut projection = Vec::new();
        for case in document.array("cases") {
            let row = case.str("axis") == "row";
            let axis = if row { Axis::Horizontal } else { Axis::Vertical };
            let extent = int(case.get("extent")) as u16;
            let count = int(case.get("count"));
            let ids: Vec<String> = (0..count).map(|index| index.to_string()).collect();
            let layout = create_default_layout(&ids, axis, None, None);
            let area = if row { Rect::new(0, 0, extent, 8) } else { Rect::new(0, 0, 8, extent) };
            let measures = solve_window_layout(&layout, area);
            let mut scene = Scene::new();
            let root = scene.root();
            scene.node_mut(root).set_constraint(Constraint { direction: Direction::Stack, ..Default::default() });
            let canvas = scene.add(root, Node::new(NodeContent::Box));
            let windows: Vec<_> = ids.iter().map(|id| (id.clone(), scene.add(canvas, Node::new(NodeContent::Chrome(ChromeState::Window(Box::new(WindowState::new(id)))))))).collect();
            mount_window_layout(&mut scene, canvas, &layout, &windows, &mut None);
            solve(&mut scene, area);
            let mut starts = Vec::new();
            let mut sizes = Vec::new();
            let mut mounted = measures.len() == count;
            for (index, measure) in measures.iter().enumerate() {
                let (start, size) = if row { (measure.rect.x, measure.rect.width) } else { (measure.rect.y, measure.rect.height) };
                starts.push(number(start));
                sizes.push(number(size));
                mounted &= windows.get(index).map(|(_, node)| scene.rect(*node) == measure.rect).unwrap_or(false);
            }
            let inside = measures.iter().all(|measure| if row { measure.rect.x + measure.rect.width <= extent } else { measure.rect.y + measure.rect.height <= extent });
            projection.push(record(vec![("axis", text(&case.str("axis"))), ("extent", number(extent)), ("count", number(count as f64)), ("starts", list(starts)), ("sizes", list(sizes)), ("mountedMatchesSolver", Json::Bool(mounted)), ("insideExtent", Json::Bool(inside))]));
        }
        Ok(Outcome::projection(list(projection)))
    }

    pub fn drag_routing(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vectors = ctx.input_json(VECTORS)?;
        let positions: Vec<u16> = match vectors.get("drag").and_then(|drag| drag.get("positions")) {
            Some(Json::Array(items)) => items.iter().map(|item| int(Some(item)) as u16).collect(),
            _ => return Err("the vectors list no drag positions".to_string()),
        };
        let (mut tui, mut built, mut layout, windows) = two_stacks();
        let (a, b) = (tui.scene.rect(windows[0]), tui.scene.rect(windows[1]));
        let axis = axis_of(&tui, &windows)?;
        let gutter = a.x + a.width - 1;
        let y = a.y + 8;
        let press = tui.dispatch(&mouse(MouseKind::Down(MouseButton::Left), gutter, y)).len();
        let drags: Vec<Json> = positions.iter().map(|offset| drag_delta(&tui.dispatch(&mouse(MouseKind::Drag(MouseButton::Left), gutter + offset, y)), axis)).collect();
        let last = positions.last().copied().unwrap_or(0);
        let release = tui.dispatch(&mouse(MouseKind::Up(MouseButton::Left), gutter + last, y)).len();
        let area = tui.scene.rect(built.canvas);
        let applied = resize_split(&mut layout, area, &[0], i32::from(last) as _);
        built.remount(&mut tui.scene, &layout);
        tui.render_full();
        let (a2, b2) = (tui.scene.rect(windows[0]), tui.scene.rect(windows[1]));
        let measures = solve_window_layout(&layout, area);
        let overshoot = !resize_split(&mut layout, area, &[0], -500) || tui.scene.rect(windows[0]).width > 0;
        Ok(Outcome::projection(record(vec![
            ("sharedCell", Json::Bool(b.x == a.x + a.width - 1)),
            ("press", number(press as f64)),
            ("drags", list(drags)),
            ("release", number(release as f64)),
            ("applied", Json::Bool(applied)),
            ("widthChange", list(vec![number(f64::from(a2.width) - f64::from(a.width)), number(f64::from(b2.width) - f64::from(b.width))])),
            ("solverAgrees", Json::Bool(measures[0].rect.width == a2.width)),
            ("overshootKeepsWidth", Json::Bool(overshoot)),
        ])))
    }

    pub fn contour_junctions(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vectors = ctx.input_json(VECTORS)?;
        let (mut tui, _built, _layout, windows) = two_stacks();
        let (a, b) = (tui.scene.rect(windows[0]), tui.scene.rect(windows[1]));
        let (x, y) = (b.x, a.y + a.height - 1);
        let glyph = |tui: &Tui, at: Pos| tui.frame().get(at.x, at.y).map(|cell| cell.ch.to_string()).unwrap_or_default();
        let cells = [("left-top", Pos { x: a.x, y: a.y }), ("splitter-bottom", Pos { x, y })];
        let junctions: Vec<Json> = vectors.array("junctions").iter().map(|vector| cells.iter().find(|(name, _)| *name == vector.str("cell")).map(|(name, at)| record(vec![("cell", text(name)), ("glyph", text(&glyph(&tui, *at)))])).unwrap_or(Json::Null)).collect();
        let axis = axis_of(&tui, &windows)?;
        tui.dispatch(&arrow(Key::Tab));
        if tui.focus() != Some(axis) {
            return Err("Tab must focus the splitter first".to_string());
        }
        tui.render();
        let focused = tui.frame().get(x, y).map(|cell| cell.fg == tui.theme.role(Role::ActiveBase)).unwrap_or(false);
        tui.dispatch(&mouse(MouseKind::Move, x, a.y + 8));
        tui.render();
        let hovered = tui.frame().get(x, y).map(|cell| cell.fg == tui.theme.role(Role::BorderEmphasized)).unwrap_or(false);
        Ok(Outcome::projection(record(vec![("junctions", list(junctions)), ("focusActive", Json::Bool(focused)), ("hoverEmphasized", Json::Bool(hovered))])))
    }

    pub fn boundary_rows(_: &Context<'_>) -> Result<Outcome, String> {
        let (tui, built, _layout, windows) = two_stacks();
        let (a, b) = (tui.scene.rect(windows[0]), tui.scene.rect(windows[1]));
        let (navbar, footer) = (tui.scene.rect(built.navbar), tui.scene.rect(built.footer));
        Ok(Outcome::projection(record(vec![
            ("navbarSharesTopRow", Json::Bool(navbar.y + navbar.height - 1 == a.y)),
            ("footerSharesBottomRow", Json::Bool(footer.y == a.y + a.height - 1)),
            ("splitterIsSharedColumn", Json::Bool(b.x == a.x + a.width - 1)),
        ])))
    }

    fn step(rig: &str, name: &str, signals: &[(NodeId, WidgetSignal)], axis: NodeId) -> Json {
        let found = drag_delta(signals, axis);
        record(vec![("rig", text(rig)), ("step", text(name)), ("path", found.get("path").cloned().unwrap_or(Json::Null)), ("delta", found.get("delta").cloned().unwrap_or(Json::Null))])
    }

    pub fn keyboard_splitter(_: &Context<'_>) -> Result<Outcome, String> {
        let mut rows = Vec::new();
        let (mut tui, _built, _layout, windows) = two_stacks();
        let axis = axis_of(&tui, &windows)?;
        tui.dispatch(&arrow(Key::Tab));
        if tui.focus() != Some(axis) {
            return Err("Tab must focus the splitter first".to_string());
        }
        rows.push(step("two-stacks", "tab-right", &tui.dispatch(&arrow(Key::Right)), axis));
        rows.push(step("two-stacks", "left", &tui.dispatch(&arrow(Key::Left)), axis));

        let mut tui = Tui::new(Size { width: 80, height: 40 }, Theme::new(AppearanceName::Dark));
        let layout = create_default_layout(&["w1".into(), "w2".into(), "w3".into()], Axis::Horizontal, None, None);
        let mut built = shell(&mut tui.scene, NavbarState { left: vec![], center: vec![], right: vec![] }, FooterState { hints: vec![], status: String::new() }, &layout);
        let widgets: Vec<NodeId> = built.windows.iter().map(|(_, window)| tui.scene.add(*window, Node::new(NodeContent::Widget(WidgetState::List(ListState::new(vec!["x".into(), "second".into()])))))).collect();
        built.remount(&mut tui.scene, &layout);
        tui.render_full();
        let axis = *tui.focus_ring().first().ok_or("the focus ring is empty")?;
        tui.focus_next();
        if tui.focus() != Some(axis) {
            return Err("the first focus step must reach the first splitter".to_string());
        }
        rows.push(step("three-windows", "first-splitter-right", &tui.dispatch(&arrow(Key::Right)), axis));
        tui.focus_next();
        rows.push(step("three-windows", "second-splitter-right", &tui.dispatch(&arrow(Key::Right)), axis));
        tui.focus_next();
        if tui.focus() != Some(widgets[0]) {
            return Err("the focus must leave the splitters for the first widget".to_string());
        }
        tui.focus_prev();
        rows.push(step("three-windows", "second-splitter-left", &tui.dispatch(&arrow(Key::Left)), axis));
        Ok(Outcome::projection(list(rows)))
    }
}

/// 🧪️ Subject role only — the oracle is numpy in `🐍️.py`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("shared-edge-geometry", subject::shared_edge_geometry)
        .subject("drag-routing", subject::drag_routing)
        .subject("contour-junctions", subject::contour_junctions)
        .subject("boundary-rows", subject::boundary_rows)
        .subject("keyboard-splitter", subject::keyboard_splitter);
    built
}
