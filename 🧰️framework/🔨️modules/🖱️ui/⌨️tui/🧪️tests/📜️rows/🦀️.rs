//! 📜️ Subject adapter of the rows case: the filter index, the viewport, the pointer and the list model of `semio-ui-tui-core` answer every scenario and hand their queries and costs to the oracle as raw bytes.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the oracle adapter: fast-check properties over a plain lowercase token scan
//! @see https://fast-check.dev

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_styling::appearance::AppearanceName;
    use semio_ui_tui_core::cell::{Cell, CellBuffer};
    use semio_ui_tui_core::event::{Key, MouseButton, MouseEvent, MouseKind};
    use semio_ui_tui_core::geometry::{Pos, Rect, Size};
    use semio_ui_tui_core::rows::{paint_scroll_bar, FilterIndex, ListModel, Rows};
    use semio_ui_tui_core::theme::Theme;
    use std::time::Instant;

    const FIXTURE: &str = "shared://📜️rows/🔣️.json";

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

    fn figure(document: &Json, key: &str) -> f64 {
        match document.get(key) {
            Some(Json::Number(found)) => *found,
            _ => 0.0,
        }
    }

    fn strings(document: &Json, key: &str) -> Vec<String> {
        document.array(key).iter().filter_map(|item| if let Json::String(found) = item { Some(found.clone()) } else { None }).collect()
    }

    fn section(document: &Json, key: &str) -> Json {
        document.get(key).cloned().unwrap_or(Json::Null)
    }

    fn with_raw(raw: &Json, projection: Json) -> Result<Outcome, String> {
        Ok(Outcome::with_raw(raw.to_string().into_bytes(), projection))
    }

    fn labels(generator: &Json, count: usize) -> Vec<String> {
        let (verbs, owners) = (strings(generator, "verbs"), strings(generator, "owners"));
        let (projects, targets, every) = (figure(generator, "projects") as usize, figure(generator, "targets") as usize, figure(generator, "ownerEvery") as usize);
        (0..count).map(|n| format!("{} / {} / project{} / target{}", verbs[n % verbs.len()], owners[(n / every) % owners.len()], n % projects, n % targets)).collect()
    }

    fn summary(query: &str, rows: &[u32]) -> Json {
        let at = |found: Option<&u32>| found.map_or(Json::Null, |row| number(*row));
        record(vec![("query", text(query)), ("count", number(rows.len() as f64)), ("first", at(rows.first())), ("last", at(rows.last())), ("sum", number(rows.iter().map(|row| f64::from(*row)).sum::<f64>()))])
    }

    fn step(trace: &mut Vec<Json>, label: &str, value: impl std::fmt::Debug) {
        trace.push(text(&format!("{label}={value:?}")));
    }

    fn click(x: u16, y: u16, clicks: u8, button: MouseButton) -> MouseEvent {
        MouseEvent { kind: MouseKind::Down(button), pos: Pos { x, y }, mods: 0, clicks }
    }

    pub fn query_selects_rows(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let fixed = strings(&document, "labels");
        let queries: Vec<String> = document.array("queries").iter().map(|entry| entry.str("query")).collect();
        let random = section(&document, "random");
        let all = labels(&section(&document, "generator"), figure(&random, "labels") as usize);
        let words = strings(&random, "words");
        let mut state = figure(&random, "seed") as u32;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state
        };
        let generated: Vec<String> = (0..figure(&random, "queries") as usize)
            .map(|_| {
                let count = 1 + next() % figure(&random, "maxTokens") as u32;
                (0..count).map(|_| words[(next() % words.len() as u32) as usize].clone()).collect::<Vec<_>>().join(" ")
            })
            .collect();
        let mut fixed_index = FilterIndex::new(&fixed);
        let mut model = ListModel::new(fixed.clone());
        let mut random_index = FilterIndex::new(&all);
        let mut index_rows = Vec::new();
        let mut model_rows = Vec::new();
        let mut random_rows = Vec::new();
        for query in &queries {
            index_rows.push(summary(query, fixed_index.matches(query)));
            model.set_query(query);
            let visible: Vec<u32> = (0..model.count()).filter_map(|position| model.option_at(position)).map(|option| option as u32).collect();
            model_rows.push(summary(query, &visible));
        }
        for query in &generated {
            random_rows.push(summary(query, random_index.matches(query)));
        }
        let raw = record(vec![("fixed", list(fixed.iter().map(|label| text(label)).collect())), ("queries", list(queries.iter().map(|query| text(query)).collect())), ("generated", list(generated.iter().map(|query| text(query)).collect())), ("labels", list(all.iter().map(|label| text(label)).collect()))]);
        with_raw(&raw, record(vec![("index", list(index_rows)), ("listModel", list(model_rows)), ("random", list(random_rows))]))
    }

    pub fn filter_laws(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let random = section(&document, "random");
        let all = labels(&section(&document, "generator"), figure(&random, "labels") as usize);
        let words = strings(&random, "words");
        let mut index = FilterIndex::new(&all);
        let mut law = (true, true, true, true);
        let mut state = figure(&random, "seed") as u32 ^ 0x5bd1_e995;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state
        };
        for _ in 0..200 {
            let first = &words[(next() % words.len() as u32) as usize];
            let second = &words[(next() % words.len() as u32) as usize];
            let both = index.matches(&format!("{first} {second}")).to_vec();
            let swapped = index.matches(&format!("{second} {first}")).to_vec();
            let doubled = index.matches(&format!("{first} {first} {second}")).to_vec();
            let one = index.matches(first).to_vec();
            let other = index.matches(second).to_vec();
            law.0 &= both.windows(2).all(|pair| pair[0] < pair[1]);
            law.1 &= both == swapped;
            law.2 &= both == doubled;
            law.3 &= both == one.iter().copied().filter(|row| other.contains(row)).collect::<Vec<u32>>();
        }
        let projection = record(vec![("ascending", Json::Bool(law.0)), ("tokenOrderIrrelevant", Json::Bool(law.1)), ("repeatedTokenIrrelevant", Json::Bool(law.2)), ("conjunction", Json::Bool(law.3))]);
        Ok(Outcome::projection(projection))
    }

    pub fn typing_scans_previous(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let typing = section(&document, "typing");
        let all = labels(&section(&document, "generator"), figure(&typing, "rows") as usize);
        let mut index = FilterIndex::new(&all);
        let mut previous = all.len() as u64;
        let mut costs = Vec::new();
        let mut rows = Vec::new();
        let queries = strings(&typing, "extending");
        for query in &queries {
            let before = index.scanned();
            let found = index.matches(query).len() as u64;
            let cost = index.scanned() - before;
            costs.push(number(cost as f64));
            rows.push(record(vec![("query", text(query)), ("rows", number(found as f64)), ("withinPrevious", Json::Bool(cost <= previous))]));
            previous = found.max(1);
        }
        let before = index.scanned();
        index.matches(queries.last().map_or("", String::as_str));
        let repeat = index.scanned() - before;
        let raw = record(vec![("queries", list(queries.iter().map(|query| text(query)).collect())), ("costs", list(costs)), ("repeat", number(repeat as f64))]);
        with_raw(&raw, record(vec![("keystrokes", list(rows)), ("repeatCostsNothing", Json::Bool(repeat == 0))]))
    }

    pub fn backspace_uses_history(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let typing = section(&document, "typing");
        let all = labels(&section(&document, "generator"), figure(&typing, "rows") as usize);
        let mut index = FilterIndex::new(&all);
        let long = typing.str("long");
        let window = figure(&typing, "historyWindow") as usize;
        let prefixes: Vec<String> = (1..=long.chars().count()).map(|n| long.chars().take(n).collect()).collect();
        let typed: Vec<Json> = prefixes.iter().map(|query| summary(query, index.matches(query))).collect();
        let before = index.scanned();
        let recent: Vec<Json> = prefixes.iter().rev().skip(1).take(window).map(|query| summary(query, index.matches(query))).collect();
        let history = index.scanned() - before;
        let older: Vec<Json> = prefixes.iter().rev().skip(window + 1).map(|query| summary(query, index.matches(query))).collect();
        let raw = record(vec![("long", text(&long)), ("historyWindow", number(window as f64))]);
        with_raw(&raw, record(vec![("typed", list(typed)), ("recent", list(recent)), ("recentCostsNothing", Json::Bool(history == 0)), ("older", list(older))]))
    }

    pub fn keystrokes_stay_fast(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let typing = section(&document, "typing");
        let all = labels(&section(&document, "generator"), figure(&typing, "rows") as usize);
        let mut index = FilterIndex::new(&all);
        let budgets = section(&typing, "budgetMs");
        let budget = figure(&budgets, if cfg!(debug_assertions) { "debug" } else { "release" });
        let mut typed = String::new();
        let mut within = true;
        let mut rows = Vec::new();
        for c in typing.str("fast").chars() {
            typed.push(c);
            let started = Instant::now();
            let found = index.matches(&typed).len();
            within &= started.elapsed().as_secs_f64() * 1000.0 < budget;
            rows.push(record(vec![("query", text(&typed)), ("rows", number(found as f64))]));
        }
        let cheap = index.scanned() < all.len() as u64 * 4;
        let raw = record(vec![("queries", list(rows.iter().map(|row| text(&row.str("query"))).collect()))]);
        with_raw(&raw, record(vec![("keystrokes", list(rows)), ("totalScanBelowFourPasses", Json::Bool(cheap)), ("withinBudget", Json::Bool(within))]))
    }

    pub fn viewport_follows_selection(_: &Context<'_>) -> Result<Outcome, String> {
        let mut rows = Rows::new();
        let mut trace = Vec::new();
        step(&mut trace, "start", rows.window(10, 100));
        for _ in 0..12 {
            rows.step(1, 100);
        }
        step(&mut trace, "after-12-down", rows.window(10, 100));
        for _ in 0..4 {
            rows.step(-1, 100);
        }
        step(&mut trace, "selected-after-4-up", rows.selected());
        step(&mut trace, "view-after-up", rows.window(10, 100));
        rows.select(1, 100);
        step(&mut trace, "view-after-select-1", rows.window(10, 100));
        Ok(Outcome::projection(list(trace)))
    }

    pub fn page_home_end(_: &Context<'_>) -> Result<Outcome, String> {
        let mut rows = Rows::new();
        let mut trace = Vec::new();
        rows.window(10, 100);
        step(&mut trace, "page-down-1", rows.navigate(Key::PageDown, 100));
        step(&mut trace, "selected-1", rows.selected());
        step(&mut trace, "page-down-2", rows.navigate(Key::PageDown, 100));
        step(&mut trace, "window-2", rows.window(10, 100));
        step(&mut trace, "page-up", rows.navigate(Key::PageUp, 100));
        step(&mut trace, "selected-3", rows.selected());
        step(&mut trace, "end", rows.navigate(Key::End, 100));
        step(&mut trace, "window-end", rows.window(10, 100));
        step(&mut trace, "end-again", rows.navigate(Key::End, 100));
        step(&mut trace, "home", rows.navigate(Key::Home, 100));
        step(&mut trace, "window-home", rows.window(10, 100));
        step(&mut trace, "char-x", rows.navigate(Key::Char('x'), 100));
        step(&mut trace, "down-empty", rows.navigate(Key::Down, 0));
        Ok(Outcome::projection(list(trace)))
    }

    pub fn wheel_scrolls_without_selection(_: &Context<'_>) -> Result<Outcome, String> {
        let mut rows = Rows::new();
        let mut trace = Vec::new();
        rows.window(10, 100);
        rows.scroll(5, 100);
        step(&mut trace, "window-after-wheel", rows.window(10, 100));
        step(&mut trace, "selected", rows.selected());
        step(&mut trace, "window-repaint", rows.window(10, 100));
        rows.step(1, 100);
        step(&mut trace, "window-after-key", rows.window(10, 100));
        rows.scroll(-50, 100);
        step(&mut trace, "top-after-wheel-up", rows.top());
        rows.scroll(500, 100);
        step(&mut trace, "window-after-wheel-down", rows.window(10, 100));
        Ok(Outcome::projection(list(trace)))
    }

    pub fn single_press_selects_double_press_activates(_: &Context<'_>) -> Result<Outcome, String> {
        let area = Rect::new(2, 3, 20, 5);
        let mut rows = Rows::new();
        let mut trace = Vec::new();
        rows.window(5, 40);
        step(&mut trace, "press-1", rows.pointer(area, &click(4, 5, 1, MouseButton::Left), 40));
        step(&mut trace, "selected", rows.selected());
        step(&mut trace, "press-2", rows.pointer(area, &click(4, 5, 2, MouseButton::Left), 40));
        step(&mut trace, "outside", rows.pointer(area, &click(0, 5, 1, MouseButton::Left), 40));
        step(&mut trace, "below-last", rows.pointer(area, &click(4, 8, 1, MouseButton::Left), 40));
        step(&mut trace, "right", rows.pointer(area, &click(5, 4, 1, MouseButton::Right), 40));
        let wheel = MouseEvent { kind: MouseKind::Scroll { dx: 0, dy: 1 }, pos: Pos { x: 4, y: 4 }, mods: 0, clicks: 0 };
        step(&mut trace, "wheel", rows.pointer(area, &wheel, 40));
        rows.window(5, 40);
        step(&mut trace, "top", rows.top());
        step(&mut trace, "scrolled-press", rows.pointer(area, &click(4, 3, 1, MouseButton::Left), 40));
        step(&mut trace, "beyond-count", rows.pointer(area, &click(4, 3, 1, MouseButton::Left), 2));
        Ok(Outcome::projection(list(trace)))
    }

    pub fn hover_follows_pointer(_: &Context<'_>) -> Result<Outcome, String> {
        let area = Rect::new(0, 0, 10, 4);
        let mut rows = Rows::new();
        let mut trace = Vec::new();
        rows.window(4, 3);
        step(&mut trace, "hover-row-1", rows.hover_at(area, Some(Pos { x: 2, y: 1 }), 3));
        step(&mut trace, "hover", rows.hover());
        step(&mut trace, "same-row", rows.hover_at(area, Some(Pos { x: 5, y: 1 }), 3));
        step(&mut trace, "missing-row", rows.hover_at(area, Some(Pos { x: 5, y: 3 }), 3));
        step(&mut trace, "hover-after-missing", rows.hover());
        step(&mut trace, "hover-row-0", rows.hover_at(area, Some(Pos { x: 1, y: 0 }), 3));
        step(&mut trace, "leave", rows.hover_at(area, None, 3));
        step(&mut trace, "hover-after-leave", rows.hover());
        Ok(Outcome::projection(list(trace)))
    }

    pub fn list_model_keeps_identity(_: &Context<'_>) -> Result<Outcome, String> {
        let mut model = ListModel::new(vec!["build".into(), "dev".into(), "test".into(), "develop".into()]);
        let mut trace = Vec::new();
        step(&mut trace, "count-selected", (model.count(), model.selected_option()));
        model.rows.select(2, 4);
        step(&mut trace, "selected-2", model.selected_option());
        model.set_query("dev");
        step(&mut trace, "filtered", (model.count(), model.option_at(0), model.option_at(1)));
        step(&mut trace, "first-match", model.selected_option());
        step(&mut trace, "position-of-3", model.position_of(3));
        step(&mut trace, "position-of-2", model.position_of(2));
        model.push_query('e');
        step(&mut trace, "query", model.query());
        step(&mut trace, "count-deve", model.count());
        step(&mut trace, "pop-1", model.pop_query());
        step(&mut trace, "pop-2-4", model.pop_query() && model.pop_query() && model.pop_query());
        step(&mut trace, "pop-empty", model.pop_query());
        step(&mut trace, "count-all", model.count());
        step(&mut trace, "set-empty", model.set_query(""));
        Ok(Outcome::projection(list(trace)))
    }

    pub fn options_refresh_keeps_label(_: &Context<'_>) -> Result<Outcome, String> {
        let mut model = ListModel::new(vec!["a".into(), "b".into(), "c".into()]);
        let mut trace = Vec::new();
        model.rows.select(2, 3);
        model.set_labels(vec!["z".into(), "c".into(), "a".into(), "b".into()]);
        step(&mut trace, "selected-label", model.selected_option());
        model.set_query("a");
        model.set_labels(vec!["a".into(), "ab".into(), "b".into()]);
        step(&mut trace, "count-with-query", model.count());
        model.set_labels(vec!["x".into()]);
        step(&mut trace, "count-selected-after-shrink", (model.count(), model.selected_option()));
        Ok(Outcome::projection(list(trace)))
    }

    pub fn list_model_filters_fifty_thousand(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let typing = section(&document, "typing");
        let filtered = section(&typing, "filtered");
        let all = labels(&section(&document, "generator"), figure(&typing, "rows") as usize);
        let mut model = ListModel::new(all.clone());
        for c in filtered.str("query").chars() {
            model.push_query(c);
        }
        let raw = record(vec![("labels", list(all.iter().map(|label| text(label)).collect())), ("query", text(&filtered.str("query")))]);
        with_raw(&raw, record(vec![("count", number(model.count() as f64)), ("selectedOption", model.selected_option().map_or(Json::Null, |option| number(option as f64))), ("scannedBelow", Json::Bool(model.scanned() < figure(&filtered, "scannedBelow") as u64))]))
    }

    pub fn scroll_bar_thumb(_: &Context<'_>) -> Result<Outcome, String> {
        let theme = Theme::new(AppearanceName::Dark);
        let blank = Cell::blank([0, 0, 0], [0, 0, 0]);
        let mut buf = CellBuffer::new(Size { width: 1, height: 10 }, blank);
        let track = Rect::new(0, 0, 1, 10);
        let mut trace = Vec::new();
        step(&mut trace, "fits", paint_scroll_bar(&mut buf, &theme, track, 0, 10, 10));
        step(&mut trace, "overflows", paint_scroll_bar(&mut buf, &theme, track, 0, 10, 40));
        let thumb = |buf: &CellBuffer| (0..10u16).filter(|&y| buf.get(0, y).is_some_and(|cell| cell.ch == '\u{2503}')).collect::<Vec<_>>();
        step(&mut trace, "thumb-start", thumb(&buf));
        paint_scroll_bar(&mut buf, &theme, track, 30, 10, 40);
        step(&mut trace, "thumb-end", thumb(&buf));
        Ok(Outcome::projection(list(trace)))
    }
}

/// 🧪️ Subject role only — the oracle is fast-check over a plain token scan in `🟦️.ts`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("query-selects-rows", subject::query_selects_rows)
        .subject("filter-laws", subject::filter_laws)
        .subject("typing-scans-previous", subject::typing_scans_previous)
        .subject("backspace-uses-history", subject::backspace_uses_history)
        .subject("keystrokes-stay-fast", subject::keystrokes_stay_fast)
        .subject("viewport-follows-selection", subject::viewport_follows_selection)
        .subject("page-home-end", subject::page_home_end)
        .subject("wheel-scrolls-without-selection", subject::wheel_scrolls_without_selection)
        .subject("single-press-selects-double-press-activates", subject::single_press_selects_double_press_activates)
        .subject("hover-follows-pointer", subject::hover_follows_pointer)
        .subject("list-model-keeps-identity", subject::list_model_keeps_identity)
        .subject("options-refresh-keeps-label", subject::options_refresh_keeps_label)
        .subject("list-model-filters-fifty-thousand", subject::list_model_filters_fifty_thousand)
        .subject("scroll-bar-thumb", subject::scroll_bar_thumb);
    built
}
