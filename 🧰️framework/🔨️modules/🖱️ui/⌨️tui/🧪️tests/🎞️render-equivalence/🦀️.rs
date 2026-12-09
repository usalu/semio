//! 🎞️ Subject adapter of the render equivalence case: the engine of the terminal ui renders seeded mutation sequences incrementally and in full, and hands every patch and every full repaint to the oracle as raw bytes.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py — the oracle adapter, which replays the bytes in pyte
//! @see https://github.com/selectel/pyte

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_styling::appearance::AppearanceName;
    use semio_ui_tui_core::cell::{Cell, CellBuffer, DiffRun};
    use semio_ui_tui_core::event::{Event, Key, KeyEvent, MouseButton, MouseEvent, MouseKind};
    use semio_ui_tui_core::geometry::{Pos, Rect, Size};
    use semio_ui_tui_core::signal::WidgetSignal;
    use semio_ui_tui_core::text::WidthMode;
    use semio_ui_tui_core::theme::{Status, Theme};
    use semio_ui_tui_engine::Tui;
    use semio_ui_tui_frame::chrome::{shell, ChromeState, FooterState, KeyHint, NavItem, NavbarState, Shell, WindowState};
    use semio_ui_tui_frame::layout::{create_default_layout, push_window_to_stack, window_node, zoom_window, Axis, Constraint, Dimension, Direction, WindowLayout};
    use semio_ui_tui_frame::scene::{Node, NodeContent, NodeId};
    use semio_ui_tui_terminal::ansi::{emit_runs, AnsiPatch};
    use semio_ui_tui_vt::VtScreen;
    use semio_ui_tui_widgets::dialog::DialogState;
    use semio_ui_tui_widgets::menu::MenuItem;
    use semio_ui_tui_widgets::palette::{PaletteItem, PaletteState};
    use semio_ui_tui_widgets::widget::{InputState, ListState, TabsState, WidgetState, WizardState};

    const FIXTURE: &str = "shared://🎞️render-equivalence/🔣️.json";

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

    fn string(value: &Json) -> String {
        match value {
            Json::String(found) => found.clone(),
            _ => String::new(),
        }
    }

    fn section(document: &Json, name: &str) -> Json {
        document.get(name).cloned().unwrap_or(Json::Null)
    }

    fn with_raw(raw: Json, projection: Json) -> Result<Outcome, String> {
        Ok(Outcome::with_raw(raw.to_string().into_bytes(), projection))
    }

    fn size_json(size: Size) -> Json {
        list(vec![number(size.width), number(size.height)])
    }

    fn kind_event(kind: &str, members: Vec<(&str, Json)>) -> Json {
        let mut all = vec![("kind", text(kind))];
        all.extend(members);
        record(all)
    }

    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn below(&mut self, n: usize) -> usize {
            (self.next() % n.max(1) as u64) as usize
        }
    }

    struct World {
        tui: Tui,
        shell: Shell,
        layout: WindowLayout,
        created: Vec<NodeId>,
    }

    fn marker(safe: bool) -> &'static str {
        if safe {
            "\u{2328}"
        } else {
            "\u{2328}\u{fe0f}"
        }
    }

    fn build(size: Size, safe: bool) -> World {
        let mut tui = Tui::new(size, Theme::new(AppearanceName::Dark));
        let mut layout = create_default_layout(&["w1".into(), "w2".into(), "w3".into()], Axis::Horizontal, None, Some(&["One".into(), "Two".into(), "Three".into()]));
        push_window_to_stack(&mut layout, "w1", window_node("w4".into(), Some("Four".into()), None));
        let nav = |id: &str| NavItem { id: id.into(), label: id.into(), active: false };
        let navbar = NavbarState { left: vec![nav("left"), nav("more")], center: vec![nav("centre")], right: vec![nav("right")] };
        let footer = FooterState { hints: vec![KeyHint { key: "q".into(), label: "quit".into() }, KeyHint { key: "z".into(), label: "zoom".into() }], status: "ready".into() };
        let mut built = shell(&mut tui.scene, navbar, footer, &layout);
        let canvas = built.canvas;
        let w4 = tui.scene.add(canvas, Node::new(NodeContent::Chrome(ChromeState::Window(Box::new(WindowState::new("Four"))))));
        built.windows.push(("w4".into(), w4));
        let mut created = Vec::new();
        for (index, (_, window)) in built.windows.clone().into_iter().enumerate() {
            let widget = match index % 3 {
                0 => WidgetState::List(ListState::new((0..12).map(|i| if i % 3 == 0 { format!("{} row {i}", marker(safe)) } else { format!("row {i}") }).collect())),
                1 => WidgetState::Tabs(TabsState::new(vec!["alpha".into(), "beta".into(), "gamma".into()], 0)),
                _ => WidgetState::Wizard(WizardState::new((0..30).map(|i| format!("option {i}")).collect())),
            };
            let id = tui.scene.add(window, Node::new(NodeContent::Widget(widget)));
            tui.scene.node_mut(id).set_constraint(Constraint { width: Dimension::Weight(1), height: Dimension::Weight(1), ..Default::default() });
            created.push(id);
        }
        built.remount(&mut tui.scene, &layout);
        World { tui, shell: built, layout, created }
    }

    fn nodes(world: &World) -> Vec<NodeId> {
        fn walk(world: &World, id: NodeId, out: &mut Vec<NodeId>) {
            out.push(id);
            for &child in world.tui.scene.node(id).children() {
                walk(world, child, out);
            }
        }
        let mut out = Vec::new();
        walk(world, world.tui.scene.root(), &mut out);
        walk(world, world.tui.scene.overlay_root(), &mut out);
        out
    }

    #[derive(Clone, Debug)]
    enum Op {
        AddWidget { parent: usize, kind: usize },
        AddBox { parent: usize, row: bool },
        Remove { node: usize },
        SetText { node: usize, value: usize },
        SetConstraint { node: usize, w: usize, h: usize, dir: usize, pad: u16 },
        SetVisible { node: usize, visible: bool },
        MutateWidget { node: usize, value: usize },
        MutateChrome { node: usize, value: usize },
        Reparent { node: usize, parent: usize },
        Focus { node: usize },
        Mouse { kind: usize, x: u16, y: u16 },
        Key { key: usize },
        Resize { width: u16, height: u16 },
        Appearance,
        OpenOverlay { kind: usize, x: u16, y: u16 },
        CloseOverlay,
        Zoom { window: usize },
        Status { window: usize, status: usize },
        Tick { ms: u64 },
    }

    fn random_op(rng: &mut Rng, size: Size) -> Op {
        let x = rng.below(usize::from(size.width)) as u16;
        let y = rng.below(usize::from(size.height)) as u16;
        match rng.below(18) {
            0 => Op::AddWidget { parent: rng.below(1000), kind: rng.below(5) },
            1 => Op::AddBox { parent: rng.below(1000), row: rng.below(2) == 0 },
            2 => Op::Remove { node: rng.below(1000) },
            3 => Op::SetText { node: rng.below(1000), value: rng.below(11) },
            4 => Op::SetConstraint { node: rng.below(1000), w: rng.below(3), h: rng.below(3), dir: rng.below(3), pad: rng.below(3) as u16 },
            5 => Op::SetVisible { node: rng.below(1000), visible: rng.below(3) != 0 },
            6 => Op::MutateWidget { node: rng.below(1000), value: rng.below(8) },
            7 => Op::MutateChrome { node: rng.below(1000), value: rng.below(6) },
            8 => Op::Reparent { node: rng.below(1000), parent: rng.below(1000) },
            9 => Op::Focus { node: rng.below(1000) },
            10 | 11 => Op::Mouse { kind: rng.below(7), x, y },
            12 => Op::Key { key: rng.below(7) },
            13 => Op::Resize { width: 20 + rng.below(70) as u16, height: 6 + rng.below(44) as u16 },
            14 => {
                if rng.below(4) == 0 {
                    Op::Appearance
                } else {
                    Op::Zoom { window: rng.below(4) }
                }
            }
            15 if rng.below(3) == 0 => Op::Status { window: rng.below(4), status: rng.below(4) },
            15 => Op::OpenOverlay { kind: rng.below(4), x, y },
            16 => Op::CloseOverlay,
            _ => Op::Tick { ms: 100 + rng.below(900) as u64 },
        }
    }

    fn texts(safe: bool) -> [String; 11] {
        let key = format!("{} kbd", marker(safe));
        let tool = if safe { "\u{1f9f0}framework" } else { "\u{1f9f0}\u{fe0f}framework" };
        let joined = if safe { "\u{1f468}\u{1f469} zwj" } else { "\u{1f468}\u{200d}\u{1f469} zwj" };
        ["", "a", "longer text value", "x y z", "\u{2500}\u{2500}", "tail", &key, tool, "\u{65e5}\u{672c}\u{8a9e} wide", "e\u{301}clair", joined].map(String::from)
    }

    fn apply(world: &mut World, op: &Op, clock: &mut u64, safe: bool) -> Vec<(NodeId, WidgetSignal)> {
        let all = nodes(world);
        let pick = |index: usize| all[index % all.len()];
        let tui = &mut world.tui;
        let mut signals = Vec::new();
        match op {
            Op::AddWidget { parent, kind } => {
                let parent = pick(*parent);
                if matches!(tui.scene.node(parent).content, NodeContent::Widget(_)) {
                    return signals;
                }
                let content = match kind {
                    0 => NodeContent::Text("text node".into()),
                    1 => NodeContent::Widget(WidgetState::List(ListState::new(vec!["a".into(), "b".into()]))),
                    2 => NodeContent::Widget(WidgetState::Input(InputState { value: "typed".into(), cursor: 2, placeholder: "ph".into() })),
                    3 => NodeContent::Widget(WidgetState::Tabs(TabsState::new(vec!["t1".into(), "t2".into()], 1))),
                    _ => NodeContent::Widget(WidgetState::Wizard(WizardState::new(vec!["x".into(), "y".into(), "z".into()]))),
                };
                let id = tui.scene.add(parent, Node::new(content));
                world.created.push(id);
            }
            Op::AddBox { parent, row } => {
                let parent = pick(*parent);
                if matches!(tui.scene.node(parent).content, NodeContent::Widget(_)) {
                    return signals;
                }
                let id = tui.scene.add(parent, Node::new(NodeContent::Box));
                tui.scene.node_mut(id).set_constraint(Constraint { direction: if *row { Direction::Row } else { Direction::Column }, width: Dimension::Weight(1), height: Dimension::Weight(1), gap: 1, ..Default::default() });
                world.created.push(id);
            }
            Op::Remove { node } => {
                let alive: Vec<NodeId> = world.created.iter().copied().filter(|id| tui.scene.contains(*id)).collect();
                if let Some(&victim) = alive.get(node % alive.len().max(1)) {
                    tui.scene.remove(victim);
                }
            }
            Op::SetText { node, value } => {
                let id = pick(*node);
                if matches!(tui.scene.node(id).content, NodeContent::Text(_)) {
                    tui.scene.node_mut(id).set_text(texts(safe)[*value].clone());
                }
            }
            Op::SetConstraint { node, w, h, dir, pad } => {
                let id = pick(*node);
                if id == tui.scene.root() || id == tui.scene.overlay_root() {
                    return signals;
                }
                let dim = |v: usize| match v {
                    0 => Dimension::Auto,
                    1 => Dimension::Cells(3 + (v as u16) * 2),
                    _ => Dimension::Weight(1 + v as u16),
                };
                let direction = match dir {
                    0 => Direction::Row,
                    1 => Direction::Column,
                    _ => Direction::Stack,
                };
                tui.scene.node_mut(id).set_constraint(Constraint { direction, width: dim(*w), height: dim(*h), gap: *pad % 2, padding: [*pad, 0, *pad, 0], ..Default::default() });
            }
            Op::SetVisible { node, visible } => {
                let id = pick(*node);
                if id != tui.scene.root() && id != tui.scene.overlay_root() {
                    tui.scene.node_mut(id).set_visible(*visible);
                }
            }
            Op::MutateWidget { node, value } => {
                let id = pick(*node);
                if let Some(widget) = tui.scene.node_mut(id).widget() {
                    match widget {
                        WidgetState::List(list) => list.selected = (list.selected + value) % list.items.len().max(1),
                        WidgetState::Tabs(tabs) => tabs.active = value % tabs.tabs.len().max(1),
                        WidgetState::Input(input) => {
                            input.value.push('z');
                            input.cursor = input.value.len();
                        }
                        WidgetState::Wizard(wizard) => {
                            wizard.list.set_query(["", "o", "option 1", "zz"][value % 4]);
                        }
                        _ => {}
                    }
                }
            }
            Op::MutateChrome { node, value } => {
                let id = pick(*node);
                if let Some(chrome) = tui.scene.node_mut(id).chrome() {
                    match chrome {
                        ChromeState::Window(window) => match value {
                            0 => window.title.push_str(if safe { "\u{1f9f0}" } else { "\u{1f9f0}\u{fe0f}" }),
                            1 => window.focused = !window.focused,
                            2 => window.new_tab = !window.new_tab,
                            3 => window.closable = !window.closable,
                            4 => window.peers = 1 + value % 3,
                            _ => window.number = Some("7".into()),
                        },
                        ChromeState::Footer(footer) => footer.status = ["", "ok", "a much longer status text for the footer", &format!("{} \u{65e5}\u{672c} status", marker(safe))][value % 4].to_string(),
                        ChromeState::Navbar(navbar) => navbar.center = vec![NavItem { id: "c".into(), label: ["", "dashboard", "a very long centre label"][value % 3].into(), active: false }],
                        ChromeState::Canvas => {}
                    }
                }
            }
            Op::Reparent { node, parent } => {
                let alive: Vec<NodeId> = world.created.iter().copied().filter(|id| tui.scene.contains(*id)).collect();
                let Some(&child) = alive.get(node % alive.len().max(1)) else { return signals };
                let target = pick(*parent);
                if !matches!(tui.scene.node(target).content, NodeContent::Widget(_)) {
                    tui.scene.reparent(child, target);
                }
            }
            Op::Focus { node } => {
                let id = pick(*node);
                tui.set_focus(Some(id));
            }
            Op::Mouse { kind, x, y } => {
                let pos = Pos { x: *x, y: *y };
                let kind = match kind {
                    0 => MouseKind::Move,
                    1 => MouseKind::Down(MouseButton::Left),
                    2 => MouseKind::Up(MouseButton::Left),
                    3 => MouseKind::Drag(MouseButton::Left),
                    4 => MouseKind::Down(MouseButton::Right),
                    5 => MouseKind::Scroll { dx: 0, dy: 1 },
                    _ => MouseKind::Scroll { dx: 0, dy: -1 },
                };
                signals = tui.dispatch_at(&Event::Mouse(MouseEvent { kind, pos, mods: 0, clicks: 1 }), *clock);
                for (_, signal) in &signals {
                    if let WidgetSignal::WindowMaximize(_) = signal {
                        let zoom = if world.layout.zoomed.is_some() { None } else { Some("w2") };
                        zoom_window(&mut world.layout, zoom);
                        world.shell.remount(&mut tui.scene, &world.layout);
                    }
                }
            }
            Op::Key { key } => {
                let key = match key {
                    0 => Key::Tab,
                    1 => Key::BackTab,
                    2 => Key::Down,
                    3 => Key::Up,
                    4 => Key::Enter,
                    5 => Key::Esc,
                    _ => Key::Char('q'),
                };
                signals = tui.dispatch_at(&Event::Key(KeyEvent { key, mods: 0 }), *clock);
            }
            Op::Resize { width, height } => {
                signals = tui.dispatch_at(&Event::Resize(Size { width: *width, height: *height }), *clock);
            }
            Op::Appearance => tui.set_appearance(if tui.theme.appearance == AppearanceName::Dark { AppearanceName::Light } else { AppearanceName::Dark }),
            Op::OpenOverlay { kind, x, y } => {
                let anchor = Pos { x: *x, y: *y };
                match kind {
                    0 => {
                        tui.open_menu(anchor, vec![MenuItem::new("copy").with_shortcut("C-c"), MenuItem::separator(), MenuItem::new("paste").disabled(), MenuItem::new("close")]);
                    }
                    1 => {
                        tui.open_dialog(DialogState::new("Title", "A body that wraps over more than one line of the dialog", vec!["No".into(), "Yes".into()]));
                    }
                    2 => {
                        let mut palette = PaletteState::new((0..14).map(|i| PaletteItem::new(format!("command {i}"), if i % 3 == 0 { "C-x" } else { "" })).collect());
                        palette.placeholder = "search".into();
                        tui.open_palette(palette);
                    }
                    _ => {
                        tui.show_tooltip(anchor, "hint text");
                    }
                }
            }
            Op::CloseOverlay => {
                if let Some(&top) = tui.overlays().last() {
                    tui.close_overlay(top);
                }
            }
            Op::Zoom { window } => {
                let id = ["w1", "w2", "w3", "w4"][window % 4];
                let zoom = if world.layout.zoomed.as_deref() == Some(id) { None } else { Some(id) };
                zoom_window(&mut world.layout, zoom);
                world.shell.remount(&mut tui.scene, &world.layout);
            }
            Op::Status { window, status } => {
                let id = ["w1", "w2", "w3", "w4"][window % 4];
                let status = [None, Some(Status::Running), Some(Status::Success), Some(Status::Failure)][*status];
                world.shell.set_status(&mut tui.scene, id, status);
            }
            Op::Tick { ms } => {
                *clock += ms;
                tui.tick(*clock);
            }
        }
        signals
    }

    fn glyph(cell: &Cell) -> char {
        if cell.ch == '\0' {
            ' '
        } else {
            cell.ch
        }
    }

    fn first_difference(a: &VtScreen, b: &VtScreen, size: Size) -> Option<String> {
        for y in 0..size.height {
            for x in 0..size.width {
                let (ca, cb) = (a.cell_at(x, y)?, b.cell_at(x, y)?);
                if glyph(ca) != glyph(cb) || ca.fg != cb.fg || ca.bg != cb.bg {
                    return Some(format!("cell ({x},{y}) incremental {:?} vs full {:?}", (ca.ch, ca.fg, ca.bg), (cb.ch, cb.fg, cb.bg)));
                }
            }
        }
        None
    }

    fn row_text(screen: &VtScreen, y: u16, width: u16) -> String {
        (0..width).filter_map(|x| screen.cell_at(x, y)).map(glyph).collect::<String>().trim_end().to_string()
    }

    struct Trace {
        events: Vec<Json>,
        checkpoints: usize,
        sampled: Vec<usize>,
        dropped: Option<usize>,
        divergence: Option<usize>,
    }

    fn run(seed: u64, steps: usize, safe: bool, every: Option<usize>, lose: bool) -> Result<Trace, String> {
        let recording = every.is_some() || lose;
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let size = Size { width: 40 + rng.below(50) as u16, height: 10 + rng.below(40) as u16 };
        let (mut a, mut b) = (build(size, safe), build(size, safe));
        let mut screen_a = VtScreen::new(size, 0);
        let mut current = size;
        let (mut clock, mut clock_b) = (0u64, 0u64);
        let mut trace = Trace { events: Vec::new(), checkpoints: 0, sampled: Vec::new(), dropped: None, divergence: None };
        let first = a.tui.render().0;
        screen_a.feed(first.as_bytes());
        if recording {
            trace.events.push(kind_event("resize", vec![("size", size_json(size))]));
            trace.events.push(kind_event("patch", vec![("data", text(&first))]));
        }
        b.tui.render_full();
        for step in 0..steps {
            let op = random_op(&mut rng, current);
            let signals_a = apply(&mut a, &op, &mut clock, safe);
            let signals_b = apply(&mut b, &op, &mut clock_b, safe);
            if signals_a != signals_b {
                return Err(format!("seed {seed} step {step}: the same input must give the same signals ({op:?})"));
            }
            if let Op::Resize { width, height } = op {
                current = Size { width, height };
                screen_a = VtScreen::new(current, 0);
                if recording {
                    trace.events.push(kind_event("resize", vec![("size", size_json(current))]));
                }
            }
            let checkpoint = rng.below(10) < 7 || step + 1 == steps;
            if !checkpoint {
                continue;
            }
            let patch = a.tui.render().0;
            let lost = lose && trace.dropped.is_none() && !patch.is_empty();
            if lost {
                trace.dropped = Some(step);
            } else {
                screen_a.feed(patch.as_bytes());
                if recording {
                    trace.events.push(kind_event("patch", vec![("data", text(&patch))]));
                }
            }
            let full = b.tui.render_full().0;
            let mut screen_b = VtScreen::new(current, 0);
            screen_b.feed(full.as_bytes());
            let difference = first_difference(&screen_a, &screen_b, current);
            trace.checkpoints += 1;
            for y in 0..current.height {
                for x in 0..current.width {
                    if a.tui.frame().get(x, y) != b.tui.frame().get(x, y) {
                        return Err(format!("seed {seed} step {step}: engine frames differ at ({x},{y}) after {op:?}"));
                    }
                }
            }
            if lose {
                if trace.dropped.is_some() {
                    trace.events.push(kind_event("check", vec![("step", number(step as f64)), ("full", text(&full))]));
                    if difference.is_some() {
                        trace.divergence = Some(step);
                        return Ok(trace);
                    }
                }
                continue;
            }
            if let Some(found) = difference {
                return Err(format!("seed {seed} step {step} after {op:?}: {found}"));
            }
            if every.is_some_and(|period| step % period == period - 1) {
                trace.sampled.push(step);
                trace.events.push(kind_event("check", vec![("step", number(step as f64)), ("full", text(&full))]));
            }
        }
        Ok(trace)
    }

    pub fn incremental_equals_full(ctx: &Context<'_>) -> Result<Outcome, String> {
        let owned = section(&ctx.input_json(FIXTURE)?, "owned");
        let (sequences, steps) = (int(owned.get("sequences")), int(owned.get("steps")));
        for seed in 1..=sequences as u64 {
            let trace = run(seed, steps, false, None, false)?;
            if trace.checkpoints == 0 {
                return Err(format!("seed {seed} rendered no checkpoint"));
            }
        }
        Ok(Outcome::projection(record(vec![("sequences", number(sequences as f64)), ("steps", number(steps as f64)), ("diverged", number(0))])))
    }

    pub fn incremental_equals_full_emulated(ctx: &Context<'_>) -> Result<Outcome, String> {
        let emulated = section(&ctx.input_json(FIXTURE)?, "emulated");
        let (sequences, steps, every) = (int(emulated.get("sequences")), int(emulated.get("steps")), int(emulated.get("every")));
        let mut raw = Vec::new();
        let mut projection = Vec::new();
        for seed in 1..=sequences as u64 {
            let trace = run(seed, steps, true, Some(every), false)?;
            for step in &trace.sampled {
                projection.push(record(vec![("seed", number(seed as f64)), ("step", number(*step as f64)), ("identical", Json::Bool(true))]));
            }
            raw.push(record(vec![("seed", number(seed as f64)), ("events", list(trace.events))]));
        }
        with_raw(list(raw), list(projection))
    }

    pub fn stale_patch_detected(ctx: &Context<'_>) -> Result<Outcome, String> {
        let stale = section(&ctx.input_json(FIXTURE)?, "stale");
        let steps = int(stale.get("steps"));
        let mut raw = Vec::new();
        let mut projection = Vec::new();
        let mut detected = 0;
        for seed in stale.array("seeds") {
            let seed = int(Some(&seed)) as u64;
            let trace = run(seed, steps, true, None, true)?;
            detected += usize::from(trace.divergence.is_some());
            let index = |value: Option<usize>| value.map(|found| number(found as f64)).unwrap_or(Json::Null);
            projection.push(record(vec![("seed", number(seed as f64)), ("dropped", index(trace.dropped)), ("firstDivergence", index(trace.divergence))]));
            raw.push(record(vec![("seed", number(seed as f64)), ("dropped", index(trace.dropped)), ("events", list(trace.events))]));
        }
        if detected == 0 {
            return Err("no sequence showed the lost patch, so the comparison could not fail".to_string());
        }
        with_raw(list(raw), list(projection))
    }

    pub fn mutation_after_first_frame(_: &Context<'_>) -> Result<Outcome, String> {
        let size = Size { width: 20, height: 4 };
        let mut tui = Tui::new(size, Theme::new(AppearanceName::Dark));
        let root = tui.scene.root();
        let label = tui.scene.add(root, Node::new(NodeContent::Text("one".into())));
        tui.scene.node_mut(label).set_constraint(Constraint { height: Dimension::Cells(1), ..Default::default() });
        let mut screen = VtScreen::new(size, 0);
        let first = tui.render().0;
        screen.feed(first.as_bytes());
        let first_row = row_text(&screen, 0, size.width);
        let settled = tui.render().0;
        let mut raw_rounds = Vec::new();
        let mut rounds = Vec::new();
        for value in ["xyz", "123", "abcd"] {
            tui.scene.node_mut(label).set_text(value);
            let patch = tui.render().0;
            screen.feed(patch.as_bytes());
            let next = tui.render().0;
            rounds.push(record(vec![("text", text(value)), ("patchNamesText", Json::Bool(patch.contains(value))), ("row", text(&row_text(&screen, 0, size.width))), ("next", Json::Bool(next.is_empty()))]));
            raw_rounds.push(record(vec![("text", text(value)), ("patch", text(&patch)), ("next", text(&next))]));
        }
        let raw = record(vec![("size", size_json(size)), ("first", text(&first)), ("settled", text(&settled)), ("rounds", list(raw_rounds))]);
        let projection = record(vec![("first", Json::Bool(!first.is_empty())), ("firstRow", text(&first_row)), ("settled", Json::Bool(settled.is_empty())), ("rounds", list(rounds))]);
        with_raw(raw, projection)
    }

    fn snapshot(screen: &VtScreen, size: Size) -> Vec<Vec<(char, [u8; 3], [u8; 3])>> {
        (0..size.height).map(|y| (0..size.width).filter_map(|x| screen.cell_at(x, y)).map(|cell| (glyph(cell), cell.fg, cell.bg)).collect()).collect()
    }

    pub fn minimal_patch(_: &Context<'_>) -> Result<Outcome, String> {
        let size = Size { width: 40, height: 6 };
        let mut tui = Tui::new(size, Theme::new(AppearanceName::Dark));
        let root = tui.scene.root();
        tui.scene.node_mut(root).set_constraint(Constraint { direction: Direction::Column, ..Default::default() });
        let rows = WidgetState::List(ListState::new((0..5).map(|i| format!("row {i}")).collect()));
        let list_node = tui.scene.add(root, Node::new(NodeContent::Widget(rows)));
        tui.scene.node_mut(list_node).set_constraint(Constraint { height: Dimension::Weight(1), ..Default::default() });
        let full = tui.render().0;
        let mut screen = VtScreen::new(size, 0);
        screen.feed(full.as_bytes());
        let before = snapshot(&screen, size);
        if let Some(WidgetState::List(rows)) = tui.scene.node_mut(list_node).widget() {
            rows.marks[1] = true;
        }
        let patch = tui.render().0;
        screen.feed(patch.as_bytes());
        let after = snapshot(&screen, size);
        let changed_rows: Vec<Json> = (0..before.len()).filter(|y| before[*y] != after[*y]).map(|y| number(y as f64)).collect();
        let changed_cells: usize = before.iter().zip(&after).map(|(old, new)| old.iter().zip(new).filter(|(left, right)| left != right).count()).sum();
        let raw = record(vec![("size", size_json(size)), ("full", text(&full)), ("patch", text(&patch))]);
        let projection = record(vec![("underQuarter", Json::Bool(patch.len() * 4 < full.len())), ("changedRows", list(changed_rows)), ("changedCells", number(changed_cells as f64))]);
        with_raw(raw, projection)
    }

    pub fn scalar_width_default(ctx: &Context<'_>) -> Result<Outcome, String> {
        let line = string(&section(&ctx.input_json(FIXTURE)?, "scalarText"));
        let size = Size { width: 30, height: 3 };
        let mut tui = Tui::new(size, Theme::new(AppearanceName::Dark));
        let scalar_default = tui.width_mode() == WidthMode::Scalar;
        let root = tui.scene.root();
        let node = tui.scene.add(root, Node::new(NodeContent::Text(line)));
        tui.scene.node_mut(node).set_constraint(Constraint { height: Dimension::Cells(1), ..Default::default() });
        let mut screen = VtScreen::new(size, 0);
        screen.feed(tui.render().0.as_bytes());
        let mut aligned = true;
        for x in 0..size.width {
            let (engine, emulator) = (tui.frame().get(x, 0).ok_or("engine cell")?, screen.cell_at(x, 0).ok_or("emulator cell")?);
            aligned &= engine.ch.max(' ') == emulator.ch.max(' ');
        }
        tui.set_width_mode(WidthMode::Cluster);
        let cluster = tui.width_mode() == WidthMode::Cluster;
        let repaints = !tui.render().0.is_empty();
        Ok(Outcome::projection(record(vec![("scalarByDefault", Json::Bool(scalar_default)), ("aligned", Json::Bool(aligned)), ("clusterMode", Json::Bool(cluster)), ("clusterRepaints", Json::Bool(repaints))])))
    }

    pub fn combining_marks_survive(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let mut raw = Vec::new();
        let mut projection = Vec::new();
        for value in document.array("combining") {
            let value = string(&value);
            let size = Size { width: 20, height: 1 };
            let mut buffer = CellBuffer::new(size, Cell::blank([255; 3], [0; 3]));
            buffer.set_width_mode(WidthMode::Scalar);
            let width = buffer.put_str(Pos { x: 0, y: 0 }, &value, [255; 3], [0; 3], 0, Rect::new(0, 0, size.width, size.height));
            let mut patch = AnsiPatch::default();
            emit_runs(&buffer, &[DiffRun { x: 0, y: 0, len: width }], &mut patch);
            raw.push(record(vec![("text", text(&value)), ("patch", text(&patch.0))]));
            projection.push(record(vec![("text", text(&value)), ("width", number(width)), ("rowText", text(buffer.row_text(0).trim_end())), ("patchNamesText", Json::Bool(patch.0.contains(&value)))]));
        }
        with_raw(list(raw), list(projection))
    }
}

/// 🧪️ Subject role only — the oracle is pyte in `🐍️.py`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("incremental-equals-full", subject::incremental_equals_full)
        .subject("incremental-equals-full-emulated", subject::incremental_equals_full_emulated)
        .subject("stale-patch-detected", subject::stale_patch_detected)
        .subject("mutation-after-first-frame", subject::mutation_after_first_frame)
        .subject("minimal-patch", subject::minimal_patch)
        .subject("scalar-width-default", subject::scalar_width_default)
        .subject("combining-marks-survive", subject::combining_marks_survive);
    built
}
