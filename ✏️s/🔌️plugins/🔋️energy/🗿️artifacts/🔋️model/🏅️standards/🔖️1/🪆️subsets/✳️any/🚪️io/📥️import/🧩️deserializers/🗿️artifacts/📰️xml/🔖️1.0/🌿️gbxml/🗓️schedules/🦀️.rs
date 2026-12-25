//! 🗓️ gbXML `Schedule`, `WeekSchedule` and `DaySchedule` as model day, week and year schedules.

use super::*;

const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// 🗂️ The imported schedules by gbXML id and the ids handed out so far.
#[derive(Default)]
pub struct Schedules {
    by_id: BTreeMap<String, ScheduleId>,
    last: u32,
    constants: Vec<(u64, ScheduleId)>,
}

impl Schedules {
    fn mint(&mut self) -> ScheduleId {
        self.last += 1;
        ScheduleId(self.last)
    }

    /// 🔢️ The constant schedule of `value`, shared between equal values.
    pub fn constant(&mut self, model: &mut Model, value: f64) -> ScheduleId {
        if let Some((_, id)) = self.constants.iter().find(|(bits, _)| *bits == value.to_bits()) {
            return *id;
        }
        let id = self.mint();
        self.constants.push((value.to_bits(), id));
        model.schedules.constants.push(ConstantSchedule { id, value });
        id
    }

    pub fn find(&self, id_ref: &str) -> Option<ScheduleId> {
        self.by_id.get(id_ref).copied()
    }

    pub fn read(root: &Element, context: &mut Context, model: &mut Model) -> Self {
        let mut schedules = Schedules::default();
        let mut days: BTreeMap<String, [f64; 24]> = BTreeMap::new();
        for element in root.children_named("DaySchedule") {
            let (id, name) = element.identity();
            context.audit(element, "DaySchedule", &name, &["Name", "Description", "ScheduleValue"]);
            let values: Vec<f64> = element.children_named("ScheduleValue").filter_map(Element::number).collect();
            if values.is_empty() || 24 % values.len() != 0 && values.len() % 24 != 0 {
                context.notice("gbxml.schedule.day-incomplete", "DaySchedule", &name, format!("skipped, {} values do not divide a day of 24 hours", values.len()), format!("übersprungen, {} Werte teilen den Tag nicht in 24 Stunden", values.len()));
                continue;
            }
            let hourly = if values.len() <= 24 {
                std::array::from_fn(|hour| values[hour * values.len() / 24])
            } else {
                let per_hour = values.len() / 24;
                context.notice("gbxml.schedule.sub-hourly-averaged", "DaySchedule", &name, "values within one hour are averaged", "Werte innerhalb einer Stunde werden gemittelt");
                std::array::from_fn(|hour| values[hour * per_hour..(hour + 1) * per_hour].iter().sum::<f64>() / per_hour as f64)
            };
            days.insert(id, hourly);
        }

        let mut weeks: BTreeMap<String, [[f64; 24]; 7]> = BTreeMap::new();
        for element in root.children_named("WeekSchedule") {
            let (id, name) = element.identity();
            context.audit(element, "WeekSchedule", &name, &["Name", "Description", "Day"]);
            let mut week: [Option<[f64; 24]>; 7] = [None; 7];
            let mut ordered: Vec<(u8, &str, &str)> = element
                .children_named("Day")
                .filter_map(|day| {
                    let kind = day.attr("dayType")?;
                    let rank = match kind {
                        "All" => 2,
                        "Weekday" | "Weekend" | "WeekendOrHoliday" => 1,
                        _ => 0,
                    };
                    Some((rank, kind, day.attr("dayScheduleIdRef")?))
                })
                .collect();
            ordered.sort_by_key(|(rank, ..)| *rank);
            for (_, kind, day_ref) in ordered {
                let Some(hourly) = days.get(day_ref).copied() else {
                    context.notice("gbxml.schedule.day-missing", "WeekSchedule", &name, format!("day schedule \"{day_ref}\" is not imported"), format!("der Tagesgang \"{day_ref}\" wurde nicht übernommen"));
                    continue;
                };
                let slots: &[usize] = match kind {
                    "All" => &[0, 1, 2, 3, 4, 5, 6],
                    "Weekday" => &[1, 2, 3, 4, 5],
                    "Weekend" | "WeekendOrHoliday" => &[0, 6],
                    "Holiday" | "HeatingDesignDay" | "CoolingDesignDay" | "Custom" => {
                        context.notice("gbxml.schedule.day-type-dropped", "WeekSchedule", &name, format!("the {kind} profile is not kept"), format!("das Profil {kind} wird nicht übernommen"));
                        &[]
                    }
                    other => match DAYS.iter().position(|day| *day == other) {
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
                    week[*slot].get_or_insert(hourly);
                }
            }
            if week.iter().any(Option::is_none) {
                context.notice("gbxml.schedule.week-incomplete", "WeekSchedule", &name, "weekdays without a profile are 0", "Wochentage ohne Profil sind 0");
            }
            weeks.insert(id, std::array::from_fn(|slot| week[slot].unwrap_or([0.0; 24])));
        }

        for element in root.children_named("Schedule") {
            let (id, name) = element.identity();
            context.audit(element, "Schedule", &name, &["Name", "Description", "YearSchedule"]);
            let mut periods: Vec<((u8, u8), [[f64; 24]; 7])> = element
                .children_named("YearSchedule")
                .filter_map(|year| {
                    let week = year.child("WeekScheduleId")?.attr("weekScheduleIdRef")?;
                    let end = year.child("EndDate").map(Element::text).and_then(|date| month_day(&date)).unwrap_or((12, 31));
                    Some((end, *weeks.get(week)?))
                })
                .collect();
            if periods.is_empty() {
                context.notice("gbxml.schedule.empty", "Schedule", &name, "skipped, it names no imported week schedule", "übersprungen, er nennt keinen übernommenen Wochenplan");
                continue;
            }
            periods.sort_by_key(|(end, _)| *end);
            let schedule = schedules.mint();
            let mut last = schedules.last;
            let lost = compose_schedule(model, schedule, &periods, &mut || {
                last += 1;
                ScheduleId(last)
            });
            schedules.last = last;
            if lost {
                context.notice("gbxml.schedule.weekdays-in-year", "Schedule", &name, "a year schedule keeps one day profile per period; the Monday profile applies to all weekdays", "ein Jahresplan behält je Zeitraum ein Tagesprofil; das Montagsprofil gilt für alle Wochentage");
            }
            schedules.by_id.insert(id, schedule);
        }
        schedules
    }
}

/// 📅️ Month and day of an ISO date `YYYY-MM-DD` or `--MM-DD`.
fn month_day(date: &str) -> Option<(u8, u8)> {
    let mut parts = date.trim().rsplit('-');
    let day = parts.next()?.get(..2)?.parse().ok()?;
    let month = parts.next()?.parse().ok()?;
    Some((month, day))
}
