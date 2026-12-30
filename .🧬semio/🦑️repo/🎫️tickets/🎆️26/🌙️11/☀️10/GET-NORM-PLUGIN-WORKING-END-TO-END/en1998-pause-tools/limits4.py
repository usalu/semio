import re,sys,json,os,subprocess
exec(open(sys.argv[0].replace('limits4.py','limits.py'),encoding='utf-8').read().split('# formulas')[0])
def swap(p,*pairs):
    t=rd(p)
    for a,b in pairs:
        assert t.count(a)==1,(p,t.count(a),a[:90]); t=t.replace(a,b)
    wr(p,t)
swap(S+'🧬️schema/📐️formulas/🛢️tank-shell/🦀️.rs',('''    /// 🫧️ Takes the minimum interior pressure''','''    /// 📏️ The smallest wall thickness, from the given one upwards, whose section satisfies `holds`; none when no thickness below the radius does. Both limits grow with the thickness.
    pub fn least_thickness(radius: f64, thickness: f64, modulus: f64, yield_stress: f64, holds: impl Fn(&Self) -> bool) -> Option<f64> {
        if !(thickness > 0.0 && thickness < radius) {
            return None;
        }
        let passes = |value: f64| Self::new(radius, value, modulus, yield_stress).is_some_and(|shell| holds(&shell));
        let thickest = radius * 0.999;
        let (mut low, mut high) = (thickness, thickness);
        while !passes(high) {
            if high >= thickest {
                return None;
            }
            (low, high) = (high, (2.0 * high).min(thickest));
        }
        for _ in 0..50 {
            let middle = 0.5 * (low + high);
            if passes(middle) { high = middle } else { low = middle }
        }
        Some(high)
    }

    /// 🫧️ Takes the minimum interior pressure'''))
swap(S+'🧬️schema/🦀️.rs',('schema_formulas::{tank_shell_coverage, tank_shell_model};','schema_formulas::{tank_shell, tank_shell_coverage, tank_shell_model};'))
E_=S+'🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs'
swap(E_,('''/// 🛢️ Reports documented steel shell sections and''','''/// 📏️ Thickens one shell course until its entered stress stays within the limit of the elastic or the plastic mode.
fn thicker_course(path: &str, course: &semio_s_artifact_norm_en1998_model::En1998TankShellSection, plastic: bool) -> Remedy {
    use semio_s_artifact_norm_en1998_schema::tank_shell::Shell;
    let target = SubjectRef::new(&course.id, format!("{path}.sections[id={}].thicknessM", course.id), lc("Wall thickness", "Wanddicke"));
    let least = Shell::least_thickness(course.radius_m, course.thickness_m, course.modulus_pa, course.yield_pa, |shell| {
        if plastic { shell.plastic_limit(course.max_pressure_pa).is_some_and(|limit| course.plastic_demand_pa <= limit) } else { shell.elastic_limit(course.min_pressure_pa, &course.quality).is_some_and(|limit| course.elastic_demand_pa <= limit) }
    });
    let Some(least) = least else {
        return Remedy::advisory(target, lc(&format!("No wall thickness carries the entered stress of course {}: reduce the stress or change the tank.", course.id), &format!("Keine Wanddicke trägt die eingegebene Spannung von Schuss {}: Spannung verringern oder den Tank ändern.", course.id)));
    };
    let shown = format!("{:.1}", (least * 1.0e4).ceil() / 10.0);
    Remedy::at_least(target, q_len(course.thickness_m), q_len(least), lc(
        &format!("Thicken course {} to at least {shown} mm for the entered stress and pressures, then calculate the stress again.", course.id),
        &format!("Schuss {} für die eingegebene Spannung und die Drücke auf mindestens {} mm verdicken, danach die Spannung neu berechnen.", course.id, shown.replace('.', ",")),
    ))
}

/// 🛢️ Reports documented steel shell sections and'''),
('''        let path = id_sel("tankShellAssessments", &assessment.id);
''','''        let path = id_sel("tankShellAssessments", &assessment.id);
        let thicker_courses = |plastic: bool| {
            let mut remedies: Vec<Remedy> = evaluated.sections.iter().zip(&assessment.sections).filter(|(row, _)| unique && Verdict::Fail == if plastic { row.plastic } else { row.elastic }).map(|(_, course)| thicker_course(&path, course, plastic)).collect();
            if (2..=semio_s_plugin_norm_compliance::MAX_REMEDY_WRITES).contains(&remedies.len()) && remedies.iter().all(|remedy| remedy.applicable) {
                let peers: Vec<String> = remedies.iter().map(|remedy| remedy.target.path.clone()).collect();
                remedies.iter_mut().for_each(|remedy| remedy.options = peers.clone());
            }
            remedies
        };
'''),
('''            report.push(CheckResult::assess(format!("en1998.4.{}.shell.{}.{suffix}"''','''            let shell = CheckResult::assess(format!("en1998.4.{}.shell.{}.{suffix}"'''),
('''.status(status(gate(value))).explanation(lc(&detail, &detail_de)).build());''','''.status(status(gate(value))).explanation(lc(&detail, &detail_de));
            report.push(thicker_courses(suffix == "plastic").into_iter().fold(shell, |shell, remedy| shell.remedy(remedy)).build());'''),
('''        for row in &evaluated.sections {
            for (suffix, clause, en, de, verdict, demand, limit) in [''','''        for (row, course) in evaluated.sections.iter().zip(&assessment.sections) {
            for (suffix, clause, en, de, verdict, demand, limit) in ['''),
('''                report.push(CheckResult::assess(format!("en1998.4.{}.shell.{}.{}.{}"''','''                let mut section = CheckResult::assess(format!("en1998.4.{}.shell.{}.{}.{}"'''),
('''.status(status(gate(verdict))).explanation(lc(&detail, &detail_de)).build());''','''.status(status(gate(verdict))).explanation(lc(&detail, &detail_de));
                if gate(verdict) == Verdict::Fail {
                    section = section.remedy(thicker_course(&path, course, suffix == "plastic"));
                }
                report.push(section.build());'''))
D=S+'🧬️schema/🛢️tank/🧱️shell-coverage/🧪️tests/'
wr(D+'🐍️thickness-oracle.py','''"""📏️ Smallest wall thickness of a tank shell course by root finding (scipy) on the buckling limits written in their textbook form. Usage: 🐍️thickness-oracle.py 📏️thickness.json; `--write` renews the results.
@see EN 1998-4:2006 Annex A.10.2 and A.10.3
"""
import json
import math
import sys

from scipy.optimize import brentq

QUALITY = {"normal": 1.0, "quality": 1.5, "very-high": 2.5}


def elastic(case, t):
    r, e, fy = case["radiusM"], case["modulusPa"], case["yieldPa"]
    classical = 0.6 * e * t / r
    amplitude = 0.06 / QUALITY[case["quality"]] * math.sqrt(r / t)
    ideal = (1 - 1.24 * amplitude * (math.sqrt(1 + 2 / (1.24 * amplitude)) - 1)) * classical
    slenderness = math.sqrt(fy / ideal)
    unpressurised = fy * (1 - slenderness**2 / 4) if slenderness <= math.sqrt(2) else ideal
    relative = case["pressurePa"] * r / t / classical
    assert 0 <= relative < 5
    return classical * (0.19 + 0.81 * math.sqrt(1 - ((1 - relative / 5) * (1 - unpressurised / classical)) ** 2))


def plastic(case, t):
    r, e, fy = case["radiusM"], case["modulusPa"], case["yieldPa"]
    slenderness = r / t / 400
    hoop = case["pressurePa"] * r / (t * fy)
    if hoop > 1:
        return 0.0
    return 0.6 * e * t / r * (1 - hoop**2) * (1 - 1 / (1.12 + slenderness**1.15)) * (slenderness + fy / 250e6) / (slenderness + 1)


def least(case):
    limit = plastic if case["mode"] == "plastic" else elastic
    gap = lambda t: limit(case, t) - case["demandPa"]
    if gap(case["thicknessM"]) >= 0:
        return case["thicknessM"]
    thickest = 0.999 * case["radiusM"]
    return None if gap(thickest) < 0 else brentq(gap, case["thicknessM"], thickest, xtol=1e-15, rtol=1e-14)


path = sys.argv[1]
cases = json.load(open(path, encoding="utf-8"))
for case in cases:
    found = least(case)
    if "--write" in sys.argv:
        case["leastThicknessM"] = found
    else:
        expected = case["leastThicknessM"]
        assert (found is None) == (expected is None) and (found is None or math.isclose(found, expected, rel_tol=1e-10)), (case["id"], found, expected)
if "--write" in sys.argv:
    with open(path, "w", encoding="utf-8") as out:
        out.write("[\\n" + ",\\n".join("  " + json.dumps(case) for case in cases) + "\\n]\\n")
print(f"{len(cases)} cases")
''')
base=dict(radiusM=10.0,thicknessM=0.01,modulusPa=210e9,yieldPa=235e6)
rows=[('elastic-normal','elastic','normal',0.0,90e6),('elastic-pressure','elastic','quality',50e3,110e6),('elastic-very-high','elastic','very-high',120e3,150e6),('elastic-enough','elastic','normal',0.0,1e6),('elastic-impossible','elastic','normal',0.0,1e12),('plastic-pressure','plastic','normal',150e3,110e6),('plastic-yielding-hoop','plastic','normal',230e3,150e6),('plastic-impossible','plastic','normal',50e3,1e12)]
wr(D+'📏️thickness.json',json.dumps([dict(id=i,mode=m,quality=q,pressurePa=p,demandPa=d,**base) for i,m,q,p,d in rows]))
for extra in(['--write'],[]): print(subprocess.run([sys.executable,'-B',D+'🐍️thickness-oracle.py',D+'📏️thickness.json',*extra],check=True,capture_output=True,text=True).stdout.strip())
found={c['id']:c['leastThicknessM'] for c in json.loads(rd(D+'📏️thickness.json'))}; print(found)
assert [i for i,v in found.items() if v is None]==['elastic-impossible','plastic-impossible'] and [i for i,v in found.items() if v==0.01]==['elastic-enough']
t=rd(D+'🦀️.rs').rstrip('\n')+'''

/// 📏️ The smallest sufficient wall thickness of the shared vectors, which `🐍️thickness-oracle.py` finds by root finding.
#[test]
fn the_least_thickness_matches_the_root_finding_vectors_and_carries_the_demand() {
    use semio_s_artifact_norm_en1998_schema_formulas::tank_shell::Shell;
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("📏️thickness.json")).unwrap();
    assert_eq!(cases.len(), 8);
    for case in &cases {
        let number = |key: &str| case[key].as_f64().unwrap();
        let holds = |shell: &Shell| {
            let limit = if case["mode"] == "plastic" { shell.plastic_limit(number("pressurePa")) } else { shell.elastic_limit(number("pressurePa"), case["quality"].as_str().unwrap()) };
            limit.is_some_and(|limit| number("demandPa") <= limit)
        };
        let least = Shell::least_thickness(number("radiusM"), number("thicknessM"), number("modulusPa"), number("yieldPa"), holds);
        match (least, case["leastThicknessM"].as_f64()) {
            (Some(found), Some(expected)) => {
                assert!((found - expected).abs() <= 1e-9 * expected, "{case}: {found}");
                assert!(holds(&Shell::new(number("radiusM"), found, number("modulusPa"), number("yieldPa")).unwrap()), "{case}");
            }
            (None, None) => {}
            (found, _) => panic!("{case}: {found:?}"),
        }
    }
    assert_eq!(Shell::least_thickness(10.0, 0.0, 210e9, 235e6, |_| false), None);
}
'''
wr(D+'🦀️.rs',t)
swap(S+'🧬️schema/🧪️tests/🏗️structures/🦀️.rs',('''    assert_eq!(find(&report,"shell.shell-1.upper.elastic").status,CheckStatus::Fail);
}
''','''    let hopeless = find(&report, "shell.shell-1.upper.elastic");
    assert_eq!(hopeless.status, CheckStatus::Fail);
    assert_eq!(hopeless.remedies.iter().map(|r| r.applicable).collect::<Vec<_>>(), [false], "no thickness carries this stress");
}

#[test]
fn thickening_the_failing_shell_courses_as_the_remedies_say_makes_every_shell_row_pass() {
    let mut snap = shell_document();
    (snap.tanks[0].height_m, snap.tanks[0].radius_m, snap.tank_shell_assessments[0].height_m) = (10.0, 10.0, 10.0);
    let lower = snap.tank_shell_assessments[0].sections[0].clone();
    snap.tank_shell_assessments[0].sections.push(semio_s_artifact_norm_en1998_model::En1998TankShellSection { id: "upper".into(), bottom_m: 5.0, top_m: 10.0, ..lower });
    snap.tank_shell_assessments[0].sections.iter_mut().for_each(|section| section.elastic_demand_pa = 9.0e7);
    let paths = ["lower", "upper"].map(|id| format!("tankShellAssessments[id=shell-1].sections[id={id}].thicknessM"));
    let report = inferences::evaluate(&snap);
    let shell = find(&report, "shell.shell-1.elastic");
    assert_eq!(shell.status, CheckStatus::Fail);
    assert_eq!(shell.remedies.iter().map(|r| r.target.path.clone()).collect::<Vec<_>>(), paths);
    assert!(shell.remedies.iter().all(|r| r.applicable && r.options == paths && r.action.en != r.action.de), "both courses change together");
    for (index, id) in ["lower", "upper"].into_iter().enumerate() {
        let row = find(&report, &format!("shell.shell-1.{id}.elastic"));
        assert_eq!(row.remedies.iter().map(|r| r.target.path.clone()).collect::<Vec<_>>(), [paths[index].clone()]);
    }
    for (section, remedy) in snap.tank_shell_assessments[0].sections.iter_mut().zip(&shell.remedies) {
        section.thickness_m = remedy.required.value;
    }
    let report = inferences::evaluate(&snap);
    for id in ["elastic", "plastic", "lower.elastic", "upper.elastic"] {
        assert_eq!(find(&report, &format!("shell.shell-1.{id}")).status, CheckStatus::Pass, "{id}");
    }
}
'''))
swap(I+'🌍️full-seismic-check/🧱️system-checks/🧭️direction-and-base-shear/🦀️.rs',('''    ));
    open(check, needs)
}''','''    ));
    if effects.modes.is_some() || needs.iter().any(|need| !need.is_met()) {
        return open(check, needs);
    }
    outside_model(check, lc("the storey masses and stiffnesses give no modes.", "Die Massen und Steifigkeiten der Geschosse ergeben keine Eigenformen.")).remedy(Remedy::advisory(
        SubjectRef::new(bid, spath, lc(&system.id, &system.id)),
        lc("Check the loads and the stiffness of every storey.", "Lasten und Steifigkeit jedes Geschosses prüfen."),
    ))
}'''))
