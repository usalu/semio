//! 📈️ Subject adapter of the chart primitives case: the scale, sparkline, line chart, gauge and stat cell of `semio-ui-tui-charts` answer every scenario from the committed fixture.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the oracle adapter, which recomputes the numbers with d3-scale, d3-array, d3-format and decimal.js
//! @see ../🧫️fixtures/📈️charts/🔣️.json

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_styling::appearance::AppearanceName;
    use semio_ui_tui_charts::chart_scale::{chart_labels, columns, domain, dot_row, eighths, grid_text, level_of, tier_columns, Aggregate, Bucket, ChartLabels, Level, Locale, Polarity, Range, Stats, XAxis};
    use semio_ui_tui_charts::gauge::{filled_eighths, gauge_grid, gauge_state, paint_gauge, GaugeSpec};
    use semio_ui_tui_charts::line_chart::{line_chart_grid, paint_line_chart, ChartSeries, Dash, LineChartSpec, Marks};
    use semio_ui_tui_charts::sparkline::{paint_sparkline, sparkline_grid, SparklineSpec};
    use semio_ui_tui_charts::stat::{format_value, paint_stat, stat_grid, StatSpec, Unit};
    use semio_ui_tui_core::cell::{attr, Cell, CellBuffer};
    use semio_ui_tui_core::geometry::{Rect, Size};
    use semio_ui_tui_core::theme::{GlyphSet, Role, Theme};

    const FIXTURE: &str = "shared://📈️charts/🔣️.json";
    const GIB: f64 = 1_073_741_824.0;
    const ROLES: [(&str, Role); 7] = [("accent", Role::Accent), ("muted-foreground", Role::MutedForeground), ("danger", Role::Danger), ("warning", Role::Warning), ("success", Role::Success), ("info", Role::Info), ("foreground", Role::Foreground)];
    static NULL: Json = Json::Null;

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

    fn num(value: &Json) -> f64 {
        match value {
            Json::Number(found) => *found,
            _ => f64::NAN,
        }
    }

    fn whole(value: &Json) -> u64 {
        num(value) as u64
    }

    fn items(value: &Json) -> &[Json] {
        match value {
            Json::Array(found) => found,
            _ => &[],
        }
    }

    fn word(value: &Json) -> &str {
        match value {
            Json::String(found) => found,
            _ => "",
        }
    }

    fn member<'a>(value: &'a Json, key: &str) -> &'a Json {
        value.get(key).unwrap_or(&NULL)
    }

    fn round(value: f64) -> f64 {
        (value * 1e9).round() / 1e9
    }

    fn stats_of(value: &Json) -> Option<Stats> {
        let parts = items(value);
        (parts.len() == 4).then(|| Stats { min: num(&parts[0]), max: num(&parts[1]), mean: num(&parts[2]), last: num(&parts[3]) })
    }

    fn buckets_of(value: &Json) -> Vec<Bucket> {
        items(value).iter().map(|row| Bucket { start: whole(&items(row)[0]), end: whole(&items(row)[1]), stats: stats_of(&items(row)[2]) }).collect()
    }

    fn axis_of(value: &Json) -> XAxis {
        if word(value) == "index" { XAxis::Index } else { XAxis::Time }
    }

    fn aggregate_of(value: &Json) -> Aggregate {
        match word(value) {
            "last" => Aggregate::Last,
            "min" => Aggregate::Min,
            "max" => Aggregate::Max,
            _ => Aggregate::Mean,
        }
    }

    fn unit_of(value: &Json) -> Unit {
        match word(value) {
            "count" => Unit::Count,
            "bytes" => Unit::Bytes,
            "percent" => Unit::Percent,
            "rate" => Unit::Rate,
            "byte_rate" => Unit::ByteRate,
            _ => Unit::DurationMs,
        }
    }

    fn locale_of(value: &Json) -> Locale {
        if word(value) == "de" { Locale::De } else { Locale::En }
    }

    fn level_name(level: Level) -> &'static str {
        match level {
            Level::Ok => "ok",
            Level::Warn => "warn",
            Level::Critical => "critical",
        }
    }

    fn framed(rows: Vec<String>) -> Vec<String> {
        rows.into_iter().map(|row| format!("|{row}|")).collect()
    }

    fn entry(name: &str, rows: Vec<String>) -> Json {
        record(vec![("name", text(name)), ("rows", list(rows.into_iter().map(Json::String).collect()))])
    }

    fn en() -> &'static ChartLabels {
        chart_labels(Locale::En)
    }

    fn point(start: u64, end: u64, value: f64) -> Bucket {
        Bucket::new(start, end, Stats::point(value))
    }

    fn secs(values: &[Option<f64>]) -> Vec<Bucket> {
        values.iter().enumerate().map(|(i, v)| v.map_or_else(|| Bucket::gap(i as u64 * 1000, i as u64 * 1000 + 1000), |v| point(i as u64 * 1000, i as u64 * 1000 + 1000, v))).collect()
    }

    fn tiered() -> Vec<Bucket> {
        let mut out = vec![point(0, 60_000, 2.0), point(60_000, 120_000, 3.0), Bucket::gap(120_000, 180_000)];
        out.extend([5.0, 7.0, 1.0, 4.0].iter().enumerate().map(|(i, v)| point(180_000 + i as u64 * 1000, 181_000 + i as u64 * 1000, *v)));
        out
    }

    fn spec_of(buckets: &[Bucket], axis: XAxis, band: bool) -> SparklineSpec<'_> {
        SparklineSpec { buckets, axis, range: Range::Auto, aggregate: Aggregate::Mean, band, role: Role::Accent }
    }

    fn plain(series: &[ChartSeries], axis: XAxis, marks: Marks, width: usize, height: usize) -> Vec<String> {
        grid_text(&line_chart_grid(&LineChartSpec { series, axis, range: Range::Auto, unit: Unit::Count, marks, area: false, legend: false }, width, height, en(), GlyphSet::Unicode))
    }

    fn one<'a>(buckets: &'a [Bucket], name: &'a str) -> ChartSeries<'a> {
        ChartSeries { name, buckets, role: Role::Accent, dash: Dash::Solid, aggregate: Aggregate::Mean, band: false }
    }

    fn gauge(value: f64, width: usize, locale: Locale) -> Vec<String> {
        let spec = GaugeSpec { label: "disk", value: value * GIB, capacity: 8.0 * GIB, unit: Unit::Bytes, warn: 0.7, critical: 0.9, polarity: Polarity::HighIsBad };
        grid_text(&gauge_grid(&spec, width, chart_labels(locale), GlyphSet::Unicode))
    }

    fn stat(title: &str, value: Option<f64>, unit: Unit, level: Option<Level>, width: usize, height: usize, locale: Locale) -> Vec<String> {
        grid_text(&stat_grid(&StatSpec { title, value, unit, level }, width, height, chart_labels(locale), GlyphSet::Unicode))
    }

    fn role_of(theme: &Theme, colour: [u8; 3]) -> &'static str {
        ROLES.iter().find(|(_, role)| theme.role(*role) == colour).map_or("unknown", |(name, _)| *name)
    }

    fn colour_at(theme: &Theme, buf: &CellBuffer, x: u16, y: u16) -> String {
        format!("fg({x},{y})={}", buf.get(x, y).map_or("none", |cell| role_of(theme, cell.fg)))
    }

    fn blank(width: u16, height: u16) -> CellBuffer {
        CellBuffer::new(Size { width, height }, Cell::blank([0, 0, 0], [0, 0, 0]))
    }

    fn row_vector(entries: Vec<Json>) -> Result<Outcome, String> {
        Ok(Outcome::projection(list(entries)))
    }

    pub fn scale_quantization(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let each = |key: &str, compute: &dyn Fn(&Json) -> usize| list(items(member(&document, key)).iter().map(|case| number(compute(case) as f64)).collect());
        let eighth = each("eighths", &|case| eighths(num(member(case, "v")), num(member(case, "lo")), num(member(case, "hi")), whole(member(case, "levels")) as usize));
        let dots = each("dot_row", &|case| dot_row(num(member(case, "v")), num(member(case, "lo")), num(member(case, "hi")), whole(member(case, "dots")) as usize));
        let filled = each("filled_eighths", &|case| filled_eighths(num(member(case, "fraction")), whole(member(case, "cells")) as usize));
        Ok(Outcome::projection(record(vec![("eighths", eighth), ("dotRow", dots), ("filledEighths", filled)])))
    }

    pub fn level_thresholds(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let levels = items(member(&document, "level")).iter().map(|case| {
            let polarity = if word(member(case, "polarity")) == "high" { Polarity::HighIsBad } else { Polarity::LowIsBad };
            text(level_name(level_of(num(member(case, "fraction")), num(member(case, "warn")), num(member(case, "critical")), polarity)))
        });
        Ok(Outcome::projection(list(levels.collect())))
    }

    pub fn column_resampling(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let resampled = items(member(&document, "columns")).iter().map(|case| {
            let (series, width, axis) = (buckets_of(member(case, "buckets")), whole(member(case, "width")) as usize, axis_of(member(case, "axis")));
            let span = items(member(case, "domain"));
            let bounds = (whole(&span[0]), whole(&span[1]));
            let cells = columns(&series, axis, bounds, width).into_iter().map(|found| found.map_or(Json::Null, |stats| list([stats.min, stats.max, stats.mean, stats.last].iter().map(|value| number(round(*value))).collect())));
            let tiers = tier_columns(&series, axis, bounds, width).into_iter().map(|(column, index)| list(vec![number(column as f64), number(index as f64)]));
            record(vec![("name", text(word(member(case, "name")))), ("columns", list(cells.collect())), ("tierColumns", list(tiers.collect()))])
        });
        let domains = items(member(&document, "domain")).iter().map(|case| {
            let found = domain(&[&buckets_of(member(case, "buckets"))], axis_of(member(case, "axis")));
            found.map_or(Json::Null, |(first, last)| list(vec![number(first as f64), number(last as f64)]))
        });
        Ok(Outcome::projection(record(vec![("columns", list(resampled.collect())), ("domains", list(domains.collect()))])))
    }

    pub fn value_formatting(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let formatted = items(member(&document, "format")).iter().map(|case| text(&format_value(num(member(case, "v")), unit_of(member(case, "unit")), chart_labels(locale_of(member(case, "locale"))))));
        Ok(Outcome::projection(list(formatted.collect())))
    }

    pub fn sparkline_vectors(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let drawn = items(member(&document, "spark")).iter().map(|case| {
            let series = buckets_of(member(case, "buckets"));
            let range = match member(case, "range") {
                Json::Array(bounds) => Range::Fixed(num(&bounds[0]), num(&bounds[1])),
                _ => Range::Auto,
            };
            let band = matches!(member(case, "band"), Json::Bool(true));
            let spec = SparklineSpec { buckets: &series, axis: axis_of(member(case, "axis")), range, aggregate: aggregate_of(member(case, "aggregate")), band, role: Role::Accent };
            entry(word(member(case, "name")), grid_text(&sparkline_grid(&spec, whole(member(case, "width")) as usize, whole(member(case, "rows")) as usize, GlyphSet::Unicode)))
        });
        row_vector(drawn.collect())
    }

    pub fn sparkline_snapshots(_: &Context<'_>) -> Result<Outcome, String> {
        let draw = |buckets: &[Bucket], width: usize, rows: usize, band: bool| grid_text(&sparkline_grid(&spec_of(buckets, XAxis::Time, band), width, rows, GlyphSet::Unicode));
        let mut spiky = vec![Some(1.0); 12];
        spiky[3] = Some(100.0);
        spiky[8] = Some(100.0);
        let banded: Vec<Bucket> = (0..8).map(|i| Bucket::new(i * 1000, i * 1000 + 1000, Stats { min: i as f64, max: i as f64 + 6.0, mean: i as f64 + 3.0, last: i as f64 + 2.0 })).collect();
        let ramp = secs(&(0..8).map(|i| Some(f64::from(i))).collect::<Vec<_>>());
        let gappy = secs(&[Some(1.0), Some(8.0), None, Some(4.0)]);
        row_vector(vec![
            entry("spark empty", framed(draw(&[], 8, 1, false))),
            entry("spark gaps", framed(draw(&secs(&[Some(1.0), Some(2.0), None, None, Some(8.0), Some(4.0), None, Some(5.0)]), 8, 1, false))),
            entry("spark one point", framed(draw(&secs(&[Some(42.0)]), 6, 1, false))),
            entry("spark flat", framed(draw(&secs(&[Some(3.0); 8]), 8, 1, false))),
            entry("spark spikes", framed(draw(&secs(&spiky), 12, 1, false))),
            entry("spark band", framed(draw(&banded, 8, 3, true))),
            entry("spark band off", framed(draw(&banded, 8, 3, false))),
            entry("spark narrow", framed(draw(&ramp, 3, 1, false))),
            entry("spark zero width", framed(draw(&secs(&[Some(1.0)]), 0, 1, false))),
            entry("spark ascii", framed(grid_text(&sparkline_grid(&spec_of(&gappy, XAxis::Time, false), 4, 1, GlyphSet::Ascii)))),
        ])
    }

    pub fn sparkline_tiers(_: &Context<'_>) -> Result<Outcome, String> {
        let series = tiered();
        let draw = |axis: XAxis| framed(grid_text(&sparkline_grid(&spec_of(&series, axis, false), 23, 1, GlyphSet::Unicode)));
        row_vector(vec![entry("spark tiers time", draw(XAxis::Time)), entry("spark tiers index", draw(XAxis::Index))])
    }

    pub fn sparkline_range_and_aggregate(_: &Context<'_>) -> Result<Outcome, String> {
        let series: Vec<Bucket> = (0..4).map(|i| Bucket::new(i * 1000, i * 1000 + 1000, Stats { min: 0.0, max: 100.0, mean: 10.0 * i as f64, last: 5.0 })).collect();
        let draw = |range: Range, aggregate: Aggregate| framed(grid_text(&sparkline_grid(&SparklineSpec { buckets: &series, axis: XAxis::Time, range, aggregate, band: false, role: Role::Accent }, 4, 1, GlyphSet::Unicode)));
        row_vector(vec![
            entry("fixed range with the mean", draw(Range::Fixed(0.0, 20.0), Aggregate::Mean)),
            entry("auto range with the max", draw(Range::Auto, Aggregate::Max)),
            entry("reversed fixed range with the last", draw(Range::Fixed(3.0, 1.0), Aggregate::Last)),
        ])
    }

    pub fn line_chart_snapshots(_: &Context<'_>) -> Result<Outcome, String> {
        let ramp = secs(&(1..=8).map(|i| Some(f64::from(i))).collect::<Vec<_>>());
        let draw = |series: &[ChartSeries]| framed(plain(series, XAxis::Time, Marks::Braille, 20, 6));
        let gappy = secs(&[Some(1.0), Some(5.0), None, None, Some(9.0), Some(2.0), None, Some(4.0)]);
        let mut spiky = vec![Some(1.0); 8];
        spiky[3] = Some(50.0);
        let band = vec![Bucket::new(0, 1000, Stats { min: 1.0, max: 9.0, mean: 5.0, last: 5.0 }), Bucket::new(1000, 2000, Stats { min: 2.0, max: 4.0, mean: 3.0, last: 3.0 }), Bucket::new(2000, 3000, Stats { min: 6.0, max: 10.0, mean: 8.0, last: 8.0 })];
        let mut banded = one(&band, "a");
        banded.band = true;
        let (single, flat, spiked) = (secs(&[Some(5.0)]), secs(&[Some(5.0); 6]), secs(&spiky));
        row_vector(vec![
            entry("line empty", draw(&[])),
            entry("line ramp", draw(&[one(&ramp, "a")])),
            entry("line one point", draw(&[one(&single, "a")])),
            entry("line flat", draw(&[one(&flat, "a")])),
            entry("line gaps", draw(&[one(&gappy, "a")])),
            entry("line spikes", draw(&[one(&spiked, "a")])),
            entry("line band", draw(&[banded])),
        ])
    }

    pub fn line_chart_narrow(_: &Context<'_>) -> Result<Outcome, String> {
        let ramp = secs(&(1..=8).map(|i| Some(f64::from(i))).collect::<Vec<_>>());
        let spec = LineChartSpec { series: &[one(&ramp, "a")], axis: XAxis::Time, range: Range::Auto, unit: Unit::Count, marks: Marks::Blocks, area: true, legend: false };
        row_vector(vec![
            entry("line narrow", framed(plain(&[one(&ramp, "a")], XAxis::Time, Marks::Braille, 6, 5))),
            entry("line narrower", framed(plain(&[one(&ramp, "a")], XAxis::Time, Marks::Braille, 3, 3))),
            entry("line tiny", framed(plain(&[one(&ramp, "a")], XAxis::Time, Marks::Braille, 2, 1))),
            entry("line area blocks", framed(grid_text(&line_chart_grid(&spec, 20, 6, en(), GlyphSet::Unicode)))),
        ])
    }

    pub fn line_chart_tiers(_: &Context<'_>) -> Result<Outcome, String> {
        let series = tiered();
        let spec = LineChartSpec { series: &[one(&series, "a")], axis: XAxis::Index, range: Range::Auto, unit: Unit::Count, marks: Marks::Braille, area: false, legend: true };
        row_vector(vec![
            entry("line tiers time", framed(plain(&[one(&series, "a")], XAxis::Time, Marks::Braille, 40, 7))),
            entry("line tiers index", framed(plain(&[one(&series, "a")], XAxis::Index, Marks::Braille, 40, 7))),
            entry("line tiers blocks", framed(plain(&[one(&series, "a")], XAxis::Index, Marks::Blocks, 40, 7))),
            entry("line ascii", framed(grid_text(&line_chart_grid(&spec, 40, 7, en(), GlyphSet::Ascii)))),
            entry("line tiers german", framed(grid_text(&line_chart_grid(&spec, 40, 7, chart_labels(Locale::De), GlyphSet::Unicode)))),
        ])
    }

    pub fn line_chart_series(_: &Context<'_>) -> Result<Outcome, String> {
        let first = tiered();
        let second: Vec<Bucket> = first.iter().map(|x| x.stats.map_or(*x, |s| Bucket::new(x.start, x.end, Stats::point(s.mean * 0.5)))).collect();
        let mut dashed = one(&second, "mem");
        dashed.dash = Dash::Dashed;
        dashed.role = Role::Warning;
        let spec = LineChartSpec { series: &[one(&first, "cpu"), dashed], axis: XAxis::Time, range: Range::Auto, unit: Unit::Percent, marks: Marks::Braille, area: false, legend: true };
        let mut dotted = one(&second, "mem");
        dotted.dash = Dash::Dotted;
        let blocks = LineChartSpec { series: &[one(&first, "cpu"), dotted], axis: XAxis::Index, range: Range::Fixed(0.0, 10.0), unit: Unit::Count, marks: Marks::Blocks, area: false, legend: true };
        row_vector(vec![
            entry("line two series", framed(grid_text(&line_chart_grid(&spec, 44, 9, en(), GlyphSet::Unicode)))),
            entry("line two series blocks", framed(grid_text(&line_chart_grid(&blocks, 44, 9, en(), GlyphSet::Unicode)))),
        ])
    }

    pub fn gauge_snapshots(_: &Context<'_>) -> Result<Outcome, String> {
        let none = GaugeSpec { label: "", value: 1.0, capacity: 0.0, unit: Unit::Count, warn: 0.7, critical: 0.9, polarity: Polarity::HighIsBad };
        row_vector(vec![
            entry("gauge", framed([gauge(1.0, 52, Locale::En), gauge(6.0, 52, Locale::En), gauge(7.6, 52, Locale::En), gauge(7.6, 52, Locale::De), gauge(12.0, 52, Locale::En), gauge(0.0, 52, Locale::En)].concat())),
            entry("gauge narrow", framed([gauge(7.6, 30, Locale::En), gauge(7.6, 24, Locale::En), gauge(7.6, 14, Locale::En), gauge(7.6, 6, Locale::En), gauge(7.6, 1, Locale::En)].concat())),
            entry("gauge no data", framed([gauge(f64::NAN, 30, Locale::En), gauge(f64::INFINITY, 30, Locale::De)].concat())),
            entry("gauge zero capacity", framed(grid_text(&gauge_grid(&none, 20, en(), GlyphSet::Unicode)))),
        ])
    }

    pub fn gauge_polarity(_: &Context<'_>) -> Result<Outcome, String> {
        let spec = |value: f64| GaugeSpec { label: "free", value, capacity: 100.0, unit: Unit::Count, warn: 0.2, critical: 0.1, polarity: Polarity::LowIsBad };
        let levels = [50.0, 15.0, 5.0].iter().map(|value| gauge_state(&spec(*value)).map_or("none".to_string(), |(_, level)| level_name(level).to_string())).collect();
        row_vector(vec![
            entry("gauge low is bad", framed([5.0, 15.0, 50.0].iter().flat_map(|value| grid_text(&gauge_grid(&spec(*value), 40, en(), GlyphSet::Ascii))).collect())),
            entry("low is bad levels", levels),
        ])
    }

    pub fn stat_snapshots(_: &Context<'_>) -> Result<Outcome, String> {
        let rows = [
            stat("memory", Some(3.5 * GIB), Unit::Bytes, Some(Level::Warn), 24, 1, Locale::En),
            stat("memory", Some(3.5 * GIB), Unit::Bytes, None, 10, 1, Locale::En),
            stat("cpu", None, Unit::Percent, None, 12, 2, Locale::En),
            stat("graph reads", Some(1500.0), Unit::Rate, Some(Level::Critical), 16, 2, Locale::En),
            stat("Dauer", Some(93_000.0), Unit::DurationMs, Some(Level::Ok), 18, 1, Locale::De),
            stat("duration", Some(2500.0), Unit::DurationMs, None, 18, 1, Locale::En),
            stat("x", Some(1.0), Unit::Count, None, 0, 1, Locale::En),
        ];
        row_vector(vec![entry("stat", framed(rows.concat()))])
    }

    pub fn paint_roles(_: &Context<'_>) -> Result<Outcome, String> {
        let theme = Theme::new(AppearanceName::Dark);
        let sparkline_series = secs(&[Some(1.0), None, Some(8.0)]);
        let mut sparkline = blank(8, 3);
        paint_sparkline(&spec_of(&sparkline_series, XAxis::Time, false), &theme, Rect::new(1, 1, 6, 1), &mut sparkline);
        let sparkline_rows = vec![framed(vec![sparkline.row_text(1)]).remove(0), colour_at(&theme, &sparkline, 2, 1), colour_at(&theme, &sparkline, 3, 1)];

        let (low, high) = (secs(&[Some(1.0), Some(1.0)]), secs(&[Some(9.0), Some(9.0)]));
        let mut second = one(&high, "b");
        second.role = Role::Danger;
        let chart_spec = LineChartSpec { series: &[one(&low, "a"), second], axis: XAxis::Time, range: Range::Auto, unit: Unit::Count, marks: Marks::Braille, area: false, legend: false };
        let mut chart = blank(12, 6);
        paint_line_chart(&chart_spec, en(), &theme, Rect::new(0, 0, 12, 6), &mut chart);
        let chart_rows = vec![colour_at(&theme, &chart, 3, 0), colour_at(&theme, &chart, 3, 3)];

        let gauge_spec = GaugeSpec { label: "", value: 95.0, capacity: 100.0, unit: Unit::Count, warn: 0.7, critical: 0.9, polarity: Polarity::HighIsBad };
        let mut bar = blank(30, 1);
        paint_gauge(&gauge_spec, en(), &theme, Rect::new(0, 0, 30, 1), &mut bar);
        let line = bar.row_text(0);
        let column = line.find("critical").map_or(0, |byte| line[..byte].chars().count() as u16);
        let word_cell = bar.get(column, 0);
        let gauge_rows = vec![
            colour_at(&theme, &bar, 0, 0),
            format!("word fg={}", word_cell.map_or("none", |cell| role_of(&theme, cell.fg))),
            format!("word bold={}", word_cell.is_some_and(|cell| cell.attrs & attr::BOLD != 0)),
        ];

        let mut cell = blank(16, 1);
        paint_stat(&StatSpec { title: "errors", value: Some(3.0), unit: Unit::Count, level: Some(Level::Critical) }, en(), &theme, Rect::new(0, 0, 16, 1), &mut cell);
        let stat_rows = vec![framed(vec![cell.row_text(0)]).remove(0), colour_at(&theme, &cell, 0, 0), colour_at(&theme, &cell, 13, 0)];

        row_vector(vec![entry("sparkline", sparkline_rows), entry("line chart", chart_rows), entry("gauge", gauge_rows), entry("stat", stat_rows)])
    }
}

/// 🧪️ Subject role only — the oracle is d3-scale, d3-array, d3-format and decimal.js in `🟦️.ts`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("scale-quantization", subject::scale_quantization)
        .subject("level-thresholds", subject::level_thresholds)
        .subject("column-resampling", subject::column_resampling)
        .subject("value-formatting", subject::value_formatting)
        .subject("sparkline-vectors", subject::sparkline_vectors)
        .subject("sparkline-snapshots", subject::sparkline_snapshots)
        .subject("sparkline-tiers", subject::sparkline_tiers)
        .subject("sparkline-range-and-aggregate", subject::sparkline_range_and_aggregate)
        .subject("line-chart-snapshots", subject::line_chart_snapshots)
        .subject("line-chart-narrow", subject::line_chart_narrow)
        .subject("line-chart-tiers", subject::line_chart_tiers)
        .subject("line-chart-series", subject::line_chart_series)
        .subject("gauge-snapshots", subject::gauge_snapshots)
        .subject("gauge-polarity", subject::gauge_polarity)
        .subject("stat-snapshots", subject::stat_snapshots)
        .subject("paint-roles", subject::paint_roles);
    built
}
