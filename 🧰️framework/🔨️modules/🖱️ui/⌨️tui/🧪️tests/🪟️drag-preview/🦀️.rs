//! 🪟️ Subject adapter of the window drag preview case: the engine, the window chrome and the docking layout answer every scenario with the preview they paint, the drop they commit and the chips they lay out, and hand their rectangles and chip cells to the oracle as raw bytes.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the oracle adapter: string-width measures the glyph and the dimensions of the dragged tab and compares the preview with the committed chip
//! @see https://github.com/sindresorhus/string-width

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_styling::appearance::AppearanceName;
    use semio_ui_tui_core::cell::CellBuffer;
    use semio_ui_tui_core::docking::{DockPlacement, WindowStackCorner};
    use semio_ui_tui_core::event::{Event, Key, KeyEvent, MouseButton, MouseEvent, MouseKind};
    use semio_ui_tui_core::geometry::{Pos, Rect, Size};
    use semio_ui_tui_core::signal::WidgetSignal;
    use semio_ui_tui_core::text::display_width;
    use semio_ui_tui_core::theme::{GlyphSet, Status, Theme};
    use semio_ui_tui_engine::Tui;
    use semio_ui_tui_frame::chrome::{shell, window_chip_layout, ChromeState, FooterState, NavbarState, Shell, TabKind, WindowState};
    use semio_ui_tui_frame::layout::{activate_stack_tab, create_default_layout, dock_window, push_window_to_stack, set_window_title, stack_hosting, stack_windows, window_node, Axis, WindowLayout};
    use semio_ui_tui_frame::scene::{Node, NodeContent, NodeId};

    const FIXTURE: &str = "shared://🪟️drag-preview/🔣️.json";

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

    fn flag(document: &Json, key: &str) -> bool {
        matches!(document.get(key), Some(Json::Bool(true)))
    }

    fn with_raw(raw: &Json, projection: Json) -> Result<Outcome, String> {
        Ok(Outcome::with_raw(raw.to_string().into_bytes(), projection))
    }

    fn step(trace: &mut Vec<Json>, label: &str, value: impl std::fmt::Debug) {
        trace.push(text(&format!("{label}={value:?}")));
    }

    fn done(trace: Vec<Json>) -> Result<Outcome, String> {
        Ok(Outcome::projection(list(trace)))
    }

    fn pointer(kind: MouseKind, pos: Pos) -> Event {
        Event::Mouse(MouseEvent { kind, pos, mods: 0, clicks: 1 })
    }

    fn rect_of(rect: Rect) -> Json {
        list([rect.x, rect.y, rect.width, rect.height].iter().map(|part| number(*part)).collect())
    }

    fn world(size: Size, weights: [f64; 2], peer: bool, same_stack: bool, compact: bool, glyphs: GlyphSet, overflow: bool) -> (Tui, Shell, WindowLayout, NodeId, NodeId) {
        let mut theme = Theme::new(AppearanceName::Dark);
        theme.set_glyphs(glyphs);
        let mut tui = Tui::new(size, theme);
        let mut layout = create_default_layout(&if same_stack { vec!["source".into()] } else { vec!["source".into(), "target".into()] }, Axis::Horizontal, Some(&weights), Some(&["Source".into(), "Target".into()]));
        if same_stack {
            push_window_to_stack(&mut layout, "source", window_node("target".into(), Some("Target".into()), None));
        }
        if peer {
            push_window_to_stack(&mut layout, "source", window_node("peer".into(), Some("Peer".into()), None));
        }
        if overflow {
            for index in 0..8 {
                push_window_to_stack(&mut layout, "target", window_node(format!("extra{index}"), Some(format!("Long target label {index}")), None));
            }
        }
        let mut ids: Vec<String> = vec!["source".into(), "target".into()];
        if peer {
            ids.push("peer".into());
        }
        if overflow {
            ids.extend((0..8).map(|index| format!("extra{index}")));
        }
        let initial = create_default_layout(&ids, Axis::Horizontal, None, None);
        let mut built = shell(&mut tui.scene, NavbarState { left: vec![], center: vec![], right: vec![] }, FooterState { hints: vec![], status: String::new() }, &initial);
        activate_stack_tab(&mut layout, "target");
        activate_stack_tab(&mut layout, "source");
        for (_, node) in &built.windows {
            if let Some(ChromeState::Window(state)) = tui.scene.node_mut(*node).chrome() {
                state.compact = compact;
            }
        }
        built.remount(&mut tui.scene, &layout);
        tui.render_full();
        let source = built.windows.iter().find(|(id, _)| id == "source").map(|found| found.1).expect("source window");
        let target = if same_stack { source } else { built.windows.iter().find(|(id, _)| id == "target").map(|found| found.1).expect("target window") };
        (tui, built, layout, source, target)
    }

    fn default_world() -> (Tui, Shell, WindowLayout, NodeId, NodeId) {
        world(Size { width: 100, height: 40 }, [1.0, 1.0], false, false, false, GlyphSet::Unicode, false)
    }

    fn window_state(tui: &Tui, node: NodeId) -> Option<&WindowState> {
        match &tui.scene.node(node).content {
            NodeContent::Chrome(ChromeState::Window(state)) => Some(state),
            _ => None,
        }
    }

    fn active_chip(tui: &Tui, node: NodeId) -> (Rect, Pos) {
        let rect = tui.scene.rect(node);
        let state = window_state(tui, node).expect("window chrome");
        let layout = window_chip_layout(state, rect);
        let (group, tab) = layout.groups.iter().find_map(|group| group.tabs.iter().find(|tab| tab.kind == TabKind::Tab && tab.index == state.active_stack_tab).map(|tab| (group, tab))).expect("active tab visible");
        (layout.chip_rect(group.corner, tab, rect), Pos { x: tab.x + 1, y: layout.text_y(group.corner, rect) })
    }

    fn chip_rows(frame: &CellBuffer, chip: Rect) -> Vec<String> {
        (chip.y..chip.y + chip.height).map(|y| (chip.x..chip.x + chip.width).map(|x| frame.get(x, y).map_or('?', |cell| cell.ch)).collect()).collect()
    }

    fn stray_cells(frame: &CellBuffer, size: Size, chip: Rect) -> usize {
        (0..size.height).flat_map(|y| (0..size.width).map(move |x| (x, y))).filter(|(x, y)| !chip.contains(Pos { x: *x, y: *y }) && frame.get(*x, *y).is_some_and(|cell| matches!(cell.ch, '+' | ':'))).count()
    }

    fn docked(signals: &[(NodeId, WidgetSignal)]) -> Option<(String, String, DockPlacement, usize)> {
        signals.iter().find_map(|(_, signal)| match signal {
            WidgetSignal::WindowDocked { source, target, placement, tab_index } => Some((source.clone(), target.clone(), *placement, *tab_index)),
            _ => None,
        })
    }

    pub fn window_drag_grips(_: &Context<'_>) -> Result<Outcome, String> {
        let mut raw = Vec::new();
        let mut rows = Vec::new();
        for (name, glyphs) in [("unicode", GlyphSet::Unicode), ("ascii", GlyphSet::Ascii)] {
            for label in ["Drag window", "Fenster ziehen"] {
                let (mut tui, _built, _layout, source, _) = world(Size { width: 100, height: 40 }, [1.0, 1.0], false, false, false, glyphs, false);
                let (chip, grip) = active_chip(&tui, source);
                if let Some(ChromeState::Window(state)) = tui.scene.node_mut(source).chrome() {
                    state.labels.close = "close".into();
                    state.labels.maximize = "maximize".into();
                    state.labels.drag = label.into();
                }
                tui.render();
                let glyph = tui.frame().get(grip.x, grip.y).map_or(' ', |cell| cell.ch).to_string();
                let rect = tui.scene.rect(source);
                let NodeContent::Chrome(chrome) = &tui.scene.node(source).content else { return Err("window chrome expected".into()) };
                let not_a_control = chrome.window_control_at(rect, grip).is_none();
                let targets_tab = chrome.window_target(rect, grip).is_some();
                let tooltip = chrome.tooltip(rect, grip);
                let chips = window_chip_layout(window_state(&tui, source).ok_or("window state expected")?, rect);
                let tab = chips.groups.iter().flat_map(|group| &group.tabs).find(|tab| tab.kind == TabKind::Tab && tab.index == 0).ok_or("first tab expected")?;
                let (close, maximize) = (tab.close_x.ok_or("close expected")?, tab.maximize_x.ok_or("maximize expected")?);
                let mut independent = chrome.window_control_at(rect, Pos { x: close, y: grip.y }) == Some(WidgetSignal::WindowClose(0)) && chrome.window_control_at(rect, Pos { x: maximize, y: grip.y }) == Some(WidgetSignal::WindowMaximize(0));
                for (x, signal) in [(close, WidgetSignal::WindowClose(0)), (maximize, WidgetSignal::WindowMaximize(0))] {
                    independent &= tui.dispatch(&pointer(MouseKind::Down(MouseButton::Left), Pos { x, y: grip.y })).contains(&(source, signal)) && !tui.dragging_window();
                }
                let signals = tui.dispatch(&pointer(MouseKind::Down(MouseButton::Left), grip));
                let begins = signals.iter().any(|(_, signal)| matches!(signal, WidgetSignal::WindowTabActivated(0))) && tui.dragging_window();
                let cancelled = tui.cancel_pointer();
                raw.push(record(vec![("glyphs", text(name)), ("label", text(label)), ("grip", text(&glyph))]));
                rows.push(record(vec![
                    ("glyphs", text(name)),
                    ("label", text(label)),
                    ("grip", text(&glyph)),
                    ("gripCells", number(display_width(&glyph) as f64)),
                    ("paddingColumn", number(grip.x.saturating_sub(chip.x))),
                    ("tooltip", tooltip.as_deref().map_or(Json::Null, text)),
                    ("gripIsNotAControl", Json::Bool(not_a_control)),
                    ("gripTargetsTab", Json::Bool(targets_tab)),
                    ("closeMaximizeIndependent", Json::Bool(independent)),
                    ("dragBegins", Json::Bool(begins)),
                    ("cancelled", Json::Bool(cancelled)),
                ]));
            }
        }
        with_raw(&list(raw), list(rows))
    }

    pub fn preview_matches_committed_drop(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let mut raw = Vec::new();
        let mut rows = Vec::new();
        for case in document.array("cases") {
            let name = case.str("name");
            let dimensions = case.array("size");
            let weights = case.array("weights");
            let at = |items: &[Json], index: usize| match items.get(index) {
                Some(Json::Number(found)) => *found,
                _ => 0.0,
            };
            let size = Size { width: at(&dimensions, 0) as u16, height: at(&dimensions, 1) as u16 };
            let (mut tui, mut built, mut layout, source, target) = world(size, [at(&weights, 0), at(&weights, 1)], flag(&case, "sourcePeer"), flag(&case, "sameStack"), flag(&case, "compact"), GlyphSet::Unicode, flag(&case, "overflow"));
            let (_, grip) = active_chip(&tui, source);
            tui.dispatch(&pointer(MouseKind::Down(MouseButton::Left), grip));
            let area = tui.scene.rect(target);
            let placement = case.str("placement");
            let pos = match placement.as_str() {
                "top-left" => Pos { x: area.x + 12.min(area.width - 2), y: area.y + 1 },
                "top-right" => Pos { x: area.x + area.width - 2, y: area.y + u16::from(area.height > 3) },
                "bottom-left" => Pos { x: area.x + 1, y: area.y + area.height - 2 },
                "bottom-right" => Pos { x: area.x + area.width - 2, y: area.y + area.height - 2 },
                "left" => Pos { x: area.x + 1, y: area.y + area.height / 2 },
                "right" => Pos { x: area.x + area.width - 2, y: area.y + area.height / 2 },
                "top" => Pos { x: area.x + area.width / 2, y: area.y + 3 },
                "bottom" => Pos { x: area.x + area.width / 2, y: area.y + area.height - 4 },
                "reorder" => {
                    let chips = window_chip_layout(window_state(&tui, target).ok_or("window state expected")?, area);
                    let tab = chips.groups.iter().flat_map(|group| &group.tabs).find(|tab| tab.kind == TabKind::Tab && tab.index == 1).ok_or("second tab expected")?;
                    Pos { x: tab.x + tab.interior_width, y: area.y + 1 }
                }
                "overflow-next" => {
                    let chips = window_chip_layout(window_state(&tui, target).ok_or("window state expected")?, area);
                    let tab = chips.groups.iter().flat_map(|group| &group.tabs).find(|tab| matches!(tab.kind, TabKind::OverflowNext(_))).ok_or("visible next overflow arrow expected")?;
                    Pos { x: tab.x + 2, y: area.y + 1 }
                }
                other => return Err(format!("unknown placement {other}")),
            };
            let proposed = tui.dispatch(&pointer(MouseKind::Drag(MouseButton::Left), pos));
            let corner = if placement == "overflow-next" { Json::Bool(proposed.iter().any(|(_, signal)| matches!(signal, WidgetSignal::WindowDockPreview { placement: DockPlacement::Corner(WindowStackCorner::TopLeft), .. }))) } else { Json::Null };
            let shown = tui.docking_preview();
            let preview_rect = shown.map_or(Rect::new(0, 0, 0, 0), |found| found.1);
            tui.render();
            let preview = tui.frame().clone();
            let signals = tui.dispatch(&pointer(MouseKind::Up(MouseButton::Left), pos));
            let drop = docked(&signals);
            let applied = drop.as_ref().is_some_and(|(from, onto, placement, index)| dock_window(&mut layout, from, onto, *placement, *index));
            built.remount(&mut tui.scene, &layout);
            tui.render();
            let (chip, _) = active_chip(&tui, source);
            let cleared = tui.docking_preview().is_none();
            raw.push(record(vec![
                ("name", text(&name)),
                ("previewRect", rect_of(preview_rect)),
                ("committedRect", rect_of(chip)),
                ("previewChip", list(chip_rows(&preview, chip).iter().map(|row| text(row)).collect())),
                ("committedChip", list(chip_rows(tui.frame(), chip).iter().map(|row| text(row)).collect())),
                ("stray", number(stray_cells(&preview, size, chip) as f64)),
                ("previewShown", Json::Bool(shown.is_some())),
                ("committedDrop", Json::Bool(drop.is_some())),
                ("dockApplied", Json::Bool(applied)),
                ("previewCleared", Json::Bool(cleared)),
                ("occupiedCorner", corner.clone()),
            ]));
            rows.push(record(vec![
                ("name", text(&name)),
                ("previewShown", Json::Bool(shown.is_some())),
                ("committedDrop", Json::Bool(drop.is_some())),
                ("dockApplied", Json::Bool(applied)),
                ("rectsEqual", Json::Bool(preview_rect == chip)),
                ("glyphsEqual", Json::Bool(chip_rows(&preview, chip) == chip_rows(tui.frame(), chip))),
                ("strayOutside", number(stray_cells(&preview, size, chip) as f64)),
                ("previewCleared", Json::Bool(cleared)),
                ("occupiedCorner", corner),
            ]));
        }
        with_raw(&list(raw), list(rows))
    }

    pub fn proposed_tab_dimensions(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let label = document.get("chip").map(|chip| chip.str("label")).unwrap_or_default();
        let mut raw = Vec::new();
        let mut rows = Vec::new();
        for compact in [false, true] {
            let (tui, _, _, source, _) = world(Size { width: 100, height: if compact { 7 } else { 40 } }, [1.0, 1.0], false, false, compact, GlyphSet::Unicode, false);
            let (chip, _) = active_chip(&tui, source);
            raw.push(record(vec![("compact", Json::Bool(compact)), ("label", text(&label))]));
            rows.push(record(vec![("compact", Json::Bool(compact)), ("width", number(chip.width)), ("height", number(chip.height))]));
        }
        with_raw(&list(raw), list(rows))
    }

    pub fn cancel_keeps_layout(_: &Context<'_>) -> Result<Outcome, String> {
        let (mut tui, _built, layout, source, target) = world(Size { width: 100, height: 40 }, [1.0, 3.0], false, false, false, GlyphSet::Unicode, false);
        let (_, grip) = active_chip(&tui, source);
        let mut trace = Vec::new();
        tui.dispatch(&pointer(MouseKind::Down(MouseButton::Left), grip));
        let area = tui.scene.rect(target);
        tui.dispatch(&pointer(MouseKind::Drag(MouseButton::Left), Pos { x: area.x + area.width - 2, y: area.y + 1 }));
        step(&mut trace, "preview-shown", tui.docking_preview().is_some());
        tui.dispatch(&Event::Key(KeyEvent { key: Key::Esc, mods: 0 }));
        step(&mut trace, "dragging-after-escape", tui.dragging_window());
        step(&mut trace, "preview-after-escape", tui.docking_preview().is_some());
        step(&mut trace, "source-stack-size", stack_hosting(&layout, "source").map(|stack| stack_windows(&stack).len()));
        done(trace)
    }

    pub fn held_preview_refreshes(_: &Context<'_>) -> Result<Outcome, String> {
        let (mut tui, mut built, mut layout, source, target) = world(Size { width: 140, height: 40 }, [1.0, 3.0], false, false, false, GlyphSet::Unicode, false);
        let mut trace = Vec::new();
        let (_, grip) = active_chip(&tui, source);
        tui.dispatch(&pointer(MouseKind::Down(MouseButton::Left), grip));
        let area = tui.scene.rect(target);
        let pos = Pos { x: area.x + area.width - 2, y: area.y + 1 };
        tui.dispatch(&pointer(MouseKind::Drag(MouseButton::Left), pos));
        tui.render();
        let original = tui.docking_preview().map(|found| found.1).ok_or("preview expected")?;
        step(&mut trace, "title-set", set_window_title(&mut layout, "source", Some("Renamed source".into())));
        built.set_status(&mut tui.scene, "source", Some(Status::Running));
        built.remount(&mut tui.scene, &layout);
        tui.tick(250);
        tui.render();
        let refreshed = tui.docking_preview().map(|found| found.1).ok_or("preview expected")?;
        step(&mut trace, "preview-width-changed", original.width != refreshed.width);
        step(&mut trace, "still-dragging", tui.dragging_window());
        let preview = tui.frame().clone();
        let signals = tui.dispatch(&pointer(MouseKind::Up(MouseButton::Left), pos));
        let (from, onto, placement, index) = docked(&signals).ok_or("drop expected")?;
        step(&mut trace, "dock-applied", dock_window(&mut layout, &from, &onto, placement, index));
        built.remount(&mut tui.scene, &layout);
        tui.render();
        let (committed, _) = active_chip(&tui, source);
        step(&mut trace, "rect-equals-committed", refreshed == committed);
        step(&mut trace, "glyphs-equal", chip_rows(&preview, committed) == chip_rows(tui.frame(), committed));
        done(trace)
    }

    pub fn repeated_ids_scope_to_canvas(_: &Context<'_>) -> Result<Outcome, String> {
        let (mut tui, _first, first_layout, first_source, _) = world(Size { width: 160, height: 60 }, [1.0, 3.0], false, false, false, GlyphSet::Unicode, false);
        let mut layout = create_default_layout(&["source".into(), "target".into()], Axis::Horizontal, Some(&[1.0, 3.0]), Some(&["Second source".into(), "Second target".into()]));
        let mut built = shell(&mut tui.scene, NavbarState { left: vec![], center: vec![], right: vec![] }, FooterState { hints: vec![], status: String::new() }, &layout);
        built.remount(&mut tui.scene, &layout);
        tui.render_full();
        let find = |built: &Shell, id: &str| built.windows.iter().find(|(name, _)| name == id).map(|found| found.1).ok_or(format!("{id} window expected"));
        let (source, target) = (find(&built, "source")?, find(&built, "target")?);
        let first_rect = tui.scene.rect(first_source);
        let canvas = tui.scene.rect(built.canvas);
        let mut trace = Vec::new();
        let (_, grip) = active_chip(&tui, source);
        tui.dispatch(&pointer(MouseKind::Down(MouseButton::Left), grip));
        let area = tui.scene.rect(target);
        let pos = Pos { x: area.x + area.width - 2, y: area.y + 1 };
        tui.dispatch(&pointer(MouseKind::Drag(MouseButton::Left), pos));
        tui.render();
        let preview_rect = tui.docking_preview().map(|found| found.1).ok_or("preview expected")?;
        step(&mut trace, "preview-inside-second-canvas", canvas.contains(Pos { x: preview_rect.x, y: preview_rect.y }));
        let preview = tui.frame().clone();
        let signals = tui.dispatch(&pointer(MouseKind::Up(MouseButton::Left), pos));
        let (from, onto, placement, index) = docked(&signals).ok_or("drop expected")?;
        step(&mut trace, "dock-applied", dock_window(&mut layout, &from, &onto, placement, index));
        built.remount(&mut tui.scene, &layout);
        tui.render();
        let (committed, _) = active_chip(&tui, source);
        step(&mut trace, "rect-equals-committed", preview_rect == committed);
        step(&mut trace, "glyphs-equal", chip_rows(&preview, committed) == chip_rows(tui.frame(), committed));
        step(&mut trace, "first-canvas-rect-unchanged", tui.scene.rect(first_source) == first_rect);
        step(&mut trace, "first-stack-size", stack_hosting(&first_layout, "source").map(|stack| stack_windows(&stack).len()));
        let (_, first_grip) = active_chip(&tui, first_source);
        tui.dispatch(&pointer(MouseKind::Down(MouseButton::Left), first_grip));
        step(&mut trace, "cross-canvas-dragging", tui.dragging_window());
        step(&mut trace, "cross-canvas-position-in-second", tui.scene.rect(source).contains(pos));
        tui.dispatch(&pointer(MouseKind::Drag(MouseButton::Left), pos));
        step(&mut trace, "cross-canvas-preview", tui.docking_preview().is_some());
        let crossed = tui.dispatch(&pointer(MouseKind::Up(MouseButton::Left), pos));
        step(&mut trace, "cross-canvas-docked", docked(&crossed).is_some());
        step(&mut trace, "first-rect-after-cross", tui.scene.rect(first_source) == first_rect);
        done(trace)
    }

    pub fn removed_source_cancels_drag(_: &Context<'_>) -> Result<Outcome, String> {
        let (mut tui, _built, _layout, source, _) = default_world();
        let mut trace = Vec::new();
        let (_, grip) = active_chip(&tui, source);
        tui.dispatch(&pointer(MouseKind::Down(MouseButton::Left), grip));
        step(&mut trace, "dragging-held", tui.dragging_window());
        tui.scene.remove(source);
        tui.render();
        step(&mut trace, "dragging-after-remove", tui.dragging_window());
        step(&mut trace, "preview-after-remove", tui.docking_preview().is_some());
        done(trace)
    }

    pub fn overflow_keeps_active_chip_and_controls(_: &Context<'_>) -> Result<Outcome, String> {
        let mut state = WindowState::new("Source").with_stack_tabs(vec!["Target".into(), "Source".into(), "Long neighboring target".into()], 1);
        state.tab_ids = vec!["target".into(), "source".into(), "neighbor".into()];
        state.peers = 3;
        let mut trace = Vec::new();
        let layout = window_chip_layout(&state, Rect::new(0, 0, 18, 12));
        let tab = layout.groups.iter().flat_map(|group| &group.tabs).find(|tab| tab.kind == TabKind::Tab && tab.index == 1).ok_or("active source chip expected")?;
        step(&mut trace, "active-controls", (tab.close_x.is_some(), tab.maximize_x.is_some(), tab.drag_x.is_some()));
        step(&mut trace, "active-width", tab.interior_width + 2);
        let arrows: Vec<_> = layout.groups.iter().flat_map(|group| &group.tabs).filter(|tab| matches!(tab.kind, TabKind::OverflowPrev(_) | TabKind::OverflowNext(_))).collect();
        step(&mut trace, "arrow-count", arrows.len());
        step(&mut trace, "arrows-are-single-glyphs", arrows.iter().all(|arrow| arrow.interior_width == 1));
        let narrow = window_chip_layout(&state, Rect::new(0, 0, 12, 12));
        step(&mut trace, "narrow-arrow-count", narrow.groups.iter().flat_map(|group| &group.tabs).filter(|tab| matches!(tab.kind, TabKind::OverflowPrev(_) | TabKind::OverflowNext(_))).count());
        step(&mut trace, "narrow-active-controls", narrow.groups.iter().flat_map(|group| &group.tabs).any(|tab| tab.kind == TabKind::Tab && tab.index == 1 && tab.close_x.is_some() && tab.maximize_x.is_some() && tab.drag_x.is_some()));
        done(trace)
    }

    pub fn mount_scope_requires_live_canvas(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let mut rows = Vec::new();
        for row in document.array("mountScope") {
            let (mut tui, built, _layout, source, target) = default_world();
            let other = tui.scene.add(tui.scene.root(), Node::new(NodeContent::Box));
            if !flag(&row, "canvasAlive") {
                tui.scene.remove(built.canvas);
            }
            let actual = tui.scene.window_layout_containing(if flag(&row, "firstKnown") { source } else { other }, if flag(&row, "secondKnown") { target } else { other });
            let members = actual.as_ref().is_some_and(|(_, canvas, windows)| *canvas == built.canvas && windows.iter().any(|(_, node)| *node == source) && windows.iter().any(|(_, node)| *node == target));
            rows.push(record(vec![("name", text(&row.str("name"))), ("matched", Json::Bool(actual.is_some())), ("membersAreTheCanvasWindows", Json::Bool(actual.is_none() || members))]));
        }
        Ok(Outcome::projection(list(rows)))
    }
}

/// 🧪️ Subject role only — the oracle is string-width in `🟦️.ts`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("window-drag-grips", subject::window_drag_grips)
        .subject("preview-matches-committed-drop", subject::preview_matches_committed_drop)
        .subject("proposed-tab-dimensions", subject::proposed_tab_dimensions)
        .subject("overflow-keeps-active-chip-and-controls", subject::overflow_keeps_active_chip_and_controls)
        .subject("cancel-keeps-layout", subject::cancel_keeps_layout)
        .subject("held-preview-refreshes", subject::held_preview_refreshes)
        .subject("repeated-ids-scope-to-canvas", subject::repeated_ids_scope_to_canvas)
        .subject("removed-source-cancels-drag", subject::removed_source_cancels_drag)
        .subject("mount-scope-requires-live-canvas", subject::mount_scope_requires_live_canvas);
    built
}
