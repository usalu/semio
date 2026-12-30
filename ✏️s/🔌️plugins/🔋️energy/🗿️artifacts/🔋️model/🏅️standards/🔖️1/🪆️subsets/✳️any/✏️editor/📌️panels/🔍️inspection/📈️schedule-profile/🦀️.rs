//! 📈️ The profile of a selected schedule: a chart from the framework chart kit and the same figures as rows.
//! Every value comes from the engine's own schedule lookup, so limits, rule order, holidays and the value a
//! missing daily schedule falls back to are the ones a simulation run uses.

use super::*;
use crate::schedule::{AnnualSchedule, DailySchedule, ScheduleContext, ScheduleId, ScheduleSet, WeeklySchedule};
use crate::snapshot::state::{EnergyModelView, StateScheduleSet};
use semio_plugin_window_kits::chart_kit::readout::{chart_readout_surface, chart_unit, ChartReadout};
use semio_plugin_window_kits::chart_kit::{ChartKind, ChartSeries, ChartView};

//#region 🔖️Model
const WIDTH: f64 = 360.0;
const HEIGHT: f64 = 300.0;
const REFERENCE_YEAR: u16 = 2025;

/// 🧾️ What a schedule's profile shows. `range` is `[minimum, mean, maximum]`; `rows` are the text alternative, one
/// per run of equal values; `at` names each chart sample; `missing` lists referenced daily schedules that do not exist.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Profile {
    pub name: &'static str,
    pub id: u32,
    pub chart: Option<ChartView>,
    pub at: Vec<String>,
    pub rows: Vec<(String, String)>,
    pub range: Option<[f64; 3]>,
    pub missing: Vec<u32>,
}

/// 🔢️ A value with at most three decimals in the language's decimal mark.
fn shown(value: f64, locale: Locale) -> String {
    let text = format!("{}", (value * 1000.0).round() / 1000.0 + 0.0);
    if locale == Locale::De {
        text.replace('.', ",")
    } else {
        text
    }
}

fn range(values: &[f64]) -> Option<[f64; 3]> {
    if values.is_empty() {
        return None;
    }
    let (low, high) = values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(*value), high.max(*value)));
    Some([low, values.iter().sum::<f64>() / values.len() as f64, high])
}

/// 🧱️ The maximal runs of equal neighbours as `(start, end)`, `end` exclusive.
fn runs<T: PartialEq>(values: &[T]) -> Vec<(usize, usize)> {
    let mut found: Vec<(usize, usize)> = Vec::new();
    for index in 0..values.len() {
        match found.last_mut() {
            Some((start, end)) if values[*start] == values[index] => *end = index + 1,
            _ => found.push((index, index + 1)),
        }
    }
    found
}

/// 🕰️ The clock span of one hour.
fn hour_text(hour: usize) -> String {
    format!("{hour:02}:00–{:02}:00", hour + 1)
}

/// 🪜️ Each value held over its whole interval: two samples per value.
fn steps(values: &[f64]) -> Vec<f64> {
    values.iter().flat_map(|value| [*value, *value]).collect()
}

fn chart(kind: ChartKind, x_title: &str, x_ticks: Vec<(usize, String)>, series: Vec<(&str, Vec<f64>)>, locale: Locale) -> ChartView {
    ChartView {
        kind,
        x_title: x_title.to_string(),
        y_title: say(locale, "Value", "Wert").to_string(),
        x_ticks,
        series: series.into_iter().map(|(label, values)| ChartSeries { label: label.to_string(), values }).collect(),
        width: WIDTH,
        height: HEIGHT,
        decimal_comma: locale == Locale::De,
    }
}

fn day(set: &ScheduleSet, id: ScheduleId, day_of_week: u8) -> Vec<f64> {
    (0..24).map(|hour| set.lookup(id, &ScheduleContext { year: REFERENCE_YEAR, month: 1, day: 1, hour, day_of_week, timestep_index: 0, is_dst: false })).collect()
}

fn clock_rows(prefix: &str, values: &[f64], locale: Locale) -> Vec<(String, String)> {
    runs(values).into_iter().map(|(start, end)| (format!("{prefix}{start:02}:00–{end:02}:00"), shown(values[start], locale))).collect()
}

fn hours_of_one_day(set: &ScheduleSet, id: ScheduleId, name: &'static str, locale: Locale) -> Profile {
    let values = day(set, id, 1);
    let columns = values.iter().all(|value| *value >= 0.0);
    let scale = if columns { 1 } else { 2 };
    let ticks = [0usize, 6, 12, 18].into_iter().map(|hour| (hour * scale, hour.to_string())).collect();
    let (kind, drawn) = if columns { (ChartKind::StackedColumns, values.clone()) } else { (ChartKind::Lines, steps(&values)) };
    let at = (0..24 * scale).map(|sample| hour_text(sample / scale)).collect();
    Profile { name, at, id: id.0, chart: Some(chart(kind, say(locale, "Hour of day", "Stunde des Tages"), ticks, vec![(name, drawn)], locale)), rows: clock_rows("", &values, locale), range: range(&values), missing: Vec::new() }
}

fn missing_days(set: &ScheduleSet, referenced: impl IntoIterator<Item = ScheduleId>) -> Vec<u32> {
    let mut missing: Vec<u32> = referenced.into_iter().filter(|id| !set.daily.iter().any(|daily| daily.id == *id)).map(|id| id.0).collect();
    missing.sort_unstable();
    missing.dedup();
    missing
}

fn week(set: &ScheduleSet, weekly: &WeeklySchedule, locale: Locale) -> Profile {
    let days = [
        ("Sunday", "Sonntag", "Sun", "So"),
        ("Monday", "Montag", "Mon", "Mo"),
        ("Tuesday", "Dienstag", "Tue", "Di"),
        ("Wednesday", "Mittwoch", "Wed", "Mi"),
        ("Thursday", "Donnerstag", "Thu", "Do"),
        ("Friday", "Freitag", "Fri", "Fr"),
        ("Saturday", "Samstag", "Sat", "Sa"),
    ];
    let name = say(locale, "Weekly profile", "Wochenprofil");
    let mut all = Vec::with_capacity(168);
    let mut rows = Vec::new();
    for (slot, weekday) in days.iter().enumerate() {
        let values = day(set, weekly.id, slot as u8 + 1);
        rows.extend(clock_rows(&format!("{} ", say(locale, weekday.0, weekday.1)), &values, locale));
        all.extend(values);
    }
    let ticks = days.iter().enumerate().map(|(slot, weekday)| (slot * 48 + 24, say(locale, weekday.2, weekday.3).to_string())).collect();
    let at = (0..all.len() * 2).map(|sample| format!("{} {}", say(locale, days[sample / 48].2, days[sample / 48].3), hour_text(sample % 48 / 2))).collect();
    Profile { name, at, id: weekly.id.0, chart: Some(chart(ChartKind::Lines, say(locale, "Day of week", "Wochentag"), ticks, vec![(name, steps(&all))], locale)), rows, range: range(&all), missing: missing_days(set, weekly.daily_schedule_ids) }
}

fn month_days(year: u16) -> [u8; 12] {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
}

fn date_text(month: u8, day: u8, locale: Locale) -> String {
    let index = usize::from(month - 1);
    if locale == Locale::De {
        format!("{day}. {}", ["Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sep.", "Okt.", "Nov.", "Dez."][index])
    } else {
        format!("{} {day}", ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][index])
    }
}

/// 📆️ One calendar year of the schedule: the year of its first holiday, else a common year.
fn year(set: &ScheduleSet, annual: &AnnualSchedule, locale: Locale) -> Profile {
    let year = annual.holiday_dates.first().map_or(REFERENCE_YEAR, |date| date.0);
    let dates: Vec<(u8, u8)> = month_days(year).iter().zip(1u8..).flat_map(|(length, month)| (1..=*length).map(move |day| (month, day))).collect();
    let days: Vec<Vec<f64>> = dates.iter().map(|&(month, day)| (0..24).map(|hour| set.lookup(annual.id, &ScheduleContext { year, month, day, hour, day_of_week: 1, timestep_index: 0, is_dst: false })).collect()).collect();
    let ranges: Vec<[f64; 3]> = days.iter().filter_map(|values| range(values)).collect();
    let rows = runs(&days)
        .into_iter()
        .map(|(start, end)| {
            let first = date_text(dates[start].0, dates[start].1, locale);
            let label = if end - start == 1 { first } else { format!("{first} – {}", date_text(dates[end - 1].0, dates[end - 1].1, locale)) };
            let [low, mean, high] = ranges[start];
            let value = if low == high {
                shown(low, locale)
            } else if locale == Locale::De {
                format!("Mittel {} ({} bis {})", shown(mean, locale), shown(low, locale), shown(high, locale))
            } else {
                format!("mean {} ({} to {})", shown(mean, locale), shown(low, locale), shown(high, locale))
            };
            (label, value)
        })
        .collect();
    let ticks = [1u8, 4, 7, 10].into_iter().filter_map(|month| dates.iter().position(|date| *date == (month, 1)).map(|index| (index, date_text(month, 1, locale)))).collect();
    let series = vec![
        (say(locale, "Maximum", "Maximum"), ranges.iter().map(|entry| entry[2]).collect()),
        (say(locale, "Mean", "Mittel"), ranges.iter().map(|entry| entry[1]).collect()),
        (say(locale, "Minimum", "Minimum"), ranges.iter().map(|entry| entry[0]).collect()),
    ];
    let referenced = annual.rules.iter().map(|rule| rule.daily_schedule_id).chain(std::iter::once(annual.default_daily_schedule_id)).chain(annual.holiday_daily_schedule_id);
    Profile {
        name: say(locale, "Annual profile", "Jahresprofil"),
        id: annual.id.0,
        at: dates.iter().map(|&(month, day)| date_text(month, day, locale)).collect(),
        chart: Some(chart(ChartKind::Lines, say(locale, "Date", "Datum"), ticks, series, locale)),
        rows,
        range: range(&days.concat()),
        missing: missing_days(set, referenced),
    }
}

fn series_of_steps(id: u32, values: &[f64], timestep_seconds: u32, locale: Locale) -> Profile {
    let name = say(locale, "Time series profile", "Zeitreihenprofil");
    let hours = |index: usize| shown(index as f64 * f64::from(timestep_seconds) / 3600.0, locale);
    let mut ticks: Vec<(usize, String)> = (0..4).map(|quarter| quarter * values.len() / 4).map(|index| (index * 2, hours(index))).collect();
    ticks.dedup_by_key(|tick| tick.0);
    Profile {
        name,
        id,
        at: (0..values.len() * 2).map(|sample| format!("{}–{} h", hours(sample / 2), hours(sample / 2 + 1))).collect(),
        chart: (!values.is_empty()).then(|| chart(ChartKind::Lines, say(locale, "Hour", "Stunde"), ticks, vec![(name, steps(values))], locale)),
        rows: runs(values).into_iter().map(|(start, end)| (format!("{}–{} h", hours(start), hours(end)), shown(values[start], locale))).collect(),
        range: range(values),
        missing: Vec::new(),
    }
}

/// 📈️ The profile of the schedule `id` of one catalogue family; `None` for any other family or an unknown id.
pub(super) fn profile(set: &ScheduleSet, family: &str, id: ScheduleId, locale: Locale) -> Option<Profile> {
    match family {
        "constants" => set.constants.iter().find(|entry| entry.id == id).map(|_| hours_of_one_day(set, id, say(locale, "Constant value profile", "Profil des konstanten Werts"), locale)),
        "daily" => set.daily.iter().find(|entry| entry.id == id).map(|_| hours_of_one_day(set, id, say(locale, "Daily profile", "Tagesprofil"), locale)),
        "weekly" => set.weekly.iter().find(|entry| entry.id == id).map(|entry| week(set, entry, locale)),
        "annual" => set.annual.iter().find(|entry| entry.id == id).map(|entry| year(set, entry, locale)),
        "time_series" => set.time_series.iter().find(|entry| entry.id == id).map(|entry| series_of_steps(id.0, &entry.values, entry.timestep_seconds, locale)),
        _ => None,
    }
}
//#endregion 🔖️Model

//#region 🔖️Admission
/// 🪪️ The schedule id at `index` of one schedule family.
fn id_at(state: &StateScheduleSet, family: &str, index: usize) -> Option<ScheduleId> {
    match family {
        "constants" => state.constants.iter().nth(index).map(|entry| entry.id),
        "daily" => state.daily.iter().nth(index).map(|entry| entry.id),
        "weekly" => state.weekly.iter().nth(index).map(|entry| entry.id),
        "annual" => state.annual.iter().nth(index).map(|entry| entry.id),
        "time_series" => state.time_series.iter().nth(index).map(|entry| entry.id),
        _ => None,
    }
}

/// 🧺️ The engine-shaped schedules one profile reads: the selected schedule and every daily schedule. Limits whose
/// bounds are out of order are left out, as clamping to them is undefined.
fn engine_set(state: &StateScheduleSet, id: ScheduleId) -> ScheduleSet {
    ScheduleSet {
        constants: state.constants.iter().filter(|entry| entry.id == id).map(|entry| crate::schedule::ConstantSchedule { id, value: entry.value }).collect(),
        daily: state.daily.iter().map(|entry| DailySchedule { id: entry.id, hourly_values: *entry.hourly_values.get(), interpolation: *entry.interpolation.get(), limits: entry.limits.get().filter(|limits| limits.min <= limits.max) }).collect(),
        weekly: state.weekly.iter().filter(|entry| entry.id == id).map(|entry| WeeklySchedule { id, daily_schedule_ids: *entry.daily_schedule_ids.get() }).collect(),
        annual: state
            .annual
            .iter()
            .filter(|entry| entry.id == id)
            .map(|entry| AnnualSchedule {
                id,
                rules: entry.rules.get().clone(),
                default_daily_schedule_id: entry.default_daily_schedule_id,
                holiday_daily_schedule_id: *entry.holiday_daily_schedule_id.get(),
                holiday_dates: entry.holiday_dates.get().clone(),
            })
            .collect(),
        time_series: state.time_series.iter().filter(|entry| entry.id == id).map(|entry| crate::schedule::TimeSeriesSchedule { id, values: entry.values.get().clone(), timestep_seconds: entry.timestep_seconds }).collect(),
    }
}
//#endregion 🔖️Admission

//#region 🔖️Render
/// 🦮️ The sentence assistive technology reads for the chart.
fn description(profile: &Profile, locale: Locale) -> String {
    let Profile { name, id, rows, .. } = profile;
    let [low, mean, high] = profile.range.unwrap_or_default().map(|value| shown(value, locale));
    let count = rows.len();
    if locale == Locale::De {
        format!("Diagramm „{name}“ des Zeitplans s{id}: Minimum {low}, Mittel {mean}, Maximum {high}. Die Werte folgen als Zeilen, Anzahl: {count}.")
    } else {
        format!("Chart “{name}” of schedule s{id}: minimum {low}, mean {mean}, maximum {high}. The values follow as rows, number of rows: {count}.")
    }
}

/// 📈️ The chart and value sections of the schedule at `index` of `family`.
pub(super) fn profile_section(mut builder: PanelTreeBuilder, windows: &TreeWindows<'_>, view: &EnergyModelView<'_>, family: &str, index: usize, locale: Locale) -> UiAssemblyResult<PanelTreeBuilder> {
    let Some(id) = id_at(view.schedules, family, index) else { return Ok(builder) };
    let Some(found) = profile(&engine_set(view.schedules, id), family, id, locale) else { return Ok(builder) };
    let mut rows = UiFixedList::default();
    if let Some(drawn) = &found.chart {
        let readout = ChartReadout { unit: chart_unit(&drawn.y_title), at: &|sample| found.at.get(sample).cloned().unwrap_or_default(), locale };
        let surface = chart_readout_surface(&format!("{ROOT}.profile.surface"), drawn, found.name, UiText::clipped(&description(&found, locale)).as_str(), drawn.series.len() as u32, &readout)?;
        let row = ui_id(ui::tree_item(ui_label(found.name)?), format!("{ROOT}.profile.chart"))?;
        push(&mut rows, ui_build(row.try_child(surface).map_err(|_| ui_error("ui.node.child"))?))?;
    } else {
        push(&mut rows, read_only_row("profile.empty", found.name, say(locale, "No values", "Keine Werte")))?;
    }
    if !found.missing.is_empty() {
        let ids = found.missing.iter().map(|id| format!("s{id}")).collect::<Vec<_>>().join(", ");
        let note = format!("{ids} · {}", say(locale, "the value 1 is used", "es gilt der Wert 1"));
        push(&mut rows, read_only_row("profile.missing", say(locale, "Missing daily schedules", "Fehlende Tageszeitpläne"), UiText::clipped(&note).as_str()))?;
    }
    builder = builder.section(format!("{ROOT}.profile"), Some(ui_label(say(locale, "Profile", "Profil"))?), true, rows)?;
    let positions: Vec<usize> = (0..found.rows.len()).collect();
    let title = format!("{} ({})", say(locale, "Profile values", "Profilwerte"), found.rows.len());
    builder = builder.window_section(windows, &format!("{ROOT}.profile.table"), Some(ui_label(&title)?), true, &positions, |at| {
        let (label, value) = &found.rows[*at];
        read_only_row(&format!("profile.table.{at}"), label, value)
    })?;
    let Some(daily) = view.schedules.daily.get(index).filter(|_| family == "daily") else { return Ok(builder) };
    let authored = daily.hourly_values.get();
    let target = format!("s{}", id.0);
    let hours: [usize; 24] = std::array::from_fn(|hour| hour);
    builder.window_section(windows, &format!("{ROOT}.profile.hours"), Some(ui_label(say(locale, "Edit daily hours", "Tagesstunden bearbeiten"))?), false, &hours, |hour| {
        super::entities::schedule_hour(*hour, authored[*hour], &target)
    })
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
