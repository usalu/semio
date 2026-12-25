//! 🧪️ Mutation aggregate — the kind vocabulary stays honest against the enum, and every builder is
//! reachable through the aggregate.

use crate::standards::v1::subsets::any::schema::mutations::*;
use protocol::{ColdMutation, Mutation};
use crate::schema::snapshot::{BitmapPinnedPixel, BitmapColor, BitmapInput, BitmapSnapshot};
use protocol::SemanticMutation;

fn scene() -> BitmapSnapshot {
    BitmapSnapshot {
        input: BitmapInput { width: 2, height: 1, palette: vec![BitmapColor::opaque(0, 0, 0), BitmapColor::opaque(255, 255, 255)], pixels: ([0, 1]).to_vec() },
        ..BitmapSnapshot::default()
    }
}

fn every_variant() -> Vec<BitmapMutation> {
    vec![
        change_seed(1),
        resize_input(2, 2),
        set_input_pixels(0, 0, 1, 1, ([1]).to_vec()),
        add_palette_color(2, BitmapColor::opaque(1, 1, 1)),
        change_palette_color(0, BitmapColor::opaque(2, 2, 2)),
        remove_palette_color(1),
        resize_output(2, 2, true),
        change_model(3, 2, false, None),
        pin_pixel(0, 0, 0),
        unpin_pixel(0, 0),
        paint_input_stroke(vec![BitmapStrokePoint { x: 0, y: 0 }, BitmapStrokePoint { x: 1, y: 0 }], 1),
        pin_solution(vec![BitmapPinnedPixel { x: 0, y: 0, color: 1 }]),
        restore_pins(crate::mutations::restore_pins::RestorePins::of(&[(1, 0, Some(0))]).expect("one pin")),
        change_solver(crate::schema::snapshot::BitmapSolver::default()),
        restrict_pixels(crate::mutations::restrict_pixels::RestrictPixels::of([(0, 0, &[1][..])].into_iter()).expect("one restriction")),
    ]
}

#[test]
fn the_kind_vocabulary_matches_the_enum_variant_order() {
    let kinds: Vec<&str> = every_variant().iter().map(|mutation| mutation.semantics().kind).collect();
    assert_eq!(kinds, KINDS, "KINDS must list every variant, in declaration order");
}

#[test]
fn every_kind_is_distinct() {
    let mut seen = KINDS.to_vec();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), KINDS.len());
}

#[test]
fn every_variant_carries_a_label_and_a_descriptor_that_agree_with_its_kind() {
    for mutation in every_variant() {
        let label = mutation.label();
        for terminology in semio_ui_locale::Terminology::ALL {
            for locale in semio_ui_locale::Locale::ALL {
                assert!(!label.resolve(terminology, locale).is_empty(), "{:?} label is empty for {terminology:?}/{locale:?}", mutation.semantics().kind);
            }
        }
        assert_eq!(mutation.descriptor().semantic_kind, mutation.semantics().kind);
    }
}

#[test]
fn every_variant_round_trips_its_single_line_text_op() {
    for mutation in every_variant() {
        let targets: &dyn protocol::ArtifactOperationTargets = &mutation;
        let authored = protocol::Mutation::<BitmapSnapshot>::conflict_target(&mutation);
        assert_eq!(targets.len(), authored.len());
        for (index, text) in authored.iter().enumerate() {
            let mut bytes = vec![0; targets.segment_len(index).unwrap()];
            assert_eq!(targets.read_segment(index, 0, &mut bytes).unwrap(), text.len());
            assert_eq!(bytes, text.as_bytes());
        }
        let line = crate::standards::v1::subsets::any::io::text::mutations::print_op(&mutation);
        assert!(!line.is_empty());
        assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&line).expect("op line parses"), mutation, "op line: {line}");
    }
}

#[test]
fn an_unknown_op_line_is_refused() {
    assert!(crate::standards::v1::subsets::any::io::text::mutations::parse_op("collapse-everything now").is_err());
}

#[test]
fn a_stale_target_warns_and_leaves_the_document_untouched() {
    let base = scene();
    let mut snapshot = base.clone();
    let outcome = <BitmapMutation as ColdMutation<BitmapSnapshot>>::diff(&unpin_pixel(9, 9), &base);
    assert!(outcome.messages().iter().any(|message| message.code.0 == "mutation.partial"));
    vcs::apply_mutation(&snapshot, &unpin_pixel(9, 9)).map(|(applied_state, _)| { snapshot = applied_state; }).expect("a stale target applies as a no-op");
    assert_eq!(snapshot, base);
}

/// 📡️ The new batch columns are exact and preserve every pin through both carriers.
#[test]
fn pin_batch_wire_follows_the_portable_column_contract() {
    use crate::standards::v1::subsets::any::io::text::mutations::{BitmapOperationDsl, operation_from_dsl};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️pin-batch/🔣️.json")).expect("wire vectors");
    for kind in fixture["kinds"].as_array().unwrap() {
        for case in fixture["wireCases"].as_array().unwrap() {
            let column = |name: &str| case[name].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
            let (xs, ys, colors) = (column("xs"), column("ys"), column("colors"));
            let operation = BitmapOperationDsl::PinSolution { xs, ys, colors };
            let decoded = operation_from_dsl(operation);
            if !case["valid"].as_bool().unwrap() { assert!(decoded.is_err(), "{}", case["id"]); continue; }
            let mutation = decoded.expect("exact columns");
            let actual = serde_json::Value::from(semio_framework_value::ToValue::to_value(&mutation));
            assert_eq!(actual[kind["variant"].as_str().unwrap()]["pins"], case["pins"]);
            let bytes = protocol::OpBinary::encode_op(&mutation).expect("batch binary");
            assert_eq!(u64::from(bytes[1]), kind["tag"].as_u64().unwrap());
            assert_eq!(<BitmapMutation as protocol::OpBinary>::decode_op(&bytes).unwrap(), mutation);
            let text = protocol::OpText::print_op(&mutation);
            assert_eq!(<BitmapMutation as protocol::OpText>::parse_op(&text).unwrap(), mutation);
        }
    }
}

/// 🗜️ A packed pin edit and a packed restriction keep every word through both carriers.
#[test]
fn packed_edits_round_trip_through_binary_and_text() {
    use crate::mutations::restore_pins::RestorePins;
    use crate::mutations::restrict_pixels::RestrictPixels;
    let colors = [0u32, 1];
    let edits: [BitmapMutation; 2] = [
        crate::mutations::restore_pins(RestorePins::of(&[(3, 1, Some(255)), (1, 2, None)]).expect("two pixels")),
        crate::mutations::restrict_pixels(RestrictPixels::of([(0, 0, &colors[..]), (2, 1, &[][..])].into_iter()).expect("two pixels")),
    ];
    for mutation in edits {
        let bytes = protocol::OpBinary::encode_op(&mutation).expect("packed binary");
        assert_eq!(<BitmapMutation as protocol::OpBinary>::decode_op(&bytes).unwrap(), mutation);
        let text = protocol::OpText::print_op(&mutation);
        assert_eq!(<BitmapMutation as protocol::OpText>::parse_op(&text).unwrap(), mutation);
    }
}

/// 🧷️ Semantic assignment laws share their inputs and expected pins with the independent Python oracle.
#[test]
fn pin_batch_semantics_obey_the_portable_document_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️pin-batch/🔣️.json")).unwrap();
    for case in fixture["semanticCases"].as_array().unwrap() {
        let mut source = fixture["document"].clone();
        source["pinned"] = case["beforePins"].clone();
        let before: BitmapSnapshot = semio_s_artifact_wfc_bitmap_snapshot::standards::v1::subsets::any::io::text::snapshot::bitmap_json_decode(&source.to_string()).unwrap();
        let mutation: BitmapMutation = semio_framework_pack_json::from_json_str(&case["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let outcome = <BitmapMutation as ColdMutation<BitmapSnapshot>>::diff(&mutation, &before);
        if let Some(code) = case["fault"].as_str() {
            assert!(outcome.messages().iter().any(|message| message.code.0 == code), "{}", case["id"]);
            assert_eq!(vcs::apply_mutation(&before, &mutation).unwrap().0, before);
            continue;
        }
        let after = vcs::apply_mutation(&before, &mutation).unwrap().0;
        let delta = &outcome.diff().pinned;
        let absent = |rows: &serde_json::Value, row: &serde_json::Value| !rows.as_array().unwrap().contains(row);
        let changed = |from: &str, to: &str| case[from].as_array().unwrap().iter().filter(|row| absent(&case[to], row)).count();
        assert_eq!((delta.removed.len(), delta.inserted.len()), (changed("beforePins", "afterPins"), changed("afterPins", "beforePins")), "{} names only the pins that change", case["id"]);
        let actual = serde_json::Value::from(semio_framework_value::ToValue::to_value(&after.pinned));
        assert_eq!(actual, case["afterPins"], "{}", case["id"]);
        let actual_messages: Vec<&str> = outcome.messages().iter().map(|message| message.code.0.as_str()).collect();
        let expected_messages: Vec<&str> = case["messages"].as_array().unwrap().iter().map(|message| message.as_str().unwrap()).collect();
        assert_eq!(actual_messages, expected_messages, "{}", case["id"]);
        let mut restored = after;
        for inverse in <BitmapMutation as ColdMutation<BitmapSnapshot>>::inverse(&mutation, &before).unwrap().iter().rev() { restored = vcs::apply_mutation(&restored, inverse).unwrap().0; }
        assert_eq!(restored, before, "{}", case["id"]);
    }
}

/// 🗣️ A reported sentence carries English and German, its places filled in both.
#[test]
fn a_reported_sentence_speaks_both_languages() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️messages/🔣️.json")).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️pin-batch/🔣️.json")).unwrap();
    let document: BitmapSnapshot = semio_s_artifact_wfc_bitmap_snapshot::standards::v1::subsets::any::io::text::snapshot::bitmap_json_decode(&fixture["document"].to_string()).unwrap();
    for case in cases.as_array().unwrap() {
        let mutation: BitmapMutation = semio_framework_pack_json::from_json_str(&case["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let outcome = <BitmapMutation as ColdMutation<BitmapSnapshot>>::diff(&mutation, &document);
        let messages: Vec<&str> = outcome.messages().iter().map(|message| message.message.as_str()).collect();
        assert_eq!(messages, [case["message"].as_str().unwrap()], "{}", case["id"]);
    }
}

/// 🧬️ The persisted mutation schema lists exactly one `oneOf` entry per aggregate variant, in declaration order, each referencing its own leaf schema.
#[test]
fn the_mutation_schema_one_of_lists_every_variant_in_order() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../🔣️.json")).expect("the mutation schema parses");
    let pascal = |kind: &str| kind.split('-').map(|part| part[..1].to_uppercase() + &part[1..]).collect::<String>();
    let entries: Vec<(String, String)> = schema["oneOf"].as_array().expect("oneOf").iter().map(|entry| {
        let key = entry["required"][0].as_str().expect("one required key").to_string();
        let reference = entry["properties"][&key]["$ref"].as_str().expect("a leaf $ref").to_string();
        (key, reference)
    }).collect();
    let expected: Vec<(String, String)> = KINDS.iter().map(|kind| (pascal(kind), format!("https://json.schemas.assets.semio-tech.com/s/wfc/bitmap/1/any/mutation/{kind}/schema.json"))).collect();
    assert_eq!(entries, expected);
}

/// 📐️ The shrink, narrowing and grow vectors shared with `../🧫️resize-narrow/🐍️oracle.py`: each applies to its committed `after`, and its inverse restores `before` exactly, cropped strip included.
#[test]
fn resize_and_narrow_vectors_apply_and_invert() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️resize-narrow/🔣️.json")).expect("vectors");
    let decode = |value: &serde_json::Value| -> BitmapSnapshot { semio_s_artifact_wfc_bitmap_snapshot::standards::v1::subsets::any::io::text::snapshot::bitmap_json_decode(&value.to_string()).expect("snapshot decodes") };
    for case in fixture["cases"].as_array().unwrap() {
        let before = decode(&case["before"]);
        let mutation: BitmapMutation = semio_framework_pack_json::from_json_str(&case["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation decodes");
        let after = vcs::apply_mutation(&before, &mutation).expect("applies").0;
        assert_eq!(after, decode(&case["after"]), "{}", case["id"]);
        let mut restored = after;
        for inverse in <BitmapMutation as ColdMutation<BitmapSnapshot>>::inverse(&mutation, &before).unwrap().iter().rev() {
            restored = vcs::apply_mutation(&restored, inverse).unwrap().0;
        }
        assert_eq!(restored, before, "{}", case["id"]);
    }
}

/// 🎛️ The default solver equals the engine's own default; every other combination maps field for field.
#[test]
fn the_solver_maps_to_the_engine_job_config_field_for_field() {
    use crate::schema::snapshot::{BitmapRestart, BitmapSolver};
    use semio_s_plugin_wfc_engine::job::{ObserveHeuristic, RestartSchedule, WfcJobConfig};
    assert_eq!(BitmapSolver::default().job_config(), WfcJobConfig::default());
    let restart = |kind, base, factor| BitmapRestart { kind, base, factor };
    let solver = |heuristic, max_backtracks, restart, max_attempts| BitmapSolver { heuristic, max_backtracks, restart, max_attempts };
    let config = solver(crate::schema::snapshot::BitmapHeuristic::Mrv, Some(0), restart(crate::schema::snapshot::BitmapRestartKind::Fixed, Some(9), None), 4).job_config();
    assert_eq!((config.heuristic, config.max_backtracks, config.restart, config.max_attempts), (ObserveHeuristic::Mrv, Some(0), RestartSchedule::Fixed(9), 4));
    let config = solver(crate::schema::snapshot::BitmapHeuristic::Scanline, None, restart(crate::schema::snapshot::BitmapRestartKind::Luby, Some(3), None), 1).job_config();
    assert_eq!((config.heuristic, config.restart), (ObserveHeuristic::Scanline, RestartSchedule::Luby(3)));
    let config = solver(crate::schema::snapshot::BitmapHeuristic::WeightedEntropy, Some(u64::MAX), restart(crate::schema::snapshot::BitmapRestartKind::Geometric, Some(4), Some(1.5)), u32::MAX).job_config();
    assert_eq!((config.heuristic, config.max_backtracks, config.restart, config.max_attempts), (ObserveHeuristic::WeightedEntropy, Some(u64::MAX), RestartSchedule::Geometric { base: 4, factor: 1.5 }, u32::MAX));
}

/// 🎛️ Every refused solver is fatal and leaves the document alone, every accepted one applies and inverts, an identical one is a no-op.
#[test]
fn the_solver_mutation_validates_applies_inverts_and_reports_a_no_op() {
    use crate::schema::snapshot::{BitmapRestart, BitmapSolver};
    let base = scene();
    let never = BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Never, base: None, factor: None };
    let accepted = BitmapSolver { heuristic: crate::schema::snapshot::BitmapHeuristic::Mrv, max_backtracks: Some(50), restart: BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Geometric, base: Some(4), factor: Some(1.5) }, max_attempts: 3 };
    let refused = [
        BitmapSolver { max_attempts: 0, ..BitmapSolver::default() },
        BitmapSolver { restart: BitmapRestart { base: Some(2), ..never }, ..BitmapSolver::default() },
        BitmapSolver { restart: BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Fixed, base: None, factor: None }, ..BitmapSolver::default() },
        BitmapSolver { restart: BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Fixed, base: Some(0), factor: None }, ..BitmapSolver::default() },
        BitmapSolver { restart: BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Luby, base: Some(2), factor: Some(2.0) }, ..BitmapSolver::default() },
        BitmapSolver { restart: BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Geometric, base: Some(2), factor: None }, ..BitmapSolver::default() },
        BitmapSolver { restart: BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Geometric, base: Some(2), factor: Some(1.0) }, ..BitmapSolver::default() },
        BitmapSolver { restart: BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Geometric, base: Some(2), factor: Some(f64::INFINITY) }, ..BitmapSolver::default() },
        BitmapSolver { restart: BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Geometric, base: Some(2), factor: Some(f64::NAN) }, ..BitmapSolver::default() },
    ];
    for solver in refused {
        let outcome = <BitmapMutation as ColdMutation<BitmapSnapshot>>::diff(&change_solver(solver.clone()), &base);
        assert!(outcome.messages().iter().any(|message| message.code.0 == "mutation.invariant"), "{solver:?}");
    }
    let mutation = change_solver(accepted.clone());
    let after = vcs::apply_mutation(&base, &mutation).expect("applies").0;
    assert_eq!(after.solver, accepted);
    let mut restored = after.clone();
    for inverse in <BitmapMutation as ColdMutation<BitmapSnapshot>>::inverse(&mutation, &base).unwrap().iter().rev() {
        restored = vcs::apply_mutation(&restored, inverse).unwrap().0;
    }
    assert_eq!(restored, base);
    let outcome = <BitmapMutation as ColdMutation<BitmapSnapshot>>::diff(&change_solver(BitmapSolver::default()), &base);
    assert!(outcome.messages().iter().any(|message| message.code.0 == "mutation.no-op"));
}

#[test]
fn solver_text_rejects_unknown_tokens() {
    let op = change_solver(crate::schema::snapshot::BitmapSolver::default());
    let text = crate::standards::v1::subsets::any::io::text::mutations::print_op(&op);
    assert!(text.contains("weighted-entropy"));
    assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text).unwrap(), op);
    assert!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text.replace("weighted-entropy", "unknown-heuristic")).is_err());
    assert!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text.replace("never", "unknown-restart")).is_err());
}
