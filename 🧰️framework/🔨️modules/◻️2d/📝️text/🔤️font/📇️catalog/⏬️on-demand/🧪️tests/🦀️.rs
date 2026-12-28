//! ⏬️ On-demand fonts: declaration, states and notices as the shared cases say.
use super::*;

#[test]
fn on_demand_fonts_follow_the_shared_cases() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let declared: serde_json::Value = serde_json::from_str(include_str!("../🔣️.json")).unwrap();
    for (font, row) in ON_DEMAND_FONTS.iter().zip(declared["fonts"].as_array().unwrap()) {
        assert_eq!((font.family, font.file, font.byte_size, font.root), (row["family"].as_str().unwrap(), row["file"].as_str().unwrap(), row["byteSize"].as_u64().unwrap(), row["root"].as_str().unwrap()));
        let ranges = row["coverage"].as_array().unwrap().iter().map(|range| (range[0].as_u64().unwrap() as u32, range[1].as_u64().unwrap() as u32)).collect::<Vec<_>>();
        assert_eq!(font.coverage, ranges);
    }
    let characters = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|text| text.as_str().unwrap().chars().next().unwrap()).collect::<Vec<_>>();
    for row in law["needed"].as_array().unwrap() {
        let families = needed_on_demand_fonts(&characters(&row["missing"])).iter().map(|font| font.family).collect::<Vec<_>>();
        assert_eq!(serde_json::json!(families), row["families"]);
    }
    for run in law["runs"].as_array().unwrap() {
        let (mut fonts, family, missing) = (OnDemandFonts::default(), ON_DEMAND_FONTS[0].family, characters(&run["missing"]));
        for step in run["steps"].as_array().unwrap() {
            match step["do"].as_str().unwrap() {
                "want" => assert_eq!(fonts.want(&missing).len() as u64, step["fetch"].as_u64().unwrap()),
                "arrived" => drop(fonts.arrived(family, step["size"].as_u64().unwrap(), step["root"].as_str().unwrap())),
                "unreachable" => fonts.unreachable(family),
                _ => fonts.retry(),
            }
            let state = format!("{:?}", fonts.state(family)).to_lowercase();
            let notice = fonts.notices(&missing).first().map(|notice| notice.1);
            assert_eq!(serde_json::json!([state, fonts.export_waits(&missing), notice]), serde_json::json!([step["state"], step["waits"], step["notice"]]), "{}", run["name"]);
        }
    }
}
