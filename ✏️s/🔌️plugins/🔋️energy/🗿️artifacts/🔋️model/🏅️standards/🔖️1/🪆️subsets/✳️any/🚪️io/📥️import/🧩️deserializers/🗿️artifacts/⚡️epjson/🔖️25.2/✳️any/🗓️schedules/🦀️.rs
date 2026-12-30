//! 🗓️ `Schedule:Constant` and `Schedule:Compact` as constant, day, week and year schedules, and the name to [`ScheduleId`] map every reference resolves through.

use super::*;

/// 🆔️ Recovers the [`ScheduleId`] that the export leaf encoded in a case-insensitive schedule name.
pub fn schedule_id_from_name(name: &str) -> Option<ScheduleId> {
    let (label, number) = name.split_once(' ')?;
    if !label.eq_ignore_ascii_case("Schedule") { return None; }
    number.parse::<u32>().ok().map(ScheduleId)
}

/// 🗂️ The schedules of the document by lower-cased name.
#[derive(Default)]
pub(super) struct ScheduleNames(std::collections::BTreeMap<String, ScheduleId>);

impl ScheduleNames {
    pub(super) fn find(&self, name: &str) -> Option<ScheduleId> {
        self.0.get(&name.to_lowercase()).copied()
    }

    /// 🔗️ Resolves only an unambiguous imported schedule; an authored zero remains a valid ID.
    pub(super) fn reference(&self, fields: &Object, key: &str, kind: &str, subject: &str, notices: &mut Vec<Notice>) -> Option<ScheduleId> {
        let named = text(fields, key).unwrap_or_default();
        let result = self.find(named);
        if result.is_none() {
            notices.push(notice("epjson.schedule.reference-missing", kind, subject, format!("{key} names the schedule \"{named}\", which was not imported. The dependent object is skipped."), format!("{key} nennt den Zeitplan \"{named}\", der nicht übernommen wurde. Das abhängige Objekt wird übersprungen.")));
        }
        result
    }
}

/// 📆️ One `Through:` period with the profile of each weekday, Sunday first.
struct Period {
    end: (u8, u8),
    week: [Option<[f64; 24]>; 7],
    other: Option<[f64; 24]>,
}

const DAYS: [&str; 7] = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];

fn row_text(item: &Value) -> Option<String> {
    let value = item.as_object()?.get("field")?;
    Some(match value {
        Value::String(text) => text.trim().to_string(),
        _ => semio_framework_pack_json::to_string(value),
    })
}

fn after<'a>(entry: &'a str, keyword: &str) -> Option<&'a str> {
    let head = entry.get(..keyword.len())?;
    head.eq_ignore_ascii_case(keyword).then(|| entry[keyword.len()..].trim_start_matches(':').trim())
}

fn parse_compact(name: &str, items: &[Value], notices: &mut Vec<Notice>) -> Vec<Period> {
    let mut periods: Vec<Period> = Vec::new();
    let mut selectors: Vec<String> = Vec::new();
    let mut profile = [0.0f64; 24];
    let mut filled = 0usize;
    let mut until: Option<usize> = None;
    let mut approximated: Vec<String> = Vec::new();
    let close = |periods: &mut Vec<Period>, selectors: &[String], profile: &mut [f64; 24], filled: &mut usize, approximated: &mut Vec<String>| {
        let Some(period) = periods.last_mut() else { return };
        if selectors.is_empty() {
            return;
        }
        if *filled < 24 {
            approximated.push(format!("For: {} ends at hour {filled}", selectors.join(" ")));
        }
        for selector in selectors {
            let slots: &[usize] = match selector.as_str() {
                "alldays" => &[0, 1, 2, 3, 4, 5, 6],
                "weekdays" => &[1, 2, 3, 4, 5],
                "weekends" => &[0, 6],
                day => match DAYS.iter().position(|candidate| *candidate == day) {
                    Some(0) => &[0],
                    Some(1) => &[1],
                    Some(2) => &[2],
                    Some(3) => &[3],
                    Some(4) => &[4],
                    Some(5) => &[5],
                    Some(6) => &[6],
                    _ => &[],
                },
            };
            for slot in slots {
                period.week[*slot].get_or_insert(*profile);
            }
            if selector == "allotherdays" {
                period.other = Some(*profile);
            } else if slots.is_empty() {
                approximated.push(format!("the {selector} profile is not kept"));
            }
        }
        (*profile, *filled) = ([0.0; 24], 0);
    };
    for entry in items.iter().filter_map(row_text) {
        if let Some(rest) = after(&entry, "Through") {
            close(&mut periods, &selectors, &mut profile, &mut filled, &mut approximated);
            selectors.clear();
            let mut parts = rest.split('/').map(|part| part.trim().parse::<u8>().unwrap_or(0));
            periods.push(Period { end: (parts.next().unwrap_or(12), parts.next().unwrap_or(31)), week: [None; 7], other: None });
        } else if let Some(rest) = after(&entry, "For") {
            close(&mut periods, &selectors, &mut profile, &mut filled, &mut approximated);
            selectors = rest.split_whitespace().map(str::to_lowercase).collect();
        } else if after(&entry, "Interpolate").is_some() {
            if !entry.to_lowercase().ends_with("no") {
                approximated.push("interpolation is not kept".to_string());
            }
        } else if let Some(rest) = after(&entry, "Until") {
            let mut parts = rest.split(':').map(|part| part.trim().parse::<usize>().unwrap_or(0));
            let (hour, minute) = (parts.next().unwrap_or(24), parts.next().unwrap_or(0));
            if minute != 0 {
                approximated.push(format!("Until: {rest} is rounded to a full hour"));
            }
            until = Some((hour + usize::from(minute >= 30)).min(24));
        } else if let Some(end) = until.take() {
            let value = entry.parse::<f64>().unwrap_or_else(|_| {
                approximated.push(format!("\"{entry}\" is not a number and reads as 0"));
                0.0
            });
            for slot in profile.iter_mut().take(end).skip(filled) {
                *slot = value;
            }
            filled = filled.max(end);
        } else {
            approximated.push(format!("\"{entry}\" is skipped"));
        }
    }
    close(&mut periods, &selectors, &mut profile, &mut filled, &mut approximated);
    if !approximated.is_empty() {
        let listed = approximated.join(", ");
        notices.push(notice("epjson.schedule.approximated", "Schedule:Compact", name, format!("approximated: {listed}"), format!("angenähert: {listed}")));
    }
    periods
}

/// 📅️ Decodes every schedule of the document into the model and returns their names.
pub(super) fn decode_schedules(root: &Object, model: &mut Model, notices: &mut Vec<Notice>) -> ScheduleNames {
    let constants: Vec<(&str, &Object)> = objects(root, "Schedule:Constant").into_iter().filter(|(name, _)| !name.eq_ignore_ascii_case(DUAL_SETPOINT_CONTROL_SCHEDULE)).collect();
    let compacts = objects(root, "Schedule:Compact");
    let mut names = ScheduleNames::default();
    let rows = || constants.iter().map(|(name, _)| ("Schedule:Constant", *name)).chain(compacts.iter().map(|(name, _)| ("Schedule:Compact", *name)));
    let mut name_counts = std::collections::HashMap::<String, usize>::new();
    let mut id_counts = std::collections::HashMap::<u32, usize>::new();
    for (_, name) in rows() {
        *name_counts.entry(name.to_lowercase()).or_default() += 1;
        if let Some(id) = schedule_id_from_name(name) {
            *id_counts.entry(id.0).or_default() += 1;
        }
    }
    let ambiguous = |name: &str| {
        name_counts.get(&name.to_lowercase()) != Some(&1)
            || schedule_id_from_name(name).is_some_and(|id| id_counts.get(&id.0) != Some(&1))
    };
    for (kind, name) in rows() {
        if ambiguous(name) {
            notices.push(notice("epjson.schedule.ambiguous", kind, name, "The schedule is skipped because its name or numeric identity is ambiguous.", "Der Zeitplan wird übersprungen, weil sein Name oder seine numerische Identität mehrdeutig ist."));
        }
    }
    let constants: Vec<_> = constants.iter().copied().filter(|(name, _)| !ambiguous(name)).collect();
    let compacts: Vec<_> = compacts.iter().copied().filter(|(name, _)| !ambiguous(name)).collect();
    let explicit: std::collections::BTreeSet<u32> = constants.iter().chain(&compacts).filter_map(|(name, _)| schedule_id_from_name(name)).map(|id| id.0).collect();
    let mut minted = 100_000u32;
    let mut mint = move || {
        minted += 1;
        while explicit.contains(&minted) {
            minted += 1;
        }
        ScheduleId(minted)
    };
    let mut assign = |kind: &str, name: &str| {
        let id = schedule_id_from_name(name).unwrap_or_else(|| {
            let id = mint();
            notices.push(notice("epjson.schedule.name-not-kept", kind, name, format!("The model uses numeric schedule names. This schedule becomes {}.", id.0), format!("Das Modell verwendet numerische Zeitplannamen. Dieser Zeitplan erhält die Nummer {}.", id.0)));
            id
        });
        names.0.insert(name.to_lowercase(), id);
        id
    };
    let constant_rows: Vec<_> = constants.into_iter().map(|(name, fields)| (assign("Schedule:Constant", name), fields)).collect();
    let compact_rows: Vec<_> = compacts.into_iter().map(|(name, fields)| (assign("Schedule:Compact", name), name, fields)).collect();
    for (id, fields) in constant_rows {
        model.schedules.constants.push(ConstantSchedule { id, value: number_or(fields, "hourly_value", 0.0) });
    }
    let mut composed = Vec::new();
    for (id, name, fields) in compact_rows {
        let periods = parse_compact(name, fields.get("data").and_then(Value::as_array).map_or::<&[Value], _>(&[], Vec::as_slice), notices);
        let weeks: Vec<((u8, u8), [[f64; 24]; 7])> = periods.iter().map(|period| (period.end, std::array::from_fn(|slot| period.week[slot].or(period.other).unwrap_or([0.0; 24])))).collect();
        match weeks.as_slice() {
            [] => model.schedules.daily.push(day_schedule(id, [0.0; 24])),
            [(_, week)] if week.iter().all(|day| day == &week[0]) => model.schedules.daily.push(day_schedule(id, week[0])),
            _ => composed.push((name, id, weeks)),
        }
    }
    for (name, id, weeks) in composed {
        if compose_schedule(model, id, &weeks, &mut mint) {
            notices.push(notice("epjson.schedule.weekdays-in-year", "Schedule:Compact", name, "a year schedule keeps one day profile per period; the Monday profile applies to all weekdays", "ein Jahresplan behält je Zeitraum ein Tagesprofil; das Montagsprofil gilt für alle Wochentage"));
        }
    }
    names
}

/// 🧩️ Adds the week profiles of consecutive periods as schedule `id`: a day schedule when all weekdays of one period agree, a week schedule for one period, else a year schedule. Day schedules with an equal profile are shared. Returns whether weekday differences were lost.
pub(crate) fn compose_schedule(model: &mut Model, id: ScheduleId, weeks: &[((u8, u8), [[f64; 24]; 7])], mint: &mut impl FnMut() -> ScheduleId) -> bool {
    let mut day_of = |model: &mut Model, hourly: [f64; 24]| match model.schedules.daily.iter().find(|daily| daily.hourly_values == hourly) {
        Some(daily) => daily.id,
        None => {
            let id = mint();
            model.schedules.daily.push(day_schedule(id, hourly));
            id
        }
    };
    match weeks {
        [] => {
            model.schedules.daily.push(day_schedule(id, [0.0; 24]));
            false
        }
        [(_, week)] if week.iter().all(|day| day == &week[0]) => {
            model.schedules.daily.push(day_schedule(id, week[0]));
            false
        }
        [(_, week)] => {
            let daily_schedule_ids = std::array::from_fn(|slot| day_of(model, week[slot]));
            model.schedules.weekly.push(WeeklySchedule { id, daily_schedule_ids });
            false
        }
        _ => {
            let mut start = (1u8, 1u8);
            let mut rules = Vec::new();
            for (end, week) in weeks {
                rules.push(CompactScheduleRule { start_month: start.0, start_day: start.1, end_month: end.0, end_day: end.1, daily_schedule_id: day_of(model, week[1]) });
                start = next_day(*end);
            }
            let default_daily_schedule_id = rules.last().map_or(ScheduleId(0), |rule| rule.daily_schedule_id);
            model.schedules.annual.push(AnnualSchedule { id, rules, default_daily_schedule_id, holiday_daily_schedule_id: None, holiday_dates: Vec::new() });
            weeks.iter().any(|(_, week)| week.iter().any(|day| day != &week[1]))
        }
    }
}

fn day_schedule(id: ScheduleId, hourly_values: [f64; 24]) -> DailySchedule {
    DailySchedule { id, hourly_values, interpolation: ScheduleInterpolation::Discrete, limits: None }
}

fn next_day((month, day): (u8, u8)) -> (u8, u8) {
    let days = [31u8, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let length = days.get(usize::from(month.saturating_sub(1))).copied().unwrap_or(31);
    if day >= length {
        (month % 12 + 1, 1)
    } else {
        (month, day + 1)
    }
}

#[cfg(test)]
mod holiday_notice_tests {
    use super::*;
    #[test]
    fn omitted_holiday_profiles_are_not_silent() {
        let fixture: Value = semio_framework_pack_json::parse(include_str!("🧪️tests/holiday-notice.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let items: Vec<Value> = case["entries"].as_array().unwrap().iter().map(|entry| { let mut row = Object::new(); row.insert("field".into(), entry.clone()); Value::Object(row) }).collect();
            let mut notices = Vec::new();
            parse_compact(case["name"].as_str().unwrap(), &items, &mut notices);
            assert_eq!(notices.len(), case["notices"].as_u64().unwrap() as usize);
        }
    }
}
