//! 🧪️ Month colours, labels and captions agree with the SQLite expectation.
use super::*;

struct Fixture {
    law: serde_json::Value,
    periods: Vec<(u16, u8)>,
}

impl FaceMonthSource for Fixture {
    fn periods(&self) -> &[(u16, u8)] {
        &self.periods
    }
    fn bounds(&self, column: usize) -> [f64; 2] {
        [0, 1].map(|end| self.law["bounds"][column][end].as_f64().unwrap())
    }
    fn row_of(&self, id: u32) -> Option<usize> {
        self.law["ids"].as_array().unwrap().iter().position(|other| other.as_u64() == Some(u64::from(id)))
    }
    fn kwh(&self, row: usize, month: usize) -> Option<[f64; 4]> {
        let values = self.law["monthly"].get(row)?.get(month)?;
        Some([0, 1, 2, 3].map(|field| values[field].as_f64().unwrap()))
    }
}

fn fixture() -> Fixture {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let periods = law["periods"].as_array().unwrap().iter().map(|pair| (pair[0].as_u64().unwrap() as u16, pair[1].as_u64().unwrap() as u8)).collect();
    Fixture { law, periods }
}

#[test]
fn month_colours_match_the_independent_expectation_on_one_shared_scale() {
    let source = fixture();
    for field in ResultField::ALL {
        for month in 0..source.periods.len() {
            let view = MonthView::new(&source, month as u32 + 1, field).unwrap();
            for (face, id) in source.law["ids"].as_array().unwrap().iter().enumerate() {
                let hex = source.law["colors"][column(field)][month][face].as_str().unwrap();
                assert_eq!(view.color(id.as_u64().unwrap() as u32), Some(hex_to_rgb01(hex)));
            }
            assert_eq!(view.color(source.law["missingId"].as_u64().unwrap() as u32), None);
        }
    }
}

#[test]
fn a_period_past_the_closed_months_shows_the_last_and_zero_is_the_whole_run() {
    let source = fixture();
    assert!(MonthView::new(&source, 0, ResultField::ConductionLoss).is_none());
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let law = &source.law["locales"][key];
        assert_eq!(period_label(&source.periods, 0, locale), law["wholeRun"].as_str().unwrap());
        for (index, caption) in law["captions"].as_array().unwrap().iter().enumerate() {
            assert_eq!(MonthView::new(&source, index as u32 + 1, ResultField::ConductionLoss).unwrap().caption(UnitSystem::Si, locale), caption.as_str().unwrap());
        }
        assert_eq!(period_label(&source.periods, 99, locale), law["periods"][1].as_str().unwrap());
    }
    assert_eq!(period_label(&[(2007, 1), (2008, 1)], 2, Locale::En), "January 2008");
    assert_eq!(month_band(5.0, [5.0, 5.0]), 0);
}

#[test]
fn inch_pound_converts_the_shared_scale_and_the_caption_unit() {
    let source = fixture();
    let view = MonthView::new(&source, 1, ResultField::ConductionLoss).unwrap();
    let (low, high) = view.bounds_in(UnitSystem::Ip);
    assert_eq!((low, high), (view.bounds().0 / 0.2930710701722222, view.bounds().1 / 0.2930710701722222));
    assert!(view.caption(UnitSystem::Ip, Locale::En).ends_with(&format!("{low:.1} – {high:.1} kBtu")));
}
