//! 🧪️ The page choice, resolution and file name laws of the neutral option fixture.

use super::*;

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn number(value: &serde_json::Value) -> usize {
    value.as_u64().unwrap() as usize
}

#[test]
fn page_choices_name_exactly_the_listed_pages() {
    for row in law()["selections"].as_array().unwrap() {
        let count = number(&row["count"]);
        let expected = match &row["pages"] {
            serde_json::Value::Array(pages) => Some(pages.iter().fold(PageSet::default(), |set, page| set.union(PageSet::single(number(page) - 1)))),
            serde_json::Value::String(_) => Some(PageSet::first(count)),
            _ => None,
        };
        assert_eq!(page_selection(row["choice"].as_str().unwrap(), number(&row["active"]), count), expected, "{row}");
    }
}

#[test]
fn resolutions_become_pixels() {
    let law = law();
    let [width, height] = [0, 1].map(|at| law["page"][at].as_f64().unwrap());
    for row in law["resolutions"].as_array().unwrap() {
        let scale = raster_scale(row["scale"].as_f64(), row["dpi"].as_u64().map(|dpi| dpi as u32));
        let pixels = scale.and_then(|scale| raster_size(width, height, scale)).map(|(width, height)| serde_json::json!([width, height]));
        assert_eq!(pixels.unwrap_or(serde_json::Value::Null), row["pixels"], "{row}");
    }
}

#[test]
fn only_a_side_beyond_the_encoder_is_refused_before_work() {
    let law = law();
    for row in law["limits"].as_array().unwrap() {
        let page = (row["page"][0].as_f64().unwrap(), row["page"][1].as_f64().unwrap());
        let outcome = check_raster([page].into_iter(), f64::from(row["dpi"].as_u64().unwrap() as u32) / 72.0);
        match row["largest"].as_u64() {
            None => assert!(outcome.is_ok(), "{row}"),
            Some(largest) => {
                let fault = outcome.unwrap_err();
                assert_eq!(fault.code.as_str(), LAYOUT_EXPORT_RASTER_TOO_LARGE);
                assert_eq!(fault.param("dpi"), Some(largest.to_string().as_str()), "{row}");
                assert!(check_raster([page].into_iter(), largest as f64 / 72.0).is_ok(), "{row}");
            }
        }
    }
    for row in law["projections"].as_array().unwrap() {
        let count = |key: &str| row[key].as_u64().unwrap();
        let projected = projected_scale(row["scale"].as_f64().unwrap(), count("written"), count("painted"), count("total"));
        assert!((projected - row["projected"].as_f64().unwrap()).abs() < 0.002, "{row}: {projected}");
    }
}

#[test]
fn progress_names_the_page_in_both_languages() {
    for row in law()["progress"].as_array().unwrap() {
        let preview = page_progress_preview(number(&row["page"]), number(&row["total"]));
        assert_eq!(serde_json::from_slice::<serde_json::Value>(preview).unwrap(), serde_json::json!({ "en": row["en"], "de": row["de"] }));
    }
    assert!(page_progress_preview(0, 3).is_empty() && page_progress_preview(4, 3).is_empty() && page_progress_preview(1, 513).is_empty());
}

#[test]
fn page_files_have_stable_readable_names() {
    for row in law()["names"].as_array().unwrap() {
        let mut name = [0; PAGE_ENTRY_NAME_BYTES];
        let length = page_entry_name(row["document"].as_str().unwrap(), number(&row["page"]), row["extension"].as_str().unwrap(), &mut name);
        assert_eq!(std::str::from_utf8(&name[..length]).unwrap(), row["name"].as_str().unwrap());
    }
}
