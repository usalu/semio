//! 🧪️ The body of a signature window against the language-agnostic fixture `🔣️.json`: any number of fixed rows, list entries, drawings and markers stays inside the node budget, and every list entry is reached by scrolling.

use super::*;
use semio_s_plugin_norm_structural_scene::{Axis, AxisScale, Interval, LocalizedCopy, Marker, MarkerShape, QuantityKind, TickRule, Tone, Vec2};
use serde_json::Value;

const BODY: &str = "norm.test.play.window";

fn fixture() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("fixture")
}

fn numbers(value: &Value) -> Vec<usize> {
    value.as_array().expect("numbers").iter().map(|number| number.as_u64().expect("number") as usize).collect()
}

fn copy(text: &str) -> LocalizedCopy {
    LocalizedCopy::new(text, text)
}

fn drawing(index: usize, markers: usize) -> Diagram2d {
    let axis = |name: &str| Axis { label: copy(name), quantity: QuantityKind::Dimensionless, unit: "1".into(), scale: AxisScale::Linear, domain: Some(Interval::new(0.0, 1.0)), ticks: TickRule::Auto };
    let marker = |at: usize| Marker { id: format!("m-{at}"), at: Vec2::new(at as f64 / 100.0, 0.5), shape: MarkerShape::Circle, tone: Tone::Neutral, label: copy(&format!("Marker {at}")), utilisation: None, bound_check: None, binding: None };
    Diagram2d {
        id: format!("drawing-{index}"),
        title: copy(&format!("Drawing {index}")),
        description: copy("A drawing of the test."),
        axes: vec![axis("x"), axis("y")],
        series: Vec::new(),
        markers: (0..markers).map(marker).collect(),
        annotations: Vec::new(),
        focus: None,
        legend: false,
        table_twin: semio_s_plugin_norm_structural_scene::DataTable { columns: Vec::new() },
    }
}

fn row(id: String) -> UiAssemblyResult<BuiltNode> {
    signature_table_row(id, "Row", &["value".to_owned()])
}

fn group(rows: usize) -> SignatureGroup {
    SignatureGroup { key: format!("{BODY}.fixed"), title: "Fixed".into(), rows: (0..rows).map(|index| row(format!("{BODY}.row.{index}")).expect("row")).collect() }
}

fn drawn(sections: Vec<SignatureSection<'static>>, drawings: &[Diagram2d], view: &semio_plugin::ViewModel) -> Value {
    let windows = TreeWindows::for_body(view, BODY);
    let node = render_signature_window(BODY, "Heading", "Alternative", sections, drawings, None, &windows, view.locale).expect("window");
    let text = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("projection");
    serde_json::from_str(&text).expect("json")
}

fn count(node: &Value) -> usize {
    1 + node["children"].as_array().map_or(0, |children| children.iter().map(count).sum())
}

fn find<'n>(node: &'n Value, key: &str) -> Option<&'n Value> {
    if node["key"] == key { Some(node) } else { node["children"].as_array()?.iter().find_map(|child| find(child, key)) }
}

fn view(locale: Locale, offset: usize, rows: usize) -> semio_plugin::ViewModel {
    let request = semio_plugin::TreeWindowRequest { body_key: BODY.into(), node_key: format!("{BODY}.list"), open: Some(true), offset: offset as u32, rows: rows as u32 };
    semio_plugin::ViewModel { tree_windows: vec![request], ..semio_plugin::ViewModel::new(locale, Terminology::Native) }
}

fn list(total: usize) -> SignatureSection<'static> {
    SignatureSection::listed(format!("{BODY}.list"), "List".into(), total, |index| row(format!("{BODY}.entry.{index}")))
}

#[test]
fn every_mix_of_rows_entries_and_drawings_stays_inside_the_budget_and_reaches_every_entry() {
    let fixture = fixture();
    let maximum = fixture["maximumNodes"].as_u64().expect("maximum") as usize;
    assert_eq!(maximum, semio_ui_contract::UI_DOCUMENT_NODES, "the fixture names the budget of the framework");
    let page = fixture["page"].as_u64().expect("page") as usize;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for fixed in numbers(&fixture["counts"]) {
        for total in numbers(&fixture["counts"]) {
            for (drawings, markers) in numbers(&fixture["drawings"]).into_iter().flat_map(|drawings| numbers(&fixture["markers"]).into_iter().map(move |markers| (drawings, markers))) {
                let name = format!("{fixed} fixed rows, {total} entries, {drawings} drawings of {markers} markers");
                let drawings: Vec<Diagram2d> = (0..drawings).map(|index| drawing(index, markers)).collect();
                let first = drawn(vec![group(fixed).into(), list(total)], &drawings, &semio_plugin::ViewModel::new(Locale::En, Terminology::Native));
                assert!(count(&first) <= maximum, "{name}: {} nodes at first", count(&first));
                let (mut offset, mut rows, mut reached) = (0, page, std::collections::BTreeSet::new());
                while offset < total {
                    let shown = drawn(vec![group(fixed).into(), list(total)], &drawings, &view(Locale::De, offset, rows));
                    assert!(count(&shown) <= maximum, "{name}: {} nodes at {offset}", count(&shown));
                    let section = find(&shown, &format!("{BODY}.list")).expect("list");
                    let keys: Vec<String> = section["children"].as_array().expect("rows").iter().map(|row| row["key"].as_str().expect("key").to_owned()).collect();
                    assert!(!keys.is_empty(), "{name}: rows at {offset}");
                    let next = section["component"]["window"]["offset"].as_u64().expect("offset") as usize + keys.len();
                    assert!(next > offset || keys.len() < rows, "{name}: moves on from {offset}");
                    (offset, rows) = (offset.max(next), rows.min(keys.len()));
                    reached.extend(keys);
                }
                assert_eq!(reached.len(), total, "{name}");
            }
        }
    }
}

#[test]
fn a_fixed_group_that_does_not_fit_says_how_many_rows_it_shows_and_where_the_rest_is() {
    let fixture = fixture();
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        for (name, place) in [("shortened", Some(("in the outliner", "in der Gliederung"))), ("unplaced", None)] {
            let shown = drawn(vec![SignatureSection::Fixed { group: group(33), place }], &[], &semio_plugin::ViewModel::new(locale, Terminology::Native));
            let expected = fixture[name][key].as_str().expect("wording");
            assert!(shown.to_string().contains(expected), "{name} in {key}: {expected}");
        }
        assert!(!drawn(vec![group(31).into()], &[], &semio_plugin::ViewModel::new(locale, Terminology::Native)).to_string().contains(".shortened"), "a group that fits has no note");
        let named = named_entries(33, ", ", ("in the list below", "in der Liste unten"), locale, |index| index.to_string());
        assert_eq!(named, fixture["named"][key].as_str().expect("wording"));
    }
}

#[test]
fn a_disclosure_that_does_not_fit_keeps_its_first_rows_and_says_so() {
    let fixture = fixture();
    let maximum = fixture["maximumNodes"].as_u64().expect("maximum") as usize;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let rows = |id: &str, count: usize| -> Vec<BuiltNode> { (0..count).map(|index| row(format!("{id}.{index}")).expect("row")).collect() };
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        for (total, markers) in numbers(&fixture["drawings"]).into_iter().flat_map(|total| numbers(&fixture["markers"]).into_iter().map(move |markers| (total, markers))) {
            let name = format!("{key}, {total} drawings of {markers} markers");
            let drawings: Vec<Diagram2d> = (0..total).map(|index| drawing(index, markers)).collect();
            let open = |id: &str, rows: Vec<BuiltNode>| blocks::group_row(id.to_owned(), "Entry".into(), true, rows).expect("disclosure");
            let mut outer = rows(&format!("{BODY}.outer"), 20);
            outer.push(open(&format!("{BODY}.inner"), rows(&format!("{BODY}.inner-row"), 30)));
            outer.extend(rows(&format!("{BODY}.late"), 5));
            let group = SignatureGroup { key: format!("{BODY}.fixed"), title: "Fixed".into(), rows: (0..4).map(|index| if index == 0 { open(&format!("{BODY}.entry"), std::mem::take(&mut outer)) } else { open(&format!("{BODY}.entry-{index}"), rows(&format!("{BODY}.entry-{index}-row"), 30)) }).collect() };
            let shown = drawn(vec![group.into()], &drawings, &semio_plugin::ViewModel::new(locale, Terminology::Native));
            assert!(count(&shown) <= maximum, "{name}: {} nodes", count(&shown));
            let entry = find(&shown, &format!("{BODY}.entry")).expect("the first entry stays");
            assert!(find(entry, &format!("{BODY}.outer.0")).is_some() && find(entry, &format!("{BODY}.outer.19")).is_some(), "{name}: its first rows stay");
            assert!(total == 0 || find(&shown, &format!("{BODY}.drawing-0")).is_some(), "{name}: the first drawing stays");
            let note = fixture["partial"][key].as_str().expect("wording");
            assert!(shown.to_string().contains(note), "{name} says {note}");
        }
    }
}

#[test]
fn a_long_text_states_how_much_of_it_is_shown() {
    let long = "Entry; ".repeat(1_000);
    let shown = clipped_text(&long, Some(("the table below holds every marker", "die Tabelle unten enthält alle Markierungen")), Locale::De);
    assert!(shown.len() < 2_400 && shown.contains("von 7000 Zeichen, die Tabelle unten enthält alle Markierungen"), "{shown}");
    assert_eq!(clipped_text("short", None, Locale::En), "short");
}
