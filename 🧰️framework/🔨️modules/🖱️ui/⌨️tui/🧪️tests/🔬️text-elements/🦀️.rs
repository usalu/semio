//! 🔬️ Subject adapter of the text and list elements case: the widget states of `semio-ui-tui-widgets` answer every scenario with the signals they emit and the cells they paint, and hand their text, caret and tree rows to the oracle as raw bytes.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the oracle adapter: Intl.Segmenter for clusters, d3-hierarchy for the ancestors of a filter match and string-width for cells
//! @see https://github.com/d3/d3-hierarchy

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_styling::appearance::AppearanceName;
    use semio_ui_tui_core::cell::{attr, Cell, CellBuffer};
    use semio_ui_tui_core::event::{mods, Key, KeyEvent, MouseButton, MouseEvent, MouseKind};
    use semio_ui_tui_core::geometry::{Pos, Rect, Size};
    use semio_ui_tui_core::signal::{CursorShape, WidgetSignal};
    use semio_ui_tui_core::text::{display_width, display_width_in, WidthMode};
    use semio_ui_tui_core::theme::{GlyphSet, Role, Status, Theme};
    use semio_ui_tui_widgets::widget::{DividerState, InputState, ListState, LogState, ProgressState, ScrollableState, SelectState, TableAlign, TableColumn, TableRow, TableState, ToggleState, TreeItem, TreeState, WidgetState, WizardState};
    use std::time::Instant;

    const FIXTURE: &str = "shared://🔬️text-elements/🔣️.json";
    const PLATFORM: &str = "\u{1f5a5}\u{fe0f}platform";
    const REPO_PATH: &str = "\u{1f9f0}\u{fe0f}framework/\u{1f528}\u{fe0f}modules/\u{1f5a5}\u{fe0f}platform/\u{2328}\u{fe0f}tui";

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

    fn strings(items: &[String]) -> Json {
        list(items.iter().map(|item| text(item)).collect())
    }

    fn figure(document: &Json, key: &str) -> f64 {
        match document.get(key) {
            Some(Json::Number(found)) => *found,
            _ => 0.0,
        }
    }

    fn section(document: &Json, key: &str) -> Json {
        document.get(key).cloned().unwrap_or(Json::Null)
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

    fn theme() -> Theme {
        Theme::new(AppearanceName::Dark)
    }

    fn key(key: Key) -> KeyEvent {
        KeyEvent { key, mods: 0 }
    }

    fn press(x: u16, y: u16, clicks: u8) -> MouseEvent {
        MouseEvent { kind: MouseKind::Down(MouseButton::Left), pos: Pos { x, y }, mods: 0, clicks }
    }

    fn wheel(x: u16, y: u16, dy: i16) -> MouseEvent {
        MouseEvent { kind: MouseKind::Scroll { dx: 0, dy }, pos: Pos { x, y }, mods: 0, clicks: 0 }
    }

    fn paint(widget: &WidgetState, rect: Rect, focused: bool) -> CellBuffer {
        let mut buf = CellBuffer::new(Size { width: rect.x + rect.width, height: rect.y + rect.height }, Cell::blank([0, 0, 0], [0, 0, 0]));
        widget.paint(&theme(), rect, &mut buf, focused);
        buf
    }

    fn rows_of(buf: &CellBuffer, rect: Rect) -> Vec<String> {
        (rect.y..rect.y + rect.height).map(|y| buf.row_text(y).chars().skip(usize::from(rect.x)).collect::<String>().trim_end_matches(['\u{2502}', '\u{2503}']).trim_end().to_string()).collect()
    }

    fn painted(widget: &WidgetState, rect: Rect, focused: bool) -> Vec<String> {
        rows_of(&paint(widget, rect, focused), rect)
    }

    fn names(count: usize) -> Vec<String> {
        (0..count).map(|n| format!("item{n:03}")).collect()
    }

    fn table() -> TableState {
        let columns = vec![TableColumn::new("Name", 0, TableAlign::Left), TableColumn::new("N", 3, TableAlign::Right)];
        let rows = vec![
            TableRow::parent("a", vec!["alpha".into(), "1".into()]),
            TableRow::child("a1", vec!["one".into(), "2".into()], 1),
            TableRow::child("a2", vec!["two".into(), "3".into()], 1),
            TableRow::parent("b", vec!["beta".into(), "4".into()]),
            TableRow::child("b1", vec!["uno".into(), "5".into()], 1),
        ];
        TableState::new(columns, rows)
    }

    fn typed(value: &str, cursor: usize) -> WidgetState {
        WidgetState::Input(InputState { value: value.to_string(), cursor, placeholder: String::new() })
    }

    fn input(widget: &WidgetState) -> (String, usize) {
        match widget {
            WidgetState::Input(found) => (found.value.clone(), found.cursor),
            _ => (String::new(), 0),
        }
    }

    fn forest_items() -> Vec<(&'static str, &'static str, usize)> {
        vec![("dev", "dev", 0), ("dev/puzzle", "puzzle3d", 1), ("dev/puzzle/react", "react", 2), ("dev/puzzle/wgpu", "wgpu", 2), ("dev/quiz", "quiz", 1), ("test", "test", 0), ("test/unit", "unit", 1)]
    }

    fn forest() -> TreeState {
        TreeState::new(forest_items().into_iter().map(|(id, label, depth)| TreeItem::new(id, label, depth)).collect())
    }

    fn visible(widget: &WidgetState) -> Vec<String> {
        let WidgetState::Tree(tree) = widget else { return Vec::new() };
        (0..tree.count()).filter_map(|row| tree.row_item(row)).filter_map(|item| tree.item(item)).map(|item| item.id.clone()).collect()
    }

    fn selected_item(widget: &WidgetState) -> Option<usize> {
        match widget {
            WidgetState::Tree(tree) => tree.selected_item(),
            _ => None,
        }
    }

    fn type_into(widget: &mut WidgetState, query: &str) {
        for c in query.chars() {
            widget.on_key(&key(Key::Char(c)));
        }
    }

    fn within(started: Instant, budget: f64) -> bool {
        started.elapsed().as_secs_f64() * 1000.0 < budget
    }

    fn budget(document: &Json) -> f64 {
        figure(&section(document, "budgetMs"), if cfg!(debug_assertions) { "debug" } else { "release" })
    }

    pub fn press_selects_double_press_activates(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let rect = Rect::new(0, 0, 12, 5);
        let mut widget = WidgetState::List(ListState::new(names(30)));
        paint(&widget, rect, true);
        step(&mut trace, "list-press", widget.on_mouse(rect, &press(3, 2, 1)));
        step(&mut trace, "list-double", widget.on_mouse(rect, &press(3, 2, 2)));
        step(&mut trace, "list-enter", widget.on_key(&key(Key::Enter)));
        let rect = Rect::new(2, 1, 20, 6);
        let mut widget = WidgetState::Wizard(WizardState::new(names(40)));
        paint(&widget, rect, true);
        step(&mut trace, "wizard-press", widget.on_mouse(rect, &press(5, 3, 1)));
        step(&mut trace, "wizard-double", widget.on_mouse(rect, &press(5, 3, 2)));
        step(&mut trace, "wizard-filter-row", widget.on_mouse(rect, &press(5, 1, 1)));
        let rect = Rect::new(0, 0, 24, 9);
        let mut widget = WidgetState::Table(table());
        paint(&widget, rect, true);
        step(&mut trace, "table-press", widget.on_mouse(rect, &press(3, 4, 1)));
        step(&mut trace, "table-hairline", widget.on_mouse(rect, &press(3, 5, 1)));
        step(&mut trace, "table-double", widget.on_mouse(rect, &press(3, 4, 2)));
        step(&mut trace, "table-parent-double", widget.on_mouse(rect, &press(3, 2, 2)));
        step(&mut trace, "table-parent-collapsed", matches!(&widget, WidgetState::Table(found) if !found.rows[0].expanded));
        step(&mut trace, "table-hover", widget.set_hover(rect, Some(Pos { x: 2, y: 4 })));
        let right = MouseEvent { kind: MouseKind::Down(MouseButton::Right), pos: Pos { x: 3, y: 2 }, mods: 0, clicks: 1 };
        step(&mut trace, "table-context", widget.on_mouse(rect, &right));
        let rect = Rect::new(0, 0, 24, 8);
        let mut widget = WidgetState::Tree(forest());
        paint(&widget, rect, true);
        step(&mut trace, "tree-marker", widget.on_mouse(rect, &press(0, 1, 1)));
        step(&mut trace, "tree-press", widget.on_mouse(rect, &press(8, 3, 1)));
        step(&mut trace, "tree-double", widget.on_mouse(rect, &press(8, 3, 2)));
        done(trace)
    }

    pub fn list_keys_wheel_hover_and_scroll_bar(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let rect = Rect::new(0, 0, 12, 5);
        let mut widget = WidgetState::List(ListState::new(names(30)));
        paint(&widget, rect, true);
        widget.on_mouse(rect, &press(3, 2, 1));
        for _ in 0..6 {
            widget.on_key(&key(Key::Down));
        }
        step(&mut trace, "last-row-after-down", painted(&widget, rect, true)[4].clone());
        for _ in 0..3 {
            widget.on_key(&key(Key::Up));
        }
        let after_up = paint(&widget, rect, true);
        step(&mut trace, "rows-after-up", rows_of(&after_up, rect));
        step(&mut trace, "highlight-moved-up", after_up.get(0, 1).is_some_and(|cell| cell.bg == theme().role(Role::ActiveBase)));
        let mut widget = WidgetState::List(ListState::new(names(30)));
        paint(&widget, rect, true);
        step(&mut trace, "page-down", widget.on_key(&key(Key::PageDown)));
        step(&mut trace, "page-up", widget.on_key(&key(Key::PageUp)));
        step(&mut trace, "end", widget.on_key(&key(Key::End)));
        step(&mut trace, "end-again", widget.on_key(&key(Key::End)));
        step(&mut trace, "home", widget.on_key(&key(Key::Home)));
        step(&mut trace, "wheel", widget.on_mouse(rect, &wheel(2, 2, 2)));
        step(&mut trace, "first-row-after-wheel", painted(&widget, rect, true)[0].clone());
        step(&mut trace, "down", widget.on_key(&key(Key::Down)));
        step(&mut trace, "first-row-after-key", painted(&widget, rect, true)[0].clone());
        step(&mut trace, "hover", widget.set_hover(rect, Some(Pos { x: 4, y: 3 })));
        step(&mut trace, "hover-same-row", widget.set_hover(rect, Some(Pos { x: 5, y: 3 })));
        step(&mut trace, "hover-colour", paint(&widget, rect, true).get(0, 3).is_some_and(|cell| cell.bg == theme().role(Role::HoverInteractive)));
        step(&mut trace, "hover-leave", widget.set_hover(rect, None));
        let bar = paint(&widget, rect, true);
        step(&mut trace, "scroll-bar-thumb", (0..5).any(|y| bar.get(11, y).is_some_and(|cell| cell.ch == '\u{2503}')));
        done(trace)
    }

    pub fn list_toggle_empty_and_status(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let mut widget = WidgetState::List(ListState::new(names(3)));
        step(&mut trace, "space-on", widget.on_key(&key(Key::Char(' '))));
        step(&mut trace, "space-off", widget.on_key(&key(Key::Char(' '))));
        let mut empty = ListState::new(vec![]);
        empty.empty = "nothing here".to_string();
        let mut widget = WidgetState::List(empty);
        let keys = [Key::Up, Key::Down, Key::PageUp, Key::PageDown, Key::Home, Key::End, Key::Enter, Key::Char(' ')];
        step(&mut trace, "empty-keys-silent", keys.iter().all(|pressed| widget.on_key(&key(*pressed)).is_none()));
        let rect = Rect::new(0, 0, 14, 3);
        step(&mut trace, "empty-text", painted(&widget, rect, false)[0].clone());
        step(&mut trace, "empty-press", widget.on_mouse(rect, &press(1, 1, 1)));
        let rect = Rect::new(0, 0, 20, 4);
        let mut state = ListState::new(vec!["build ui".into(), "test ui".into(), "dev ui".into()]);
        state.set_status(0, Some(Status::Success));
        state.set_status(1, Some(Status::Running));
        state.set_status(2, Some(Status::Failure));
        let mut widget = WidgetState::List(state);
        let buf = paint(&widget, rect, false);
        step(&mut trace, "status-rows", rows_of(&buf, rect)[..3].to_vec());
        let colour = |x: u16, y: u16, role: Role| buf.get(x, y).is_some_and(|cell| cell.fg == theme().role(role));
        step(&mut trace, "status-colours", (colour(2, 0, Role::Success), colour(2, 1, Role::Accent), colour(2, 2, Role::Danger)));
        step(&mut trace, "tick-0", widget.tick(0));
        step(&mut trace, "tick-100", widget.tick(100));
        step(&mut trace, "tick-130", widget.tick(130));
        step(&mut trace, "running-row", painted(&widget, rect, false)[1].clone());
        let mut idle = WidgetState::List(ListState::new(names(2)));
        step(&mut trace, "idle-tick", idle.tick(10_000));
        step(&mut trace, "idle-row", painted(&idle, rect, false)[0].clone());
        done(trace)
    }

    pub fn wizard_signals_carry_option_identities(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let options: Vec<String> = ["build ui", "dev ui", "test ui", "dev quiz"].iter().map(|option| option.to_string()).collect();
        let mut widget = WidgetState::Wizard(WizardState::new(options));
        type_into(&mut widget, "dev");
        step(&mut trace, "down", widget.on_key(&key(Key::Down)));
        step(&mut trace, "enter", widget.on_key(&key(Key::Enter)));
        step(&mut trace, "backspace", widget.on_key(&key(Key::Backspace)));
        step(&mut trace, "escape-clears", widget.on_key(&key(Key::Esc)));
        step(&mut trace, "escape-back", widget.on_key(&key(Key::Esc)));
        done(trace)
    }

    pub fn held_backspace_stays(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let mut widget = WidgetState::Wizard(WizardState::new(names(3)));
        step(&mut trace, "backspace-empty", widget.on_key(&key(Key::Backspace)));
        step(&mut trace, "backspace-held", widget.on_key(&key(Key::Backspace)));
        step(&mut trace, "alt-backspace", widget.on_key(&KeyEvent { key: Key::Backspace, mods: mods::ALT }));
        step(&mut trace, "escape", widget.on_key(&key(Key::Esc)));
        done(trace)
    }

    pub fn wizard_paste_and_refresh(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let rect = Rect::new(2, 1, 20, 6);
        let mut widget = WidgetState::Wizard(WizardState::new(names(40)));
        paint(&widget, rect, true);
        step(&mut trace, "paste", widget.on_paste("item03\n9"));
        if let WidgetState::Wizard(wizard) = &widget {
            step(&mut trace, "count", wizard.list.count());
            step(&mut trace, "selected-option", wizard.selected_option());
        }
        let rect = Rect::new(0, 0, 20, 5);
        let mut state = WizardState::new(vec!["a".into(), "b".into(), "c".into()]);
        state.steps.push(("dev".into(), "dev".into()));
        let mut widget = WidgetState::Wizard(state);
        widget.on_key(&key(Key::Down));
        widget.on_key(&key(Key::Down));
        if let WidgetState::Wizard(wizard) = &mut widget {
            wizard.set_options(vec!["z".into(), "c".into(), "a".into()]);
            step(&mut trace, "selected-after-refresh", wizard.selected_option());
        }
        widget.on_key(&key(Key::Char('é')));
        let spec = widget.cursor(rect);
        step(&mut trace, "cursor", spec.map(|found| (found.pos, found.shape == CursorShape::Bar)));
        let rows = painted(&widget, rect, true);
        step(&mut trace, "breadcrumb", rows[0].clone());
        step(&mut trace, "filter-row", rows[1].clone());
        done(trace)
    }

    pub fn wizard_filters_fifty_thousand(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let wizard = section(&document, "wizard");
        let verbs: Vec<String> = wizard.array("verbs").iter().filter_map(|item| if let Json::String(found) = item { Some(found.clone()) } else { None }).collect();
        let (projects, targets) = (figure(&wizard, "projects") as usize, figure(&wizard, "targets") as usize);
        let options: Vec<String> = (0..figure(&wizard, "rows") as usize).map(|n| format!("{} / project{} / target{}", verbs[n % verbs.len()], n % projects, n % targets)).collect();
        let mut widget = WidgetState::Wizard(WizardState::new(options.clone()));
        let rect = Rect::new(0, 0, 60, 20);
        let limit = budget(&wizard);
        let mut fast = true;
        for c in wizard.str("query").chars() {
            let started = Instant::now();
            widget.on_key(&key(Key::Char(c)));
            paint(&widget, rect, true);
            fast &= within(started, limit);
        }
        let count = match &widget {
            WidgetState::Wizard(found) => found.list.count(),
            _ => 0,
        };
        let raw = record(vec![("options", strings(&options)), ("query", text(&wizard.str("query")))]);
        with_raw(&raw, record(vec![("count", number(count as f64)), ("withinBudget", Json::Bool(fast))]))
    }

    pub fn table_survives_stale_selection(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let rect = Rect::new(0, 0, 24, 8);
        let mut stale = table();
        stale.selected = 99;
        let mut widget = WidgetState::Table(stale);
        for pressed in [Key::Down, Key::Up, Key::PageDown, Key::PageUp, Key::Home, Key::End, Key::Left, Key::Right, Key::Enter] {
            widget.on_key(&key(pressed));
        }
        paint(&widget, rect, true);
        step(&mut trace, "stale-survived", true);
        let mut collapsed = table();
        collapsed.selected = 2;
        collapsed.rows[0].expanded = false;
        let mut widget = WidgetState::Table(collapsed);
        step(&mut trace, "hidden-restarts", widget.on_key(&key(Key::Down)).is_some());
        let mut empty = WidgetState::Table(TableState::new(vec![], vec![]));
        step(&mut trace, "empty-silent", [Key::Down, Key::End, Key::Enter].iter().all(|pressed| empty.on_key(&key(*pressed)).is_none()));
        let mut widget = WidgetState::Table(table());
        paint(&widget, rect, true);
        step(&mut trace, "end", widget.on_key(&key(Key::End)));
        step(&mut trace, "home", widget.on_key(&key(Key::Home)));
        done(trace)
    }

    pub fn table_rule_reaches_scroll_track(_: &Context<'_>) -> Result<Outcome, String> {
        let rect = Rect::new(0, 0, 24, 6);
        let buf = paint(&WidgetState::Table(table()), rect, true);
        let rule: String = buf.row_text(1).chars().take(24).collect();
        let mut trace = Vec::new();
        step(&mut trace, "header-rule-whole-width", (rule.chars().all(|c| c == '\u{2500}'), rule.chars().count()));
        done(trace)
    }

    pub fn divider_joins_walls(_: &Context<'_>) -> Result<Outcome, String> {
        let rect = Rect::new(1, 1, 6, 1);
        let mut buf = CellBuffer::new(Size { width: 8, height: 3 }, Cell::blank([0, 0, 0], [0, 0, 0]));
        for y in 0..3 {
            for x in [0, 7] {
                buf.put_border(x, y, Cell { ch: '\u{2502}', fg: [1, 1, 1], bg: [0, 0, 0], attrs: 0, width: 1 });
            }
        }
        WidgetState::Divider(DividerState { label: None }).paint(&theme(), rect, &mut buf, false);
        let mut trace = Vec::new();
        step(&mut trace, "divider-row", buf.row_text(1));
        step(&mut trace, "wall-above", buf.row_text(0).chars().next());
        done(trace)
    }

    pub fn log_scrolls_by_wheel_and_keys(_: &Context<'_>) -> Result<Outcome, String> {
        let mut log = LogState::new(100);
        for n in 0..40 {
            log.push(&format!("line{n}"));
        }
        let rect = Rect::new(0, 0, 12, 6);
        let mut widget = WidgetState::Log(log);
        let mut trace = Vec::new();
        step(&mut trace, "tail", painted(&widget, rect, false)[5].clone());
        widget.on_mouse(rect, &wheel(2, 2, -2));
        step(&mut trace, "wheel-up", painted(&widget, rect, false)[5].clone());
        widget.on_key(&key(Key::Home));
        step(&mut trace, "home", painted(&widget, rect, false)[0].clone());
        widget.on_key(&key(Key::PageDown));
        step(&mut trace, "page-down", painted(&widget, rect, false)[0].clone());
        widget.on_key(&key(Key::End));
        step(&mut trace, "end", painted(&widget, rect, false)[5].clone());
        widget.on_key(&key(Key::PageUp));
        step(&mut trace, "page-up", painted(&widget, rect, false)[5].clone());
        done(trace)
    }

    pub fn caret_crosses_whole_clusters(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let samples: Vec<String> = document.array("clusters").iter().filter_map(|item| if let Json::String(found) = item { Some(found.clone()) } else { None }).collect();
        let mut rows = Vec::new();
        for sample in &samples {
            let mut widget = typed(sample, sample.len());
            let mut left = Vec::new();
            loop {
                let before = input(&widget).1;
                widget.on_key(&key(Key::Left));
                let (value, cursor) = input(&widget);
                if cursor == before {
                    break;
                }
                left.push(text(&value[..cursor]));
            }
            let mut widget = typed(sample, 0);
            let mut right = Vec::new();
            loop {
                let before = input(&widget).1;
                widget.on_key(&key(Key::Right));
                let (value, cursor) = input(&widget);
                if cursor == before {
                    break;
                }
                right.push(text(&value[..cursor]));
            }
            let mut widget = typed(sample, 0);
            widget.on_key(&key(Key::Right));
            widget.on_key(&key(Key::Right));
            widget.on_key(&key(Key::Backspace));
            let backspaced = input(&widget).0;
            let mut widget = typed(sample, 0);
            widget.on_key(&key(Key::Right));
            widget.on_key(&key(Key::Delete));
            let deleted = input(&widget).0;
            rows.push(record(vec![("text", text(sample)), ("left", list(left)), ("right", list(right)), ("backspaced", text(&backspaced)), ("deleted", text(&deleted))]));
        }
        let raw = record(vec![("samples", strings(&samples))]);
        with_raw(&raw, list(rows))
    }

    pub fn caret_repairs_inside_a_character(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let mut widget = typed("ü", 1);
        widget.on_key(&key(Key::Char('x')));
        step(&mut trace, "repaired", input(&widget));
        step(&mut trace, "delete-behind", widget.on_key(&key(Key::Delete)));
        step(&mut trace, "delete-end", widget.on_key(&key(Key::Delete)));
        widget.on_key(&key(Key::Home));
        step(&mut trace, "delete-last", widget.on_key(&key(Key::Delete)));
        done(trace)
    }

    pub fn input_ignores_control_and_edits_words(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let mut widget = typed("", 0);
        step(&mut trace, "ctrl-a", widget.on_key(&KeyEvent { key: Key::Char('a'), mods: mods::CTRL }));
        step(&mut trace, "alt-z", widget.on_key(&KeyEvent { key: Key::Char('z'), mods: mods::ALT }));
        step(&mut trace, "still-empty", input(&widget));
        let mut widget = typed("one two three", 13);
        widget.on_key(&KeyEvent { key: Key::Char('w'), mods: mods::CTRL });
        step(&mut trace, "ctrl-w", input(&widget));
        widget.on_key(&KeyEvent { key: Key::Left, mods: mods::CTRL });
        step(&mut trace, "ctrl-left", input(&widget).1);
        widget.on_key(&KeyEvent { key: Key::Char('k'), mods: mods::CTRL });
        step(&mut trace, "ctrl-k", input(&widget));
        widget.on_key(&KeyEvent { key: Key::Char('u'), mods: mods::CTRL });
        step(&mut trace, "ctrl-u", input(&widget));
        step(&mut trace, "paste", widget.on_paste("a\tb\nc\u{7}"));
        done(trace)
    }

    pub fn input_scrolls_and_click_places_caret(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let rect = Rect::new(3, 1, 8, 1);
        let widget = typed("0123456789abcdef", 16);
        let buf = paint(&widget, rect, true);
        step(&mut trace, "view", rows_of(&buf, rect)[0].clone());
        step(&mut trace, "caret", widget.cursor(rect).map(|spec| spec.pos));
        step(&mut trace, "no-painted-caret", buf.get(10, 1).is_some_and(|cell| cell.attrs & attr::REVERSE == 0));
        let mut widget = typed("0123456789abcdef", 16);
        widget.on_mouse(rect, &press(5, 1, 1));
        step(&mut trace, "click", input(&widget).1);
        let wide = typed("a世b", 1);
        let area = Rect::new(0, 0, 6, 1);
        step(&mut trace, "wide-row", rows_of(&paint(&wide, area, true), area)[0].clone());
        step(&mut trace, "wide-cells", display_width("a世"));
        done(trace)
    }

    pub fn select_cycles_by_key_wheel_and_click(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let rect = Rect::new(0, 0, 24, 1);
        let mut widget = WidgetState::Select(SelectState { label: "L".into(), options: vec!["a".into(), "b".into(), "c".into()], index: 0 });
        step(&mut trace, "end", widget.on_key(&key(Key::End)));
        step(&mut trace, "end-again", widget.on_key(&key(Key::End)));
        step(&mut trace, "home", widget.on_key(&key(Key::Home)));
        step(&mut trace, "page-down", widget.on_key(&key(Key::PageDown)));
        step(&mut trace, "click", widget.on_mouse(rect, &press(2, 0, 1)));
        step(&mut trace, "wheel", widget.on_mouse(rect, &wheel(2, 0, -1)));
        done(trace)
    }

    pub fn tree_expands_and_walks(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let mut widget = WidgetState::Tree(forest());
        step(&mut trace, "closed", visible(&widget));
        step(&mut trace, "right", widget.on_key(&key(Key::Right)));
        step(&mut trace, "opened", visible(&widget));
        step(&mut trace, "right-enters", widget.on_key(&key(Key::Right)));
        step(&mut trace, "right-opens-child", widget.on_key(&key(Key::Right)));
        step(&mut trace, "down", widget.on_key(&key(Key::Down)));
        step(&mut trace, "left-to-parent", widget.on_key(&key(Key::Left)));
        step(&mut trace, "left-collapses", widget.on_key(&key(Key::Left)));
        step(&mut trace, "left-to-root", widget.on_key(&key(Key::Left)));
        step(&mut trace, "enter-folder", widget.on_key(&key(Key::Enter)));
        step(&mut trace, "end", widget.on_key(&key(Key::End)));
        step(&mut trace, "home", widget.on_key(&key(Key::Home)));
        if let WidgetState::Tree(tree) = &mut widget {
            tree.select_item(6);
        }
        step(&mut trace, "enter-leaf", widget.on_key(&key(Key::Enter)));
        done(trace)
    }

    pub fn tree_filter_keeps_ancestors(_: &Context<'_>) -> Result<Outcome, String> {
        let items = forest_items();
        let queries = ["dev wgpu", "u", "puzzle", "quiz unit", "zzz"];
        let mut rows = Vec::new();
        for query in queries {
            let mut widget = WidgetState::Tree(forest());
            type_into(&mut widget, query);
            rows.push(record(vec![("query", text(query)), ("visible", strings(&visible(&widget))), ("selected", selected_item(&widget).map_or(Json::Null, |item| number(item as f64)))]));
        }
        let raw = record(vec![("items", list(items.iter().map(|(id, label, depth)| record(vec![("id", text(id)), ("label", text(label)), ("depth", number(*depth as f64))])).collect())), ("queries", strings(&queries.iter().map(|query| query.to_string()).collect::<Vec<_>>()))]);
        with_raw(&raw, list(rows))
    }

    pub fn tree_clearing_filter_keeps_selection(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let mut widget = WidgetState::Tree(forest());
        type_into(&mut widget, "dev wgpu");
        step(&mut trace, "enter", widget.on_key(&key(Key::Enter)));
        step(&mut trace, "escape", widget.on_key(&key(Key::Esc)));
        step(&mut trace, "revealed", visible(&widget));
        step(&mut trace, "selected", selected_item(&widget));
        done(trace)
    }

    pub fn tree_pointer_toggles_selects_activates(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let rect = Rect::new(0, 0, 24, 8);
        let mut widget = WidgetState::Tree(forest());
        paint(&widget, rect, true);
        step(&mut trace, "marker", widget.on_mouse(rect, &press(0, 1, 1)));
        step(&mut trace, "label", widget.on_mouse(rect, &press(8, 3, 1)));
        step(&mut trace, "double", widget.on_mouse(rect, &press(8, 3, 2)));
        step(&mut trace, "hover", widget.set_hover(rect, Some(Pos { x: 5, y: 2 })));
        let rows = painted(&widget, rect, true);
        step(&mut trace, "row-dev", rows[1].clone());
        step(&mut trace, "row-puzzle", rows[2].clone());
        let right = MouseEvent { kind: MouseKind::Down(MouseButton::Right), pos: Pos { x: 8, y: 2 }, mods: 0, clicks: 1 };
        step(&mut trace, "context", widget.on_mouse(rect, &right));
        step(&mut trace, "filter-cursor", widget.cursor(rect).map(|spec| spec.pos));
        done(trace)
    }

    pub fn tree_filters_fifty_thousand(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let big = section(&document, "tree");
        let (projects, targets) = (figure(&big, "projects") as usize, figure(&big, "targets") as usize);
        let mut items = Vec::with_capacity(projects * (targets + 1));
        let mut flat = Vec::new();
        for project in 0..projects {
            items.push(TreeItem::new(format!("p{project}"), format!("project{project}"), 0));
            flat.push(record(vec![("id", text(&format!("p{project}"))), ("label", text(&format!("project{project}"))), ("depth", number(0))]));
            for target in 0..targets {
                items.push(TreeItem::new(format!("p{project}/t{target}"), format!("target{target}"), 1));
                flat.push(record(vec![("id", text(&format!("p{project}/t{target}"))), ("label", text(&format!("target{target}"))), ("depth", number(1))]));
            }
        }
        let mut widget = WidgetState::Tree(TreeState::new(items));
        let rect = Rect::new(0, 0, 40, 20);
        let limit = budget(&big);
        let mut fast = true;
        for c in big.str("query").chars() {
            let started = Instant::now();
            widget.on_key(&key(Key::Char(c)));
            paint(&widget, rect, true);
            fast &= within(started, limit);
        }
        let shown = visible(&widget);
        let raw = record(vec![("items", list(flat)), ("query", text(&big.str("query")))]);
        with_raw(&raw, record(vec![("count", number(shown.len() as f64)), ("first", strings(&shown.iter().take(3).cloned().collect::<Vec<_>>())), ("withinBudget", Json::Bool(fast))]))
    }

    pub fn scrollable_scrolls_both_axes(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let lines: Vec<String> = (0..50).map(|n| format!("{n:02} {}", "x".repeat(40))).collect();
        let rect = Rect::new(0, 0, 20, 6);
        let mut widget = WidgetState::Scrollable(ScrollableState::new(lines));
        let head = |widget: &WidgetState, row: usize, count: usize| painted(widget, rect, true)[row].chars().take(count).collect::<String>();
        step(&mut trace, "start", head(&widget, 0, 5));
        widget.on_key(&key(Key::PageDown));
        step(&mut trace, "page-down", head(&widget, 0, 2));
        widget.on_key(&key(Key::End));
        step(&mut trace, "end", head(&widget, 5, 2));
        widget.on_key(&key(Key::Home));
        widget.on_mouse(rect, &wheel(3, 3, 2));
        step(&mut trace, "wheel", head(&widget, 0, 2));
        widget.on_key(&key(Key::Right));
        step(&mut trace, "right-starts", painted(&widget, rect, true)[0].starts_with("xx"));
        widget.on_key(&key(Key::Home));
        widget.on_mouse(rect, &MouseEvent { kind: MouseKind::Down(MouseButton::Left), pos: Pos { x: 19, y: 5 }, mods: 0, clicks: 1 });
        step(&mut trace, "bar-press", head(&widget, 5, 2));
        done(trace)
    }

    pub fn scrollable_keeps_wide_clusters_whole(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let mut state = ScrollableState::new(vec!["a世界b".into(); 2]);
        state.left = 2;
        let rect = Rect::new(0, 0, 4, 2);
        step(&mut trace, "inside-wide", painted(&WidgetState::Scrollable(state), rect, false)[0].clone());
        let mut state = ScrollableState::new(vec!["a世界b".into(); 2]);
        state.left = 1;
        let rect = Rect::new(0, 0, 5, 2);
        step(&mut trace, "before-wide", painted(&WidgetState::Scrollable(state), rect, false)[0].clone());
        done(trace)
    }

    pub fn progress_animates_only_when_unknown(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let rect = Rect::new(0, 0, 40, 1);
        let widget = WidgetState::Progress(ProgressState::determinate("build", 0.5));
        let row = painted(&widget, rect, false)[0].clone();
        let filled = row.chars().filter(|&c| c == '\u{2588}').count();
        let track = row.chars().filter(|&c| c == '\u{2591}').count();
        step(&mut trace, "label", row.starts_with("build "));
        step(&mut trace, "percentage", row.ends_with(" 50%"));
        step(&mut trace, "half-full", filled.abs_diff(track) <= 1);
        step(&mut trace, "not-interactive", !widget.interactive());
        let mut waiting = WidgetState::Progress(ProgressState::indeterminate("sync"));
        step(&mut trace, "first-tick", waiting.tick(0));
        let before = painted(&waiting, rect, false)[0].clone();
        step(&mut trace, "same-frame", waiting.tick(50));
        step(&mut trace, "next-frame", waiting.tick(900));
        step(&mut trace, "marker-moved", before != painted(&waiting, rect, false)[0]);
        let mut done_bar = WidgetState::Progress(ProgressState::determinate("x", 1.0));
        step(&mut trace, "determinate-tick", done_bar.tick(10_000));
        let mut ascii = theme();
        ascii.set_glyphs(GlyphSet::Ascii);
        let mut buf = CellBuffer::new(Size { width: 40, height: 1 }, Cell::blank([0, 0, 0], [0, 0, 0]));
        widget.paint(&ascii, rect, &mut buf, false);
        let row = rows_of(&buf, rect)[0].clone();
        step(&mut trace, "ascii", row.contains('#') && row.contains('-') && row.is_ascii());
        done(trace)
    }

    pub fn toggle_flips_and_reports_hover(_: &Context<'_>) -> Result<Outcome, String> {
        let mut trace = Vec::new();
        let rect = Rect::new(0, 0, 20, 1);
        let mut widget = WidgetState::Toggle(ToggleState::new("Reduce motion", false));
        step(&mut trace, "space", widget.on_key(&key(Key::Char(' '))));
        step(&mut trace, "enter", widget.on_key(&key(Key::Enter)));
        step(&mut trace, "right", widget.on_key(&key(Key::Right)));
        step(&mut trace, "right-again", widget.on_key(&key(Key::Right)));
        step(&mut trace, "click", widget.on_mouse(rect, &press(4, 0, 1)));
        step(&mut trace, "click-outside", widget.on_mouse(rect, &press(4, 3, 1)));
        step(&mut trace, "hover", widget.set_hover(rect, Some(Pos { x: 1, y: 0 })));
        step(&mut trace, "hover-same", widget.set_hover(rect, Some(Pos { x: 2, y: 0 })));
        let buf = paint(&widget, rect, false);
        step(&mut trace, "hover-colour", buf.get(0, 0).is_some_and(|cell| cell.bg == theme().role(Role::HoverInteractive)));
        step(&mut trace, "row", rows_of(&buf, rect)[0].clone());
        step(&mut trace, "preferred", widget.preferred_size());
        done(trace)
    }

    fn paint_in(widget: &WidgetState, rect: Rect, mode: WidthMode) -> CellBuffer {
        let mut buf = CellBuffer::new(Size { width: rect.x + rect.width, height: rect.y + rect.height }, Cell::blank([0, 0, 0], [0, 0, 0]));
        buf.set_width_mode(mode);
        widget.paint(&theme(), rect, &mut buf, true);
        buf
    }

    const MODES: [(&str, WidthMode); 2] = [("cluster", WidthMode::Cluster), ("scalar", WidthMode::Scalar)];

    pub fn width_mode_carets(_: &Context<'_>) -> Result<Outcome, String> {
        let rect = Rect::new(0, 0, 20, 1);
        let wide = Rect::new(0, 0, 30, 4);
        let mut rows = Vec::new();
        let mut raw = Vec::new();
        for (name, mode) in MODES {
            let widget = typed(PLATFORM, PLATFORM.len());
            let buf = paint_in(&widget, rect, mode);
            let row = rows_of(&buf, rect)[0].clone();
            let column = widget.cursor(rect).map_or(0, |spec| spec.pos.x);
            let mut clicked = typed(PLATFORM, 0);
            clicked.on_mouse(rect, &press(column - 1, 0, 1));
            let mut tree = WidgetState::Tree(TreeState::new(vec![TreeItem::new("a", PLATFORM, 0)]));
            paint_in(&tree, wide, mode);
            tree.on_paste(PLATFORM);
            let mut wizard = WidgetState::Wizard(WizardState::new(vec![PLATFORM.to_string()]));
            paint_in(&wizard, wide, mode);
            wizard.on_paste(PLATFORM);
            let tree_column = tree.cursor(wide).map_or(0, |spec| spec.pos.x);
            let wizard_column = wizard.cursor(wide).map_or(0, |spec| spec.pos.x);
            rows.push(record(vec![
                ("mode", text(name)),
                ("inputColumn", number(column)),
                ("paintedWidth", number(display_width_in(&row, mode))),
                ("clickBeforeLast", Json::Bool(input(&clicked).1 == PLATFORM.len() - 1)),
                ("treeColumn", number(tree_column)),
                ("wizardColumn", number(wizard_column)),
            ]));
            raw.push(record(vec![("mode", text(name)), ("text", text(PLATFORM)), ("row", text(&row))]));
        }
        with_raw(&list(raw), list(rows))
    }

    pub fn width_mode_elision(_: &Context<'_>) -> Result<Outcome, String> {
        let width = 14u16;
        let rect = Rect::new(0, 0, width, 4);
        let mut rows = Vec::new();
        let mut raw = Vec::new();
        for (name, mode) in MODES {
            let items = vec![REPO_PATH.to_string(), PLATFORM.to_string(), format!("{PLATFORM}-{PLATFORM}")];
            let widgets = [
                ("list", WidgetState::List(ListState::new(items.clone()))),
                ("wizard", WidgetState::Wizard(WizardState::new(items.clone()))),
                ("tree", WidgetState::Tree(TreeState::new(items.iter().map(|label| TreeItem::new(label.clone(), label.clone(), 0)).collect()))),
            ];
            for (widget_name, widget) in widgets {
                let buf = paint_in(&widget, rect, mode);
                let painted_rows = rows_of(&buf, rect);
                let edge_clean = (0..rect.height).all(|y| (0..width).all(|x| buf.get(x, y).is_none_or(|cell| u16::from(cell.width) <= width - x || cell.width == 0)));
                rows.push(record(vec![("widget", text(widget_name)), ("mode", text(name)), ("rowsFit", Json::Bool(painted_rows.iter().all(|row| display_width_in(row, mode) <= width))), ("edgeClean", Json::Bool(edge_clean))]));
                raw.push(record(vec![("widget", text(widget_name)), ("mode", text(name)), ("rows", strings(&painted_rows)), ("width", number(width))]));
            }
        }
        with_raw(&list(raw), list(rows))
    }
}

/// 🧪️ Subject role only — the oracles are Intl.Segmenter, d3-hierarchy and string-width in `🟦️.ts`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("press-selects-double-press-activates", subject::press_selects_double_press_activates)
        .subject("list-keys-wheel-hover-and-scroll-bar", subject::list_keys_wheel_hover_and_scroll_bar)
        .subject("list-toggle-empty-and-status", subject::list_toggle_empty_and_status)
        .subject("wizard-signals-carry-option-identities", subject::wizard_signals_carry_option_identities)
        .subject("held-backspace-stays", subject::held_backspace_stays)
        .subject("wizard-paste-and-refresh", subject::wizard_paste_and_refresh)
        .subject("wizard-filters-fifty-thousand", subject::wizard_filters_fifty_thousand)
        .subject("table-survives-stale-selection", subject::table_survives_stale_selection)
        .subject("table-rule-reaches-scroll-track", subject::table_rule_reaches_scroll_track)
        .subject("divider-joins-walls", subject::divider_joins_walls)
        .subject("log-scrolls-by-wheel-and-keys", subject::log_scrolls_by_wheel_and_keys)
        .subject("caret-crosses-whole-clusters", subject::caret_crosses_whole_clusters)
        .subject("caret-repairs-inside-a-character", subject::caret_repairs_inside_a_character)
        .subject("input-ignores-control-and-edits-words", subject::input_ignores_control_and_edits_words)
        .subject("input-scrolls-and-click-places-caret", subject::input_scrolls_and_click_places_caret)
        .subject("select-cycles-by-key-wheel-and-click", subject::select_cycles_by_key_wheel_and_click)
        .subject("tree-expands-and-walks", subject::tree_expands_and_walks)
        .subject("tree-filter-keeps-ancestors", subject::tree_filter_keeps_ancestors)
        .subject("tree-clearing-filter-keeps-selection", subject::tree_clearing_filter_keeps_selection)
        .subject("tree-pointer-toggles-selects-activates", subject::tree_pointer_toggles_selects_activates)
        .subject("tree-filters-fifty-thousand", subject::tree_filters_fifty_thousand)
        .subject("scrollable-scrolls-both-axes", subject::scrollable_scrolls_both_axes)
        .subject("scrollable-keeps-wide-clusters-whole", subject::scrollable_keeps_wide_clusters_whole)
        .subject("progress-animates-only-when-unknown", subject::progress_animates_only_when_unknown)
        .subject("toggle-flips-and-reports-hover", subject::toggle_flips_and_reports_hover)
        .subject("width-mode-carets", subject::width_mode_carets)
        .subject("width-mode-elision", subject::width_mode_elision);
    built
}
