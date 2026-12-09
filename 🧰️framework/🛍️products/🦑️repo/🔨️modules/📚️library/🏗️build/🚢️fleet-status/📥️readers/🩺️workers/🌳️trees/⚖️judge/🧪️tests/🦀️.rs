//! 🧪️ The reports (verdicts, deviating fields and values, warnings) of seeded fleets against `judgeFleetV1` of the TypeScript twin.

use super::{cursor, judge, Cursor, Report, Window, Windows};
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

fn windows(value: &Json) -> Windows {
    value.entries().iter().map(|(origin, window)| {
        let events = window.at("events").list().iter().map(|event| (cursor(event.at("end")), event.at("path").text().to_owned(), event.at("ms").num())).collect();
        (origin.clone(), Window { from: cursor(window.at("from")), to: cursor(window.at("to")), events })
    }).collect()
}

fn shown(report: &Report) -> serde_json::Value {
    let rows: Vec<_> = report.verdicts.iter().map(|(origin, verdict)| json!({"originId":origin,"verdict":verdict,"differs":report.differs.get(origin).cloned().unwrap_or_default()})).collect();
    let differing: Vec<_> = report.differing.iter().map(|row| json!({"originId":row.origin,"field":row.field,"value":row.value,"expected":row.expected})).collect();
    let warnings: Vec<_> = report.warnings.iter().map(|row| json!({"originId":row.origin,"kind":row.kind,"detail":row.detail})).collect();
    json!({"ok":report.ok,"rows":rows,"differing":differing,"warnings":warnings})
}

#[test]
fn every_report_is_identical_to_the_typescript_twin() {
    let fixture = Json::parse(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    let expected: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    let cases = fixture.at("cases").list();
    assert!(cases.len() >= 90);
    let (mut seen, mut kinds, mut fields) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for (index, case) in cases.iter().enumerate() {
        let heads: BTreeMap<String, Cursor> = case.at("heads").entries().iter().map(|(origin, head)| (origin.clone(), cursor(head))).collect();
        let attestations: BTreeMap<String, Json> = case.at("attestations").entries().iter().cloned().collect();
        let retired: BTreeSet<String> = case.at("retirements").entries().iter().filter(|(_, row)| row.at("retired").flag()).map(|(origin, _)| origin.clone()).collect();
        let registered: BTreeSet<String> = case.at("registered").list().iter().map(|origin| origin.text().to_owned()).collect();
        let found = judge(case.at("now").num(), &heads, &attestations, &retired, &registered, &windows(case.at("windows")));
        let shape = shown(&found);
        assert_eq!(shape, expected["cases"][index]["expected"], "case {index}");
        seen.extend(found.verdicts.values().cloned());
        kinds.extend(found.warnings.iter().map(|row| row.kind));
        fields.extend(found.differing.iter().map(|row| row.field));
    }
    assert!(["ok", "diverged", "lagging", "off", "retired", "stale", "missing"].iter().all(|verdict| seen.contains(*verdict)), "{seen:?}");
    assert!(["git-version", "volume", "over-budget", "symlinks", "code-fallback", "guards-unknown", "blobs", "no-checkpoints", "git-broken", "stage", "never-attested", "view"].iter().all(|kind| kinds.contains(kind)), "{kinds:?}");
    assert!(["code", "manifest", "head.commit", "indexTree", "guards.pins"].iter().all(|field| fields.contains(field)), "{fields:?}");
}
