import re,sys,json
exec(open(sys.argv[0].replace('limits3.py','limits.py'),encoding='utf-8').read().split('# formulas')[0])
# FRP shear rests on the same base resistance
p=I+'🏚️assessment-checks/🧵️frp-shear.rs'; t=rd(p)
a='        let check = if let Some((result, base, contribution)) = evaluated {\n            check.'; assert t.count(a)==1
t=t.replace(a,'        let check = if let Some((result, base, contribution)) = evaluated {\n            let judged = check.')
i=t.index('            let judged = check.'); j=t.index('\n        } else {',i); body=t[i:j]; assert '\n' not in body,body
t=t[:i]+body+''';
            let holds = assessment.shear_force_demand_n.abs() <= result.resistance_n;
            match semio_s_plugin_norm_compliance::record_ndp_reads(|| part_details::chord_capacity(annex, assessment)).0.beyond_model().filter(|_| holds) {
                Some(reason) => outside_model(judged, reason),
                None => judged,
            }'''+t[j:]
wr(p,t)
# document of the rules patch
p=S+'🧪️tests/🧫️fixtures/🚦️check-outcome/seismic-declared-methods/🔣️.json'; t=rd(p)
if 'displacementLimitSource' not in t:
    t,n=re.subn(r'(\n *)"displacementLimit": ([0-9.eE-]+)\n',r'\1"displacementLimit": \2,\1"displacementLimitSource": "Structural calculation, section 4"\n',t); assert n==1; json.loads(t); wr(p,t)
# outcome rows
F=S+'🧪️tests/🚦️check-outcome-en1998-1/🥒️.feature'; L=rd(F).split('\n')
def row(i,**kw):
    k=[n for n,l in enumerate(L) if l.strip().startswith('| '+i+' |')]; assert len(k)==1,(i,k)
    if kw.get('drop'): del L[k[0]]; return
    c=[x.strip() for x in L[k[0]].split('|')][1:-1]; c[0]=kw.get('id',c[0]); c[2]=kw.get('check',c[2]); c[3]=kw.get('status',c[3]); c[4]=kw.get('u',c[4]); c[5]=kw.get('tol',c[5])
    L[k[0]]='      | '+' | '.join(c)+' |'
for i in('pass-42','pass-v30-1','pass-v30-15','fail-v30-19'): row(i,drop=True)
for i in('pass-12','pass-38','pass-85'): row(i,status='unverifiedBasis')
for n,i in enumerate(('pass-18','pass-36','fail-43','fail-50','pass-89','pass-v30-30','pass-v30-37','fail-v30-48'),1): row(i,id=f'info-{n:02}',status='info',u='0',tol='1e-6')
row('fail-51',id='integrity-01',check='en1998.integrity.steelClass.buildings[id=bldg-office].members[id=col-c1].steelSectionClass',u='1')
row('fail-v30-6',id='integrity-02',check='en1998.integrity.plan.buildings[id=bldg-office].planWidthM',u='1',tol='1e-6')
row('fail-v30-88',id='model-01',status='unverifiedBasis',u='0',tol='1e-6'); row('pass-v30-91',id='model-02',status='unverifiedBasis',u='0',tol='1e-6')
k=next(n for n,l in enumerate(L) if '| open-07 |' in l); L.insert(k+1,'      | open-08 | shared://🚦️check-outcome/seismic-open-inputs/🔣️.json | en1998.5.tb-1.displacement | unverifiedBasis | 0 | 1e-6 |')
t='\n'.join(L); ids=re.findall(r'^      \| ([\w-]+) \|',t,re.M); assert len(ids)==len(set(ids)),[i for i in ids if ids.count(i)>1]; wr(F,t)
# Rust tests
ed(S+'🧬️schema/🧪️tests/🏗️structures/🦀️.rs',('''async fn plan_dimensions_status_follows_the_data_and_elevation_regularity_needs_no_plan() {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    assert_eq!(find(&inferences::evaluate(&snap), ".planDims").status, CheckStatus::Pass);
    snap.buildings[0].plan_width_m = 0.0;
    let report = inferences::evaluate(&snap);
    assert_eq!(find(&report, ".planDims").status, CheckStatus::Fail);
    assert!(!find(&report, ".planDims").remedies.is_empty());
''','''async fn an_implausible_plan_side_is_an_input_error_and_elevation_regularity_needs_no_plan() {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    let id = format!("en1998.integrity.plan.buildings[id={}].planWidthM", snap.buildings[0].id);
    assert!(inferences::evaluate(&snap).checks.iter().all(|c| !c.id.starts_with("en1998.integrity.plan.")));
    snap.buildings[0].plan_width_m = 0.005;
    let report = inferences::evaluate(&snap);
    assert_eq!(find(&report, &id).status, CheckStatus::Fail);
    assert!(!find(&report, &id).remedies.is_empty());
    snap.buildings[0].plan_width_m = 0.0;
    let report = inferences::evaluate(&snap);
    assert!(report.checks.iter().all(|c| c.id != id), "a missing side is no implausible side");
    assert!(!matches!(find(&report, ".plan.slenderness").status, CheckStatus::Pass | CheckStatus::Info));
'''))
C=S+'🧬️schema/🧪️tests/⚖️compliance/🦀️.rs'
ed(C,('assert_eq!(status_of(&fine, ".plan.slenderness"), CheckStatus::Pass);','assert_eq!(status_of(&fine, ".plan.slenderness"), CheckStatus::UnverifiedBasis, "the slenderness limit is an unverified registry value");'),
('''    assert!(crushed.section_response(&k).is_none());
}
''','''    assert!(crushed.section_response(&k).is_none());
    assert!(part_3::beyond_linear_section(&crushed, &k) && !part_3::beyond_linear_section(&strong, &k) && !part_3::beyond_linear_section(&member, &k));
}
'''),
('''    assert_eq!(find(&failing, "tb-1.displacement").status, CheckStatus::Fail);
''','''    assert_eq!(find(&failing, "tb-1.displacement").status, CheckStatus::Fail);
    assert_eq!(find(&report, "tb-1.displacement").status, CheckStatus::Pass);
    assert!(find(&report, "tb-1.displacement").explanation.en.contains(doc.tie_beams[0].displacement_limit_source.as_str()));
    let mut unsourced = tie_slope_document("seismic-tie-slope-fail");
    unsourced.tie_beams[0].displacement_limit_source = " ".into();
    names_missing(&inferences::evaluate(&unsourced), "tb-1.displacement", CheckStatus::UnverifiedBasis, &["displacementLimitSource"]);
'''),
('''/// 🕳️ The check `suffix` has `status` and,''','''/// 🧭️ Outside the range of its model a check gets no verdict, and no check that rests on the same model passes.
#[semio_framework_async_macros::async_test]
async fn a_check_outside_its_calculation_model_stays_open_with_every_passing_check_that_rests_on_it() {
    let open = |report: &CheckReport, suffix: &str| {
        let check = find(report, suffix);
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{suffix}");
        assert!(check.explanation.en.contains("Outside the range of the calculation model") && check.explanation.de.contains("Außerhalb des Gültigkeitsbereichs des Rechenmodells"), "{suffix}: {}", check.explanation.en);
    };
    let mut document = tie_slope_document("geotechnics-fail");
    let report = inferences::evaluate(&document);
    open(&report, "fd-1.pile.length");
    open(&report, "fd-1.pile.moment");
    let pile = document.foundations.iter_mut().find(|f| f.id == "fd-1").expect("fd-1");
    pile.pile_moment_rd_nm = 1.0;
    assert_eq!(find(&inferences::evaluate(&document), "fd-1.pile.moment").status, CheckStatus::Fail, "a failure stays a failure");
    let mut crushed = sectioned_assessment();
    crushed.assessments[0].shear_force_demand_n = 1.0;
    assert_eq!(find(&inferences::evaluate(&crushed), ".chordRotation.linearity").status, CheckStatus::Info, "the fibre section replaces the linear one");
    (crushed.assessments[0].axial_force_n, crushed.assessments[0].limit_state) = (1.0e9, semio_s_artifact_norm_en1998_model::LimitState::Dl);
    let report = inferences::evaluate(&crushed);
    for suffix in [".chordRotation.linearity", ".chordRotation", ".cyclicShear"] {
        open(&report, suffix);
    }
}

/// ℹ️ Quantities without a known limit are shown for information, and the limits that no one has read in the standard are registry rows marked unverified.
#[test]
fn quantities_without_a_limit_are_information_and_the_unread_limits_are_unverified_registry_rows() {
    let report = inferences::evaluate(&tie_slope_document("families-pass"));
    for suffix in ["br-1.periodRatio", "fd-1.radiationDamping"] {
        assert_eq!(find(&report, suffix).status, CheckStatus::Info, "{suffix}");
    }
    let detail = inferences::evaluate(&tie_slope_document("seismic-detail-fail"));
    for suffix in ["bldg-office.t1Given", "beam-b1.rc.omegaWdBeam"] {
        assert_eq!(find(&detail, suffix).status, CheckStatus::Info, "{suffix}");
    }
    assert_eq!(find(&detail, "en1998.integrity.steelClass.buildings[id=bldg-office].members[id=col-c1].steelSectionClass").status, CheckStatus::Fail);
    for id in ["ndp.en1998.en1.plan.slenderness-max", "ndp.en1998.en1.elevation.setback-max", "ndp.en1998.en1.elevation.soft-storey-share", "ndp.en1998.en1.elevation.mass-ratio-max", "ndp.en1998.en1.p-delta.theta-max", "ndp.en1998.en1.rc.beam.compression-steel-share", "ndp.en1998.en5.slope.min-safety-factor"] {
        assert_ne!(semio_s_plugin_norm_compliance::ndp(id).unwrap_or_else(|| panic!("registry row {id} missing")).status, semio_s_plugin_norm_compliance::NdpStatus::Verified, "{id}");
    }
}

/// 🕳️ The check `suffix` has `status` and,'''))
ed(S+'🔮️oracles/🚦️check-outcome/🐍️.py',('`rc.rho`, `rc.omegaWdBeam`, `rc.noSteelClass`, `steel.class`.','`rc.rho`, `steel.class`, and the input errors `integrity.plan` and `integrity.steelClass`; `t1Given` and `rc.omegaWdBeam` are information without a limit.'))
ed(S+'../../../../README.md',('Torsion bound delta at most 1.6 (own bound, no clause); given T1 at most 1.5 x C_t estimate and k_f/k_s of at least 1.5; the NA.4 table','Plan slenderness 4, set-back 0.20, soft storey 0.70 and mass ratio 1.5 (the last two are own assumptions), P-delta 0.2, compression steel share 0.5 and slope safety factor 1.0: registry rows that can fail a check but never show it as passed without the unverified basis; the NA.4 table'))
