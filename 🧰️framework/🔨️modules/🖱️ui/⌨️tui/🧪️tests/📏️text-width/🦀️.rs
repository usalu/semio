//! 📏️ Subject adapter of the terminal text width case: the text module and the cell buffer of `semio-ui-tui-core` answer every scenario of the feature in the projection shapes of the Python `wcwidth` oracle.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py — the oracle adapter, whose projections these are
//! @see https://github.com/jquast/wcwidth

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_tui_core::cell::{diff, Cell, CellBuffer};
    use semio_ui_tui_core::geometry::{Pos, Rect, Size};
    use semio_ui_tui_core::text::{boundary_at_cell, boundary_at_or_before, char_cells, cluster_cells, clusters, display_width, display_width_in, elide, next_boundary, previous_boundary, truncate_to, window_cells, Elision, WidthMode, ELLIPSIS};

    const WIDTH: &str = "shared://📏️text-width/🔣️.json";
    const CONSOLE: &str = "shared://📏️text-width/🪟️console/🔣️.json";
    const VECTORS: &str = "shared://📏️text-width/🧵️vectors/🔣️.json";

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

    fn projection(value: Json) -> Result<Outcome, String> {
        Ok(Outcome::projection(value))
    }

    fn members(document: &Json, key: &str) -> Vec<Json> {
        document.array(key)
    }

    fn integer(value: &Json, key: &str) -> u64 {
        match value.get(key) {
            Some(Json::Number(found)) => *found as u64,
            _ => 0,
        }
    }

    fn flag(value: &Json, key: &str) -> bool {
        matches!(value.get(key), Some(Json::Bool(true)))
    }

    fn numbers(value: &Json, key: &str) -> Vec<u64> {
        value.array(key).iter().map(|item| if let Json::Number(found) = item { *found as u64 } else { 0 }).collect()
    }

    fn fnv(hash: u32, line: &str) -> u32 {
        line.bytes().fold(hash, |state, byte| (state ^ u32::from(byte)).wrapping_mul(16_777_619))
    }

    fn extend(ranges: &mut Vec<(u32, u32)>, codepoint: u32) {
        match ranges.last_mut() {
            Some(last) if last.1 + 1 == codepoint => last.1 = codepoint,
            _ => ranges.push((codepoint, codepoint)),
        }
    }

    fn range_list(ranges: &[(u32, u32)]) -> Json {
        list(ranges.iter().map(|(first, last)| list(vec![number(*first), number(*last)])).collect())
    }

    fn scalar_counts(sample: &str) -> String {
        clusters(sample).map(|cluster| cluster.chars().count().to_string()).collect::<Vec<_>>().join(",")
    }

    pub fn cluster_widths(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = members(&ctx.input_json(WIDTH)?, "cases")
            .iter()
            .map(|case| {
                let sample = case.str("text");
                record(vec![
                    ("name", text(&case.str("name"))),
                    ("clusters", list(clusters(&sample).map(text).collect())),
                    ("cells", number(display_width(&sample))),
                    ("summed", number(clusters(&sample).map(|cluster| u32::from(cluster_cells(cluster))).sum::<u32>())),
                ])
            })
            .collect();
        projection(list(rows))
    }

    pub fn scalar_widths(_: &Context<'_>) -> Result<Outcome, String> {
        let (mut wide, mut zero) = (Vec::new(), Vec::new());
        for codepoint in 0..=0x10ffffu32 {
            let Some(scalar) = char::from_u32(codepoint) else { continue };
            match char_cells(scalar) {
                2 => extend(&mut wide, codepoint),
                0 => extend(&mut zero, codepoint),
                _ => {}
            }
        }
        projection(record(vec![("wide", range_list(&wide)), ("zero", range_list(&zero))]))
    }

    pub fn scalar_contexts(_: &Context<'_>) -> Result<Outcome, String> {
        let plain: [(&str, &str); 4] = [("a", ""), ("", "a"), ("\u{1f468}\u{200d}", ""), ("\u{1f1e6}", "")];
        let special: [(&str, &str); 10] = [("", ""), ("\u{1f1e6}\u{1f1e7}", ""), ("\u{1100}", ""), ("\u{ac00}", ""), ("\u{ac01}", ""), ("\u{915}\u{94d}", ""), ("\u{915}\u{94d}\u{93c}", ""), ("", "\u{200d}\u{1f469}"), ("\r", ""), ("", "\n")];
        let swept = (0..0x20000u32).chain((0x20000..0x32000u32).step_by(37)).chain(0xe0000..0xe1000).filter_map(char::from_u32);
        let (mut hash, mut checked, mut specials) = (2_166_136_261u32, 0u64, 0u64);
        for scalar in swept {
            let mut interesting = false;
            for (before, after) in plain {
                let sample = format!("{before}{scalar}{after}");
                let counts = scalar_counts(&sample);
                interesting |= clusters(&sample).count() != sample.chars().count();
                hash = fnv(hash, &format!("{counts};"));
                checked += 1;
            }
            if interesting {
                specials += 1;
                for (before, after) in special {
                    let sample = format!("{before}{scalar}{after}");
                    hash = fnv(hash, &format!("{};", scalar_counts(&sample)));
                    checked += 1;
                }
            }
        }
        projection(record(vec![("checked", number(checked as f64)), ("specials", number(specials as f64)), ("hash", text(&format!("{hash:08x}")))]))
    }

    const ATOMS: [&str; 35] = [
        "a", "界", "e", "\u{301}", "\u{200d}", "\u{fe0f}", "\u{fe0e}", "\u{20e3}", "1", "#", "🙂", "🧰", "🖥", "⌨", "❤", "☝", "👍", "🏽", "🇨", "🇭", "\u{1100}", "\u{1161}", "\u{11a8}", "\u{ac00}", "क", "\u{94d}", "ष", "ा", "\u{e0067}", "\u{e007f}", "🏴", "🌈", "🔥", "⌚", "\u{200b}",
    ];

    pub fn short_sequences(_: &Context<'_>) -> Result<Outcome, String> {
        let (mut hash, mut checked) = (2_166_136_261u32, 0u64);
        for first in ATOMS {
            for second in ATOMS {
                for third in ATOMS {
                    let sample = format!("{first}{second}{third}");
                    let modifier_joiner = sample.starts_with(|scalar: char| ('\u{1f3fb}'..='\u{1f3ff}').contains(&scalar)) && sample.contains('\u{200d}');
                    let cells = if modifier_joiner { -1 } else { i32::from(display_width(&sample)) };
                    hash = fnv(hash, &format!("{}|{cells};", scalar_counts(&sample)));
                    checked += 1;
                }
            }
        }
        projection(record(vec![("checked", number(checked as f64)), ("hash", text(&format!("{hash:08x}")))]))
    }

    pub fn variation_selectors(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = members(&ctx.input_json(VECTORS)?, "selectors")
            .iter()
            .map(|item| match item {
                Json::String(sample) => record(vec![("text", text(sample)), ("cells", number(display_width(sample)))]),
                other => other.clone(),
            })
            .collect();
        projection(list(rows))
    }

    pub fn width_modes(ctx: &Context<'_>) -> Result<Outcome, String> {
        let strings = members(&ctx.input_json(WIDTH)?, "cases")
            .iter()
            .map(|case| {
                let sample = case.str("text");
                record(vec![("name", text(&case.str("name"))), ("scalar", number(display_width_in(&sample, WidthMode::Scalar))), ("cluster", number(display_width_in(&sample, WidthMode::Cluster)))])
            })
            .collect();
        let probes = members(&ctx.input_json(CONSOLE)?, "cases")
            .iter()
            .map(|case| {
                let scalars = case.str("scalarText");
                record(vec![
                    ("id", text(&case.str("id"))),
                    ("scalarCells", number(scalars.chars().map(|scalar| u32::from(char_cells(scalar))).sum::<u32>())),
                    ("clusterCells", number(display_width(&case.str("text")))),
                    ("windowsScalarCells", number(display_width_in(&scalars, WidthMode::WindowsConsole))),
                ])
            })
            .collect();
        projection(record(vec![("strings", list(strings)), ("probes", list(probes))]))
    }

    pub fn width_mode_vectors(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(VECTORS)?;
        let modes = members(&document, "modes").iter().map(|vector| record(vec![("id", text(&vector.str("id"))), ("cluster", number(display_width_in(&vector.str("text"), WidthMode::Cluster))), ("scalar", number(display_width_in(&vector.str("text"), WidthMode::Scalar)))])).collect();
        let lengths = members(&document, "lengths").iter().map(|vector| record(vec![("id", text(&vector.str("id"))), ("cells", number(display_width(&vector.str("unit").repeat(integer(vector, "times") as usize))))])).collect();
        projection(record(vec![("modes", list(modes)), ("lengths", list(lengths))]))
    }

    fn blank() -> Cell {
        Cell::blank([1, 1, 1], [2, 2, 2])
    }

    fn widths(buffer: &CellBuffer) -> Vec<u8> {
        (0..buffer.size.width).map(|x| buffer.get(x, 0).map_or(0, |cell| cell.width)).collect()
    }

    fn paired(buffer: &CellBuffer) -> bool {
        let mut x = 0u16;
        while x < buffer.size.width {
            let width = u16::from(buffer.get(x, 0).map_or(1, |cell| cell.width));
            if width == 0 {
                return false;
            }
            for covered in x + 1..x + width {
                if covered >= buffer.size.width || buffer.get(covered, 0).map_or(true, |cell| cell.width != 0) {
                    return false;
                }
            }
            x += width.max(1);
        }
        true
    }

    fn write(buffer: &mut CellBuffer, clip: Rect, x: u16, sample: &str) -> u16 {
        buffer.put_str(Pos { x, y: 0 }, sample, [9, 9, 9], [8, 8, 8], 0, clip)
    }

    pub fn wide_cluster_cells(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = members(&ctx.input_json(VECTORS)?, "cells")
            .iter()
            .map(|vector| {
                let width = integer(vector, "width") as u16;
                let mut buffer = CellBuffer::new(Size { width, height: 1 }, blank());
                if flag(vector, "scalar") {
                    buffer.set_width_mode(WidthMode::Scalar);
                }
                let clip = match numbers(vector, "clip").as_slice() {
                    [x, y, w, h] => Rect::new(*x as u16, *y as u16, *w as u16, *h as u16),
                    _ => Rect::new(0, 0, width, 1),
                };
                let mut consumed = 0;
                for step in vector.array("writes") {
                    consumed = write(&mut buffer, clip, integer(&step, "x") as u16, &step.str("text"));
                }
                for step in vector.array("puts") {
                    let ch = step.str("ch").chars().next().unwrap_or(' ');
                    buffer.put(integer(&step, "x") as u16, 0, Cell { ch, width: integer(&step, "width") as u8, ..blank() });
                }
                record(vec![("id", text(&vector.str("id"))), ("row", text(buffer.row_text(0).trim_end())), ("widths", list(widths(&buffer).into_iter().map(number).collect())), ("consumed", number(consumed))])
            })
            .collect();
        projection(list(rows))
    }

    fn elision_of(kind: &str, tail: u64) -> Elision {
        match kind {
            "start" => Elision::Start,
            "middle" => Elision::Middle { tail: tail as u16 },
            _ => Elision::End,
        }
    }

    pub fn cut_and_elide(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(VECTORS)?;
        let cuts = members(&document, "truncate")
            .iter()
            .map(|vector| {
                let (cut, used) = truncate_to(&vector.str("text"), integer(vector, "budget") as u16);
                record(vec![("id", text(&vector.str("id"))), ("cut", text(cut)), ("used", number(used))])
            })
            .collect();
        let elisions = members(&document, "elide")
            .iter()
            .map(|vector| {
                let result = elide(&vector.str("text"), integer(vector, "budget") as u16, elision_of(&vector.str("kind"), integer(vector, "tail")), &vector.str("ellipsis"));
                record(vec![("id", text(&vector.str("id"))), ("result", text(&result))])
            })
            .collect();
        projection(record(vec![("truncate", list(cuts)), ("elide", list(elisions))]))
    }

    pub fn end_and_start_ellipsis(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = members(&ctx.input_json(WIDTH)?, "cases")
            .iter()
            .map(|case| {
                let sample = case.str("text");
                let results = (0..=12u16)
                    .map(|budget| list(vec![text(&elide(&sample, budget, Elision::End, ELLIPSIS)), text(&elide(&sample, budget, Elision::Start, ELLIPSIS))]))
                    .collect();
                record(vec![("name", text(&case.str("name"))), ("results", list(results))])
            })
            .collect();
        projection(list(rows))
    }

    pub fn view_windows(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(VECTORS)?;
        let windows = members(&document, "window")
            .iter()
            .map(|vector| {
                let (visible, lead) = window_cells(&vector.str("text"), integer(vector, "start") as u16, integer(vector, "width") as u16);
                record(vec![("id", text(&vector.str("id"))), ("visible", text(visible)), ("lead", number(lead))])
            })
            .collect();
        let at_cell = members(&document, "atCell").iter().map(|vector| record(vec![("id", text(&vector.str("id"))), ("byte", number(boundary_at_cell(&vector.str("text"), integer(vector, "cell") as u16) as f64))])).collect();
        projection(record(vec![("windows", list(windows)), ("atCell", list(at_cell))]))
    }

    pub fn cursor_boundaries(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = members(&ctx.input_json(VECTORS)?, "boundaryTexts")
            .iter()
            .map(|item| {
                let sample = match item {
                    Json::String(found) => found.as_str(),
                    _ => "",
                };
                let offsets = (0..=sample.len())
                    .filter(|byte| sample.is_char_boundary(*byte))
                    .map(|byte| list(vec![number(byte as f64), number(boundary_at_or_before(sample, byte) as f64), number(previous_boundary(sample, byte) as f64), number(next_boundary(sample, byte) as f64)]))
                    .collect();
                record(vec![("text", text(sample)), ("offsets", list(offsets))])
            })
            .collect();
        projection(list(rows))
    }

    pub fn cursor_steps(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = members(&ctx.input_json(VECTORS)?, "boundaries")
            .iter()
            .map(|vector| {
                let sample = vector.str("text");
                let (mut forward, mut backward) = (vec![0usize], vec![sample.len()]);
                while *forward.last().unwrap_or(&0) < sample.len() {
                    let last = *forward.last().unwrap_or(&0);
                    forward.push(next_boundary(&sample, last));
                }
                while *backward.last().unwrap_or(&0) > 0 {
                    let last = *backward.last().unwrap_or(&0);
                    backward.push(previous_boundary(&sample, last));
                }
                record(vec![("id", text(&vector.str("id"))), ("forward", list(forward.into_iter().map(|byte| number(byte as f64)).collect())), ("backward", list(backward.into_iter().map(|byte| number(byte as f64)).collect()))])
            })
            .collect();
        projection(list(rows))
    }

    pub fn boundary_cost(_: &Context<'_>) -> Result<Outcome, String> {
        let sample = "row é中\n".repeat(150_000);
        let started = std::time::Instant::now();
        for step in 0..200 {
            let byte = sample.len() - 1 - step * 7;
            let _ = (boundary_at_or_before(&sample, byte), previous_boundary(&sample, byte), next_boundary(&sample, byte));
        }
        projection(record(vec![("withinBudget", Json::Bool(started.elapsed() < std::time::Duration::from_millis(500)))]))
    }

    pub fn diff_runs(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = members(&ctx.input_json(VECTORS)?, "diffs")
            .iter()
            .map(|vector| {
                let (width, height) = (integer(vector, "width") as u16, integer(vector, "height") as u16);
                let clip = Rect::new(0, 0, width, 1);
                let mut before = CellBuffer::new(Size { width, height }, blank());
                for step in vector.array("before") {
                    write(&mut before, clip, integer(&step, "x") as u16, &step.str("text"));
                }
                let after_size = Size { width: if integer(vector, "afterWidth") > 0 { integer(vector, "afterWidth") as u16 } else { width }, height: if integer(vector, "afterHeight") > 0 { integer(vector, "afterHeight") as u16 } else { height } };
                let mut after = CellBuffer::new(after_size, blank());
                for step in vector.array("after") {
                    write(&mut after, Rect::new(0, 0, after_size.width, 1), integer(&step, "x") as u16, &step.str("text"));
                }
                let runs = diff(&before, &after).into_iter().map(|run| list(vec![number(run.y), number(run.x), number(run.len)])).collect();
                record(vec![("id", text(&vector.str("id"))), ("runs", list(runs))])
            })
            .collect();
        projection(list(rows))
    }

    pub fn pairing_property(_: &Context<'_>) -> Result<Outcome, String> {
        let samples = ["a", "世", "🧰\u{fe0f}", "e\u{301}", "🧑\u{200d}💻", "🇨🇭", "z"];
        let mut state = 0x2545_f491_u32;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state
        };
        let mut buffer = CellBuffer::new(Size { width: 11, height: 1 }, blank());
        let clip = Rect::new(0, 0, 11, 1);
        let mut violations = 0u64;
        for _ in 0..4000 {
            let sample = samples[(next() % samples.len() as u32) as usize];
            let x = (next() % 12) as u16;
            match next() % 3 {
                0 => {
                    write(&mut buffer, clip, x, sample);
                }
                1 => buffer.put(x, 0, Cell { ch: sample.chars().next().unwrap_or(' '), width: (next() % 3) as u8, ..blank() }),
                _ => buffer.fill_rect(Rect::new(x, 0, (next() % 4) as u16, 1), blank()),
            }
            if !paired(&buffer) {
                violations += 1;
            }
        }
        projection(record(vec![("steps", number(4000)), ("violations", number(violations as f64))]))
    }
}

/// 🧪️ Subject role only — the oracle is Python `wcwidth` in `🐍️.py`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("cluster-widths", subject::cluster_widths)
        .subject("scalar-widths", subject::scalar_widths)
        .subject("scalar-contexts", subject::scalar_contexts)
        .subject("short-sequences", subject::short_sequences)
        .subject("variation-selectors", subject::variation_selectors)
        .subject("width-modes", subject::width_modes)
        .subject("width-mode-vectors", subject::width_mode_vectors)
        .subject("wide-cluster-cells", subject::wide_cluster_cells)
        .subject("cut-and-elide", subject::cut_and_elide)
        .subject("end-and-start-ellipsis", subject::end_and_start_ellipsis)
        .subject("view-windows", subject::view_windows)
        .subject("cursor-boundaries", subject::cursor_boundaries)
        .subject("cursor-steps", subject::cursor_steps)
        .subject("boundary-cost", subject::boundary_cost)
        .subject("diff-runs", subject::diff_runs)
        .subject("pairing-property", subject::pairing_property);
    built
}
