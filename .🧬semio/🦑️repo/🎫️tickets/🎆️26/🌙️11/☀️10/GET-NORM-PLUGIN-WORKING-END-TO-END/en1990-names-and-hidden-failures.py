"""🏷️ Applies check A of waiting-tasks-2026-12-22.md to EN 1990: names of the check documents, governing rail deflection limit, incomplete fatigue spectra."""
import json, os, re, shutil
from pathlib import Path
A = Path(os.environ["A"]); I = A / "🧬️schema/💡️inferences"; F = A / "🧪️tests/🧫️fixtures"
def sub(path, *pairs):
    text = path.read_text()
    for old, new, count in pairs:
        assert text.count(old) == count, (path.name, text.count(old), old[:90])
        text = text.replace(old, new)
    path.write_text(text)

sub(I / "🌍️working-life-and-bridge-annexes/🦀️.rs", (
'''    } else {
        a2_limit(report, document, member, sls, "deflection", "bridgeDeflection", "2.4.4.3", ("Bridge vertical deflection", "Vertikale Brückendurchbiegung"), sls.bridge_deflection,''',
'''    } else if rail && member.span > 0.0 && sls.bridge_deflection_limit > 0.0 {
        push_rail_deflection(report, document, member, sls);
    } else {
        a2_limit(report, document, member, sls, "deflection", "bridgeDeflection", "2.4.4.3", ("Bridge vertical deflection", "Vertikale Brückendurchbiegung"), sls.bridge_deflection,''', 1), (
'''pub(super) fn push_a2_bridge_sls(''',
'''/// 🚆️ The deflection of a rail deck against the smaller of the entered limit and L/n of the NDP registry, so that a lenient entry hides no failure.
fn push_rail_deflection(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, sls: &BridgeSls) {
    let ratio = ndp(document.annex, "ndp.en1990.a2.rail.deflection.ratio");
    let (entered, standard, value) = (sls.bridge_deflection_limit, member.span / ratio, sls.bridge_deflection);
    let limit = entered.min(standard);
    let subject = a2_subject(&sls.id, member, "bridgeDeflection");
    let mut builder = CheckResult::assess(format!("en1990.a2.deflection.{}.{}", member.id, sls.id), "EN 1990 Annex A2.4", ClauseId::new("EN 1990", "A2.4.4.3", "2.4.4.3"), subject.clone(), copy("Bridge vertical deflection", "Vertikale Brückendurchbiegung"))
        .utilization(Quantity::new(QuantityKind::Length, value.abs()), Quantity::new(QuantityKind::Length, limit))
        .annex(document.annex)
        .explanation(name_entered_zero(value, copy(
            format!("{:.1} mm vs {:.1} mm, the smaller of the entered limit {:.1} mm and L/{ratio:.0} = {:.1} mm.", value * 1000.0, limit * 1000.0, entered * 1000.0, standard * 1000.0),
            format!("{:.1} mm gegenüber {:.1} mm, dem kleineren Wert aus eingetragener Grenze {:.1} mm und L/{ratio:.0} = {:.1} mm.", value * 1000.0, limit * 1000.0, entered * 1000.0, standard * 1000.0),
        )));
    if value.abs() > limit {
        builder = builder.remedy(within_magnitude(subject, QuantityKind::Length, value, limit, copy(format!("Reduce bridge deflection to at most {:.1} mm.", limit * 1000.0), format!("Brückendurchbiegung auf höchstens {:.1} mm reduzieren.", limit * 1000.0))));
    }
    report.push(builder.ndp_reads().build());
}

pub(super) fn push_a2_bridge_sls(''', 1))

sub(I / "📊️annex-analyses/🦀️.rs", (
'''/// 🔩️ Whether the damage sum of the member's spectrum verifies its fatigue; without bins, or with an indeterminate spectrum, its `rdFat` check stays in charge.''',
'''/// 🕳️ The first bin with an entry of 0 or an invalid one: its damage says nothing about the member.
fn incomplete_bin(bins: &[&semio_s_artifact_norm_en1990_model::FatigueSpectrum]) -> bool {
    bins.iter().any(|bin| [bin.stress_range, bin.cycles, bin.detail_category].iter().any(|value| !(value.is_finite() && *value > 0.0)))
}

/// 🔩️ Whether the damage sum of the member's spectrum verifies its fatigue; without bins, or with an incomplete spectrum, its `rdFat` check stays in charge.''', 1), (
'''    let bins: Vec<_> = document.fatigue_spectra.iter().filter(|bin| bin.member_id == member.id).map(|bin| (bin.stress_range, bin.cycles, bin.detail_category)).collect();
    !bins.is_empty() && spectrum_damage(&bins).is_ok()''',
'''    let bins: Vec<_> = document.fatigue_spectra.iter().filter(|bin| bin.member_id == member.id).collect();
    !bins.is_empty() && !incomplete_bin(&bins)''', 1), (
'''    let valid = |value: f64| value.is_finite() && value >= 0.0;''', '''    let valid = |value: f64| value.is_finite() && value > 0.0;''', 1), (
'''if !(valid(bin.detail_category) && bin.detail_category > 0.0)''', '''if !valid(bin.detail_category)''', 1), (
'''    match spectrum_damage(&tuples) {
''', '''    match spectrum_damage(&tuples) {
        Ok(_) if incomplete_bin(&bins) => {
            let refused = refused_bin_field(&bins, member);
            report.push(missing_input(id, "EN 1990 FAT", clause, title, document.annex, CheckStatus::UnverifiedBasis, vec![refused], copy("A bin of the fatigue spectrum has an entry of 0: the damage sum is incomplete and verifies nothing.", "Eine Klasse des Ermüdungskollektivs hat einen Eintrag 0: Die Schädigungssumme ist unvollständig und weist nichts nach.")));
        }
''', 1))
sub(I / "📊️annex-analyses/🦀️.rs", ("/// 🕳️ The first bin with an entry of 0 or an invalid one: its damage says nothing about the member.", "/// 🧺️ Whether a bin has an entry of 0 or an invalid one: such a spectrum says nothing about the member.", 1))

sub(A / "🔮️oracles/🚦️check-outcome/🐍️.py", (
'''            put(f"en1990.a2.deflection.{key}", abs(sls["bridgeDeflection"]) / sls["bridgeDeflectionLimit"])''',
'''            span = next((m["span"] for m in doc["members"] if m["id"] == sls["memberId"]), 0.0)
            put(f"en1990.a2.deflection.{key}", abs(sls["bridgeDeflection"]) / min([sls["bridgeDeflectionLimit"]] + [span / RAIL_DEFLECTION] * (rail and span > 0)))''', 1), (
'''bin["memberId"] == mid and bin["detailCategory"] <= 0 for bin''', '''bin["memberId"] == mid and min(bin["detailCategory"], bin["stressRange"], bin["cycles"]) <= 0 for bin''', 1), (
'''and f"en1990.fat.damage.{mid}" in base:
                STATUS''', '''and f"en1990.fat.damage.{mid}" in base and f"en1990.fat.damage.{mid}" not in missing_inputs(doc):
                STATUS''', 1), (
'''RECOMMENDED = (''', '''RAIL_DEFLECTION = 600.0
RECOMMENDED = (''', 1))
sub(A / "🔮️oracles/📜️citation/🐍️.py", (
'''    if head == "a2" and tail.startswith("traffic-group."):''',
'''    if head == "a2" and tail.startswith("deflection.") and doc["structureKind"] == "railBridge":
        return ["ndp.en1990.a2.rail.deflection.ratio"] * any(member["span"] > 0 and tail == f"deflection.{member['id']}.{sls['id']}" for member in doc["members"] for sls in doc["bridgeSls"])
    if head == "a2" and tail.startswith("traffic-group."):''', 1))

FORM = {"resistanceMean": 330000.0, "resistanceSd": 30000.0, "actionMean": 150000.0, "actionSd": 30000.0}
def edit(folder, change, copy_from=None):
    path = F / folder / "🔣️.json"
    if copy_from:
        path.parent.mkdir(); shutil.copy(F / copy_from / "🔣️.json", path)
    raw = path.read_text(); doc = json.loads(raw); change(doc)
    path.write_text(json.dumps(doc, ensure_ascii=False, indent=2 if raw.startswith("{\n  \"") else None) + ("\n" if raw.endswith("\n") else ""))
def plausible(doc): doc["reliabilityAnalyses"][0].update(FORM)
for name in ("material", "geometry", "analysis"):
    for side in ("pass", "fail"): edit(f"🚄️rail-and-overrides/{name}-{side}", plausible)
def named(name, change=lambda doc: None):
    def run(doc): doc["projectId"] = name; change(doc)
    return run
edit("🚦️check-outcome/bridge-sls-declared-limit-fail", named("bridge-sls-declared-limit-fail"), "🚦️check-outcome/bridge-sls-pass")
def shallow(doc):
    for sls in doc["bridgeSls"]: sls["bridgeDeflection"] = 0.008
for name in ("bridge-sls-pass", "repeated-rows", "values-below-zero"): edit(f"🚦️check-outcome/{name}", shallow)
def idle(doc):
    for bin in doc["fatigueSpectra"]: bin["cycles"] = 0.0
edit("🚦️check-outcome/fatigue-spectrum-idle-fail", named("fatigue-spectrum-idle-fail", idle), "🚦️check-outcome/effect-reversal-fail")
for old in ("traffic-groups", "traffic-group-table"): (F / f"🚦️check-outcome/{old}-fail").rename(F / f"🚦️check-outcome/{old}-warning")
sub(A / "📚️examples/🏢️road-bridge-compliant/🦀️.rs", ("CC2 road bridge", "CC2 rail bridge", 1))
sub(A / "📚️examples/🏢️road-bridge-failing/🦀️.rs", ("CC2 road bridge", "CC2 rail bridge", 1))

sub(I / "🌍️working-life-and-bridge-annexes/🦀️.rs", (
'''/// 🚆️ The deflection of a rail deck against the smaller of the entered limit and L/n of the NDP registry, so that a lenient entry hides no failure.
''', '''/// 📏️ The deflection limit that governs a bridge row: the entered one, for a rail deck with a span at most L/n of the NDP registry; 0 without an entry.
pub fn governing_deflection_limit(document: &En1990Snapshot, member: &Member, sls: &BridgeSls) -> f64 {
    let entered = sls.bridge_deflection_limit;
    if document.structure_kind != semio_s_artifact_norm_en1990_model::StructureKind::RailBridge || member.span <= 0.0 || entered <= 0.0 {
        return entered;
    }
    entered.min(member.span / ndp(document.annex, "ndp.en1990.a2.rail.deflection.ratio"))
}

/// 🚆️ The deflection of a rail deck against [`governing_deflection_limit`], so that a lenient entry hides no failure.
''', 1), (
'''    let limit = entered.min(standard);
''', '''    let limit = governing_deflection_limit(document, member, sls);
''', 1))
sub(I / "🦀️.rs", ("use working_life_and_bridge_annexes::*;", "pub use working_life_and_bridge_annexes::governing_deflection_limit;\nuse working_life_and_bridge_annexes::*;", 1))
S = A / "🎬️scene"
sub(S / "📊️effects-and-spectra/🦀️.rs", ("sls.bridge_deflection, sls.bridge_deflection_limit, \"mm\"", "sls.bridge_deflection, super::inferences::governing_deflection_limit(document, member, sls), \"mm\"", 1))
sub(S / "🏗️members/🦀️.rs", (
'''(Some(pose), Some(member)) = (layout.member(&sls.member_id), d.members.iter().find(|m| m.id == sls.member_id)) else { continue };
''', '''(Some(pose), Some(member)) = (layout.member(&sls.member_id), d.members.iter().find(|m| m.id == sls.member_id)) else { continue };
        let deflection_limit = inferences::governing_deflection_limit(d, member, sls);
''', 1), (
'''mm", sls.bridge_deflection * 1e3, sls.bridge_deflection_limit * 1e3)''', '''mm", sls.bridge_deflection * 1e3, deflection_limit * 1e3)''', 2), (
'''("deflection", sls.bridge_deflection, sls.bridge_deflection_limit, "δ"''', '''("deflection", sls.bridge_deflection, deflection_limit, "δ"''', 1))

R = I / "🧪️tests/🔬️compliance-report/🦀️.rs"
R.write_text(R.read_text().rstrip("\n") + '''

#[test]
fn a_lenient_entered_deflection_limit_hides_no_failure_of_a_rail_deck() {
    let id = "en1990.a2.deflection.beam-B1.bri-1";
    let row = |doc: &En1990Snapshot| evaluate(doc).checks.into_iter().find(|check| check.id == id).expect("deflection");
    let lenient = missing_input_document("bridge-sls-declared-limit-fail");
    let check = row(&lenient);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!((check.utilization - 1.6).abs() < 1e-9 && check.explanation.en.contains("L/600 = 10.0 mm") && check.explanation.de.contains("L/600 = 10.0 mm"), "{:?}", check.explanation);
    let mut strict = lenient.clone();
    strict.bridge_sls[0].bridge_deflection_limit = 0.008;
    assert!((row(&strict).utilization - 2.0).abs() < 1e-9, "a stricter entry governs");
    let mut road = lenient;
    road.structure_kind = StructureKind::RoadBridge;
    assert!((row(&road).utilization - 0.8).abs() < 1e-9, "the span ratio is a rail rule");
}

#[test]
fn a_spectrum_bin_without_cycles_or_range_verifies_no_member() {
    let idle = missing_input_document("fatigue-spectrum-idle-fail");
    assert_reported(&idle, "en1990.fat.damage.beam-B1", CheckStatus::UnverifiedBasis, &["cycles"]);
    let range = |doc: &En1990Snapshot| evaluate(doc).checks.into_iter().find(|check| check.id == "en1990.fat.beam-B1").expect("fatigue range").status;
    assert_eq!(range(&idle), CheckStatus::Fail);
    let mut flat = missing_input_document("effect-reversal-fail");
    assert_eq!(range(&flat), CheckStatus::UnverifiedBasis);
    flat.fatigue_spectra[0].stress_range = 0.0;
    assert_reported(&flat, "en1990.fat.damage.beam-B1", CheckStatus::UnverifiedBasis, &["stressRange"]);
    assert_eq!(range(&flat), CheckStatus::Fail);
}

/// 🏷️ A document named `-pass` or `-compliant` has no failing check and one named `-fail` or `-failing` has at least one.
#[test]
fn every_document_keeps_the_promise_of_its_name() {
    use semio_s_artifact_norm_en1990_examples as examples;
    let root = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures");
    let mut documents = vec![
        ("accidental-seismic-compliant".to_string(), examples::accidental_seismic_compliant::reference_snapshot()),
        ("accidental-seismic-failing".to_string(), examples::accidental_seismic_failing::reference_snapshot()),
        ("fatigue-compliant".to_string(), examples::fatigue_compliant::reference_snapshot()),
        ("fatigue-failing".to_string(), examples::fatigue_failing::reference_snapshot()),
        ("road-bridge-compliant".to_string(), examples::road_bridge_compliant::reference_snapshot()),
        ("road-bridge-failing".to_string(), examples::road_bridge_failing::reference_snapshot()),
    ];
    for group in ["🚦️check-outcome", "🚄️rail-and-overrides"] {
        for entry in std::fs::read_dir(root.join(group)).expect("fixtures") {
            let folder = entry.expect("entry").path();
            let name = folder.file_name().expect("name").to_string_lossy().into_owned();
            if name.ends_with("-pass") || name.ends_with("-fail") {
                let text = std::fs::read_to_string(folder.join("🔣️.json")).expect("fixture");
                documents.push((name, serde_json::from_str(&text).expect("document")));
            }
        }
    }
    let mut broken = Vec::new();
    let (mut passing, mut failing) = (0, 0);
    for (name, document) in &documents {
        let fails: Vec<_> = evaluate(document).checks.into_iter().filter(|check| check.status == CheckStatus::Fail).map(|check| check.id).collect();
        let promised = name.ends_with("-fail") || name.ends_with("-failing");
        *(if promised { &mut failing } else { &mut passing }) += 1;
        if promised == fails.is_empty() {
            broken.push((name, fails));
        }
    }
    assert!(passing >= 12 && failing >= 12, "{passing} passing and {failing} failing documents");
    assert!(broken.is_empty(), "{broken:?}");
}
''')

O = A / "🔮️oracles/🚦️check-outcome/🐍️.py"
sub(O, ('''def self_check():
''', '''def example_document(text):
    """📖️ The snapshot of an example in its text form: `key=value` lines and `name [column:TYPE …] { rows }` tables, typed by the snapshot schema."""
    schema = json.loads((HERE.parents[1] / "🧬️schema" / "📸️snapshot" / "🔣️.json").read_text(encoding="utf8"))
    camel = lambda name: re.sub(r"-(\\w)", lambda match: match[1].upper(), name)
    plain = lambda word: re.sub(r"[^a-z0-9]", "", word.lower())

    def rule(node):
        while "$ref" in node:
            node = schema["$defs"][node["$ref"].rsplit("/", 1)[-1]]
        return node

    def typed(node, word):
        node = rule(node)
        if node.get("type") in ("integer", "number"):
            return int(word) if node["type"] == "integer" else float(word)
        return next(name for name in node["enum"] if plain(name) == plain(word)) if "enum" in node else word

    document, table = {}, None
    for line in filter(str.strip, text.split("\\n")[1:]):
        if table and line.strip() == "}":
            table = None
        elif table:
            document[table[0]].append({key: typed(table[2][key], word) for key, word in zip(table[1], shlex.split(line), strict=True)})
        elif "{" in line:
            name, columns = camel(line.split()[0]), re.search(r"\\[(.*)\\]", line)[1].split()
            table = (name, [camel(column.split(":")[0]) for column in columns], rule(schema["properties"][name]["items"])["properties"])
            document[name] = []
        else:
            for pair in shlex.split(line):
                key, word = pair.split("=", 1)
                document[camel(key)] = typed(schema["properties"][camel(key)], word)
    return document


def broken_names():
    """🏷️ The fixtures and examples whose failing checks contradict their name: `-pass` and `-compliant` have none, `-fail` and `-failing` at least one."""
    base = HERE.parents[1]
    documents = {path.parent.name: json.loads(path.read_text(encoding="utf8")) for group in ("🚦️check-outcome", "🚄️rail-and-overrides") for path in (base / "🧪️tests" / "🧫️fixtures" / group).glob("*/🔣️.json")}
    documents |= {path.parent.name: example_document(path.read_text(encoding="utf8")) for path in (base / "🖼️assets").glob("*/*/🗣️.dsl.semio")}
    promises = {name: name.endswith(("-fail", "-failing")) for name in documents if name.endswith(("-pass", "-compliant", "-fail", "-failing"))}
    assert sum(promises.values()) >= 12 and len(promises) - sum(promises.values()) >= 12, promises
    broken = []
    for name, promised in promises.items():
        rows = evaluate(documents[name])
        if promised != any(STATUS[check] == "fail" for check in rows):
            broken.append(name)
    return broken


def self_check():
''', 1), ('''    r = comp.scipy_dist("normal", 300.0, 30.0)
''', '''    assert not broken_names(), broken_names()
    r = comp.scipy_dist("normal", 300.0, 30.0)
''', 1), ('''import pathlib
import sys
''', '''import pathlib
import re
import shlex
import sys
''', 1))

G = A / "🧪️tests/🚦️check-outcome-en1990-1/🥒️.feature"
B = "shared://🚦️check-outcome/"
sub(G, (f"{B}traffic-groups-fail/", f"{B}traffic-groups-warning/", 2), (f"{B}traffic-group-table-fail/", f"{B}traffic-group-table-warning/", 2),
    ("| fail-a2-08 |", "| warn-a2-08 |", 1), ("| fail-a2-12 |", "| warn-a2-12 |", 1), ("| fail-act-01 |", "| warn-act-01 |", 1), ("| fail-act-02 |", "| warn-act-02 |", 1),
    ("bridge-sls-pass/🔣️.json | en1990.a2.deflection.beam-B1.bri-1 | pass | 0.8 |", "bridge-sls-pass/🔣️.json | en1990.a2.deflection.beam-B1.bri-1 | unverifiedBasis | 0.8 |", 1),
    ("bridge-sls-fail/🔣️.json | en1990.a2.deflection.beam-B1.bri-1 | fail | 1.6 |", "bridge-sls-fail/🔣️.json | en1990.a2.deflection.beam-B1.bri-1 | fail | 3.2 |", 1))
text = G.read_text().rstrip("\n")
assert text.split("\n")[-1].lstrip().startswith("|")
rows = [("fail-hid-01", "bridge-sls-declared-limit-fail", "a2.deflection.beam-B1.bri-1", "fail", "1.6"), 
        ("fail-hid-02", "fatigue-spectrum-idle-fail", "fat.beam-B1", "fail", "1.3"), ("pass-hid-03", "fatigue-spectrum-idle-fail", "fat.damage.beam-B1", "unverifiedBasis", "0")]
G.write_text(text + "\n" + "".join(f"      | {i} | {B}{f}/🔣️.json | en1990.{c} | {s} | {u} | 1e-6 |\n" for i, f, c, s, u in rows))
