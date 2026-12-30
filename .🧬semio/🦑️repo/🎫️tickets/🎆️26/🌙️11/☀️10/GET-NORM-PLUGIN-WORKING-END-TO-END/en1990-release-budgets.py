"""⏱️ Splits the three thousand-member budget tests of EN 1990 into content tests and release-only time gates; applied once on 23 December."""
import os, re, sys
from pathlib import Path
A = Path(sys.argv[1])
def edit(path, pairs):
    p = A / path; s = p.read_text()
    for a, b in pairs:
        assert s.count(a) == 1, (s.count(a), a[:90])
        s = s.replace(a, b)
    q = p.with_suffix(".tmp"); q.write_text(s); os.replace(q, p)
edit("🎬️scene/🧪️tests/🔬️unit/🦀️.rs", [('''/// ⏱️ A thousand members project within 2 s in a release build; like the latency bench the wall-clock gate asserts in release builds only, a debug run prints the figure.
#[test]
fn projecting_a_thousand_members_stays_interactive() {
    let mut document = office();
    let template = document.members[0].clone();
    document.members = (0..1000).map(|i| model::Member { id: format!("m{i}"), ..template.clone() }).collect();
    document.effects.clear();
    let report = CheckReport::default();
    let started = std::time::Instant::now();
    let scene = project(&SceneInput { document: &document, report: &report, placements: &[], revision: revision(), combination: None, traffic_group: None });
    assert_scene_laws(&scene);
    assert!(scene.entities.len() >= 1000);
''', '''fn thousand_members() -> En1990Snapshot {
    let mut document = office();
    let template = document.members[0].clone();
    document.members = (0..1000).map(|i| model::Member { id: format!("m{i}"), ..template.clone() }).collect();
    document.effects.clear();
    document
}

#[test]
fn a_thousand_members_project_to_a_lawful_scene() {
    let scene = project(&SceneInput { document: &thousand_members(), report: &CheckReport::default(), placements: &[], revision: revision(), combination: None, traffic_group: None });
    assert!(scene.entities.len() >= 1000);
    assert_scene_laws(&scene);
}

/// ⏱️ A thousand members project within 2 s in a release build; the content of that scene is checked by [`a_thousand_members_project_to_a_lawful_scene`] in every build.
#[test]
#[cfg_attr(debug_assertions, ignore = "latency gate: the 2.0 s budget of projecting a thousand members holds for a release build; run it there by name")]
fn projecting_a_thousand_members_stays_interactive() {
    let document = thousand_members();
    let report = CheckReport::default();
    let started = std::time::Instant::now();
    let scene = project(&SceneInput { document: &document, report: &report, placements: &[], revision: revision(), combination: None, traffic_group: None });
    assert_scene_laws(&scene);
    assert!(scene.entities.len() >= 1000);
'''), ('assert!(cfg!(debug_assertions) || started.elapsed().as_millis() < 2000,', 'assert!(started.elapsed().as_millis() < 2000,')])
BUILD = '''    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let template = doc.members[0].clone();
    let wiring: Vec<MemberEffect> = doc.effects.iter().filter(|effect| effect.member_id == template.id).cloned().collect();
    for index in 0..1000 {
        let mut member = template.clone();
        member.id = format!("scaled-{index}");
        doc.effects.extend(wiring.iter().map(|effect| MemberEffect { member_id: member.id.clone(), ..effect.clone() }));
        doc.members.push(member);
    }
'''
M = "#[semio_framework_async_macros::async_test]\n"
IG = '#[cfg_attr(debug_assertions, ignore = "latency gate: the {} holds for a release build; run it there by name")]\n'
edit("🧬️schema/💡️inferences/🧪️tests/🔬️compliance-report/🦀️.rs", [
(M + "async fn a_member_row_unit_of_a_thousand_wired_members_stays_within_the_commit_budget() {\n" + BUILD,
 "/// 🧵️ The example with a thousand more members, each wired like its first one.\nfn thousand_wired_members() -> En1990Snapshot {\n" + BUILD + '''    doc
}

''' + M + '''async fn a_row_unit_of_a_thousand_wired_members_reports_its_own_member_alone() {
    let doc = thousand_wired_members();
    let first = doc.members.len() - 1000;
    for index in [0, 499, 999] {
        let report = evaluate_scoped(&doc, semio_s_plugin_norm_compliance::incremental_evaluation::Scope::Row("members", first + index));
        let named: Vec<String> = report.checks.iter().filter_map(|check| check.id.split_once("scaled-")).map(|(_, rest)| rest.chars().take_while(char::is_ascii_digit).collect()).collect();
        assert!(!named.is_empty() && named.iter().all(|id| *id == index.to_string()), "row {index} reports {named:?}");
        assert!(report.checks.iter().all(|check| !check.id.ends_with(".unassessable")), "row {index} is wired");
    }
}

''' + M + '''async fn a_row_takes_the_verdict_of_the_shared_gate_and_computes_none_of_its_own() {
    use semio_s_plugin_norm_compliance::incremental_evaluation::{Gate, Scope};
    let doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let id = doc.members[0].id.clone();
    let mut invalid = doc.clone();
    invalid.consequence_class = 9;
    let mut unwired = doc.clone();
    for effect in unwired.effects.iter_mut().filter(|effect| effect.member_id == id) {
        effect.action_id = format!("{}-x", effect.action_id);
    }
    let row = |source: &En1990Snapshot| {
        let gate = Gate::new();
        gate.get(|| RowGate::of(source));
        evaluate_gated(&doc, Scope::Row("members", 0), &gate).checks
    };
    assert!(row(&doc).len() > 1, "the gate of the document itself admits the row");
    assert!(row(&invalid).is_empty(), "a refusing gate refuses the row although the document is valid");
    assert!(row(&unwired).iter().any(|check| check.id == format!("en1990.integrity.member.{id}.unassessable")), "the wiring verdict comes from the gate too");
}

''' + M + IG.format("400 ms commit budget of a member row") + "async fn a_member_row_unit_of_a_thousand_wired_members_stays_within_the_commit_budget() {\n    let doc = thousand_wired_members();\n"),
("(times[4], times[8], if cfg!(debug_assertions) { 8000.0 } else { 400.0 })", "(times[4], times[8], 400.0)"),
(M + "async fn a_thousand_member_rows_share_one_gate_evaluation_within_the_cold_budget() {\n    use semio_s_plugin_norm_compliance::incremental_evaluation::{Gate, Scope};\n" + BUILD,
 M + IG.format("100 ms cold budget of a thousand rows") + "async fn a_thousand_member_rows_share_one_gate_evaluation_within_the_cold_budget() {\n    use semio_s_plugin_norm_compliance::incremental_evaluation::{Gate, Scope};\n    let doc = thousand_wired_members();\n"),
("    let budget = if cfg!(debug_assertions) { 5000.0 } else { 100.0 };\n", "    let budget = 100.0;\n"),
])
