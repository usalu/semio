"""Applies the coordinator's decision on EN 1998-1 4.3.3.2.4(2) to a patched EN 1998 subset folder (argument 1)."""
import sys
R=sys.argv[1].rstrip('/')+'/'
def edit(f,*pairs):
    t=open(R+f,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1,(f,t.count(a),a[:110]); t=t.replace(a,b)
    open(R+f,'w',encoding='utf-8').write(t)
def cut(f,a,z,new):
    t=open(R+f,encoding='utf-8').read(); assert t.count(a)==1,(f,a[:90]); i=t.index(a); j=t.index(z,i); open(R+f,'w',encoding='utf-8').write(t[:i]+new+t[j:])

F='🧬️schema/📐️formulas/🦀️.rs'
cut(F,'    /// 🌀 Accidental torsion amplification δ','    /// 🌀 Upper bound of δ','''    /// 🌀 Factor of δ for a plan symmetric in stiffness and mass (EN 1998-1 §4.3.3.2.4(1)).
    pub const TORSION_FACTOR: f64 = 0.6;

    /// 🌀 Factor of δ with the doubled accidental eccentricity of two planar models (EN 1998-1 §4.3.3.2.4(2)); whether it also holds for a symmetric plan is not compared with the print.
    pub const TORSION_FACTOR_PLANAR: f64 = 1.2;

    /// 🌀 Accidental torsion amplification δ = 1 + factor·x/L_e (EN 1998-1 §4.3.3.2.4); x = distance of the element from the centre of mass without e_ai, L_e = distance of the outermost resisting elements.
    pub fn torsion_amplification(factor: f64, x_m: f64, l_e_m: f64) -> f64 {
        1.0 + factor * x_m.abs() / l_e_m.max(1e-6)
    }

''')
edit(F,('gives 1.6.','gives 1.6 with [`TORSION_FACTOR`]; it limits x, so it is compared with that factor whatever factor the forces take.'))

W='🧬️schema/🧱️wall-plan/🦀️.rs'
edit(W,('use super::cracked_stiffness;\nuse semio_s_artifact_norm_en1998_model::{En1998Member,','use super::{cracked_stiffness, part_1};\nuse semio_s_artifact_norm_en1998_model::{En1998Building, En1998Member,'))
t=open(R+W,encoding='utf-8').read().rstrip('\n')+'''

/// 🌀 Torsion of a building under an action in one direction (EN 1998-1 4.3.3.2.4): the plan side across it, the largest offset of the centres across it with its storey, and whether the centres of mass and stiffness coincide in both directions in every storey.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanTorsion<'a> {
    pub l_e_m: f64,
    pub offset_m: f64,
    pub worst_storey: &'a str,
    pub symmetric: bool,
}

impl PlanTorsion<'_> {
    /// 📏 Distance x of the edge element, without e_ai.
    pub fn x_m(&self) -> f64 {
        0.5 * self.l_e_m + self.offset_m
    }

    /// 🌀 δ of the edge element with `factor`.
    pub fn delta_with(&self, factor: f64) -> f64 {
        part_1::torsion_amplification(factor, self.x_m(), self.l_e_m)
    }

    /// 🌀 Factor of the forces: 0.6 for a symmetric plan, else the 1.2 of two planar models, one per direction.
    pub fn factor(&self) -> f64 {
        if self.symmetric { part_1::TORSION_FACTOR } else { part_1::TORSION_FACTOR_PLANAR }
    }

    /// 🌀 δ of the forces.
    pub fn delta(&self) -> f64 {
        self.delta_with(self.factor())
    }
}

/// 🌀 The torsion of `building` under an action along y or x; `None` without plan dimensions.
pub fn plan_torsion(building: &En1998Building, along_y: bool) -> Option<PlanTorsion<'_>> {
    if building.plan_width_m <= 0.0 || building.plan_length_m <= 0.0 {
        return None;
    }
    let offsets = building.storeys.iter().map(|s| {
        let (cs_x, cs_y, _) = stiffness_centre_of(&building.members, s);
        let (e_x, e_y) = ((s.centre_of_mass_x_m - cs_x).abs(), (s.centre_of_mass_y_m - cs_y).abs());
        if along_y { (e_x, e_y, s.id.as_str()) } else { (e_y, e_x, s.id.as_str()) }
    });
    let (offset_m, other_m, worst_storey) = offsets.fold((0.0_f64, 0.0_f64, ""), |(across, along, worst), (e, other, id)| if e > across { (e, along.max(other), id) } else { (across, along.max(other), worst) });
    Some(PlanTorsion { l_e_m: if along_y { building.plan_width_m } else { building.plan_length_m }, offset_m, worst_storey, symmetric: offset_m.max(other_m) <= 1e-6 })
}
'''
open(R+W,'w',encoding='utf-8').write(t)

D='🎬️scene/🧮️response/🦀️.rs'
cut(D,'    let plan = if along_y { building.plan_width_m }','    let twisted =','    let delta = wall_plan::plan_torsion(building, along_y).map_or(1.0, |torsion| torsion.delta());\n')

C='🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🏬️storey-forces-and-drift/🦀️.rs'
edit(C,('that the factor 0.6 of δ covers.','that δ covers.'),
 ('The factor δ = 1 + 0.6·x/L_e covers','The torsion factor δ covers'),('Der Faktor δ = 1 + 0.6·x/L_e deckt','Der Torsionsfaktor δ deckt'),
 ('/// 🏬 Checks the accidental torsion amplified','''/// 🌀 Why a symmetric plan leaves the basis of δ unverified.
const SYMMETRIC_BASIS: (&str, &str) = (
    "Unverified basis: EN 1998-1 4.3.3.2.4(2), factor 0.6 or 1.2. The plan is symmetric and each direction is analysed with its own planar model; it is not confirmed in the printed standard which factor holds.",
    "Ungeprüfte Grundlage: EN 1998-1 4.3.3.2.4(2), Faktor 0.6 oder 1.2. Der Grundriss ist symmetrisch, und jede Richtung wird an einem eigenen ebenen Modell berechnet; welcher Faktor gilt, ist nicht am gedruckten Normtext bestätigt.",
);

/// 🏬 Checks the accidental torsion amplified'''))
cut(C,'    let plan_w = if system.direction','        let (limit, limit_ndps)','''    let along_y = system.direction == semio_s_artifact_norm_en1998_model::AnalysisDirection::Y;
    let (torsion, centre_ndps) = semio_s_plugin_norm_compliance::record_ndp_reads(|| wall_plan::plan_torsion(building, along_y));
    let symmetric = torsion.is_some_and(|t| t.symmetric);
    if let Some(torsion) = torsion {
        let (e0, l_e, x, worst_storey) = (torsion.offset_m, torsion.l_e_m, torsion.x_m(), torsion.worst_storey);
        let (delta, planar) = (torsion.delta_with(part_1::TORSION_FACTOR), torsion.delta_with(part_1::TORSION_FACTOR_PLANAR));
''')
edit(C,('vereinfachtes Verfahren nur bei planRegular={}", building.plan_regular),\n        ));\n','''vereinfachtes Verfahren nur bei planRegular={}", building.plan_regular),
        ));
        if torsion.symmetric {
            tor = tor.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis).explanation(lc(
                &format!("e0=0, x=L_e/2={x:.3} m, L_e={l_e:.1} m: δ={delta:.3} with the factor 0.6 (used), δ={planar:.3} with 1.2 (bound {limit:.2} on x with 0.6), simplified procedure allowed only for planRegular={}. {}", building.plan_regular, SYMMETRIC_BASIS.0),
                &format!("e0=0, x=L_e/2={x:.3} m, L_e={l_e:.1} m: δ={delta:.3} mit dem Faktor 0.6 (verwendet), δ={planar:.3} mit 1.2 (Grenze {limit:.2} für x mit 0.6), vereinfachtes Verfahren nur bei planRegular={}. {}", building.plan_regular, SYMMETRIC_BASIS.1),
            ));
        }
'''),
 ('the factor 0.6 contains e_ai=0.05·L, L_e={l_e:.1} m, δ={delta:.3} (simplified-procedure bound {limit:.2})','L_e={l_e:.1} m, 1 + 0.6·x/L_e={delta:.3} (simplified-procedure bound {limit:.2} on x); the centres of mass and stiffness are apart, so the forces take the factor 1.2 of 4.3.3.2.4(2): δ={planar:.3}'),
 ('der Faktor 0.6 enthält e_ai=0.05·L, L_e={l_e:.1} m, δ={delta:.3} (Grenze vereinfachtes Verfahren {limit:.2})','L_e={l_e:.1} m, 1 + 0.6·x/L_e={delta:.3} (Grenze vereinfachtes Verfahren {limit:.2} für x); Massen- und Steifigkeitsmittelpunkt liegen auseinander, die Kräfte erhalten daher den Faktor 1.2 nach 4.3.3.2.4(2): δ={planar:.3}'),
 ('still amplified by δ = {delta:.3}.", building','still amplified by δ = {:.3}.", building'),('weiterhin mit δ = {delta:.3} vergrössert.", building','weiterhin mit δ = {:.3} vergrössert.", building'),
 ('.ndps(&centre_ndps).build());\n        delta\n    } else {\n        1.0\n    };\n','.ndps(&centre_ndps).build());\n    }\n    let (delta_torsion, delta_planar) = torsion.map_or((1.0, 1.0), |t| (t.delta(), t.delta_with(part_1::TORSION_FACTOR_PLANAR)));\n'),
 ('        &format!("Fi={fi:.0} N, Vi={v_i:.0} N, VRd,i={v_rd:.0} N",),\n        &format!("Fi={fi:.0} N, Vi={v_i:.0} N, V_Rd,i={v_rd:.0} N",),\n    ));\n','''            &format!("Fi={fi:.0} N, Vi={v_i:.0} N with δ={delta_torsion:.3}, VRd,i={v_rd:.0} N"),
            &format!("Fi={fi:.0} N, Vi={v_i:.0} N mit δ={delta_torsion:.3}, V_Rd,i={v_rd:.0} N"),
        ));
        if symmetric {
            let v_planar = v_i * delta_planar / delta_torsion;
            let (ratio_used, ratio) = (v_i / v_rd.max(1e-9), v_planar / v_rd.max(1e-9));
            if semio_s_plugin_norm_compliance::within_limit(ratio_used) {
                sc = sc.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
            }
            sc = sc.explanation(lc(
                &format!("Fi={fi:.0} N, VRd,i={v_rd:.0} N; Vi={v_i:.0} N with δ={delta_torsion:.3} (factor 0.6, used), Vi={v_planar:.0} N with δ={delta_planar:.3} (factor 1.2), utilisation then {ratio:.3}. {}", SYMMETRIC_BASIS.0),
                &format!("Fi={fi:.0} N, V_Rd,i={v_rd:.0} N; Vi={v_i:.0} N mit δ={delta_torsion:.3} (Faktor 0.6, verwendet), Vi={v_planar:.0} N mit δ={delta_planar:.3} (Faktor 1.2), Ausnutzung dann {ratio:.3}. {}", SYMMETRIC_BASIS.1),
            ));
        }
'''))
t=open(R+C,encoding='utf-8').read()
for l in ('weiterhin mit δ = {:.3} vergrössert.", building.plan_regular)','still amplified by δ = {:.3}.", building.plan_regular)'):
    assert t.count(l)==1; t=t.replace(l,l[:-1]+', torsion.delta())')
open(R+C,'w',encoding='utf-8').write(t)

O='🔮️oracles/🚦️check-outcome/🐍️.py'
edit(O,('            delta = 1.0\n            if lx > 0 and ly > 0:\n','''            delta, symmetric = 1.0, False
            if lx > 0 and ly > 0:
                symmetric = all(abs(st[f"centreOfMass{axis}M"] - st[f"centreOfStiffness{axis}M"]) <= 1e-6 for st in storeys for axis in "XY")
'''),
 ('                delta = 1 + 0.6 * (0.5 * across + e0) / max(across, 1e-9)\n                simplified = b["planRegular"] and delta <= 1.6 + 1e-12\n','''                edge = (0.5 * across + e0) / max(across, 1e-9)
                delta, bounded = 1 + (0.6 if symmetric else 1.2) * edge, 1 + 0.6 * edge
                simplified = b["planRegular"] and bounded <= 1.6 + 1e-12
'''),
 ('torsion", delta / 1.6, ["ndp.en1998.en.torsion.simplified-bound"])\n','torsion", bounded / 1.6, ["ndp.en1998.en.torsion.simplified-bound"])\n                    rows[-1] = basis_of_delta(rows[-1], symmetric)\n'),
 ('max(delta / 1.6, 1.0)','max(bounded / 1.6, 1.0)'),
 ('v_amplified / max(st["shearResistanceN"], 1e-9), demand)\n','v_amplified / max(st["shearResistanceN"], 1e-9), demand)\n                rows[-1] = basis_of_delta(rows[-1], symmetric)\n'),
 ('CF = {"kl1"','''def basis_of_delta(row, symmetric):
    """🌀 EN 1998-1 4.3.3.2.4(2): a symmetric plan takes the factor 0.6, but whether 1.2 holds for two planar models is not confirmed, so a passing row has an unverified basis; a failing one fails."""
    return {**row, "status": "unverifiedBasis"} if symmetric and row["status"] == "pass" else row


CF = {"kl1"'''))
edit('🔮️oracles/⚖️compliance/🐍️.py',('"delta_x5_le10": 1 + 0.6 * 5 / 10,','"delta_x5_le10": 1 + 0.6 * 5 / 10,\n        "delta_planar_x5_le10": 1 + 1.2 * 5 / 10,'))

T='🧬️schema/🧪️tests/⚖️compliance/🦀️.rs'
edit(T,('part_1::torsion_amplification(5.0, 10.0));','part_1::torsion_amplification(part_1::TORSION_FACTOR, 5.0, 10.0));\n    close("torsion", "delta_planar_x5_le10", part_1::torsion_amplification(part_1::TORSION_FACTOR_PLANAR, 5.0, 10.0));'),
 ('part_1::torsion_amplification(5.0, 10.0) - 1.3','part_1::torsion_amplification(part_1::TORSION_FACTOR, 5.0, 10.0) - 1.3'),
 ('#[semio_framework_async_macros::async_test]\nasync fn review_regressions_match_the_python_oracle() {','''#[semio_framework_async_macros::async_test]
async fn a_symmetric_plan_names_both_torsion_factors_and_stays_open_and_an_offset_takes_the_larger() {
    let mut snap = En1998Snapshot::compliant_de_office();
    snap.buildings.truncate(1);
    for storey in &mut snap.buildings[0].storeys {
        (storey.centre_of_stiffness_x_m, storey.centre_of_stiffness_y_m) = (storey.centre_of_mass_x_m, storey.centre_of_mass_y_m);
    }
    let id = format!(".{}.storeyForces.{}", snap.buildings[0].systems[0].id, snap.buildings[0].storeys[0].id);
    let base = find(&inferences::evaluate(&snap), &id).computed.value;
    let mut judged = |resistance: f64| {
        snap.buildings[0].storeys[0].shear_resistance_n = resistance;
        find(&inferences::evaluate(&snap), &id).clone()
    };
    let between = judged(base * 1.1);
    assert_eq!(between.status, CheckStatus::UnverifiedBasis, "passes with 0.6 only");
    assert!((between.utilization - 1.0 / 1.1).abs() < 1e-9, "{}", between.utilization);
    for text in [&between.explanation.en, &between.explanation.de] {
        assert!(text.contains("4.3.3.2.4(2)") && text.contains("1.600") && text.contains(&format!("{:.3}", 1.6 / 1.3 / 1.1)), "{text}");
    }
    assert_eq!(judged(base * 2.0).status, CheckStatus::UnverifiedBasis, "passes with both factors");
    assert_eq!(judged(base * 0.9).status, CheckStatus::Fail, "fails with 0.6");
    snap.buildings[0].storeys[0].shear_resistance_n = base * 2.0;
    snap.buildings[0].storeys[0].centre_of_stiffness_x_m += 1e-3;
    let shifted = find(&inferences::evaluate(&snap), &id).computed.value;
    assert!((shifted / base - 1.6 / 1.3).abs() < 1e-3, "the edge of a plan with an offset takes 1.2: {shifted} {base}");
}

#[semio_framework_async_macros::async_test]
async fn review_regressions_match_the_python_oracle() {'''))
edit('🧬️schema/🧪️tests/🏗️structures/🦀️.rs',
 ('    let suffix = format!(".{sid}.storeyForces.{storey}");\n    snap','    let suffix = format!(".{sid}.storeyForces.{storey}");\n    for row in &mut snap.buildings[0].storeys {\n        (row.centre_of_stiffness_x_m, row.centre_of_stiffness_y_m) = (row.centre_of_mass_x_m, row.centre_of_mass_y_m);\n    }\n    snap'),
 ('assert!((a / b - delta / torsion_centred).abs() < 1e-6, "the storey shear carries','assert!((a / b - (1.0 + 2.0 * (delta - 1.0)) / torsion_centred).abs() < 1e-6, "the storey shear carries'))
edit('🎬️scene/🧪️tests/🔬️unit/🦀️.rs',('1.0 + 0.6 * (0.5 * perpendicular + offset)','1.0 + 1.2 * (0.5 * perpendicular + offset)'))

# rows: storey shear without torsion (hand calculation, step 7; the others are the rows before 23 December) times the clause's delta
import json,re
P=R+'🧪️tests/🚦️check-outcome-en1998-1/🥒️.feature'; t=open(P,encoding='utf-8').read()
for key,document,plain in (('pass-06','seismic-rich-pass',.158047843),('pass-34','seismic-rayleigh-gross',.305724159),('pass-35','seismic-rayleigh-cracked',.220706219),('fail-21','seismic-rich-fail',1.2825),('pass-87','seismic-setback',.438678172)):
    m=re.search(r'\| '+key+r' \| shared://\S+ \| en1998\.1\.(\S+)\.sys-x\.storeyForces\.\S+ \| \w+ \| ([\d.]+) \|',t)
    b=next(b for b in json.load(open(R+f'🧪️tests/🧫️fixtures/🚦️check-outcome/{document}/🔣️.json'))['buildings'] if b['id']==m[1])
    offset=lambda a:max(abs(st[f'centreOfMass{a}M']-st[f'centreOfStiffness{a}M']) for st in b['storeys'])
    factor=.6 if max(offset('X'),offset('Y'))<=1e-6 else 1.2; delta=1+factor*(.5+offset('Y')/b['planLengthM'])
    new=f'{plain*delta:.9f}'.rstrip('0'); print(key,'factor',factor,'delta',round(delta,6),m[2],'->',new); t=t.replace(m[0],m[0].replace(f'| {m[2]} |',f'| {new} |'))
open(P,'w',encoding='utf-8').write(t)
edit('../../../../README.md',('accidental torsion delta = 1 + 0.6 x/L_e (simplified procedure only if the plan is regular)','accidental torsion delta = 1 + 0.6 x/L_e for a symmetric plan, left with an unverified basis because EN 1998-1 4.3.3.2.4(2) may ask for 1.2, and 1 + 1.2 x/L_e when the centres of mass and stiffness are apart (simplified procedure only if the plan is regular)'))
