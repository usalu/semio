import os,re,json,shutil,subprocess
from pathlib import Path
X=Path(os.environ['X']); P=Path(os.environ['P']); T=Path(os.environ['T'])
S='🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema'
def build(name, edits):
    root=X/'pp'/name; shutil.rmtree(root,ignore_errors=True)
    out=[]
    for rel,changes in edits.items():
        src=P/rel; old=src.read_text(); new=old
        for a,b,n in changes:
            assert new.count(a)==n,(rel[-60:],new.count(a),n,a[:100]); new=new.replace(a,b)
        for side,t in (('a',old),('b',new)):
            f=root/side/src; f.parent.mkdir(parents=True,exist_ok=True); f.write_text(t)
        r=subprocess.run(['diff','-u',f'a/{src}',f'b/{src}'],cwd=root,capture_output=True,text=True)
        lines=r.stdout.split('\n'); lines[0]=f'--- a/{src}'; lines[1]=f'+++ b/{src}'; out.append('\n'.join(lines))
    (T/name).write_text(''.join(out)); print(name,len(edits),'files')
D='⚖️compliance/🧰️design-case/'
R='⚖️compliance/🗣️reasons/'
shared={
D+'🦀️.rs':[
('    pub range: Option<(f64, f64)>,\n','    pub range: Option<(f64, f64)>,\n    pub needed: bool,\n',1),
('unit, range: None, lever: false','unit, range: None, needed: false, lever: false',1),
('    pub const fn lever(mut self)','    /// 🕳️ Marks a number whose 0 has no meaning of its own or favours the check: an entered 0 is reported as open and names the input. An input whose label says what 0 means is not marked.\n    pub const fn needed(mut self) -> Self { self.needed = true; self }\n    pub const fn lever(mut self)',1),
('    OutOfRange { key: String, value: f64, min: f64, max: f64 },\n','    OutOfRange { key: String, value: f64, min: f64, max: f64 },\n    Zero { key: String },\n',1),
('''                    out.push(CaseIssue::OutOfRange { key: key.clone(), value: *value, min, max });
                }
''','''                    out.push(CaseIssue::OutOfRange { key: key.clone(), value: *value, min, max });
                } else if row.needed && *value == 0.0 {
                    out.push(CaseIssue::Zero { key: key.clone() });
                }
''',1),
('        CaseIssue::OutOfRange { key, .. } => (key.as_str(), true),\n','        CaseIssue::OutOfRange { key, .. } | CaseIssue::Zero { key } => (key.as_str(), true),\n',1),
('''    .annex(annex)
    .status(CheckStatus::Fail);
    match issue {
''','''    .annex(annex)
    .status(if matches!(issue, CaseIssue::Zero { .. }) { CheckStatus::UnverifiedBasis } else { CheckStatus::Fail });
    match issue {
        CaseIssue::Zero { .. } => {
            let (en, de) = row.map_or((key, key), |r| (r.en, r.de));
            builder
                .explanation(loc(&format!("Input {key} is 0. A 0 can be meant or forgotten, so the case stays open."), &format!("Die Eingabe {key} ist 0. Eine 0 kann gemeint oder vergessen sein, deshalb bleibt der Fall offen.")))
                .remedy(Remedy::advisory(target, loc(&format!("Check the input {en}."), &format!("Die Eingabe {de} prüfen."))))
                .build()
        }
''',1),
('''//#endregion 🔖️Cases
''','''/// 🎯️ The value row of a declared input as remedy target, for a vector or series its first element; the row need not exist yet.
pub fn input_target(case_id: &str, row: &InputSpec) -> SubjectRef {
    let key = if row.is_sequence() { row.element_key(0) } else { row.key.to_owned() };
    SubjectRef::new(case_id, input_path(case_id, &key, row.is_number()), loc(row.en, row.de))
}
//#endregion 🔖️Cases
''',1),
('''            .not_applicable(loc(&format!("No catalogue entry {}.", case.entry_id), &format!("Kein Katalogeintrag {}.", case.entry_id)))
''','''            .evidence_only(CheckStatus::UnverifiedBasis)
            .explanation(loc(&format!("No catalogue entry {}, so the case is not checked.", case.entry_id), &format!("Kein Katalogeintrag {}, der Fall wird deshalb nicht nachgewiesen.", case.entry_id)))
            .remedy(Remedy::advisory(SubjectRef::new(&case.id, format!("cases[id={}].entryId", case.id), loc("Catalogue entry", "Katalogeintrag")), loc("Choose an existing catalogue entry.", "Einen vorhandenen Katalogeintrag wählen.")))
''',1)],
D+'🧪️tests/🔬️unit/🦀️.rs':[
('''    assert_eq!(results[0].status, CheckStatus::NotApplicable);
''','''    assert_eq!(results[0].status, CheckStatus::UnverifiedBasis);
    assert!(results[0].explanation.en.contains("T-99") && results[0].explanation.de.contains("T-99"));
    assert_eq!(results[0].remedies[0].target.path, "cases[id=c1].entryId");
''',1),
('''    InputSpec::text("note", "Note", "Notiz"),
''','''    InputSpec::number("settlement", "Settlement", "Setzung", UnitId::Millimetre).range(0.0, 500.0).needed(),
    InputSpec::text("note", "Note", "Notiz"),
''',1),
('''#[test]
fn unknown_entry_is_not_applicable() {''','''#[test]
fn an_entered_value_is_open_only_where_zero_has_no_meaning() {
    let fixture = fixture();
    let entry = &ENTRIES[0];
    for row in fixture["values"].as_array().unwrap() {
        let (key, value) = (row["key"].as_str().unwrap(), row["value"].as_f64().unwrap());
        let found = match issues::<Toy>(entry, &CaseValues::default().with_number(key, value)).as_slice() {
            [] => "none",
            [CaseIssue::Zero { .. }] => "zero",
            [CaseIssue::OutOfRange { .. }] => "outOfRange",
            other => panic!("{key} = {value}: {other:?}"),
        };
        assert_eq!(found, row["issue"].as_str().unwrap(), "{key} = {value}");
    }
}

#[test]
fn a_needed_zero_adds_an_open_row_and_softens_no_failure() {
    let mut open = case("T-01", 200.0, 1_300_000.0);
    open.values = open.values.with_number("settlement", 0.0);
    let results = evaluate_case::<Toy>(&open, AnnexChoice::De);
    assert_eq!(results.iter().map(|r| r.status).collect::<Vec<_>>(), [CheckStatus::UnverifiedBasis, CheckStatus::Fail]);
    assert_eq!(results[0].remedies[0].target.path, "cases[id=c1].numbers[id=settlement].value");
    assert!(!results[0].remedies[0].applicable);
    assert!(results[0].explanation.en.contains("settlement") && results[0].explanation.de.contains("vergessen"));
}

#[test]
fn an_input_target_names_the_row_of_a_missing_input() {
    let row = |key: &str| spec::<Toy>("T-01", key).expect("row");
    assert_eq!(input_target("c1", row("n")).path, "cases[id=c1].numbers[id=n].value");
    assert_eq!(input_target("c1", row("class")).path, "cases[id=c1].texts[id=class].value");
    assert_eq!(input_target("c1", &InputSpec::vector("profile", "P", "P", UnitId::Metre)).path, "cases[id=c1].numbers[id=profile.0].value");
}

#[test]
fn an_unknown_entry_stays_open_and_is_named() {''',1)],
D+'🧪️tests/🧫️fixtures/🔣️.json':[
('''"required": 162.5 }
  ]
''','''"required": 162.5 }
  ],
  "inputs": {
    "angle": { "min": 0.0, "max": 90.0, "needed": false },
    "settlement": { "min": 0.0, "max": 500.0, "needed": true }
  },
  "values": [
    { "key": "angle", "value": 0.0, "issue": "none" },
    { "key": "angle", "value": 120.0, "issue": "outOfRange" },
    { "key": "settlement", "value": 0.0, "issue": "zero" },
    { "key": "settlement", "value": -0.001, "issue": "outOfRange" },
    { "key": "settlement", "value": 0.001, "issue": "none" },
    { "key": "settlement", "value": 500.0, "issue": "none" }
  ]
''',1)],
D+'🔮️oracles/🐍️.py':[
('''def check_fixture():''','''def issue(rule, value):
    """🕳️ Outside its bounds a value is wrong; a 0 inside them is open only where the input is marked as needed."""
    if min(max(value, rule["min"]), rule["max"]) != value:
        return "outOfRange"
    return "zero" if rule["needed"] and not value else "none"


def check_fixture():''',1),
('''    return len(fixture["searches"]), len(fixture["levers"])''','''    for row in fixture["values"]:
        assert issue(fixture["inputs"][row["key"]], row["value"]) == row["issue"], row
    return len(fixture["searches"]), len(fixture["levers"])''',1)],
D+'🧪️tests/🥒️scenarios/🥒️.feature':[
('''  - A failing case sizes''','''  - A forgotten 0 stays open: Given an input marked as needed and entered as 0 When the case is evaluated Then an unverified check names the input in both languages and a failing check of the same case keeps failing
  - A documented 0 is accepted: Given an input whose bounds include 0 and that is not marked as needed When 0 is entered Then no issue is reported
  - An unknown entry stays open: Given a case that names an entry the catalogue does not have When the case is evaluated Then one unverified check names the entry in both languages
  - A failing case sizes''',1)],
R+'🦀️.rs':[
('''const ENGLISH_MARKERS''','''/// 🕳️ The row of a design case that its entry refuses to evaluate: open, with the reason in both languages and an advisory remedy on every declared input the reason names. Only a method the National Annex rules out (`annex.*`) is not applicable. `case_id` is `None` when the values come from another entity than a design case.
pub fn refused<C: crate::design_case::CaseCatalogue>(check: crate::CheckBuilder, entry_id: &str, case_id: Option<&str>, reason: &str) -> crate::CheckResult {
    let resolved = explain_reason(reason);
    let copy = reason_copy(entry_id, reason);
    if resolved.code.starts_with("annex.") {
        return check.not_applicable(copy).build();
    }
    let named: Vec<&str> = resolved.params.iter().flat_map(|param| param.split(|c: char| !(c.is_alphanumeric() || c == '_'))).collect();
    let open = check.evidence_only(crate::CheckStatus::UnverifiedBasis).explanation(copy);
    let Some((entry, case_id)) = crate::design_case::entry::<C>(entry_id).zip(case_id) else { return open.build() };
    crate::design_case::declared::<C>(&entry)
        .into_iter()
        .filter(|row| named.contains(&row.key))
        .fold(open, |open, row| open.remedy(crate::Remedy::advisory(crate::design_case::input_target(case_id, row), crate::LocalizedCopy::new(format!("Complete or correct the input {}.", row.en), format!("Die Eingabe {} ergänzen oder berichtigen.", row.de)))))
        .build()
}

const ENGLISH_MARKERS''',1)],
R+'🧪️tests/🦀️.rs':[
('''#[test]
fn unmapped_reason_keeps''','''struct Toy;

impl crate::design_case::CaseCatalogue for Toy {
    fn entries() -> Vec<crate::design_case::CaseEntry> {
        vec![crate::design_case::CaseEntry { id: "T-01", part: "EN TOY-1", clause: "1", en: "Twist", de: "Verwindung", inputs: &["twist", "v_kmh", "basis"], geometry: None }]
    }

    fn vocabulary() -> &'static [crate::design_case::InputSpec] {
        use crate::design_case::InputSpec;
        static ROWS: [InputSpec; 3] = [InputSpec::number("twist", "Twist", "Verwindung", crate::UnitId::One), InputSpec::number("v_kmh", "Train speed", "Zuggeschwindigkeit", crate::UnitId::KilometrePerHour), InputSpec::text("basis", "Basis", "Grundlage")];
        &ROWS
    }

    fn evaluate(_: &crate::design_case::CaseEntry, _: crate::AnnexChoice, _: &crate::design_case::DesignCase) -> Vec<crate::CheckResult> {
        Vec::new()
    }
}

/// 🕳️ A refusal leaves the case open and names the field; only a method the National Annex rules out is not applicable.
#[test]
fn a_refused_case_stays_open_and_names_the_missing_input() {
    let row = |reason: &str, case_id: Option<&str>| {
        let subject = crate::SubjectRef::new("c1", "cases[id=c1]", crate::LocalizedCopy::new("c1", "c1"));
        let check = crate::CheckResult::assess("toy.t-01.input.c1", "EN TOY-1", crate::ClauseId::new("EN TOY-1", "§1", "1"), subject, crate::LocalizedCopy::new("Twist", "Verwindung"));
        refused::<Toy>(check, "T-01", case_id, reason)
    };
    let paths = |check: &crate::CheckResult| check.remedies.iter().map(|remedy| remedy.target.path.clone()).collect::<Vec<_>>();
    let missing = row("missing input v_kmh", Some("c1"));
    assert_eq!(missing.status, crate::CheckStatus::UnverifiedBasis);
    assert_eq!(paths(&missing), ["cases[id=c1].numbers[id=v_kmh].value"]);
    assert_eq!((missing.explanation.en.as_str(), missing.explanation.de.as_str()), ("T-01: missing input v_kmh.", "T-01: Eingabe v_kmh fehlt."));
    assert_eq!(paths(&row("missing inputs: twist, basis", Some("c1"))), ["cases[id=c1].numbers[id=twist].value", "cases[id=c1].texts[id=basis].value"]);
    let indeterminate = row("FORM did not converge in 50 iterations", Some("c1"));
    assert_eq!((indeterminate.status, indeterminate.remedies.len()), (crate::CheckStatus::UnverifiedBasis, 0));
    let wall = row("missing input v_kmh", None);
    assert_eq!((wall.status, wall.remedies.len()), (crate::CheckStatus::UnverifiedBasis, 0));
    assert_eq!(row("The German National Annex excludes Annex F for equivalent fire duration", Some("c1")).status, crate::CheckStatus::NotApplicable);
}

#[test]
fn unmapped_reason_keeps''',1)],
'⚖️compliance/🦀️.rs':[('looks_english, reason_copy, Reason,','looks_english, reason_copy, refused, Reason,',1)],
}
build('design-case-open-refusal-shared.patch',shared)
C='💡️inferences/⚖️checks/📇️catalogue/'
g=lambda n:f'🗿️artifacts/{n}/{S}/'
NA='CheckStatus::NotApplicable'; UB='CheckStatus::UnverifiedBasis'
def lines(rel,nums):
    L=(P/rel).read_text().split('\n'); return [L[n-1] for n in nums]
K='semio_s_plugin_norm_compliance::'
def unknown(c='loc',sub='subject(case)'):
    x=c+'(&format!("No catalogue entry {entry_id}."), &format!("Kein Katalogeintrag {entry_id}."))' if c!='LocalizedCopy::new' else c+'(format!("No catalogue entry {entry_id}."), format!("Kein Katalogeintrag {entry_id}."))'
    return ('.not_applicable('+x+')','.evidence_only(CheckStatus::UnverifiedBasis).explanation('+x+').remedy('+REM+'advisory('+sub+', '+c+'("Choose an existing catalogue entry.", "Einen vorhandenen Katalogeintrag wählen.")))',1)
REM='semio_s_plugin_norm_compliance::Remedy::'
norms={
g('🏛️en1992')+'💡️inferences/⚖️checks/🗄️registry/🦀️.rs':[unknown('LocalizedCopy::new')],
g('⚖️en1990')+C+'🦀️.rs':[('vec![base("input", e.en, e.de).not_applicable(semio_s_plugin_norm_compliance::reason_copy(e.id, &reason)).build()]','vec![semio_s_plugin_norm_compliance::refused::<En1990Cases>(base("input", e.en, e.de), e.id, Some(&case.id), &reason)]',1),('missing inputs yield a single not-applicable result','a refusal yields a single open result that names the inputs',1),unknown()],
g('⚖️en1990')+C+'🗂️cases/🧪️tests/🔬️unit/🦀️.rs':[('assert_eq!(results[issues].status, '+NA,'assert_eq!(results[issues].status, '+UB,1)],
g('⚖️en1990')+'🧪️tests/⚖️compliance/🦀️.rs':[('c.status == '+NA+' || entry.inputs','c.status == '+UB+' || entry.inputs',1)],
g('🏋️en1991')+C+'🦀️.rs':[('vec![base("input", e.en, e.de).not_applicable(semio_s_plugin_norm_compliance::reason_copy(e.id, &reason)).build()]','vec![semio_s_plugin_norm_compliance::refused::<En1991Cases>(base("input", e.en, e.de), e.id, Some(&case.id), &reason)]',1),('missing inputs yield a single not-applicable result','a refusal yields a single open result that names the inputs, or a not-applicable one when the National Annex rules the method out',1),unknown('copy','subject(case, "id")')],
g('🏋️en1991')+'🧪️tests/📇️catalogue/🦀️.rs':[('results.iter().all(|r| r.status == '+NA+'), "{} must','results.iter().all(|r| r.status == if matches!(e.id, "E12.02" | "E12.04") { '+NA+' } else { '+UB+' }), "{} must',1),('evaluate_case("E99.99", &de("x"))[0].status == '+NA,'evaluate_case("E99.99", &de("x"))[0].status == '+UB,1)],
g('🔩️en1993')+C+'🦀️.rs':[('vec![base("input", e.en.into(), e.de.into()).not_applicable(semio_s_plugin_norm_compliance::reason_copy(e.id, &reason)).build()]','vec![semio_s_plugin_norm_compliance::refused::<En1993Cases>(base("input", e.en.into(), e.de.into()), e.id, Some(&case.id), &reason)]',1)],
g('🔩️en1993')+C+'🧪️tests/🔬️unit/🦀️.rs':[('assert_eq!(results[0].status, '+NA+', "{id}")','assert_eq!(results[0].status, '+UB+', "{id}")',3),('"not-applicable" => '+NA,'"unverified" => '+UB,1),('assert_eq!(results[0].status, '+K+NA,'assert_eq!(results[0].status, '+K+UB,1),('assert_eq!(incomplete[0].status, '+K+NA,'assert_eq!(incomplete[0].status, '+K+UB,1),('a_missing_input_is_a_single_not_applicable_result','a_missing_input_is_a_single_open_result',1)],
g('🧩️en1994')+C+'🦀️.rs':[('''            let (check, reason, missing) = (base("input", e.en.into(), e.de.into()), semio_s_plugin_norm_compliance::reason_copy(e.id, &reason), zeros(e, case, |key| !ZERO_IS_NAMED.contains(&key)));
            vec![if missing.is_empty() { check.not_applicable(reason) } else { open(check.evidence_only(CheckStatus::UnverifiedBasis).explanation(reason), case, missing) }.build()]''','''            let (check, missing) = (base("input", e.en.into(), e.de.into()), zeros(e, case, |key| !ZERO_IS_NAMED.contains(&key)));
            vec![if missing.is_empty() { semio_s_plugin_norm_compliance::refused::<En1994Cases>(check, e.id, Some(&case.id), &reason) } else { open(check.evidence_only(CheckStatus::UnverifiedBasis).explanation(semio_s_plugin_norm_compliance::reason_copy(e.id, &reason)), case, missing).build() }]''',1)],
g('🧩️en1994')+C+'🧪️tests/🔬️unit/🦀️.rs':[('assert_eq!(assess(&unsupported)[0].status, '+NA,'assert_eq!(assess(&unsupported)[0].status, '+UB,2),('assert_eq!(assess(&sample)[0].status, '+NA,'assert_eq!(assess(&sample)[0].status, '+UB,3),('assert_eq!(results[0].status, '+K+NA,'assert_eq!(results[0].status, '+K+UB,1),('a_missing_input_is_a_single_not_applicable_result','a_missing_input_is_a_single_open_result',1)],
g('🪨️en1996')+'📇️masonry-catalogue/🦀️.rs':[('vec![base("input", e.en, e.de).not_applicable(semio_s_plugin_norm_compliance::reason_copy(e.id, &reason)).build()]','vec![semio_s_plugin_norm_compliance::refused::<En1996Cases>(base("input", e.en, e.de), e.id, case.subject.as_ref().is_none_or(|(_, path, _)| path.starts_with("cases[")).then_some(case.id.as_str()), &reason)]',1),('missing inputs yield a single not-applicable result','a refusal yields a single open result that names the inputs',1),unknown('loc','subject(case, "id")')],
g('🪨️en1996')+'🧪️tests/📇️catalogue/🦀️.rs':[('fn missing_input_is_not_applicable_not_a_placeholder','fn missing_input_is_open_not_a_placeholder',1),('    assert_eq!(results.len(), 1);\n    assert_eq!(results[0].status, '+NA,'    assert_eq!(results.len(), 1);\n    assert_eq!(results[0].status, '+UB,1)],
g('🫨️en1998')+'📐️formulas/📇️catalogue/🦀️.rs':[('vec![base("input", e.en.into(), e.de.into()).not_applicable(semio_s_plugin_norm_compliance::reason_copy(e.id, &reason)).build()]','vec![semio_s_plugin_norm_compliance::refused::<En1998Cases>(base("input", e.en.into(), e.de.into()), e.id, Some(&case.id), &reason)]',1)],
g('🫨️en1998')+'📐️formulas/📇️catalogue/🧪️tests/🔬️unit/🦀️.rs':[('assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, '+NA,'assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, '+UB,9),('assert_eq!(results[0].status, '+K+NA,'assert_eq!(results[0].status, '+K+UB,1),('a_missing_input_is_a_single_not_applicable_result','a_missing_input_is_a_single_open_result',1)],
}
t=next((P/'🗿️artifacts/🔩️en1993').rglob('table-8-10.json')); n=t.read_text().count('"not-applicable"')
norms[str(t.relative_to(P))]=[('"not-applicable"','"unverified"',n)]; print('8-10 strings',n)
build('design-case-open-refusal-norms.patch',norms)
