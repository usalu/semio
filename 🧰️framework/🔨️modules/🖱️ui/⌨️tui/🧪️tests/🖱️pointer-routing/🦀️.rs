//! 🖱️ Subject adapter of the pointer routing case: the terminal engine of `semio-ui-tui-engine` replays every pointer sequence of the committed table and reports the signals, the focus and the hover, the painter reports the chrome rows and the chip geometry.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the oracle adapter, which derives the chrome signals with a small model and measures rows and labels with string-width and cli-truncate
//! @see ../🧫️fixtures/🖱️pointer-routing/🔣️.json

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_styling::appearance::AppearanceName;
    use semio_ui_tui_core::docking::{DockPlacement, WindowStackCorner};
    use semio_ui_tui_core::event::{Event, MouseButton, MouseEvent, MouseKind};
    use semio_ui_tui_core::geometry::{Pos, Size};
    use semio_ui_tui_core::signal::WidgetSignal;
    use semio_ui_tui_core::text::{display_width, elide_end};
    use semio_ui_tui_core::theme::Theme;
    use semio_ui_tui_engine::Tui;
    use semio_ui_tui_frame::chrome::{shell, window_chip_layout, ChromeState, FooterState, NavbarState, TabKind, WindowState};
    use semio_ui_tui_frame::layout::{axis_node, stack_node, window_node, Axis, Constraint, Dimension, WindowLayout};
    use semio_ui_tui_frame::scene::{Node, NodeContent, NodeId};
    use semio_ui_tui_widgets::widget::{TabsState, WidgetState, WizardState};
    use std::collections::BTreeMap;

    const FIXTURE: &str = "shared://🖱️pointer-routing/🔣️.json";
    static NULL: Json = Json::Null;

    struct Fixture {
        tui: Tui,
        names: BTreeMap<String, NodeId>,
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

    fn uint(value: &Json, key: &str) -> u64 {
        match member(value, key) {
            Json::Number(found) => *found as u64,
            _ => 0,
        }
    }

    fn optional(value: Option<u16>) -> Json {
        value.map_or(Json::Null, |found| number(f64::from(found)))
    }

    fn name_or_null(value: Option<String>) -> Json {
        value.map_or(Json::Null, Json::String)
    }

    fn build(scene: &Json) -> Fixture {
        let size = items(member(scene, "size"));
        let size = Size { width: match &size[0] { Json::Number(found) => *found as u16, _ => 0 }, height: match &size[1] { Json::Number(found) => *found as u16, _ => 0 } };
        let mut tui = Tui::new(size, Theme::new(AppearanceName::Dark));
        let layout_spec = member(scene, "layout");
        let stacks_spec = items(member(layout_spec, "stacks"));
        let stacks = stacks_spec.iter().map(|stack| stack_node(None, Some(word(stack, "active").to_string()), items(member(stack, "windows")).iter().map(|w| window_node(word(w, "id").to_string(), Some(word(w, "title").to_string()), None)).collect())).collect();
        let layout = WindowLayout { root: axis_node(if word(layout_spec, "kind") == "row" { Axis::Horizontal } else { Axis::Vertical }, None, stacks), zoomed: None };
        let mut built = shell(&mut tui.scene, NavbarState { left: vec![], center: vec![], right: vec![] }, FooterState { hints: vec![], status: String::new() }, &layout);
        let canvas = built.canvas;
        let mut names = BTreeMap::new();
        for stack in stacks_spec {
            for window in items(member(stack, "windows")) {
                let id = word(window, "id").to_string();
                if !built.windows.iter().any(|(known, _)| *known == id) {
                    let node = tui.scene.add(canvas, Node::new(NodeContent::Chrome(ChromeState::Window(Box::new(WindowState::new(id.clone()))))));
                    built.windows.push((id, node));
                }
            }
        }
        for (id, node) in &built.windows {
            names.insert(id.clone(), *node);
        }
        if let Json::Object(widgets) = member(scene, "widgets") {
            for (window, kind) in widgets {
                let chrome = names[window];
                let kind = match kind {
                    Json::String(found) => found.as_str(),
                    _ => "",
                };
                let widget = match kind {
                    "wizard" => WidgetState::Wizard(WizardState::new((0..6).map(|i| format!("option {i}")).collect())),
                    "tabs" => WidgetState::Tabs(TabsState::new(vec!["one".into(), "two".into(), "three".into()], 0)),
                    other => panic!("unknown widget kind {other}"),
                };
                let node = tui.scene.add(chrome, Node::new(NodeContent::Widget(widget)));
                tui.scene.node_mut(node).set_constraint(Constraint { width: Dimension::Weight(1), height: Dimension::Weight(1), ..Default::default() });
                names.insert(format!("{window}.{kind}"), node);
            }
        }
        built.remount(&mut tui.scene, &layout);
        tui.render_full();
        fn name_axes(tui: &Tui, id: NodeId, names: &mut BTreeMap<String, NodeId>) {
            if let NodeContent::Axis(axis) = &tui.scene.node(id).content {
                let path: Vec<String> = axis.path.iter().map(usize::to_string).collect();
                names.insert(if path.is_empty() { "axis".to_string() } else { format!("axis/{}", path.join("/")) }, id);
            }
            for &child in tui.scene.node(id).children() {
                name_axes(tui, child, names);
            }
        }
        name_axes(&tui, tui.scene.root(), &mut names);
        Fixture { tui, names }
    }

    fn placement_name(placement: DockPlacement) -> &'static str {
        match placement {
            DockPlacement::Tabs => "tabs",
            DockPlacement::Left => "left",
            DockPlacement::Right => "right",
            DockPlacement::Top => "top",
            DockPlacement::Bottom => "bottom",
            DockPlacement::Corner(WindowStackCorner::TopLeft) => "top-left",
            DockPlacement::Corner(WindowStackCorner::TopRight) => "top-right",
            DockPlacement::Corner(WindowStackCorner::BottomLeft) => "bottom-left",
            DockPlacement::Corner(WindowStackCorner::BottomRight) => "bottom-right",
        }
    }

    fn signal_name(signal: &WidgetSignal) -> String {
        let index = |value: Option<usize>| value.map_or("-".into(), |found| found.to_string());
        match signal {
            WidgetSignal::WindowClose(i) => format!("WindowClose({i})"),
            WidgetSignal::WindowMaximize(i) => format!("WindowMaximize({i})"),
            WidgetSignal::WindowNewTab(i) => format!("WindowNewTab({i})"),
            WidgetSignal::WindowTabActivated(i) => format!("WindowTabActivated({i})"),
            WidgetSignal::WindowFocus => "WindowFocus".into(),
            WidgetSignal::WindowDockPreview { source, target, placement, tab_index } => format!("WindowDockPreview({source}->{target},{},{})", placement_name(*placement), index(*tab_index)),
            WidgetSignal::WindowDocked { source, target, placement, tab_index } => format!("WindowDocked({source}->{target},{},{})", placement_name(*placement), index(*tab_index)),
            WidgetSignal::TabMoved { from, to } => format!("TabMoved({from}->{to})"),
            WidgetSignal::SplitterDragged { path, delta } => format!("SplitterDragged({},{delta})", path.iter().map(usize::to_string).collect::<Vec<_>>().join("/")),
            WidgetSignal::ContextMenu { pos, item } => format!("ContextMenu({},{},{})", pos.x, pos.y, item.map_or("-".into(), |i| i.to_string())),
            WidgetSignal::TabChanged(i) => format!("TabChanged({i})"),
            WidgetSignal::Activated(i) => format!("Activated({i})"),
            WidgetSignal::SelectionChanged(i) => format!("SelectionChanged({i})"),
            other => format!("{other:?}"),
        }
    }

    fn event(spec: &Json) -> (Event, u64) {
        let (x, y) = (uint(spec, "x") as u16, uint(spec, "y") as u16);
        let button = match word(spec, "b") {
            "middle" => MouseButton::Middle,
            "right" => MouseButton::Right,
            _ => MouseButton::Left,
        };
        let kind = match word(spec, "t") {
            "down" => MouseKind::Down(button),
            "up" => MouseKind::Up(button),
            "drag" => MouseKind::Drag(button),
            "move" => MouseKind::Move,
            "wheel" => MouseKind::Scroll { dx: 0, dy: match member(spec, "dy") { Json::Number(found) => *found as i16, _ => 1 } },
            other => panic!("unknown event {other}"),
        };
        (Event::Mouse(MouseEvent { kind, pos: Pos { x, y }, mods: 0, clicks: 1 }), uint(spec, "at"))
    }

    fn name_of(fixture: &Fixture, node: Option<NodeId>) -> Option<String> {
        let node = node?;
        fixture.names.iter().find(|(_, id)| **id == node).map(|(name, _)| name.clone())
    }

    fn rows(fixture: &Fixture, first: u16, last: u16) -> Vec<String> {
        (first..=last).map(|y| (0..fixture.tui.frame().size.width).map(|x| fixture.tui.frame().get(x, y).map_or(' ', |c| if c.ch == '\0' { ' ' } else { c.ch })).collect()).collect()
    }

    pub fn routing(ctx: &Context<'_>, scenario: &str) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let mut replayed = Vec::new();
        for case in items(member(&document, "cases")).iter().filter(|case| word(case, "scenario") == scenario) {
            let mut fixture = build(member(&document, "scene"));
            if let Json::String(capture) = member(case, "capture") {
                let node = fixture.names[capture];
                fixture.tui.capture(Some(node));
            }
            if let Json::String(focus) = member(case, "start_focus") {
                let node = fixture.names[focus];
                fixture.tui.set_focus(Some(node));
            }
            let mut signals = Vec::new();
            for spec in items(member(case, "events")) {
                let (event, at) = event(spec);
                for (node, signal) in fixture.tui.dispatch_at(&event, at) {
                    signals.push(format!("{}:{}", name_of(&fixture, Some(node)).unwrap_or_else(|| "?".into()), signal_name(&signal)));
                }
            }
            let chrome: Vec<Json> = signals.iter().filter(|signal| !signal.starts_with("w1.") && !signal.starts_with("w2.")).map(|signal| text(signal)).collect();
            replayed.push(record(vec![
                ("name", text(word(case, "name"))),
                ("chrome", list(chrome)),
                ("signals", list(signals.iter().map(|signal| text(signal)).collect())),
                ("focus", name_or_null(name_of(&fixture, fixture.tui.focus()))),
                ("hovered", name_or_null(name_of(&fixture, fixture.tui.hovered()))),
            ]));
        }
        Ok(Outcome::projection(list(replayed)))
    }

    pub fn painted_geometry(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let fixture = build(member(&document, "scene"));
        let golden = member(&document, "frame");
        let first = uint(golden, "first") as u16;
        let expected = items(member(golden, "rows"));
        let painted = rows(&fixture, first, first + expected.len() as u16 - 1);
        let golden_rows = painted.iter().zip(expected).enumerate().map(|(row, (got, want))| {
            let matches = matches!(want, Json::String(found) if found == got);
            record(vec![("row", number((usize::from(first) + row) as f64)), ("matches", Json::Bool(matches)), ("cells", number(f64::from(display_width(got))))])
        });
        let glyph = |row: usize, column: Option<u16>| column.map_or(Json::Null, |found| painted.get(row).and_then(|line| line.chars().nth(usize::from(found))).map_or(Json::Null, |ch| text(&ch.to_string())));
        let mut spans: BTreeMap<String, Vec<(u16, u16)>> = BTreeMap::new();
        let mut chips = Vec::new();
        for chip in items(member(&document, "chips")) {
            let window = fixture.names[word(chip, "window")];
            let rect = fixture.tui.scene.rect(window);
            let NodeContent::Chrome(ChromeState::Window(state)) = &fixture.tui.scene.node(window).content else { return Err("a declared window has no window chrome".into()) };
            let layout = window_chip_layout(state, rect);
            let index = uint(chip, "index") as usize;
            let (group, found) = layout.groups.iter().find_map(|group| group.tabs.iter().find(|tab| tab.kind == TabKind::Tab && tab.index == index).map(|tab| (group, tab))).ok_or("a declared chip does not exist")?;
            let right = found.x + found.interior_width + 1;
            spans.entry(word(chip, "window").to_string()).or_default().push((found.x, right));
            chips.push(record(vec![
                ("window", text(word(chip, "window"))),
                ("index", number(index as f64)),
                ("corner", text(placement_name(DockPlacement::Corner(group.corner)))),
                ("x", number(f64::from(found.x))),
                ("right", number(f64::from(right))),
                ("drag", optional(found.drag_x)),
                ("maximize", optional(found.maximize_x)),
                ("close", optional(found.close_x)),
                ("leftWall", glyph(1, Some(found.x))),
                ("rightWall", glyph(1, Some(right))),
                ("grip", glyph(1, found.drag_x)),
                ("maximizeGlyph", glyph(1, found.maximize_x)),
                ("closeGlyph", glyph(1, found.close_x)),
                ("beforeClose", glyph(1, found.close_x.map(|column| column - 1))),
                ("junction", glyph(0, Some(found.x))),
                ("run", glyph(0, Some(found.x + 1))),
            ]));
        }
        let windows = items(member(&document, "windows")).iter().map(|window| {
            let name = word(window, "window");
            let rect = fixture.tui.scene.rect(fixture.names[name]);
            let right = rect.x + rect.width - 1;
            let mut own = spans.get(name).cloned().unwrap_or_default();
            own.sort();
            let ordered = own.windows(2).all(|pair| pair[1].0 >= pair[0].1) && own.last().is_none_or(|last| last.1 <= right);
            record(vec![("window", text(name)), ("x", number(f64::from(rect.x))), ("right", number(f64::from(right))), ("textRow", number(f64::from(rect.y + 1))), ("ordered", Json::Bool(ordered))])
        });
        Ok(Outcome::projection(record(vec![("rows", list(golden_rows.collect())), ("chips", list(chips)), ("windows", list(windows.collect()))])))
    }

    pub fn elision(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let elided = items(member(&document, "elision")).iter().map(|case| record(vec![("text", text(word(case, "text"))), ("max", number(uint(case, "max") as f64)), ("out", text(&elide_end(word(case, "text"), uint(case, "max") as u16)))]));
        Ok(Outcome::projection(list(elided.collect())))
    }
}

/// 🧪️ Subject role only — the oracle is a routing model, string-width and cli-truncate in `🟦️.ts`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("chrome-controls-carry-their-tab-index", |ctx| subject::routing(ctx, "chrome-controls-carry-their-tab-index"))
        .subject("press-focuses-the-containing-focusable", |ctx| subject::routing(ctx, "press-focuses-the-containing-focusable"))
        .subject("wheel-and-capture", |ctx| subject::routing(ctx, "wheel-and-capture"))
        .subject("click-counting", |ctx| subject::routing(ctx, "click-counting"))
        .subject("hover-and-gutter", |ctx| subject::routing(ctx, "hover-and-gutter"))
        .subject("drags", |ctx| subject::routing(ctx, "drags"))
        .subject("painted-geometry-is-hit-geometry", subject::painted_geometry)
        .subject("elision-matches-cli-truncate", subject::elision);
    built
}
