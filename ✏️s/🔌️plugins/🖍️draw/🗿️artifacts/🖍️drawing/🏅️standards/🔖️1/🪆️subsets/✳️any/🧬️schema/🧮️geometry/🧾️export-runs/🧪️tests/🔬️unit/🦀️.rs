//! 🧪️ Export plans, pixel limits and progress texts against the cases the TypeScript twin reads.
use super::*;

fn corpus() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

fn request(row: &serde_json::Value) -> ExportRequest<'_> {
    let number = |key: &str| row[key].as_u64().map(|value| value as u32);
    ExportRequest { format: row["format"].as_str().unwrap(), width: number("width"), height: number("height"), scale: row["scale"].as_f64(), scales: row["scales"].as_str(), quality: number("quality"), dither: row["dither"] == true, clipboard: row["clipboard"] == true }
}

#[test]
fn plans_and_refusals() {
    for row in corpus()["plans"].as_array().unwrap() {
        let planned = plan_export(&request(&row["request"]));
        if let Some(code) = row["refusal"].as_str() {
            assert_eq!(planned.unwrap_err().code(), code, "{row}");
            continue;
        }
        let plan = planned.unwrap();
        assert_eq!(plan.runs() as u64, row["runs"].as_u64().unwrap(), "{row}");
        assert_eq!(plan.scale(plan.runs()), None, "{row}");
        let typed: Vec<f64> = (0..plan.runs()).filter_map(|run| plan.name_scale(run)).collect();
        assert_eq!(typed, row["scales"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect::<Vec<_>>(), "{row}");
        if typed.is_empty() {
            assert_eq!(plan.scale(0), row["single"].as_f64(), "{row}");
        }
    }
}

#[test]
fn effects_painted_in_one_piece() {
    for row in corpus()["effects"].as_array().unwrap() {
        let (width, height) = (row["width"].as_u64().unwrap() as u32, row["height"].as_u64().unwrap() as u32);
        let (scale, spread) = (row["scale"].as_f64().unwrap(), row["spread"].as_f64().unwrap());
        assert_eq!(effects_fit(width, height, spread), row["fits"] == true, "{row}");
        assert_eq!(largest_effect_scale(width, height, scale, spread, row["depth"].as_u64().unwrap() as u32), row["largest"].as_f64(), "{row}");
    }
}

#[test]
fn pixel_limits_and_sizes() {
    let corpus = corpus();
    for row in corpus["fits"].as_array().unwrap() {
        assert_eq!(raster_fits(row["format"].as_str().unwrap(), row["width"].as_u64().unwrap(), row["height"].as_u64().unwrap()), row["fits"].as_bool().unwrap(), "{row}");
    }
    for row in corpus["sizes"].as_array().unwrap() {
        let request = request(&row["request"]);
        let plan = plan_export(&request).unwrap();
        let world = [row["world"][0].as_f64().unwrap(), row["world"][1].as_f64().unwrap()];
        assert_eq!(check_sizes(&request, &plan, world).err().map(ExportRefusal::code), row["refusal"].as_str(), "{row}");
    }
}

#[test]
fn the_largest_scale_that_fits() {
    for row in corpus()["largest"].as_array().unwrap() {
        let world = [row["world"][0].as_f64().unwrap(), row["world"][1].as_f64().unwrap()];
        assert_eq!(largest_fitting_scale(row["format"].as_str().unwrap(), world), row["scale"].as_f64(), "{row}");
    }
}

#[test]
fn panel_settings() {
    let strings = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_string()).collect::<Vec<_>>();
    for row in corpus()["settings"].as_array().unwrap() {
        let ids = strings(&row["ids"]);
        let settings = export_settings(ids.iter().map(String::as_str));
        let expected = &row["expected"];
        assert_eq!((settings.format, u64::from(settings.quality), settings.scales, settings.dither), (expected["format"].as_str().unwrap(), expected["quality"].as_u64().unwrap(), expected["scales"].as_str().unwrap(), expected["dither"] == true), "{row}");
    }
    for row in corpus()["choices"].as_array().unwrap() {
        let next = choose_export_setting(&strings(&row["settings"]), row["name"].as_str().unwrap(), row["value"].as_str().unwrap());
        assert_eq!(next, (!row["next"].is_null()).then(|| strings(&row["next"])), "{row}");
    }
}

#[test]
fn progress_texts() {
    for row in corpus()["previews"].as_array().unwrap() {
        assert_eq!(run_preview(row["run"].as_u64().unwrap() as usize, row["runs"].as_u64().unwrap() as usize), row["text"].as_str().unwrap().as_bytes(), "{row}");
    }
    for runs in 2..=EXPORT_SCALE_CAPACITY {
        for run in 0..runs {
            let text: serde_json::Value = serde_json::from_slice(run_preview(run, runs)).unwrap();
            assert_eq!(text["en"], format!("Export {} of {runs}", run + 1));
        }
    }
}
