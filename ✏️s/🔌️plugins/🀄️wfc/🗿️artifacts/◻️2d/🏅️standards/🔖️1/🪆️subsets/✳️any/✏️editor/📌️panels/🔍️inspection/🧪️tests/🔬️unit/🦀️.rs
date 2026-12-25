use super::{inspected, render, toggled_restriction, Wfc2dInspected};
use crate::editor::wfc2d::modes::edit::tools::fill::Wfc2dFillTickPayload;
use crate::editor::wfc2d::collapse_view::collapse_view;
use crate::editor::wfc2d::transient::Wfc2dTransient;
use crate::Wfc2dSnapshot;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔍️inspection.json")).unwrap()
}

fn document() -> Wfc2dSnapshot {
    semio_framework_pack_json::from_json_str(&fixture()["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn ids(value: &serde_json::Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect()
}

#[test]
fn the_selection_names_one_subject_with_slots_first() {
    let document = document();
    for case in fixture()["subjects"].as_array().unwrap() {
        let found = match inspected(&document, &ids(&case["selection"])) {
            Wfc2dInspected::Nothing => serde_json::json!(["nothing"]),
            Wfc2dInspected::Slots(slots) => std::iter::once("slots".to_string()).chain(slots).collect(),
            Wfc2dInspected::Edge(id) => serde_json::json!(["edge", id]),
            Wfc2dInspected::Tile(id) => serde_json::json!(["tile", id]),
            Wfc2dInspected::Rule(id) => serde_json::json!(["rule", id]),
        };
        assert_eq!(found, case["subject"], "{}", case["selection"]);
    }
}

#[test]
fn excluding_and_allowing_a_tile_follow_the_portable_rows() {
    let document = document();
    for case in fixture()["toggles"].as_array().unwrap() {
        let (allowed, next) = toggled_restriction(&document, &ids(&case["ids"]), case["tile"].as_str().unwrap());
        assert_eq!(allowed, case["allowed"].as_bool().unwrap(), "{case}");
        assert_eq!(next, ids(&case["next"]), "{case}");
    }
}

#[test]
fn every_subject_renders_in_both_languages() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = document();
    let view = collapse_view(&document, &Wfc2dTransient::default(), None);
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        for case in fixture()["subjects"].as_array().unwrap() {
            let view_model = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
            let tree = render(&document, &view, None, false, &ids(&case["selection"]), &view_model).unwrap_or_else(|error| panic!("{}: {error:?}", case["selection"]));
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).unwrap();
        }
    }
}

fn find<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    if node["key"] == key {
        return Some(node);
    }
    node["children"].as_array()?.iter().find_map(|child| find(child, key))
}

fn has_text(value: &serde_json::Value, matches: &dyn Fn(&str) -> bool) -> bool {
    match value {
        serde_json::Value::String(text) => matches(text),
        serde_json::Value::Array(values) => values.iter().any(|value| has_text(value, matches)),
        serde_json::Value::Object(values) => values.values().any(|value| has_text(value, matches)),
        _ => false,
    }
}

#[test]
fn a_neighbour_row_selects_that_slot_through_the_framework_selection() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = document();
    let view = collapse_view(&document, &Wfc2dTransient::default(), None);
    let view_model = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let expected = &fixture()["neighbourRows"];
    let tree = render(&document, &view, None, false, &ids(&expected["selection"]), &view_model).unwrap();
    let tree: serde_json::Value = serde_json::from_str(&semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).unwrap()).unwrap();
    for row in expected["rows"].as_array().unwrap() {
        let key = format!("wfc-wfc2d-inspector.neighbour.{}", row["edge"].as_str().unwrap());
        let node = find(&tree, &key).unwrap_or_else(|| panic!("no row {key}"));
        let picked = format!("\"id\":\"slot:{}\"", row["selects"].as_str().unwrap());
        assert!(has_text(&node["component"], &|text| text == semio_plugin::INTERACTION_SELECT_ACTION_ID), "{key}: {node}");
        assert!(has_text(&node["component"], &|text| text.contains(&picked)), "{key}: {node}");
    }
}

fn last_step_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🌊️last-step.json")).unwrap()
}

fn running() -> Wfc2dFillTickPayload {
    let fixture = last_step_fixture();
    let payload = serde_json::json!({ "sourceRevision": [], "assignments": {}, "contradiction": false, "done": false, "activity": fixture["activity"], "open": fixture["open"] });
    semio_framework_pack_json::from_json_str(&payload.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn projected(document: &Wfc2dSnapshot, run: Option<&Wfc2dFillTickPayload>, selection: &[String], locale: semio_ui_locale::Locale) -> serde_json::Value {
    let view = collapse_view(document, &Wfc2dTransient::default(), run);
    let tree = render(document, &view, run, false, selection, &semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native)).unwrap();
    serde_json::from_str(&semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).unwrap()).unwrap()
}

#[test]
fn the_inspector_says_in_words_what_the_last_step_did_to_the_selected_slots() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = document();
    let run = running();
    let fixture = last_step_fixture();
    for (locale, language) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
        for row in fixture["rows"].as_array().unwrap() {
            let tree = projected(&document, Some(&run), &ids(&row["selection"]), locale);
            let step = find(&tree, "wfc-wfc2d-inspector.step").unwrap_or_else(|| panic!("no last step for {}", row["selection"]));
            let said = row[language].as_str().unwrap();
            assert!(has_text(&step["component"], &|text| text == said), "{}: {step}", row["selection"]);
            if let Some(count) = row["count"].as_u64() {
                let shown = find(&tree, "wfc-wfc2d-inspector.count").expect("the candidate count");
                assert!(has_text(&shown["component"], &|text| text == count.to_string()), "{}: {shown}", row["selection"]);
            }
        }
        for (run, key) in [(Some(&run), "searching"), (None, "alone")] {
            let tree = projected(&document, run, &["b".to_string()], locale);
            let basis = find(&tree, "wfc-wfc2d-inspector.basis").expect("what the candidates are computed from");
            assert!(has_text(&basis["component"], &|text| text == fixture["basis"][key][language].as_str().unwrap()), "{key}: {basis}");
        }
    }
}

#[test]
fn the_graph_highlights_the_edges_it_draws_and_keeps_a_selected_slots_whole_name() {
    use crate::editor::wfc2d::modes::edit::windows::graph::graph_records;
    use crate::editor::wfc2d::{wfc2d_graph_overlay, Wfc2dGraphView};
    let fixture = last_step_fixture();
    let run = running();
    let mut document = document();
    let overlay = wfc2d_graph_overlay(&document, &collapse_view(&document, &Wfc2dTransient::default(), Some(&run)), &[], semio_ui_locale::Locale::En);
    let (_, edges) = graph_records(&Wfc2dGraphView(&document), &overlay);
    assert_eq!(overlay.highlighted.iter().map(|id| format!("edge:{id}")).collect::<Vec<_>>(), ids(&fixture["waveEdges"]));
    assert!(overlay.highlighted.iter().all(|id| edges.iter().any(|edge| edge.id == *id)));
    let long = fixture["longName"].as_str().unwrap().to_string();
    document.slots[1].id = long.clone();
    let view = collapse_view(&document, &Wfc2dTransient::default(), None);
    let caption = |selection: &[String]| wfc2d_graph_overlay(&document, &view, selection, semio_ui_locale::Locale::En).marks[&long].caption.clone();
    assert!(!caption(&[]).contains(&long));
    assert!(caption(&[long.clone()]).contains(&long));
}

#[test]
fn every_tile_a_slot_may_still_take_is_marked_possible_beyond_the_listed_few() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let many = &last_step_fixture()["manyTiles"];
    let mut document = document();
    let template = document.tiles[0].clone();
    document.tiles = (0..many["count"].as_u64().unwrap()).map(|index| crate::schema::snapshot::Wfc2dTile { id: format!("tile-{index:02}"), label: None, ..template.clone() }).collect();
    let tree = projected(&document, None, &ids(&many["selection"]), semio_ui_locale::Locale::En);
    for tile in &document.tiles {
        let row = find(&tree, &format!("wfc-wfc2d-inspector.tile.{}", tile.id)).unwrap_or_else(|| panic!("no row for {}", tile.id));
        let marked = format!("{} {}", many["signs"].as_str().unwrap(), tile.id);
        assert!(has_text(&row["component"], &|text| text == marked), "{}: {row}", tile.id);
    }
}

#[test]
fn a_taken_back_contradiction_keeps_its_restored_count() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture = last_step_fixture();
    let rewound = &fixture["rewound"];
    let slot = rewound["slot"].as_str().unwrap().to_string();
    let mut run = running();
    run.open.insert(slot.clone(), semio_framework_pack_json::from_json_str(&rewound["open"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    for (locale, language) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
        let tree = projected(&document(), Some(&run), std::slice::from_ref(&slot), locale);
        let step = find(&tree, "wfc-wfc2d-inspector.step").expect("the last step");
        assert!(has_text(&step["component"], &|text| text == rewound[language].as_str().unwrap()), "{step}");
        let count = find(&tree, "wfc-wfc2d-inspector.count").expect("the candidate count");
        assert!(has_text(&count["component"], &|text| text == rewound["open"]["count"].as_u64().unwrap().to_string()), "{count}");
    }
}

#[test]
fn every_mark_the_graph_draws_has_a_legend_row_in_both_languages() {
    use crate::editor::wfc2d::collapse_view::{mark_kinds, Wfc2dMark};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture = last_step_fixture();
    let listed: Vec<(&str, &str)> = fixture["legend"].as_array().unwrap().iter().map(|row| (row["key"].as_str().unwrap(), row["sign"].as_str().unwrap())).collect();
    assert_eq!(listed, Wfc2dMark::ALL.map(|mark| (mark.key(), mark.sign())).to_vec());
    let document = document();
    for slot in collapse_view(&document, &Wfc2dTransient::default(), Some(&running())).slots {
        assert!(mark_kinds(&slot).iter().all(|mark| Wfc2dMark::ALL.contains(mark)), "{slot:?}");
    }
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        let tree = projected(&document, None, &[], locale);
        for mark in Wfc2dMark::ALL {
            let row = find(&tree, &format!("wfc-wfc2d-inspector.legend.{}", mark.key())).unwrap_or_else(|| panic!("no legend row for {}", mark.key()));
            assert!(has_text(&row["component"], &|text| text == mark.sign()), "{row}");
        }
    }
}

/// ↩️ Two tiles that must differ on a ring of three slots: every choice runs into a contradiction and is rewound. In every
/// published step the words of a contradicted slot fit the count of that step, in the graph and in the inspector.
#[test]
fn a_contradiction_mark_fits_the_count_of_its_step() {
    use crate::editor::wfc2d::modes::edit::tools::fill::{Wfc2dFillFold, Wfc2dFillRunJob, decode_fill_payload};
    use semio_framework_job::{Generation, InteractiveJob as _};
    use semio_framework_tool_run::{ToolRunId, ToolRunIdentity};
    use semio_plugin::ToolRunJobPort;
    use semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver;
    use std::sync::Arc;
    use crate::editor::wfc2d::modes::edit::windows::graph::GraphNodeStatus;
    use crate::editor::wfc2d::panels::inspection::last_step;
    use crate::editor::wfc2d::wfc2d_graph_overlay;
    let ring = serde_json::json!({
        "schema": "s.wfc.wfc2d",
        "seed": 7,
        "solver": { "heuristic": "weighted-entropy", "restart": { "kind": "never" }, "maxAttempts": 1 },
        "tiles": [{ "id": "a", "weight": 1 }, { "id": "b", "weight": 1 }],
        "slots": (0..3).map(|index| serde_json::json!({ "id": format!("s{index}"), "x": index, "y": 0, "width": 1, "height": 1 })).collect::<Vec<_>>(),
        "edges": (0..3).map(|index| serde_json::json!({ "id": format!("e{index}"), "fromSlotId": format!("s{index}"), "toSlotId": format!("s{}", (index + 1) % 3), "relation": "beside" })).collect::<Vec<_>>(),
        "rules": [{ "id": "r", "tileAId": "a", "tileBId": "b", "allowed": true }],
    });
    let snapshot: Arc<Wfc2dSnapshot> = Arc::new(semio_framework_pack_json::from_json_str(&ring.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the ring decodes"));
    let own = ToolRunIdentity::new(ToolRunId { app_instance_id: 90_012, run: 1 }, [7; 32]);
    let mut job = Wfc2dFillRunJob::new(own, snapshot.clone(), ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut fold = Wfc2dFillFold::default();
    let (mut marked, mut taken_back) = (0, 0);
    for _ in 0..500_000 {
        let published = driver.step(&mut job, 1, |outcome| match outcome {
            Some(semio_framework_job::JobOutcomeBorrow::PreviewReady { payload, .. }) => Some((0..payload.page_count()).flat_map(|index| payload.page(index).expect("page").to_vec()).collect::<Vec<u8>>()),
            _ => None,
        });
        let Some(bytes) = published else { continue };
        let tick = semio_framework_tool_run::ToolRunTick::decode(&bytes).expect("a tool run tick");
        let Some(tick) = tick.payload.as_deref().and_then(decode_fill_payload) else { continue };
        let done = tick.done;
        fold.apply(&tick);
        let run = fold.as_payload();
        let view = collapse_view(&snapshot, &Wfc2dTransient::default(), Some(&run));
        if let Some(slot) = run.activity.conflict.as_deref() {
            let state = view.slot(slot).expect("the contradicted slot");
            let count = run.open.get(slot).map_or(u32::from(run.assignments.get(slot).is_some_and(Option::is_some)), |open| open.count);
            assert_eq!(state.count, count, "{state:?}");
            let words = match count {
                0 => "Contradiction: no tile fits".to_string(),
                back => format!("Contradicted, taken back · {back} possible again"),
            };
            let overlay = wfc2d_graph_overlay(&snapshot, &view, &[], semio_ui_locale::Locale::En);
            assert_eq!(overlay.marks[slot].status, GraphNodeStatus::Contradiction(words.clone()));
            assert!(last_step(semio_ui_locale::Locale::En, &[state]).starts_with(&format!("⚠ {words}")));
            marked += 1;
            taken_back += usize::from(count > 0);
        }
        if done {
            break;
        }
    }
    driver.close(&mut job);
    assert!(marked > 0, "the ring must publish at least one contradiction");
    assert!(taken_back > 0, "the ring must publish at least one rewound contradiction");
}
