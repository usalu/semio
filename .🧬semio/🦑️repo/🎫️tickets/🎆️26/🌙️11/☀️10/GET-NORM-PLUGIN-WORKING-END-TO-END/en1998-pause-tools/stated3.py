I=S+'🧬️schema/💡️inferences/'; st=lambda path,reason:{'path':path,'reason':reason}
# 9 checks
p=I+'🌍️full-seismic-check/🦀️.rs'; t=rd(p)
a=t.index('/// 🌍️ The open row of a site whose'); b=t.index('/// 📋️ Full EN 1998 evaluate'); t=t[:a]+'''/// 🌍️ The zone exemption of a site whose reference acceleration is 0. It holds only where the document states the 0 with its source; an unstated 0 may be a forgotten entry and leaves the exemption open.
fn zone_zero(document: &En1998Snapshot, annex: AnnexChoice, id: String) -> CheckResult {
    let (field, en, de, value) = match annex {
        AnnexChoice::De => ("sApR", "plateau spectral acceleration S_aP,R of the site", "Spektralbeschleunigung S_aP,R des Standorts im Plateau", document.site.s_ap_r),
        _ => ("aGr", "reference peak ground acceleration a_gR of the site", "Referenz-Spitzenwert der Bodenbeschleunigung a_gR des Standorts", document.site.a_gr),
    };
    let subject = SubjectRef::new("", format!("site.{field}"), lc(en, de));
    let check = CheckResult::assess(id, "DIN EN 1998-1/NA", ClauseId::new("EN 1998-1", "1", "3.2.1"), subject.clone(), lc("Very low seismicity exemption", "Befreiung bei sehr geringer Seismizität"));
    if value != 0.0 {
        return confirm(check, &[Need::new("", "site", field, en, de, value)]).annex(annex).build();
    }
    let check = check.not_applicable(lc("In cases of very low seismicity EN 1998 need not be observed.", "Bei sehr geringer Seismizität braucht EN 1998 nicht beachtet zu werden."));
    rests_on_zeros(check, vec![subject], document.stated(), zero_paths(annex), || document.zero_entries()).annex(annex).build()
}

/// 0️⃣ One failed row for each statement about a zero that the document contradicts.
fn check_stated_zeros(document: &En1998Snapshot, annex: AnnexChoice, report: &mut CheckReport) {
    let statements = document.stated();
    report.extend(statement_faults(statements, zero_paths(annex), &document.zero_entries()).into_iter().map(|(index, fault)| {
        let path = &statements[index].path;
        let subject = SubjectRef::new("", path.clone(), lc(&format!("Stated 0 at {path}"), &format!("Bestätigte 0 bei {path}")));
        CheckResult::assess(format!("en1998.statedZero.{}", index + 1), "DIN EN 1998-1/NA", ClauseId::new("EN 1998-1", "1", "3.2.1"), subject.clone(), lc("Stated 0", "Bestätigte 0"))
            .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
            .annex(annex)
            .explanation(fault_copy(fault, path))
            .remedy(Remedy::advisory(subject, lc("Withdraw the statement, or correct the entry.", "Bestätigung zurücknehmen oder den Eintrag berichtigen.")))
            .build()
    }));
}

'''+t[b:]
t=sub(t,'use super::*;\n','use super::*;\nuse semio_s_artifact_norm_en1998_model::zero_paths;\nuse semio_s_plugin_norm_compliance::{fault_copy, rests_on_zeros, statement_faults, zero_basis, CheckStatus, ZeroBasis};\n')
t=t.replace('            .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)\n            .annex(annex)\n            .explanation(fault_copy','            .status(CheckStatus::Fail)\n            .annex(annex)\n            .explanation(fault_copy')
t=sub(t,'        if document.site.a_gr > 0.0 && (document.site.a_gr - derived).abs() > 1e-9 {\n','''        if document.site.a_gr > 0.0 && (document.site.a_gr - derived).abs() > 1e-9 {
            let contradicts = document.site.s_ap_r == 0.0 && matches!(zero_basis(document.stated(), zero_paths(annex), "site.sApR", || document.zero_entries()), ZeroBasis::Stated(_));
            let explanation = if contradicts {
                lc(
                    &format!("S_aP,R is stated as meant to be 0, but site.aGr={:.3} m/s² gives a seismic action for the same site.", document.site.a_gr),
                    &format!("S_aP,R ist als gemeinte 0 bestätigt, site.aGr={:.3} m/s² gibt für denselben Standort aber eine Erdbebeneinwirkung an.", document.site.a_gr),
                )
            } else {
                lc(
                    &format!("DE annex derives a_gR={derived:.3} m/s² from S_aP,R={:.3} m/s²; site.aGr={:.3} is ignored for the spectrum.", document.site.s_ap_r, document.site.a_gr),
                    &format!("DE-NA leitet a_gR={derived:.3} m/s² aus S_aP,R={:.3} m/s² ab; site.aGr={:.3} wird für das Spektrum ignoriert.", document.site.s_ap_r, document.site.a_gr),
                )
            };
            let action = if contradicts {
                lc("Set a_gR to 0, or withdraw the stated 0 and enter S_aP,R.", "a_gR auf 0 setzen oder die Bestätigung der 0 zurücknehmen und S_aP,R eintragen.")
            } else {
                lc("Set a_gR to the zone Table NA.1 value (or switch annex to EN).", "a_gR auf Tab. NA.1-Zonenwert setzen (oder Anhang EN wählen).")
            };
''')
m=re.search(r'                \.status\(semio_s_plugin_norm_compliance::CheckStatus::Warning\)\n                \.annex\(annex\)\n                \.explanation\(lc\(\n.*\n.*\n                \)\)\n',t); assert m
t=t.replace(m[0],'                .status(if contradicts { CheckStatus::Fail } else { CheckStatus::Warning })\n                .annex(annex)\n                .explanation(explanation)\n'); t=sub(t,'                    q_acc(derived),\n                    lc("Set a_gR to the zone Table NA.1 value (or switch annex to EN).", "a_gR auf Tab. NA.1-Zonenwert setzen (oder Anhang EN wählen)."),\n','                    q_acc(derived),\n                    action,\n')
t=sub(t,'    if a_g <= 0.0 {\n        report.push(zone_zero(document, annex, "en1998.site.zone0".to_owned()));\n    }\n','    if a_g <= 0.0 {\n        report.push(zone_zero(document, annex, "en1998.site.zone0".to_owned()));\n    }\n    check_stated_zeros(document, annex, &mut report);\n'); wr(p,t)
ed(I+'🦀️.rs',('"bearings", "joints"],','"bearings", "joints", "statedZeros"],'))
# 10 demo cases
p=M+'🎲️demo-cases/🦀️.rs'; t=rd(p); u='use semio_s_artifact_norm_en1998_mut_buildings::change_site_a_gr::ChangeSiteAGr;\n'; t=sub(t,u,u+'use semio_s_artifact_norm_en1998_mut_buildings::{change_stated_zero::ChangeStatedZero, remove_stated_zero::RemoveStatedZero};\n')
u='use semio_s_artifact_norm_en1998_mut_buildings::change_site_a_gr;\n'; t=sub(t,u,u+'use semio_s_artifact_norm_en1998_mut_buildings::{change_stated_zero, remove_stated_zero};\n')
t=sub(t,'    snapshot.bridges.push(bridge);\n    snapshot\n','    snapshot.bridges.push(bridge);\n    snapshot.site.a_gr = 0.0;\n    snapshot.stated_zeros = Some(vec![semio_s_artifact_norm_en1998_model::StatedZero { path: "site.aGr".into(), reason: "The German annex gives S_aP,R instead".into() }]);\n    snapshot\n')
t=sub(t,'plus a second bridge as the target of the bridge-reference cases.','plus a second bridge as the target of the bridge-reference cases and a stated zero.')
l=re.search(r'        En1998Mutation::BuildingsSite\(BuildingsSiteMutation::ChangeSiteImportanceClass\(.*\n',t)[0]; t=sub(t,l,l+'        En1998Mutation::BuildingsSite(BuildingsSiteMutation::ChangeStatedZero(ChangeStatedZero { path: "site.aGr".into(), new_reason: "Seismic zone map \\"NA\\"".into() })),\n        En1998Mutation::BuildingsSite(BuildingsSiteMutation::RemoveStatedZero(RemoveStatedZero { path: "site.aGr".into() })),\n'); wr(p,t)
# 11 vectors
dump=lambda p,d:wr(p,json.dumps(d,ensure_ascii=False,indent=2)+'\n')
b=J(FX+'✏️change-site-s-ap-r/✅apply/🔣️.before.json'); df=J(FX+'✏️change-site-s-ap-r/✅apply/🔣️.diff.json'); empty={**df,'site':None}; zero=copy.deepcopy(b); zero['site']['sApR']=0.0
row=st('site.sApR','Seismic zone map of DIN EN 1998-1/NA: the site lies in zone 0'); held={**zero,'statedZeros':[row]}; back=copy.deepcopy(b)
def vec(folder,before,mutation,after_,diff):
    for n,d in(('before',before),('mutation',mutation),('after',after_),('diff',diff),('outcome',{'status':'applied'})): dump(f'{FX}{folder}/🔣️.{n}.json',d)
vec(L[0][1]+'/✅apply',zero,{'mutation':'changeStatedZero','path':row['path'],'newReason':row['reason']},held,{**empty,'statedZeros':{'stated':[row],'withdrawn':[]}})
vec(L[1][1]+'/✅apply',held,{'mutation':'removeStatedZero','path':row['path']},zero,{**empty,'statedZeros':{'stated':[],'withdrawn':[row['path']]}})
site=copy.deepcopy(zero['site']); site['sApR']=1.2; vec('✏️change-site-s-ap-r/0️⃣️stated-zero',held,{'mutation':'changeSiteSApR','newSApR':1.2},{**zero,'site':site},{**df,'site':site,'statedZeros':{'stated':[],'withdrawn':[row['path']]}})
p=S+'🧪️tests/🫨️mutate-en1998-1/🥒️.feature'; t=rd(p); l='      | change-site-s-ap-r | ✏️change-site-s-ap-r | ✅apply  |\n'; t=sub(t,l,l+'      | change-site-s-ap-r-stated-zero | ✏️change-site-s-ap-r | 0️⃣️stated-zero |\n',2); wr(p,t)
p=S+'🧪️tests/🫨️mutate-en1998-1/🦀️.rs'; t=rd(p); l='    "change-site-s-ap-r",\n'; t=sub(t,l,l+'    "change-site-s-ap-r-stated-zero",\n'); m=re.search(r'        "change-site-s-ap-r" => \(\n(?:.*\n){4}        \),\n',t); t=t.replace(m[0],m[0]+m[0].replace('"change-site-s-ap-r"','"change-site-s-ap-r-stated-zero"').replace('✅apply','0️⃣️stated-zero')); wr(p,t)
# 12 outcome documents and rows
O=S+'🧪️tests/🧫️fixtures/🚦️check-outcome/'; z=O+'families-zone0/🔣️.json'; d=J(z); raw=rd(z); assert json.dumps(d,ensure_ascii=False,indent=2)+'\n'==raw or json.dumps(d,ensure_ascii=False,indent=2)==raw
small={k:([] if isinstance(v,list) else v) for k,v in d.items()}; small['buildings']=[next(q for q in d['buildings'] if q['id']=='bldg-office')]; small['site']=copy.deepcopy(d['site'])
d['statedZeros']=[row]; dump(z,d)
def doc(name,annex=None,site={},zeros=None): q=copy.deepcopy(small); q['annex']=annex or q['annex']; q['site'].update(site); q.update({'statedZeros':zeros} if zeros else {}); dump(O+name+'/🔣️.json',q)
doc('seismic-zone0-reasonless',zeros=[st('site.sApR',' ')]); doc('seismic-zone0-other-annex','En',zeros=[row]); doc('seismic-zone0-unstated')
doc('seismic-stated-zero-fail',site={'aGr':0.6},zeros=[st('buildings[id=bldg-office].planWidthM','typo'),row]); doc('seismic-stated-nonzero-fail',site={'sApR':1.5,'aGr':0.6},zeros=[row,row])
p=S+'🧪️tests/🚦️check-outcome-en1998-1/🥒️.feature'; t=rd(p); r=lambda i,f,c,s_,u:f'      | {i} | shared://🚦️check-outcome/{f}/🔣️.json | {c} | {s_} | {u} | 1e-2 |\n'
o1,o2=r('open-v30-3','families-zone0','en1998.1.bldg-office.zone0','unverifiedBasis',0),r('open-v30-4','families-zone0','en1998.site.zone0','unverifiedBasis',0)
t=sub(t,o1+o2,o1.replace('open-v30-3','none-v30-3').replace('unverifiedBasis','notApplicable')+o2.replace('open-v30-4','none-v30-4').replace('unverifiedBasis','notApplicable')+''.join(r(f'open-zero-{i:02}',f,c,'unverifiedBasis',0) for i,(f,c) in enumerate([(f,c) for f in('seismic-zone0-unstated','seismic-zone0-reasonless','seismic-zone0-other-annex') for c in('en1998.site.zone0','en1998.1.bldg-office.zone0')],1))
 +r('fail-zero-07','seismic-stated-zero-fail','en1998.site.aGr.derived','fail',1)+r('fail-zero-08','seismic-stated-zero-fail','en1998.statedZero.1','fail',1)+r('fail-zero-09','seismic-stated-nonzero-fail','en1998.statedZero.2','fail',1)+r('none-zero-10','seismic-stated-zero-fail','en1998.site.zone0','notApplicable',0)+r('fail-zero-11','seismic-stated-nonzero-fail','en1998.statedZero.1','fail',1))
l='rows were picked away from the near-limit band so the status is unambiguous.\n'; t=sub(t,l,l+'  A reference acceleration of 0 exempts the site only where `statedZeros` states it with its source; without a statement, without a reason or under the other annex the exemption stays open, and a statement the document contradicts fails.\n'); wr(p,t)
# 13 oracles
p=S+'🔮️oracles/🚦️check-outcome/🐍️.py'; t=rd(p)
t=sub(t,'\nG = 9.81\n','''
_spec_zeros = importlib.util.spec_from_file_location("norm_stated_zeros", next(p for p in pathlib.Path(__file__).resolve().parents if p.name == "📕️norm") / "⚖️compliance" / "0️⃣️stated-zeros" / "🐍️.py")
stated_zeros = importlib.util.module_from_spec(_spec_zeros)
_spec_zeros.loader.exec_module(stated_zeros)

G = 9.81
''')
t=sub(t,'def evaluate(doc):\n    a_gr, s, tb, tc, td = site_parameters(doc)\n    if a_gr <= 0:\n','''def zero_paths(doc):
    """0️⃣ The accelerations whose 0 can be meant: S_aP,R under the German annex, a_gR under the others."""
    german = doc.get("annex", "de").lower() == "de"
    return [{"template": "site.sApR", "member": None, "used": german}, {"template": "site.aGr", "member": None, "used": not german}]


def statement_rows(doc):
    """0️⃣ The contradicting statements, and under the German annex a stated S_aP,R of 0 beside a positive a_gR."""
    statements, paths = doc.get("statedZeros", []), zero_paths(doc)
    rows = [{"id": f"en1998.statedZero.{index + 1}", "utilization": 1.0, "status": "fail"} for index, _ in stated_zeros.faults(statements, paths, doc)]
    if doc["site"]["aGr"] > 0 and stated_zeros.basis(statements, paths, "site.sApR", doc)["basis"] == "stated":
        rows.append({"id": "en1998.site.aGr.derived", "utilization": 1.0, "status": "fail"})
    return rows


def evaluate(doc):
    a_gr, s, tb, tc, td = site_parameters(doc)
    stated = statement_rows(doc)
    if a_gr <= 0:
        field = zero_paths(doc)[0 if doc.get("annex", "de").lower() == "de" else 1]["template"]
        status = "notApplicable" if stated_zeros.basis(doc.get("statedZeros", []), zero_paths(doc), field, doc)["basis"] == "stated" else "unverifiedBasis"
''')
t=sub(t,'''        return [{"id": key, "utilization": 0.0, "status": "unverifiedBasis"} for key in ["en1998.site.zone0", *(f"en1998.1.{b['id']}.zone0" for b in doc.get("buildings", []))]]\n''','''        return stated + [{"id": key, "utilization": 0.0, "status": status} for key in ["en1998.site.zone0", *(f"en1998.1.{b['id']}.zone0" for b in doc.get("buildings", []))]]\n''')
t=sub(t,'    return [row for row in rows if row["id"] not in replaced] + list(replaced.values())\n','    return [row for row in rows if row["id"] not in replaced] + list(replaced.values()) + stated\n'); wr(p,t)
# 14 Rust tests
p=S+'🧬️schema/🧪️tests/⚖️compliance/🦀️.rs'; t=rd(p); H='semio_s_plugin_norm_compliance::'
t=sub(t,'    let report = inferences::check_full_seismic(&doc);\n    names_missing(&report, "en1998.site.zone0", CheckStatus::UnverifiedBasis, &["sApR"]);\n','    zone_is_open(&inferences::check_full_seismic(&doc), "en1998.site.zone0", "sApR");\n')
a=t.index('#[semio_framework_async_macros::async_test]\nasync fn a_site_without_seismic_action_leaves_the_zone_exemption_open() {'); b=t.index('#[semio_framework_async_macros::async_test]',a+10)
t=t[:a]+'''fn zone_is_open(report: &CheckReport, row: &str, field: &str) {
    let check = find(report, row);
    assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{row}: {}", check.explanation.en);
    assert!(check.remedies.iter().any(|remedy| remedy.target.path == format!("site.{field}") && remedy.action.en.contains("state it with a reason") && remedy.action.de.contains("mit Begründung bestätigen")), "{row} names site.{field}");
    assert!(!report.complies());
}

#[semio_framework_async_macros::async_test]
async fn a_site_without_seismic_action_leaves_the_zone_exemption_open() {
    let mut document = En1998Snapshot { stated_zeros: None, ..En1998Snapshot::low_seismicity() };
    for (annex, field) in [(semio_s_plugin_norm_compliance::AnnexChoice::De, "sApR"), (semio_s_plugin_norm_compliance::AnnexChoice::En, "aGr")] {
        document.annex = annex;
        let report = inferences::evaluate(&document);
        zone_is_open(&report, "bldg-office.zone0", field);
        zone_is_open(&report, "en1998.site.zone0", field);
    }
    document.buildings.clear();
    zone_is_open(&inferences::evaluate(&document), "en1998.site.zone0", "aGr");
}

#[semio_framework_async_macros::async_test]
async fn a_stated_zero_clears_its_own_entry_only() {
    use semio_s_artifact_norm_en1998_model::StatedZero;
    let mut document = En1998Snapshot::low_seismicity();
    let report = inferences::evaluate(&document);
    for row in ["en1998.site.zone0", "bldg-office.zone0"] {
        let check = find(&report, row);
        assert_eq!(check.status, CheckStatus::NotApplicable);
        assert!(check.explanation.en.contains("“Seismic zone map of DIN EN 1998-1/NA: the site lies in zone 0”") && check.explanation.de.contains("bestätigt"), "{}", check.explanation.en);
    }
    assert!(report.checks.iter().all(|check| !check.id.starts_with("en1998.statedZero")));
    document.site.a_gr = 0.6;
    assert_eq!(find(&inferences::evaluate(&document), "en1998.site.aGr.derived").status, CheckStatus::Fail);
    document.site.a_gr = 0.0;
    document.annex = semio_s_plugin_norm_compliance::AnnexChoice::En;
    zone_is_open(&inferences::evaluate(&document), "en1998.site.zone0", "aGr");
    document.stated_zeros.get_or_insert_default().insert(0, StatedZero { path: "site.aGr".into(), reason: "National zone map".into() });
    assert_eq!(find(&inferences::evaluate(&document), "en1998.site.zone0").status, CheckStatus::NotApplicable);
    document.site.a_gr = 0.6;
    assert_eq!(find(&inferences::evaluate(&document), "en1998.statedZero.1").status, CheckStatus::Fail);
}

'''+t[b:]; wr(p,t)
wr(M+'🧪️tests/🔬️stated-zeros/🦀️.rs','''//! 0️⃣ The statements about zeros through the editor's edits: what states and withdraws them, what an edit keeps or drops, and that undo restores the value together with its statement.

use crate::*;
use semio_framework_value::DslValue;
use semio_s_artifact_norm_en1998_model::{En1998Snapshot, StatedZero};
use semio_s_plugin_norm_app_surface::NormEdit;

fn set(path: &str, value: DslValue) -> NormEdit {
    NormEdit::SetField { path: path.into(), value }
}

fn state(entry: &str, reason: &str) -> NormEdit {
    set(&format!("{entry}.statedZero"), DslValue::String(reason.into()))
}

/// ✏️ Runs `edit` and checks that undoing its steps restores `document` exactly.
fn edited(document: &En1998Snapshot, edit: &NormEdit) -> En1998Snapshot {
    let (mut after, mut undo) = (document.clone(), Vec::new());
    for step in resolve_edit(document, edit).unwrap_or_else(|refusal| panic!("{edit:?}: {refusal}")) {
        undo.push(inverse_en1998_mutation(&step, &after).expect("inverse"));
        after = apply_en1998_mutation(&after, &step).expect("applied").0;
    }
    let restored = undo.iter().rev().flatten().fold(after.clone(), |held, step| apply_en1998_mutation(&held, step).expect("undone").0);
    assert_eq!(&restored, document, "undo of {edit:?}");
    after
}

fn paths(document: &En1998Snapshot) -> Vec<&str> {
    document.stated().iter().map(|statement| statement.path.as_str()).collect()
}

/// 🌍️ The office without a seismic action, once without a statement and once with both accelerations stated.
fn stated() -> (En1998Snapshot, En1998Snapshot) {
    let document = En1998Snapshot { stated_zeros: None, ..En1998Snapshot::low_seismicity() };
    let both = edited(&edited(&document, &state("site.sApR", "Seismic zone map")), &state("site.aGr", "National zone map"));
    assert_eq!(paths(&both), ["site.aGr", "site.sApR"]);
    (document, both)
}

#[test]
fn a_statement_is_withdrawn_by_blank_text_null_or_its_row() {
    let (document, both) = stated();
    for withdrawal in [state("site.aGr", "  "), set("site.aGr.statedZero", DslValue::Null), NormEdit::RemoveItem { path: "statedZeros".into(), index: 0 }] {
        let one = edited(&both, &withdrawal);
        assert_eq!(paths(&one), ["site.sApR"]);
        assert_eq!(edited(&one, &NormEdit::RemoveItem { path: "statedZeros".into(), index: 0 }), document);
    }
}

#[test]
fn a_statement_stays_while_its_own_value_stays() {
    let (_, both) = stated();
    for kept in [set("site.vS30MS", DslValue::float(400.0)), set("annex", DslValue::String("En".into()))] {
        assert_eq!(paths(&edited(&both, &kept)), ["site.aGr", "site.sApR"], "{kept:?}");
    }
    assert_eq!(paths(&edited(&both, &set("site.sApR", DslValue::float(1.2)))), ["site.aGr"]);
    assert_eq!(paths(&edited(&both, &set("site.aGr", DslValue::float(0.6)))), ["site.sApR"]);
}

#[test]
fn a_refused_statement_says_why_in_both_languages() {
    let (document, _) = stated();
    let refusal = resolve_edit(&document, &state("site.sApR", " ")).expect_err("refused");
    assert!(refusal.contains("needs a reason") && refusal.contains("braucht eine Begründung"), "{refusal}");
    assert!(resolve_edit(&En1998Snapshot::compliant_de_office(), &state("site.sApR", "Map")).expect_err("refused").contains("not 0"));
    assert!(resolve_edit(&document, &state("site.nSpt", "Map")).is_err());
    assert!(can_set_field("site.sApR.statedZero") && can_set_field("site.aGr.statedZero") && !can_set_field("site.nSpt.statedZero") && can_remove_item("statedZeros"));
}

#[test]
fn an_import_accepts_one_written_form_only() {
    let row = |path: &str| StatedZero { path: path.into(), reason: "Map".into() };
    let refused = |rows: Option<Vec<StatedZero>>| En1998Snapshot { stated_zeros: rows, ..En1998Snapshot::low_seismicity() }.import_refusal().is_some();
    assert_eq!([None, Some(vec![row("site.aGr"), row("site.sApR")]), Some(Vec::new()), Some(vec![row("site.sApR"), row("site.sApR")]), Some(vec![row("site.sApR"), row("site.aGr")])].map(refused), [false, false, true, true, true]);
}
''')
p=S+'🧬️schema/🧪️tests/shell-order/snapshot-order.test.ts'; t=rd(p); t=sub(t,'tankShellAssessments: shells };','tankShellAssessments: shells, statedZeros: [{ path: "site.aGr", reason: "National zone map" }] };'); wr(p,t)
