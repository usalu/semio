"""Turns the EN 1998 torsion row into information without a limit in a patched subset folder (argument 1)."""
import json,re,sys
R=sys.argv[1].rstrip('/')+'/'
def edit(f,*pairs):
    t=open(R+f,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1,(f,t.count(a),a[:110]); t=t.replace(a,b)
    open(R+f,'w',encoding='utf-8').write(t)
def cut(f,a,z,new):
    t=open(R+f,encoding='utf-8').read(); assert t.count(a)==1,(f,t.count(a),a[:90]); i=t.index(a); j=t.index(z,i); open(R+f,'w',encoding='utf-8').write(t[:i]+new+t[j:])
F='🧬️schema/📐️formulas/🦀️.rs'
cut(F,'    /// 🌀 Upper bound of δ','    /// 📏 Damage limitation utilisation','')
C='🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🏬️storey-forces-and-drift/🦀️.rs'
t=open(R+C,encoding='utf-8').read(); i=t.index('    let symmetric = torsion.is_some_and'); j=t.index('    let (delta_torsion, delta_planar)',i)
t=t[:i]+'''    let symmetric = torsion.is_some_and(|t| t.symmetric);
    if let Some(torsion) = torsion {
        let (e0, l_e, x, worst_storey) = (torsion.offset_m, torsion.l_e_m, torsion.x_m(), torsion.worst_storey);
        let (single, planar) = (torsion.delta_with(part_1::TORSION_FACTOR), torsion.delta_with(part_1::TORSION_FACTOR_PLANAR));
        let place = if worst_storey.is_empty() { String::new() } else { format!(" ({worst_storey})") };
        let (basis_en, basis_de) = if torsion.symmetric {
            (format!("δ={single:.3} with the factor 0.6 (used), δ={planar:.3} with 1.2. {}", SYMMETRIC_BASIS.0), format!("δ={single:.3} mit dem Faktor 0.6 (verwendet), δ={planar:.3} mit 1.2. {}", SYMMETRIC_BASIS.1))
        } else {
            (
                format!("δ={planar:.3} with the factor 1.2 of 4.3.3.2.4(2) (used), because the centres of mass and stiffness are apart; δ={single:.3} with 0.6."),
                format!("δ={planar:.3} mit dem Faktor 1.2 nach 4.3.3.2.4(2) (verwendet), weil Massen- und Steifigkeitsmittelpunkt auseinanderliegen; δ={single:.3} mit 0.6."),
            )
        };
        report.push(
            CheckResult::assess(
                format!("en1998.1.{bid}.{}.torsion", system.id),
                "DIN EN 1998-1",
                ClauseId::new("EN 1998-1", "1", "4.3.3.2.4"),
                SubjectRef::new(bid, format!("{bpath}.accidentalEccentricityRatio"), blabel.clone()),
                lc("Accidental torsion factor δ (information)", "Faktor δ der zufälligen Torsion (Angabe)"),
            )
            .informative(q_dim(torsion.delta()))
            .annex(annex)
            .explanation(lc(
                &format!("L_e={l_e:.1} m, e0(max over storeys)={e0:.3} m{place}, x=L_e/2+e0={x:.3} m; {basis_en} δ multiplies the storey shears V_i, which are checked in the storeyForces rows, and the drawn storey forces."),
                &format!("L_e={l_e:.1} m, e0 (Maximum über Geschosse)={e0:.3} m{place}, x=L_e/2+e0={x:.3} m; {basis_de} δ vergrössert die Geschossquerkräfte V_i, die in den Zeilen storeyForces nachgewiesen werden, und die gezeichneten Geschosskräfte."),
            ))
            .ndps(&centre_ndps)
            .build(),
        );
    }
'''+t[j:]
open(R+C,'w',encoding='utf-8').write(t)
edit(C,('''            ));
        }
        sc = sc.field("storey-shear"''','''            ));
        } else if !building.plan_regular && semio_s_plugin_norm_compliance::within_limit(v_i / v_rd.max(1e-9)) {
            sc = sc.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
        }
        if !building.plan_regular {
            sc = sc.explanation(lc(
                &format!("Fi={fi:.0} N, Vi={v_i:.0} N with δ={delta_torsion:.3}, VRd,i={v_rd:.0} N. The plan is irregular, so EN 1998-1 4.2.3.1 asks for a spatial model; these forces come from planar models and hold no torsional effects of a spatial one."),
                &format!("Fi={fi:.0} N, Vi={v_i:.0} N mit δ={delta_torsion:.3}, V_Rd,i={v_rd:.0} N. Der Grundriss ist unregelmässig, EN 1998-1 4.2.3.1 verlangt daher ein räumliches Modell; diese Kräfte stammen aus ebenen Modellen und enthalten keine Torsionswirkungen eines räumlichen."),
            ));
        }
        sc = sc.field("storey-shear"'''))
B='🧬️schema/🕳️inputs/📏️bounds/🦀️.rs'
edit(B,('use semio_s_artifact_norm_en1998_model::En1998Snapshot;\n','use super::super::wall_plan;\nuse semio_s_artifact_norm_en1998_model::En1998Snapshot;\n'))
t=open(R+B,encoding='utf-8').read().rstrip('\n')+'''

/// 🎯️ One failing check per storey and direction whose centres of mass and stiffness lie more than half the plan side apart: the edge element would then lie farther from the centre of mass than the plan is long (x > L_e).
pub fn centres_beyond_plan(document: &En1998Snapshot, annex: AnnexChoice) -> Vec<CheckResult> {
    let mut out = Vec::new();
    for building in document.buildings.iter().filter(|b| b.plan_width_m > 0.0 && b.plan_length_m > 0.0) {
        for storey in &building.storeys {
            let (cs_x, cs_y, _) = wall_plan::stiffness_centre_of(&building.members, storey);
            for (field, side, offset) in [("centreOfMassXM", building.plan_width_m, (storey.centre_of_mass_x_m - cs_x).abs()), ("centreOfMassYM", building.plan_length_m, (storey.centre_of_mass_y_m - cs_y).abs())] {
                if offset <= 0.5 * side * (1.0 + 1e-9) {
                    continue;
                }
                let path = format!("buildings[id={}].storeys[id={}].{field}", building.id, storey.id);
                let subject = SubjectRef::new(&building.id, &path, LocalizedCopy::new("Centre of mass", "Massenmittelpunkt"));
                out.push(
                    CheckResult::assess(format!("en1998.integrity.centre.{path}"), "EN 1998 integrity", ClauseId::new("EN 1998", "§2", "centre"), subject.clone(), LocalizedCopy::new("Centres of mass and stiffness within the plan", "Massen- und Steifigkeitsmittelpunkt innerhalb des Grundrisses"))
                        .annex(annex)
                        .evidence_only(CheckStatus::Fail)
                        .explanation(LocalizedCopy::new(
                            format!("The centres of mass and stiffness are {offset:.3} m apart, more than half the plan side of {side:.3} m."),
                            format!("Massen- und Steifigkeitsmittelpunkt liegen {offset:.3} m auseinander, mehr als die halbe Grundrissseite von {side:.3} m."),
                        ))
                        .remedy(Remedy::advisory(subject, LocalizedCopy::new("Correct the centre of mass, the centre of stiffness or the plan dimensions.", "Massenmittelpunkt, Steifigkeitsmittelpunkt oder Grundrissabmessungen berichtigen.")))
                        .build(),
                );
            }
        }
    }
    out
}
'''
open(R+B,'w',encoding='utf-8').write(t)
edit('🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs',('bounds::out_of_bounds(document, annex).into_iter().for_each(|check| report.push(check));\n','bounds::out_of_bounds(document, annex).into_iter().for_each(|check| report.push(check));\n    semio_s_artifact_norm_en1998_schema::inputs::bounds::centres_beyond_plan(document, annex).into_iter().for_each(|check| report.push(check));\n'))

O='🔮️oracles/🚦️check-outcome/🐍️.py'
t=open(R+O,encoding='utf-8').read(); i=t.index('                delta, bounded = '); j=t.index('            limit_class = b.get("driftLimitClass"',i)
t=t[:i]+'''                delta = 1 + (0.6 if symmetric else 1.2) * edge
                rows.append({"id": f"en1998.1.{bid}.{sid}.torsion", "utilization": 0.0, "status": "info", "value": delta})
'''+t[j:]
open(R+O,'w',encoding='utf-8').write(t)
edit(O,('rows[-1] = basis_of_delta(rows[-1], symmetric)','rows[-1] = basis_of_delta(rows[-1], symmetric or not b["planRegular"])'),
 ('def basis_of_delta(row, symmetric):','def basis_of_delta(row, doubtful):'),(' if symmetric and row["status"]',' if doubtful and row["status"]'),
 ('is not confirmed, so a passing row','is not confirmed, and an irregular plan needs a spatial model (4.2.3.1), so a passing row'),
 ('def load_categories(doc):','''def centres_beyond_plan(doc):
    """🎯️ One failing row per storey and direction whose centres of mass and stiffness are more than half the plan side apart, so that the edge lies farther from the centre of mass than the plan is long."""
    sides = lambda b: (("X", b["planWidthM"]), ("Y", b["planLengthM"])) if min(b["planWidthM"], b["planLengthM"]) > 0 else ()
    return [{"id": f"en1998.integrity.centre.buildings[id={b['id']}].storeys[id={st['id']}].centreOfMass{axis}M", "utilization": 1.0, "status": "fail"}
            for b in doc.get("buildings", []) for st in b["storeys"] for axis, side in sides(b) if 2 * abs(st[f"centreOfMass{axis}M"] - st[f"centreOfStiffness{axis}M"]) > side * (1 + 1e-9)]


def load_categories(doc):'''))
t=open(R+O,encoding='utf-8').read(); uses=[m.start() for m in re.finditer(r'(?<!def )load_categories\(doc\)',t)]; print('load_categories used',len(uses)); 
t=re.sub(r'(?<!def )load_categories\(doc\)','load_categories(doc) + centres_beyond_plan(doc)',t); open(R+O,'w',encoding='utf-8').write(t)
edit('🔮️oracles/🕳️missing-inputs/🐍️.py',('            out(f"{key}.{s[\'id\']}.torsion", covered(b["accidentalEccentricityRatio"]))\n',''))

A='🧬️schema/🧪️tests/⚖️compliance/🦀️.rs'
edit(A,('"sys-x.torsion").status, CheckStatus::Fail);','"sys-x.torsion").status, CheckStatus::Info);'),
 ('    assert_eq!(row_of(false, true, AnalysisMethodChoice::Derived, StructuralModel::Spatial, "sys-x.torsion").status, CheckStatus::UnverifiedBasis);\n','''    for model in [StructuralModel::Unstated, StructuralModel::Spatial] {
        let shear = row_of(false, true, AnalysisMethodChoice::Derived, model, "sys-x.storeyForces.s1");
        assert_eq!(shear.status, CheckStatus::UnverifiedBasis, "{}", shear.explanation.en);
        assert!(shear.explanation.en.contains("4.2.3.1") && shear.explanation.de.contains("räumliches Modell"), "{}", shear.explanation.en);
    }
'''),
 ('        || bad.checks.iter().any(|c| c.id.contains(".torsion") && c.status == CheckStatus::Fail)\n',''),
 ('        assert!((find(&report, id).computed.value - 1.3).abs() < 1e-12, "δ at the edge of a symmetric plan is 1 + 0.6·0.5, without e_ai");\n','''        let row = find(&report, id);
        assert!((row.computed.value - 1.3).abs() < 1e-12, "δ at the edge of a symmetric plan is 1 + 0.6·0.5, without e_ai");
        assert_eq!((row.status, row.utilization, row.limit.value, row.rated_utilisation()), (CheckStatus::Info, 0.0, 0.0, None), "δ is shown, not checked");
        assert!(row.explanation.en.contains("storeyForces") && row.explanation.de.contains("storeyForces"), "{}", row.explanation.en);
'''),
 ('filter(|check| check.id.ends_with(".torsion") || check.id.contains(".storeyForces."))','filter(|check| check.id.contains(".storeyForces."))'),
 ('        ("en1998.1.bldg-masonry-house.sys-x.torsion", "accidentalEccentricityRatio"),\n',''),
 ('#[semio_framework_async_macros::async_test]\nasync fn review_regressions_match_the_python_oracle() {','''#[semio_framework_async_macros::async_test]
async fn centres_farther_apart_than_half_the_plan_are_an_input_error() {
    let mut snap = En1998Snapshot::compliant_de_office();
    let (width, building, storey) = (snap.buildings[0].plan_width_m, snap.buildings[0].id.clone(), snap.buildings[0].storeys[0].id.clone());
    let id = format!("en1998.integrity.centre.buildings[id={building}].storeys[id={storey}].centreOfMassXM");
    for (share, reported) in [(0.0, false), (0.5, false), (0.51, true), (-0.51, true)] {
        let row = &mut snap.buildings[0].storeys[0];
        row.centre_of_stiffness_x_m = row.centre_of_mass_x_m + share * width;
        let report = inferences::evaluate(&snap);
        let found: Vec<_> = report.checks.iter().filter(|c| c.id.starts_with("en1998.integrity.centre.")).collect();
        assert_eq!(found.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), if reported { vec![id.as_str()] } else { vec![] }, "{share}");
        assert!(found.iter().all(|c| c.status == CheckStatus::Fail && !c.remedies.is_empty()));
    }
}

#[semio_framework_async_macros::async_test]
async fn review_regressions_match_the_python_oracle() {'''))
edit('🧬️schema/🧪️tests/🏗️structures/🦀️.rs',('(1.0 + 2.0 * (delta - 1.0)) / torsion_centred','delta / torsion_centred'))

# expected rows, from the rule: information has no utilisation; the offset of 33 m exceeds half of 24 m; an irregular plan with a planar model is excluded by 4.2.3.1
P='🧪️tests/🚦️check-outcome-en1998-1/🥒️.feature'; t=open(R+P,encoding='utf-8').read()
t,n=re.subn(r'(\| en1998\.1\.\S+\.torsion \| )\w+ \| \S+ \|',r'\1info | 0 |',t); print('torsion rows',n)
line=next(l for l in t.split('\n') if '| fail-47 |' in l); document=json.load(open(R+'🧪️tests/🧫️fixtures/🚦️check-outcome/seismic-detail-fail/🔣️.json'))
new=[]
for b in document['buildings']:
    for st in b['storeys']:
        for axis,side in (('X',b['planWidthM']),('Y',b['planLengthM'])):
            if min(b['planWidthM'],b['planLengthM'])>0 and abs(st[f'centreOfMass{axis}M']-st[f'centreOfStiffness{axis}M'])>side/2: new.append(re.sub(r'\| fail-47 \| (\S+) \| \S+ \|',lambda m:f"| centre-0{len(new)+1} | {m[1]} | en1998.integrity.centre.buildings[id={b['id']}].storeys[id={st['id']}].centreOfMass{axis}M |",line).replace('| info | 0 |','| fail | 1 |'))
print('\n'.join(new)); t=t.replace(line,'\n'.join([line,*new])); open(R+P,'w',encoding='utf-8').write(t)
edit('../../../../README.md',(' (simplified procedure only if the plan is regular)',' (shown as information, the storey shears are checked; an irregular plan leaves them open)'))
