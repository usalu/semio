use super::{rectangle, Hole, SectionPick, Unlined};
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanBounds, PlanKind, PlanLinework, PlanPolyline, PlanStyle, PlanVertex};
use serde_json::Value;

fn table() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("the section pick table")
}

fn name(row: &Value, key: &str) -> String {
    row[key].as_str().expect("a name").to_string()
}

fn numbers<const N: usize>(value: &Value) -> [f64; N] {
    std::array::from_fn(|index| value[index].as_f64().expect("a number"))
}

fn rows<'a>(table: &'a Value, key: &str) -> &'a Vec<Value> {
    table[key].as_array().expect("a list")
}

fn drawing(table: &Value, hollow: bool) -> PlanLinework {
    let regions = rows(table, "regions")
        .iter()
        .map(|row| {
            let mut region = rectangle(&name(row, "element"), numbers(&row["rect"]));
            if row["kind"] == "cut" {
                (region.kind, region.style) = (PlanKind::SectionCut, PlanStyle::Cut);
            }
            if hollow {
                region.holes = rows(table, "holes").iter().filter(|hole| hole["host"] == row["element"]).map(|hole| rectangle("", numbers(&hole["rect"])).outer).collect();
            }
            region
        })
        .collect();
    let corner = |at: [f64; 2]| PlanVertex { x: at[0], y: at[1], bulge: 0.0 };
    let polylines = rows(table, "edges").iter().map(|row| PlanPolyline { id: name(row, "element"), element: name(row, "element"), kind: PlanKind::Edge, style: PlanStyle::Projection, closed: false, vertices: vec![corner(numbers(&row["from"])), corner(numbers(&row["to"]))] }).collect();
    PlanLinework { storey: String::new(), cut_height: 0.0, cut_elevation: 0.0, regions, polylines, texts: Vec::new(), bounds: PlanBounds { min_x: 0.0, min_y: -0.2, max_x: 10.2, max_y: 3.0 } }
}

#[semio_framework_async_macros::async_test]
async fn the_section_pick_answers_front_to_back() {
    let table = table();
    let unlined = Unlined {
        holes: rows(&table, "holes").iter().map(|row| Hole { host: name(row, "host"), region: rectangle(&name(row, "element"), numbers(&row["rect"])) }).collect(),
        rooms: rows(&table, "rooms").iter().map(|row| rectangle(&name(row, "element"), numbers(&row["rect"]))).collect(),
    };
    let reach = table["reach"].as_f64().expect("the reach");
    for (cases, hollow) in [("cases", false), ("holed", true)] {
        let drawing = drawing(&table, hollow);
        let unlined = if hollow { unlined.clone() } else { Unlined { holes: Vec::new(), rooms: unlined.rooms.clone() } };
        for case in rows(&table, cases) {
            let hidden: Vec<&str> = case["hidden"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            let backdrop = |element: &str| rows(&table, "backdrop").iter().any(|row| row == element);
            let pick = SectionPick::of(&drawing, &unlined, &backdrop, &|element: &str| !hidden.contains(&element));
            assert_eq!(pick.at(numbers(&case["at"]), reach), case["picked"].as_str(), "{}", case["name"]);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn unfilled_openings_are_clipped_to_the_view_plane() {
    for case in rows(&table(), "clipping") {
        let actual = super::clip_span(numbers(&case["span"]), case["length"].as_f64().unwrap());
        let expected = case["expected"].as_array().map(|_| numbers(&case["expected"]));
        assert_eq!(actual, expected, "{}", case["name"]);
    }
}
