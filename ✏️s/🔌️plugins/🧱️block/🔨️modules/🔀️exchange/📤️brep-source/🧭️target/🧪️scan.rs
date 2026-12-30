//! 🧪️ Mixed-source selection retains its established precedence while reads are pending.
use super::*;

#[test]
fn mixed_source_scan_preserves_selection_and_refusal_precedence() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️scan.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let target = match case["target"].as_str().unwrap() { "unique" => Target::Unique, "second" => Target::Exact("second"), "missing" => Target::Exact("missing"), "choose" => Target::Choose, _ => unreachable!() };
        let rows = case["rows"].as_array().unwrap();
        let mut scan = Scan::default();
        let mut resolution = Resolution::Pending;
        for (index, row) in rows.iter().enumerate() {
            let id = if index == 1 { "second" } else { "first" };
            resolution = scan.step(target, Some(id), || match row.as_str().unwrap() { "absent" => Source::Absent, "available" => Source::Available, "damaged" => Source::Damaged, _ => unreachable!() });
            if resolution != Resolution::Pending { break; }
        }
        if resolution == Resolution::Pending { resolution = scan.step(target, None, || panic!("terminal scan must not probe")); }
        let actual = match resolution { Resolution::Export(index) => format!("export:{index}"), Resolution::NoSource => "none".into(), Resolution::MissingTarget => "missing".into(), Resolution::Damaged => "damaged".into(), Resolution::Choose => "choose".into(), Resolution::Pending => panic!("scan did not terminate") };
        assert_eq!(actual, case["expected"].as_str().unwrap(), "{case}");
    }
}

#[test]
fn pending_probe_does_not_consume_or_reorder_a_candidate() {
    let mut scan = Scan::default();
    for _ in 0..3 {
        assert_eq!(scan.step(Target::Unique, Some("first"), || Source::Pending), Resolution::Pending);
        assert_eq!(scan.index, 0);
    }
    assert_eq!(scan.step(Target::Unique, Some("first"), || Source::Available), Resolution::Pending);
    assert_eq!(scan.index, 1);
    assert_eq!(scan.step(Target::Unique, Some("second"), || Source::Pending), Resolution::Pending);
    assert_eq!(scan.index, 1);
    assert_eq!(scan.step(Target::Unique, Some("second"), || Source::Damaged), Resolution::Pending);
    assert_eq!(scan.step(Target::Unique, None, || panic!("terminal scan must not probe")), Resolution::Export(0));
}

#[test]
fn mixed_inline_and_retained_originals_are_selected_by_representation_not_source_id() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️scan.json")).unwrap();
    let law = &fixture["mixedOriginals"]; let rows = law["rows"].as_array().unwrap();
    assert_eq!(law["sourceId"], "Panel");
    assert_eq!((rows[0]["storage"].as_str(), rows[1]["storage"].as_str()), (Some("inline"), Some("retained")));
    assert_ne!(rows[0]["pack"], rows[1]["pack"]);
    for case in law["cases"].as_array().unwrap() {
        let target = match case["target"].as_str().unwrap() { "unique" => Target::Unique, id => Target::Exact(id) };
        let mut scan = Scan::default(); let mut probes = [0u64; 2]; let mut result = Resolution::Pending;
        for _ in 0..16 {
            let index = scan.index;
            let id = rows.get(index).and_then(|row| row["id"].as_str());
            result = scan.step(target, id, || { probes[index] += 1; if probes[index] == 1 { Source::Pending } else { Source::Available } });
            if result != Resolution::Pending { break; }
        }
        let actual = match result { Resolution::Export(index) => format!("export:{index}"), Resolution::Choose => "choose".into(), other => panic!("unexpected {other:?}") };
        assert_eq!(actual, case["expected"].as_str().unwrap());
        assert_eq!(probes.as_slice(), case["probes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()).collect::<Vec<_>>());
    }
}
