//! 🪟️ The view moves the selection out from under floating controls, and node text reads on every node fill of every theme.

use semio_os_infinite_board_dag_model::*;
use semio_os_infinite_board_engine::CanvasPalette;
use semio_framework_canvas as canvas;
use serde_json::Value;

const FIXTURE: &str = include_str!("../../🧫️fixtures/🪟️clear-view/🔣️.json");

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().expect("array").iter().map(|found| found.as_f64().expect("number")).collect()
}

fn rect(value: &Value) -> [f64; 4] {
    numbers(value).try_into().expect("rect")
}

fn color(value: &Value) -> canvas::Color {
    let text = value.as_str().expect("hex");
    let channel = |at: usize| u8::from_str_radix(&text[at..at + 2], 16).expect("channel");
    canvas::Color::from_rgba8(channel(1), channel(3), channel(5), 255)
}

#[test]
fn clearing_shift_matches_the_fixture() {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("fixture");
    let viewport = numbers(&fixture["viewport"]);
    for case in fixture["cases"].as_array().expect("cases") {
        let obscured: Vec<[f64; 4]> = case["obscured"].as_array().expect("obscured").iter().map(rect).collect();
        let found = dag_clearing_shift((viewport[0], viewport[1]), rect(&case["target"]), &obscured);
        let expected = (!case["shift"].is_null()).then(|| numbers(&case["shift"])).map(|shift| (shift[0], shift[1]));
        assert_eq!(found, expected, "{}", case["name"]);
    }
}

#[test]
fn contrast_matches_the_published_ratios() {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("fixture");
    for case in fixture["contrast"].as_array().expect("contrast") {
        let found = dag_contrast(color(&case["ink"]), color(&case["ground"]));
        assert!((found - case["ratio"].as_f64().expect("ratio")).abs() < 0.01, "{case}: {found}");
    }
}

#[test]
fn node_text_reads_on_every_node_fill_in_every_theme() {
    for (name, board) in [("light", &ui_styling::BOARD_LIGHT), ("dark", &ui_styling::BOARD_DARK), ("mono light", &ui_styling::BOARD_MONO_LIGHT), ("mono dark", &ui_styling::BOARD_MONO_DARK)] {
        let theme = CanvasPalette::from_board_palette(board);
        for state in 0..16u8 {
            let [dimmed, selected, highlighted, hovered] = [1, 2, 4, 8].map(|bit| state & bit != 0);
            let fill = dag_node_paint_fill(DagDrawLod::Normal, &theme, dimmed, selected, highlighted, hovered).expect("body");
            let ground = dag_composite(fill, theme.raster_clear);
            let ink = dag_composite(dag_node_label_fill(&theme, dimmed, selected, highlighted, hovered), ground);
            let minimum = if dimmed { DAG_DIMMED_CONTRAST } else { DAG_TEXT_CONTRAST };
            assert!(dag_contrast(ink, ground) >= minimum, "{name} state {state}: {}", dag_contrast(ink, ground));
        }
    }
}
