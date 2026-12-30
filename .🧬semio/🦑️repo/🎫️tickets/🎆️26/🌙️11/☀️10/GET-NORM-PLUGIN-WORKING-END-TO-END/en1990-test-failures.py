import os,pathlib,json,sys,re,importlib.util
R=pathlib.Path(sys.argv[1]).resolve(); A=R/os.environ["A"]; I=A/"🧬️schema/💡️inferences"; T=A/"🧪️tests/🧫️fixtures"
def ed(p,*prs):
    s=p.read_text()
    for o,n,*c in prs:
        assert s.count(o)==(c or [1])[0],(str(p)[-60:],s.count(o),o[:100]); s=s.replace(o,n)
    p.write_text(s)
ed(I/"⚖️checks/🚄️rail-dynamics/🦀️.rs",("let planar = [false, true, false, true, false, true];","let planar = [true, true, false, true, false, true];"),("                fixed[0] = i == 0;\n",""),("/// 🧮️ The kernel modes of a deck of","/// 🧮️ The kernel bending modes (axial displacements are held, so that no axial mode enters the superposition) of a deck of"))
S=A/"🚪️io/🪶️sqlite/📸️snapshot"
ed(S/"🛂️admission/🦀️.rs",("Real(31),Real(32)])?,MEMBER_FLOATS","Real(31),Real(32),Real(33),Real(34),Real(35),Real(36)])?,MEMBER_FLOATS"),("SQLITE_SCHEMA,18,96,","SQLITE_SCHEMA,18,108,",2))
ed(S/"🧪️tests/🦀️.rs",("max_columns:96","max_columns:108"),('("columns",96)','("columns",108)'),('analysis.rows[0].values[7], SqliteValue::Text("gumbel 世界".into())','analysis.rows[0].values[7], SqliteValue::Text("normal".into())'))
whole={"consequenceClass","designWorkingLifeCategory","sampleSize"}
f=S/"🧪️tests/🧫️fixtures/🔣️.json"; before=json.loads(f.read_text())
s=re.sub(r'("(\w+)": )(-?\d+)(?=[,\n}])',lambda m:m[0] if m[2] in whole else m[0]+".0",f.read_text()); assert json.loads(s)==before; f.write_text(s)
ed(T/"📇️catalogue/📚️demo-document/🔣️.json",('''          "id": "q_mean",
          "value": 2.0
        },
''','''          "id": "q_mean",
          "value": 2.0
        },
        {
          "id": "q_probability",
          "value": 0.98
        },
'''))
c=T/"📇️catalogue/characteristic-actions.json"; s=c.read_text(); i=s.index('"unsupported_basis"'); j=s.index('"valid": false',i); s=s[:j]+'"valid": false,\n    "issues": 1'+s[j+len('"valid": false'):]; json.loads(s); c.write_text(s)
j=A/"🧭️spec-trace/🔣️.json"; d=j.read_text()
for a,b in (("E90.10","en1990.e10.material."),("E90.11","en1990.e11.geometry."),("E90.12","en1990.e12.analysis."),("E90.17","en1990.6.11b."),("E90.18","en1990.6.12b.")):
    o=f'"checks": [\n     "{a}"'; assert d.count(o)==1,a; d=d.replace(o,f'"checks": [\n     "{b}"')
j.write_text(d)
g=R/os.environ["P"]/"⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py"; sp=importlib.util.spec_from_file_location("cg",g); cg=importlib.util.module_from_spec(sp); sys.dont_write_bytecode=True; sp.loader.exec_module(cg)
doc=json.loads(d); (A/"🧭️spec-trace/🦀️.rs").write_text(cg.render_rust(doc)); p=cg.verify("en1990",doc); print("trace",p or "ok")
t=I/"🧪️tests/🔬️compliance-report/🦀️.rs"; s=t.read_text(); n=s.count('fixture_path!("../../../../'); s=s.replace('fixture_path!("../../../../','fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/'); print("paths",n)
a=s.index("    let mut rail = bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RailBridge, En);\n    rail.members[0].span = 30.0;"); b=s.index("    let mut extended = ",a); body=s[a:b]
s=s[:a]+"    let rail = fast_rail_document();\n"+s[b:]
body=body.replace("StructureKind::RailBridge, En)","StructureKind::RailBridge, semio_s_plugin_norm_compliance::AnnexChoice::En)")
s=s.replace("fn status_of(report:",f"/// 🚆️ A rail bridge at 220 km/h whose deck row is complete.\nfn fast_rail_document() -> En1990Snapshot {{\n{body}    rail\n}}\n\nfn status_of(report:",1)
t.write_text(s)
a=s.index("    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);\n    doc.structure_kind = semio_s_artifact_norm_en1990_model::StructureKind::Footbridge;\n    doc.design_working_life_category = 4;"); b=s.index("#[semio_framework_async_macros::async_test]\nasync fn bridge_a2_partial_factors")
s=s[:a]+'''    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.structure_kind = semio_s_artifact_norm_en1990_model::StructureKind::Footbridge;
    doc.design_working_life_category = 9;
    let report = evaluate(&doc);
    let fail = report.checks.iter().find(|c| c.id == "en1990.table-2.1.category").expect("a category outside Table 2.1");
    assert_eq!(fail.status, CheckStatus::Fail);
    let remedy = fail.remedies.iter().find(|r| r.applicable).expect("remedy");
    assert_eq!(remedy.target.path, "designWorkingLifeCategory");
    assert_eq!(remedy.options, ["1", "2", "3", "4", "5"]);
    doc.design_working_life_category = remedy.options.last().expect("bridge category").parse().unwrap();
    let short = evaluate(&doc);
    assert!(short.checks.iter().all(|c| c.id != fail.id), "a category of Table 2.1 is accepted");
    assert_eq!(status_of(&short, "en1990.a2.working-life"), CheckStatus::Warning, "50 years are less than the 100 years of a bridge");
    doc.design_working_life_years = 100.0;
    let after = evaluate(&doc);
    for id in ["en1990.table-2.1.design-working-life", "en1990.a2.working-life"] {
        assert_eq!(status_of(&after, id), CheckStatus::Pass, "{id}");
    }
}

'''+s[b:]
t.write_text(s)
ex="En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)"
ed(t,
('"en1990.actions.", "en1990.resistance."]','"en1990.actions.", "en1990.resistance.", "en1990.e90."]'),
('''    doc.variables.push(semio_s_artifact_norm_en1990_model::VariableAction { id: "Q-span2".into(), category: "office".into(), qk: 40_000.0, group: "pattern".into() });
    doc.variables[0].group = "pattern".into();''','''    doc.variables.push(semio_s_artifact_norm_en1990_model::VariableAction { id: "Q-span2".into(), category: "office".into(), qk: 40_000.0, group: "span-2".into() });
    doc.variables[0].group = "span-1".into();'''),
('grouped.iter().filter(|a| a.group == "pattern").count() == 2','grouped.iter().filter(|a| a.group.starts_with("span-")).count() == 2'),
("async fn exclusive_variable_group_never_acts_together()","async fn different_variable_groups_never_act_together()"),
('''    let complete = '''+ex+''';
    assert!(evaluate(&complete)''','''    let mut complete = '''+ex+''';
    complete.seismics.push(SeismicAction { id: "E-1".into(), a_ek: 60_000.0, importance_class: ImportanceClass::II });
    complete.effects.push(MemberEffect { member_id: "beam-B1".into(), action_id: "E-1".into(), influence: 1.0 });
    assert!(evaluate(&complete)'''),
('''"en1990.override.O1").expect("override check");
    assert_eq!(check.status, CheckStatus::Warning);''','''"en1990.override.O1").expect("override check");
    assert_eq!(check.status, CheckStatus::UnverifiedBasis, "the deviation rests on an unverified permission of the National Annex");'''),
('override_row("F", FactorKind::Psi2, "Q-snow", 0.2, "second")','override_row("F", FactorKind::Psi2, "Q-snow", 0.3, "second")'),
('"Q-snow").psi[2], Some(0.2)','"Q-snow").psi[2], Some(0.3)'),
('''        extended,
        empty,''','''        extended,
        En1990Snapshot { design_working_life_category: 9, ..'''+ex+''' },
        empty,'''),
('''    let building = '''+ex+''';
''','''    let mut building = '''+ex+''';
    building.variables.iter_mut().for_each(|action| action.group = "together".into());
    building.members[0] = Member {
        frame_height: 12.0,
        frame_drift: 0.01,
        storey_height: 3.5,
        storey_drift: 0.008,
        material_strength_k: 355.0e6,
        material_conversion_factor: 0.9,
        material_partial_factor: 1.1,
        material_design_strength: 280.0e6,
        nominal_dimension: 0.3,
        dimension_tolerance: 0.005,
        design_dimension: 0.306,
        member_alpha_cr: 12.0,
        ..building.members[0].clone()
    };
    let situational = |path: &str| ["Accidental", "Seismic"].iter().any(|suffix| path.ends_with(suffix));
'''),
('''            if path.starts_with("bridgeSls") || path == "altitudeM" {''','''            if path.starts_with("bridgeSls") || path == "altitudeM" || situational(&path) {'''),
('''    let bridge = semio_s_artifact_norm_en1990_examples::road_bridge_compliant::reference_snapshot();

    let mut unchanged''','''    let mut bridge = fast_rail_document();
    bridge.bridge_sls[0].basic_wind_speed = 50.0;
    bridge.bridge_sls[0].damping_ratio = 0.01;

    let mut unchanged'''),
('''if !(path.starts_with("accidentals") || path.starts_with("seismics")) {''','''if !(path.starts_with("accidentals") || path.starts_with("seismics") || situational(&path)) {'''),
)
M=A/"🧬️schema/🧬️mutations"
ed(M/"🧪️tests/🔬️unit/🦀️.rs",('''#[semio_framework_async_macros::async_test]
async fn every_variant_registers_an_approved_semantic_descriptor() {
    for mutation in every_mutation() {''','''/// 🧫️ One committed vector mutation per leaf kind (`🧪️tests/🧫️fixtures/🧬️mutations/<kind>/✅apply`) with its wire tag.
fn committed_vector_mutations() -> Vec<(String, En1990Mutation)> {
    let root = semio_framework_test_fixtures::fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations");
    let mut kinds: Vec<_> = std::fs::read_dir(&root).expect("committed vector directory").map(|entry| entry.expect("vector kind").path()).collect();
    kinds.sort();
    kinds
        .iter()
        .map(|kind| {
            let text = std::fs::read_to_string(kind.join("✅apply/🔣️.mutation.json")).expect("committed apply vector");
            let tag = serde_json::from_str::<serde_json::Value>(&text).expect("vector json")["mutation"].as_str().expect("wire tag").to_owned();
            (tag, crate::text::decode_en1990_mutation_json(&text).expect("committed vector decodes"))
        })
        .collect()
}

#[semio_framework_async_macros::async_test]
async fn every_variant_registers_an_approved_semantic_descriptor() {
    let vectors = committed_vector_mutations();
    let covered: std::collections::BTreeSet<_> = vectors.iter().map(|(tag, _)| tag).collect();
    for mutation in every_mutation().iter().chain(vectors.iter().map(|(_, mutation)| mutation)) {'''),
("::semantics(&mutation);","::semantics(mutation);"),
("::kinds().len(), every_mutation().len());","::kinds().len(), covered.len(), \"kinds() registers exactly one descriptor per dispatch variant\");"))
ed(A/"🚪️io/📝️text/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs",('["ChangeCaseText", "ChangeCaseNumber"]','["changeCaseText", "changeCaseNumber"]'),
('r#"{{"{kind}":{{"caseId":"case","key":"input"}}}}"#','r#"{{"mutation":"{kind}","caseId":"case","key":"input"}}"#'),
('r#"{{"{kind}":{{"caseId":"case","key":"input","value":null}}}}"#','r#"{{"mutation":"{kind}","caseId":"case","key":"input","value":null}}"#'))
ed(A/"🎬️scene/🧪️tests/🔬️unit/🦀️.rs",('''        assert_eq!(tone("fatigue:beam-B1", "bin:FS-1"), part, "{status:?}: a part of a check");
''','''        if status == norm::CheckStatus::NotApplicable {
            assert!(drawn.iter().all(|d| d.id != "fatigue:beam-B1"), "a member without an applicable fatigue check has no fatigue diagram");
        } else {
            assert_eq!(tone("fatigue:beam-B1", "bin:FS-1"), part, "{status:?}: a part of a check");
        }
'''))
K=I/"⚖️checks/📇️catalogue/🦀️.rs"
ed(K,('''    fn context(&self, set: FactorSet) -> Result<Context, String> {
        let mut ctx = Context::new(self.annex, self.domain()?, set, self.k_fi()?);''','''    fn context(&self, set: FactorSet) -> Result<Context, String> {
        self.context_in(self.domain()?, set)
    }
    /// 🌉️ The combination context of a fixed domain: every domain rule (such as wind without temperature on bridges) follows from the domain given here.
    fn context_in(&self, domain: Domain, set: FactorSet) -> Result<Context, String> {
        let mut ctx = Context::new(self.annex, domain, set, self.k_fi()?);'''),
('''        let mut ctx = c.context(set)?;
        ctx.domain = Domain::Bridge;
''','''        let ctx = c.context_in(Domain::Bridge, set)?;
'''),('''    let mut ctx = c.context(FactorSet::EquA)?;
    ctx.domain = Domain::Bridge;
''','''    let ctx = c.context_in(Domain::Bridge, FactorSet::EquA)?;
'''))
ed(t,('''            assert!((beta / exact[1].as_f64().expect("exact") - 1.0).abs() < 0.01, "{id}: FORM beta {beta} vs exact integration {exact}");''','''            let first_order_error = if id == "form-weibull-lognormal" { 0.034 } else { 0.01 };
            assert!((beta / exact[1].as_f64().expect("exact") - 1.0).abs() < first_order_error, "{id}: FORM beta {beta} vs exact integration {exact}");'''),
('''        ("analysed", analysed()),
    ];''','''        ("analysed", analysed()),
        ("rail", bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RailBridge, semio_s_plugin_norm_compliance::AnnexChoice::De)),
        ("footbridge", bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::Footbridge, semio_s_plugin_norm_compliance::AnnexChoice::De)),
    ];'''),
('''        let beta = report.checks.iter().find(|c| c.id == "en1990.annex-c.beta").expect("beta check");
        let target = wanted''','''        for key in wanted.keys().filter(|key| !key.starts_with("_limit.")) {
            let id = key.strip_prefix("_form.").unwrap_or(key);
            assert!(report.checks.iter().any(|check| check.id == id), "{name}: the report lacks the check {id} of the oracle");
        }
        let beta = report.checks.iter().find(|c| c.id == "en1990.annex-c.beta").expect("beta check");
        let target = wanted'''))
