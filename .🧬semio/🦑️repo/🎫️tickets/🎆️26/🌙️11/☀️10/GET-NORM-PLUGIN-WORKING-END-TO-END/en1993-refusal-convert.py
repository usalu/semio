import re,sys
B='/private/tmp/claude-501/s/799435770485/scratchpad/conv/new/📇️catalogue/'
E=B+'🧮️evaluators/'
def edit(p,subs=(),rx=()):
    t=open(p).read()
    for a,b in rx: t=re.sub(a,b,t)
    for a,b in subs:
        assert t.count(a)==1,(p.split('/')[-2:],a[:110],t.count(a)); t=t.replace(a,b)
    open(p,'w').write(t)
def fnless(t,sig):
    i=t.index(sig); j=t.index('\n}\n',i)+3
    while t[j:j+1]=='\n': j+=1
    return t[:i]+t[j:]
def drop(p,*sigs):
    t=open(p).read()
    for s in sigs: t=fnless(t,s)
    open(p,'w').write(t)
HELP_POS='fn positive(q: &Inputs<\'_>, key: &str)'
STR=[(r', String>',', Refusal>')]
LIM='let limit_de = german_number(limit);'

# main
edit(E+'🦀️.rs',[
('use semio_s_plugin_norm_compliance::design_case::DesignCase;\nuse semio_s_plugin_norm_compliance::QuantityKind;','use semio_s_plugin_norm_compliance::design_case::DesignCase;\nuse semio_s_plugin_norm_compliance::{german_number, QuantityKind, Refusal};\nuse std::ops::{Bound, RangeBounds};'),
('/// 🧾 Rows of one evaluation, or the reason an input is missing.','/// 🧾 Rows of one evaluation, or the refusal that names the input to correct.'),
('''    pub fn n(&self, key: &str) -> Result<f64, Refusal> {
        self.0.values.numbers.get(key).copied().ok_or_else(|| format!("missing input {key}"))
    }
''','''    pub fn n(&self, key: &str) -> Result<f64, Refusal> {
        self.0.values.numbers.get(key).copied().ok_or_else(|| Refusal::missing(key))
    }

    /// 📏️ The finite number of `key` inside `range`.
    pub fn within(&self, key: &str, range: impl RangeBounds<f64>) -> Result<f64, Refusal> {
        let value = self.n(key)?;
        if !value.is_finite() {
            Err(Refusal::not_finite(key))
        } else if range.contains(&value) {
            Ok(value)
        } else {
            Err(Refusal::out_of_range(key, range))
        }
    }

    /// ➕️ The finite number of `key`, greater than zero.
    pub fn positive(&self, key: &str) -> Result<f64, Refusal> {
        self.within(key, (Bound::Excluded(0.0), Bound::Unbounded))
    }

    /// 0️⃣️ The finite number of `key`, zero or more.
    pub fn non_negative(&self, key: &str) -> Result<f64, Refusal> {
        self.within(key, 0.0..)
    }
'''),
('.map(String::as_str).ok_or_else(|| format!("missing input {key}"))','.map(String::as_str).ok_or_else(|| Refusal::missing(key))'),
('''    use thermal_plate::{Plate, solve};
    let plate = Plate {
        width: q.n("thermal_width")?,
        height: q.n("thermal_height")?,
        density: q.n("thermal_density")?,
        capacity: q.n("thermal_capacity")?,
        conductivity: q.n("thermal_conductivity")?,
        initial: q.n("thermal_initial")?,
        duration: q.n("thermal_duration")?,
        flux: [q.n("thermal_left")?, q.n("thermal_right")?, q.n("thermal_bottom")?, q.n("thermal_top")?],
        x: q.n("thermal_x")?,
        y: q.n("thermal_y")?,
    };
    let temperature = solve(&plate, 40, 8, &mut |_, _| true).map_err(str::to_string)?;''','''    use thermal_plate::{Fault, Plate, solve};
    const FLUX: [&str; 4] = ["thermal_left", "thermal_right", "thermal_bottom", "thermal_top"];
    let (width, height) = (q.positive("thermal_width")?, q.positive("thermal_height")?);
    let flux = |key: &str| q.within(key, ..);
    let plate = Plate {
        width,
        height,
        density: q.positive("thermal_density")?,
        capacity: q.positive("thermal_capacity")?,
        conductivity: q.positive("thermal_conductivity")?,
        initial: q.positive("thermal_initial")?,
        duration: q.non_negative("thermal_duration")?,
        flux: [flux(FLUX[0])?, flux(FLUX[1])?, flux(FLUX[2])?, flux(FLUX[3])?],
        x: q.within("thermal_x", 0.0..=width)?,
        y: q.within("thermal_y", 0.0..=height)?,
    };
    let temperature = solve(&plate, 40, 8, &mut |_, _| true).map_err(|fault| match fault {
        Fault::Temperature => Refusal::new("en1993.thermal.temperature", &FLUX, "The calculated temperature falls to absolute zero or below; reduce the heat flux leaving the plate", "Die berechnete Temperatur sinkt auf den absoluten Nullpunkt oder darunter; den abfließenden Wärmestrom verringern"),
        Fault::Input | Fault::Work | Fault::Cancelled => Refusal::new(
            "en1993.thermal.range",
            &["thermal_duration", "thermal_width", "thermal_height"],
            "The heating duration is outside the range of our model for this plate and material; shorten it or use a larger plate",
            "Die Dauer der Wärmeeinwirkung liegt für dieses Blech und diesen Werkstoff außerhalb des Bereichs unseres Modells; kürzer wählen oder ein größeres Blech verwenden",
        ),
    })?;'''),
('if q.t(key)?.trim().is_empty() { Err(format!("missing input {key}")) } else { Ok(()) }','if q.t(key)?.trim().is_empty() { Err(Refusal::missing(key)) } else { Ok(()) }'),
('''/// 🔥️ EN 1993-1-2 §§3.2.1, 3.4.1.1 and 4.3.3: compression''','''/// 🔥️ Why the restrained bar has no response, told with the inputs of the case: those that set its `temperature`, then length, area, spring, modulus and yield strength.
fn bar_refusal(fault: restrained_fire_bar::Fault, temperature: &[&str], [length, area, spring, e20, fy20]: [&str; 5]) -> Refusal {
    use restrained_fire_bar::Fault;
    match fault {
        Fault::Temperature => Refusal::new("en1993.fire.temperature", temperature, "The steel temperature must be at least 20 °C and below 1200 °C", "Die Stahltemperatur muss mindestens 20 °C und unter 1200 °C betragen"),
        Fault::HeatingRate => Refusal::new("en1993.fire.heating-rate", temperature, "The heating rate must stay between 2 and 50 K/min; the steel law of EN 1993-1-2 applies only there", "Die Aufheizrate muss zwischen 2 und 50 K/min bleiben; nur dort gilt das Stahlgesetz nach EN 1993-1-2"),
        Fault::Steel => Refusal::new("en1993.fire.steel", &[e20, fy20], "No stress-strain curve follows from this modulus of elasticity and yield strength", "Aus diesem Elastizitätsmodul und dieser Streckgrenze ergibt sich keine Spannungs-Dehnungs-Linie"),
        Fault::Input | Fault::Equilibrium => Refusal::new("en1993.fire.equilibrium", &[length, area, spring], "No equilibrium between the bar and the spring was found for these values", "Für diese Werte wurde kein Gleichgewicht zwischen Stab und Feder gefunden"),
    }
}

/// 🔥️ EN 1993-1-2 §§3.2.1, 3.4.1.1 and 4.3.3: compression'''),
('''    if !(2.0..=50.0).contains(&q.n("restrained_rate")?) {
        return Err("heating rate outside 2 to 50 K/min".into());
    }
''','''    const BAR: [&str; 5] = ["restrained_length", "restrained_area", "restrained_spring", "restrained_e20", "restrained_fy20"];
    if !(2.0..=50.0).contains(&q.n("restrained_rate")?) {
        return Err(bar_refusal(restrained_fire_bar::Fault::HeatingRate, &["restrained_rate"], BAR));
    }
'''),
('carbon_steel(theta, q.n("restrained_e20")?, q.n("restrained_fy20")?)','carbon_steel(theta, q.positive("restrained_e20")?, q.positive("restrained_fy20")?)'),
('restrained_fire_bar::solve(theta, q.n("restrained_length")?, q.n("restrained_area")?, q.n("restrained_spring")?, steel).ok_or("invalid restrained bar input")?','restrained_fire_bar::solve(theta, q.positive("restrained_length")?, q.positive("restrained_area")?, q.non_negative("restrained_spring")?, steel).map_err(|fault| bar_refusal(fault, &["restrained_temperature"], BAR))?'),
('''    let (length, area, spring) = (q.n("flux_bar_length")?, q.n("flux_bar_area")?, q.n("flux_bar_spring")?);
    let (e20, fy20) = (q.n("flux_bar_e20")?, q.n("flux_bar_fy20")?);
''','''    const BAR: [&str; 5] = ["flux_bar_length", "flux_bar_area", "flux_bar_spring", "flux_bar_e20", "flux_bar_fy20"];
    let (length, area, spring) = (q.positive("flux_bar_length")?, q.positive("flux_bar_area")?, q.non_negative("flux_bar_spring")?);
    let (e20, fy20) = (q.positive("flux_bar_e20")?, q.positive("flux_bar_fy20")?);
'''),
('''        q.n("flux_bar_net")?,
        q.n("flux_bar_section")?,
        q.n("flux_bar_duration")?,''','''        q.positive("flux_bar_net")?,
        q.within("flux_bar_section", restrained_fire_bar::LEAST_SECTION_FACTOR..)?,
        q.within("flux_bar_duration", (Bound::Excluded(0.0), Bound::Included(restrained_fire_bar::LONGEST_HEATING)))?,'''),
('    .ok_or("invalid transient restrained bar input")?;','    .map_err(|fault| bar_refusal(fault, &["flux_bar_net", "flux_bar_section", "flux_bar_duration"], BAR))?;'),
('''.find(|(_, item)| item.0 == detail) else {
        return Err(format!("unknown model {detail}"));
    };
    if q.t("hot_spot_crack")?''','''.find(|(_, item)| item.0 == detail) else {
        return Err(Refusal::not_offered("hot_spot_detail", detail));
    };
    if q.t("hot_spot_crack")?'''),
('''.find(|(_, item)| item.0 == detail) else {
        return Err(format!("unknown model {detail}"));
    };
    if q.t("runway_basis")?''','''.find(|(_, item)| item.0 == detail) else {
        return Err(Refusal::not_offered("runway_detail", detail));
    };
    if q.t("runway_basis")?'''),
('''    if check_angle && !(0.0..=fatigue("annex-b.toe-angle")).contains(&q.n("hot_spot_angle")?) {
        return''','''    if check_angle && !(0.0..=fatigue("annex-b.toe-angle")).contains(&q.n("hot_spot_angle")?) {
        let limit = fatigue("annex-b.toe-angle");
        '''+LIM+'''
        return'''),
('''    let gamma_ff = q.n("gamma_ff")?;
    let gamma_mf = q.n("gamma_mf")?;
    let range = q.n("hot_spot_range")?;
    let frequent = q.n("hot_spot_frequent")?;
    let fy = q.n("fy")?;
    if ![gamma_ff, gamma_mf, fy].into_iter().all(|value| value.is_finite() && value > 0.0)
        || ![range, frequent].into_iter().all(|value| value.is_finite() && value >= 0.0)
    {
        return Err("Enter finite stresses and positive partial factors and yield strength".into());
    }
''','''    let gamma_ff = q.positive("gamma_ff")?;
    let gamma_mf = q.positive("gamma_mf")?;
    let range = q.non_negative("hot_spot_range")?;
    let frequent = q.non_negative("hot_spot_frequent")?;
    let fy = q.positive("fy")?;
'''),
('''    let range = q.n("runway_range")?;
    let frequent = q.n("runway_frequent")?;
    let gamma_ff = q.n("gamma_ff")?;
    let gamma_mf = q.n("gamma_mf")?;
    let fy = q.n("fy")?;
    if ![range, frequent].into_iter().all(|value| value.is_finite() && value >= 0.0)
        || ![gamma_ff, gamma_mf, fy].into_iter().all(|value| value.is_finite() && value > 0.0)
    {
        return Err("Enter finite stresses and positive partial factors and yield strength".into());
    }
''','''    let range = q.non_negative("runway_range")?;
    let frequent = q.non_negative("runway_frequent")?;
    let gamma_ff = q.positive("gamma_ff")?;
    let gamma_mf = q.positive("gamma_mf")?;
    let fy = q.positive("fy")?;
'''),
('''    let thickness = q.n("deck_open_thickness")?;
    if thickness <= 0.0 {
        return Err("Enter a positive plate thickness for Table 8.9 detail 1".into());
    }
''','''    let thickness = q.positive("deck_open_thickness")?;
'''),
('''    let equivalence = q.n("deck_cross_equivalence")?;
    if equivalence <= 0.0 {
        return Err("Enter a positive damage equivalence and impact factor".into());
    }
''','''    let equivalence = q.positive("deck_cross_equivalence")?;
'''),
('''            let thickness = q.n("closed_web_thickness")?;
            if thickness <= 0.0 {
                return Err("Enter a positive cross-girder web thickness".into());
            }
''','''            let thickness = q.positive("closed_web_thickness")?;
'''),
('        _ => return Err(format!("unknown model {detail}")),','        _ => return Err(Refusal::not_offered("closed_connection_detail", detail)),'),
('return Err(format!("unknown model {method}"))','return Err(Refusal::not_offered("closed_cutout_method", method))'),
('return Err(format!("unknown model {group}"))','return Err(Refusal::not_offered("closed_splice_group", group))'),
('return Err(format!("unknown model {kind}"))','return Err(Refusal::not_offered("closed_weld_type", kind))'),
('''    let thickness = q.n("closed_splice_thickness")?;
    if thickness <= 0.0 {
        return Err("Enter a positive rib splice thickness".into());
    }
''','''    let thickness = q.positive("closed_splice_thickness")?;
'''),
('''    let rib = q.n("closed_weld_rib_thickness")?;
    let throat = q.n("closed_weld_throat")?;
''','''    let rib = q.positive("closed_weld_rib_thickness")?;
    let throat = q.positive("closed_weld_throat")?;
'''),
('''    if rib <= 0.0 || throat <= 0.0 {
        return Err("Enter positive rib wall and weld throat thicknesses".into());
    }
''',''),
('        "recessed" | "fillet" => return Err','        "recessed" | "fillet" => {\n            let limit = fatigue("t88.8.gap");\n            let limit_de = german_number(limit);\n            return Err'),
('höchstens {limit_de} mm betragen"))),','höchstens {limit_de} mm betragen")));\n        }'),
('''/// 🔲 Factors from EN 1993-1-9:2005 with AC:2009, Tables 4.1 and 4.2 (`t41.*`, `t42.*`).
fn lattice_factor(section: &str, joint: &str, member: &str, [beta, gamma, tau, angle]: [f64; 4])''','''/// 🗝️ The inputs that give a lattice factor in one catalogue entry; the wall ratio τ may come from two of them.
struct LatticeKeys {
    section: &'static str,
    joint: &'static str,
    member: &'static str,
    beta: &'static str,
    gamma: &'static str,
    tau: &'static [&'static str],
    angle: &'static str,
}

const LATTICE_JOINT: LatticeKeys = LatticeKeys { section: "lattice_section", joint: "lattice_joint", member: "lattice_member", beta: "lattice_beta", gamma: "lattice_gamma", tau: &["lattice_tau"], angle: "lattice_angle" };
const LATTICE_NODE: LatticeKeys = LatticeKeys { section: "node_section", joint: "node_joint", member: "node_member", beta: "node_beta", gamma: "node_gamma", tau: &["node_ti", "node_t0"], angle: "node_angle" };

/// 🔲 Factors from EN 1993-1-9:2005 with AC:2009, Tables 4.1 and 4.2 (`t41.*`, `t42.*`); `keys` names the inputs behind the values.
fn lattice_factor(keys: &LatticeKeys, section: &str, joint: &str, member: &str, [beta, gamma, tau, angle]: [f64; 4])'''),
('return Err(format!("unknown model {section}"))','return Err(Refusal::not_offered(keys.section, section))'),
('return Err(format!("unknown model {joint}"))','return Err(Refusal::not_offered(keys.joint, joint))'),
('return Err(format!("unknown model {member}"))','return Err(Refusal::not_offered(keys.member, member))'),
('return Err("The selected table has no factor for a K-joint vertical".into());','return Err(Refusal::new("en1993.lattice.vertical", &[keys.member, keys.joint], "A K joint has no vertical; select the chord or a diagonal, or a joint with a vertical", "Ein K-Knoten hat keinen Pfosten; Gurt oder Diagonale wählen oder einen Knoten mit Pfosten"));'),
('''    if !beta_range.contains(&beta) || !gamma_range.contains(&gamma) || !(0.25..=1.0).contains(&tau) || !(30.0..=60.0).contains(&angle) {
        return Err(format!("The joint geometry exceeds the bounds of Table {table}"));
    }
''','''    let tau_text = ("the wall ratio τ = tᵢ/t₀", "das Wanddickenverhältnis τ = tᵢ/t₀");
    for (fields, value, range, (en, de)) in [(&[keys.beta][..], beta, beta_range, LABEL), (&[keys.gamma][..], gamma, gamma_range, LABEL), (keys.tau, tau, 0.25..=1.0, tau_text), (&[keys.angle][..], angle, 30.0..=60.0, LABEL)] {
        if !range.contains(&value) {
            let (least, most) = (range.start(), range.end());
            return Err(Refusal::new("en1993.lattice.bounds", fields, format!("For Table {table} {en} must be between {least} and {most}"), format!("Für Tabelle {table} muss {de} zwischen {} und {} liegen", german_number(least), german_number(most))));
        }
    }
'''),
('/// 🗝️ The inputs that give a lattice factor','/// 🏷️ The place of the input labels in a sentence, English and German.\nconst LABEL: (&str, &str) = ("“{label}”", "„{label}“");\n\n/// 🗝️ The inputs that give a lattice factor'),
('lattice_factor(q.t("lattice_section")?','lattice_factor(&LATTICE_JOINT, q.t("lattice_section")?'),
('''    let range = q.n("lattice_range")?;
    let category = q.n("delta_sigma_c")?;
    let gamma_ff = q.n("gamma_ff")?;
    let gamma_mf = q.n("gamma_mf")?;
    if !range.is_finite() || range < 0.0 || ![category, gamma_ff, gamma_mf].into_iter().all(|value| value.is_finite() && value > 0.0) {
        return Err("Enter a finite nonnegative stress range and positive category and partial factors".into());
    }
''','''    let range = q.non_negative("lattice_range")?;
    let category = q.positive("delta_sigma_c")?;
    let gamma_ff = q.positive("gamma_ff")?;
    let gamma_mf = q.positive("gamma_mf")?;
'''),
],STR+[(r'(?s)angle_one_leg_formula::angle_resistance\(.*?\)\s*\.ok_or\("Document[^"]*"\)\?','angle_one_leg_formula::angle_resistance(q)?'),(r'(?s)q\.n\("angle_one_leg_demand"\)\.ok\(\).*?\.ok_or\("Provide[^"]*"\)\?','q.non_negative("angle_one_leg_demand")?')])

# thermal
edit(E+'thermal-plate.rs',[
('/// 🌡️ Solves a cell-centred','''/// 🚧️ Why there is no temperature: an input that is no plate or a grid that is none, more work than the budget, a temperature at or below absolute zero, or the caller's stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Input,
    Work,
    Temperature,
    Cancelled,
}

/// 🌡️ Solves a cell-centred'''),
("Result<f64, &'static str>",'Result<f64, Fault>'),
('Err("invalid thermal input")','Err(Fault::Input)'),
('ok_or("thermal grid exceeds budget")','ok_or(Fault::Work)'),
('Err("temperature outside physical domain")','Err(Fault::Temperature)'),
],[(r'Err\("thermal calculation cancelled"\)','Err(Fault::Cancelled)'),(r'Err\(Refusal::new\("en1993\.thermal\.range".*?\)\)','Err(Fault::Work)'),(r'Err\("(invalid thermal step|thermal work exceeds budget)"\)','Err(Fault::Work)')])

# fire bar
edit(E+'restrained-fire-bar.rs',[
('pub(super) struct Response {','''/// 🚧️ Why the bar has no response: a value that is no bar, a temperature outside the elongation law, a heating rate outside the steel law, no stress-strain curve, or no equilibrium.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fault {
    Input,
    Temperature,
    HeatingRate,
    Steel,
    Equilibrium,
}

/// 🧱️ Smallest section factor (1/m) and longest heating (s) of the prescribed heat flux.
pub(super) const LEAST_SECTION_FACTOR: f64 = 10.0;
pub(super) const LONGEST_HEATING: f64 = 7200.0;

pub(super) struct Response {'''),
('restraint_n_m: f64, steel: CarbonSteel) -> Option<Response> {\n    let thermal = thermal_elongation(temperature_c)?;\n    let curve = steel.curve()?;','restraint_n_m: f64, steel: CarbonSteel) -> Result<Response, Fault> {\n    let thermal = thermal_elongation(temperature_c).ok_or(Fault::Temperature)?;\n    let curve = steel.curve().ok_or(Fault::Steel)?;'),
('''area_m2 <= 0.0 || restraint_n_m < 0.0 {
        return None;''','''area_m2 <= 0.0 || restraint_n_m < 0.0 {
        return Err(Fault::Input);'''),
('''(steel.yield_pa * area_m2).is_finite() {
        return None;''','''(steel.yield_pa * area_m2).is_finite() {
        return Err(Fault::Equilibrium);'''),
('return Some(Response { force_n: 0.0, displacement_m: free, stress_pa: 0.0 });','return Ok(Response { force_n: 0.0, displacement_m: free, stress_pa: 0.0 });'),
('.then_some(Response { force_n, displacement_m, stress_pa })','.then_some(Response { force_n, displacement_m, stress_pa })\n        .ok_or(Fault::Equilibrium)'),
('response_at: impl Fn(f64) -> Option<Response>,\n) -> Option<HeatingHistory> {','response_at: impl Fn(f64) -> Result<Response, Fault>,\n) -> Result<HeatingHistory, Fault> {'),
('design_section_m_inv < 10.0','design_section_m_inv < LEAST_SECTION_FACTOR'),
('duration_s <= 7200.0)\n    {\n        return None;','duration_s <= LONGEST_HEATING)\n    {\n        return Err(Fault::Input);'),
('.contains(&(rise_per_s * 60.0)) {\n            return None;','.contains(&(rise_per_s * 60.0)) {\n            return Err(Fault::HeatingRate);'),
('if temperature_c >= 1200.0 {\n            return None;','if temperature_c >= 1200.0 {\n            return Err(Fault::Temperature);'),
('    Some(HeatingHistory {','    Ok(HeatingHistory {'),
('                Some(Response { force_n: rise','                Ok(Response { force_n: rise'),
('assert!(peak.is_none(), "{}", fields[0]);','assert!(peak.is_err(), "{}", fields[0]);'),
('''        assert!(solve(f64::NAN, 1.0, 0.01, 1e5, steel).is_none());
        assert!(solve(1200.0, 1.0, 0.01, 1e5, steel).is_none());
        assert!(solve(100.0, 0.0, 0.01, 1e5, steel).is_none());
        assert!(solve(100.0, 1.0, 0.01, -1.0, steel).is_none());
''','''        let fault = |theta: f64, length: f64, spring: f64, steel: CarbonSteel| solve(theta, length, 0.01, spring, steel).err();
        assert_eq!(fault(f64::NAN, 1.0, 1e5, steel), Some(Fault::Temperature));
        assert_eq!(fault(1200.0, 1.0, 1e5, steel), Some(Fault::Temperature));
        assert_eq!(fault(100.0, 0.0, 1e5, steel), Some(Fault::Input));
        assert_eq!(fault(100.0, 1.0, -1.0, steel), Some(Fault::Input));
'''),
('        assert!(solve(100.0, 1.0, 0.01, 1e5, invalid).is_none());','        assert_eq!(fault(100.0, 1.0, 1e5, invalid), Some(Fault::Steel));'),
('use super::{CarbonSteel, Response,','use super::{CarbonSteel, Fault, Response,'),
])

# angle
open(E+'angle-one-leg.rs','w').write('''//! 📐 EN 1993-1-8:2005 §3.10.3 and Table 3.8, one-leg angle net-section resistance.

use super::{documented, Inputs};
use semio_s_plugin_norm_compliance::Refusal;

/// 🔖️ A number of Table 3.8 from the registry: its row below `ndp.en1993.1-8.3.10.3.`.
fn row(key: &str) -> f64 {
    semio_s_plugin_norm_compliance::ndp_common(&format!("ndp.en1993.1-8.3.10.3.{key}"))
}

/// 🔩 Returns the resistance for the documented single-row angle, without assessing other joint limit states.
pub fn angle_resistance(q: &Inputs<'_>) -> Result<f64, Refusal> {
    if q.t("angle_one_leg_basis")? != "confirmed" {
        return Err(Refusal::new("en1993.angle.basis", &["angle_one_leg_basis"], "Confirm that a single angle is connected by one leg with one row of bolts and that the net area applies", "Bestätigen, dass ein einzelner Winkel an einem Schenkel mit einer Schraubenreihe angeschlossen ist und die Nettofläche gilt"));
    }
    documented(q, "angle_one_leg_source")?;
    let bolts = q.t("angle_one_leg_count")?;
    let d0 = q.positive("angle_one_leg_d0")?;
    let fu = q.positive("angle_one_leg_fu")?;
    let gamma = q.positive("angle_one_leg_gamma")?;
    let (numerator, section) = match bolts {
        "one" => {
            let edge = q.positive("angle_one_leg_edge")?;
            let t = q.positive("angle_one_leg_thickness")?;
            let width = edge - 0.5 * d0;
            if width <= 0.0 {
                return Err(Refusal::new("en1993.angle.edge", &["angle_one_leg_edge", "angle_one_leg_d0"], "The edge distance must be greater than half the hole diameter", "Der Randabstand muss größer als der halbe Lochdurchmesser sein"));
            }
            (2.0 * width * t * fu, "angle_one_leg_thickness")
        }
        "two" | "three-plus" => {
            let pitch = q.positive("angle_one_leg_pitch")?;
            let area = q.positive("angle_one_leg_net_area")?;
            let ratio = pitch / d0;
            if !ratio.is_finite() {
                return Err(Refusal::inconsistent(&["angle_one_leg_pitch", "angle_one_leg_d0"]));
            }
            let start = row(if bolts == "two" { "beta-2.short" } else { "beta-3.short" });
            let pitch_limit = row("pitch");
            let fraction = ((ratio - pitch_limit) / pitch_limit).clamp(0.0, 1.0);
            let beta = start + (row("beta.long") - start) * fraction;
            (beta * area * fu, "angle_one_leg_net_area")
        }
        _ => return Err(Refusal::not_offered("angle_one_leg_count", bolts)),
    };
    let resistance = numerator / gamma;
    (resistance.is_finite() && resistance > 0.0).then_some(resistance).ok_or_else(|| Refusal::inconsistent(&[section, "angle_one_leg_fu", "angle_one_leg_gamma"]))
}
''')

# fatigue method
edit(E+'🕵️fatigue-method/🦀️.rs',[('use super::{Inputs, Outcome, Row};','use super::{Inputs, Outcome, Row};\nuse semio_s_plugin_norm_compliance::Refusal;'),
('''    let mut inspection = q.t("fatigue_lifetime_maintenance").unwrap_or("unknown");''','''    let entered = q.t("fatigue_lifetime_maintenance").unwrap_or("unknown");
    let mut inspection = entered;'''),
],[(r'Selection::Unverified => return Err\("Provide[^"]*"\.into\(\)\)','''Selection::Unverified => {
            let open = match (method, rapid, entered, inspection) {
                ("damageTolerant", "no", "yes", "yes") => "fatigue_tolerance_basis",
                ("damageTolerant", "no", "yes", _) => "fatigue_maintenance_record",
                ("damageTolerant", "no", _, _) => "fatigue_lifetime_maintenance",
                ("damageTolerant", _, _, _) => "fatigue_rapid_failure",
                _ => "fatigue_method",
            };
            return Err(Refusal::new("en1993.fatigue-method.evidence", &[open], "The choice of the fatigue method is not justified yet: enter “{label}”", "Die Wahl des Ermüdungsnachweises ist noch nicht begründet: „{label}“ angeben"));
        }''')])

# plain
P=E+'🔩️plain-fastened/🦀️.rs'
drop(P,HELP_POS,"fn range(q: &Inputs<'_>, key: &str)")
edit(P,[('use super::{Inputs, Outcome, QuantityKind, Row, fatigue, frequent_factor, nominal_direct_checks};','use super::{Inputs, Outcome, QuantityKind, Row, fatigue, frequent_factor, nominal_direct_checks};\nuse semio_s_plugin_norm_compliance::{german_number, Refusal};'),
('return Err("The selected hole detail needs both edge and end distances of at least 1.5 times the bolt diameter".into());','return Err(Refusal::new("en1993.t81.edge", &[key], format!("“{{label}}” must be at least {edge} times the diameter d"), format!("„{{label}}“ muss mindestens das {}-Fache des Durchmessers d betragen", german_number(edge))));'),
('return Err("Where adjacent holes are present, pitching in both directions must be at least 2.5 times the bolt diameter".into());','return Err(Refusal::new("en1993.t81.pitch", &[key], format!("“{{label}}” must be at least {spacing} times the diameter d, or 0 without a neighbouring hole"), format!("„{{label}}“ muss mindestens das {}-Fache des Durchmessers d betragen, oder 0 ohne benachbartes Loch", german_number(spacing))));'),
('''fn shear_rows(q: &Inputs<'_>, equivalent: f64, frequent: f64, reference: &str) -> Outcome {
    if ![equivalent, frequent].into_iter().all(|value| value.is_finite() && value >= 0.0) {
        return Err("The nominal shear stress ranges must be finite and nonnegative".into());
    }
''','''fn shear_rows(q: &Inputs<'_>, equivalent: f64, frequent: f64, reference: &str) -> Outcome {
'''),
('''    match q.t("detail81_bolt_type")? {
        "fitted" => {}
        "normal" if q.t("detail81_reversal")? == "none" && matches!(q.t("detail81_bolt_grade")?, "5.6" | "8.8" | "10.9") => {}
        _ => return Err("Detail 15 uses fitted bolts or normal class 5.6, 8.8 or 10.9 bolts without load reversal".into()),
    }
''','''    match q.t("detail81_bolt_type")? {
        "fitted" => {}
        "normal" if q.t("detail81_reversal")? != "none" => {
            return Err(Refusal::new("en1993.t81.bolt-reversal", &["detail81_reversal", "detail81_bolt_type"], "Table 8.1, detail 15 with normal bolts applies only without load reversal; use fitted bolts otherwise", "Tabelle 8.1, Detail 15 gilt mit normalen Schrauben nur ohne Lastumkehr; sonst Passschrauben verwenden"));
        }
        "normal" if !matches!(q.t("detail81_bolt_grade")?, "5.6" | "8.8" | "10.9") => {
            return Err(Refusal::new("en1993.t81.bolt-class", &["detail81_bolt_grade"], "Table 8.1, detail 15 with normal bolts applies to the classes 5.6, 8.8 and 10.9", "Tabelle 8.1, Detail 15 gilt mit normalen Schrauben für die Klassen 5.6, 8.8 und 10.9"));
        }
        "normal" => {}
        other => return Err(Refusal::not_offered("detail81_bolt_type", other)),
    }
'''),
('    let reference = if detail == "rolled-shear"','''    if ![equiv, frequent].into_iter().all(f64::is_finite) {
        return Err(Refusal::inconsistent(&["detail81_first_moment", "detail81_inertia", "detail81_thickness", "detail81_shear_force", "detail81_frequent_force"]));
    }
    let reference = if detail == "rolled-shear"'''),
],STR+[(r'\bpositive\(q, ','q.positive('),(r'\brange\(q, ','q.non_negative(')])

# hollow
edit(E+'🛞️hollow-section/🦀️.rs',[('nominal_direct_checks};','nominal_direct_checks};\nuse semio_s_plugin_norm_compliance::{german_number, Refusal};'),
('''    if !(0.0 < thickness && thickness <= fatigue("t86.wall")) {
''','''    let limit = fatigue("t86.wall");
    if !(0.0 < thickness && thickness <= limit) {
        '''+LIM+'\n'),
('    let thick = thickness > fatigue("t86.wall-step");','    let step = fatigue("t86.wall-step");\n    let thick = thickness > step;'),
('''            if !(0.0 < diameter && diameter < fatigue("t86.1.diameter")) {
''','''            let limit = fatigue("t86.1.diameter");
            if !(0.0 < diameter && diameter < limit) {
                '''+LIM+'\n'),
('''            let weld = q.n("hollow_weld_dimension")?;
            let reinforcement = q.n("hollow_reinforcement")?;
            if !weld.is_finite() || weld <= 0.0 || !(0.0..=fatigue("t86.reinforcement") * weld).contains(&reinforcement) {
                return Err("The weld reinforcement is limited to 10% of the weld dimension for details 3 and 4".into());
            }
''','''            let weld = q.positive("hollow_weld_dimension")?;
            let reinforcement = q.n("hollow_reinforcement")?;
            let share = fatigue("t86.reinforcement");
            if !(0.0..=share * weld).contains(&reinforcement) {
                let limit = 100.0 * share;
                return Err(Refusal::new("en1993.t86.reinforcement", &["hollow_reinforcement", "hollow_weld_dimension"], format!("For Table 8.6, details 3 and 4 the weld reinforcement must be between 0 and {limit:.0} % of the weld dimension"), format!("Für Tabelle 8.6, Details 3 und 4 muss die Nahtüberhöhung zwischen 0 und {limit:.0} % der Nahtabmessung liegen")));
            }
'''),
('''            if !(0.0 < width && width <= fatigue("t86.5.width")) {
''','''            let limit = fatigue("t86.5.width");
            if !(0.0 < width && width <= limit) {
                '''+LIM+'\n'),
('''"chs-fillet-endplate" | "rhs-fillet-endplate" if thick => {
''','''"chs-fillet-endplate" | "rhs-fillet-endplate" if thick => {
            let limit = step;
            '''+LIM+'\n'),
('''    let equivalent = q.n("hollow_range")?;
    let frequent = q.n("hollow_frequent")?;
    let gamma_ff = q.n("gamma_ff")?;
    let gamma_mf = q.n("gamma_mf")?;
    let fy = q.n("fy")?;
    if ![equivalent, frequent].into_iter().all(|value| value.is_finite() && value >= 0.0)
        || ![gamma_ff, gamma_mf, fy].into_iter().all(|value| value.is_finite() && value > 0.0)
    {
        return Err("Enter finite nonnegative stress ranges and positive material and partial-factor values".into());
    }
''','''    let equivalent = q.non_negative("hollow_range")?;
    let frequent = q.non_negative("hollow_frequent")?;
    let gamma_ff = q.positive("gamma_ff")?;
    let gamma_mf = q.positive("gamma_mf")?;
    let fy = q.positive("fy")?;
'''),
('''        let shear = q.n("hollow_weld_shear")?;
        let frequent_shear = q.n("hollow_weld_frequent_shear")?;
        if ![shear, frequent_shear].into_iter().all(|value| value.is_finite() && value >= 0.0) {
            return Err("Enter finite nonnegative weld throat shear stress ranges".into());
        }
''','''        let shear = q.non_negative("hollow_weld_shear")?;
        let frequent_shear = q.non_negative("hollow_weld_frequent_shear")?;
'''),
],STR)

# built up
P=E+'🛠️built-up-weld/🦀️.rs'
drop(P,HELP_POS,"fn stress(q: &Inputs<'_>, key: &str)")
edit(P,[('nominal_direct_checks};','nominal_direct_checks};\nuse semio_s_plugin_norm_compliance::{german_number, Refusal};'),
('''    let limit = fatigue("t82.9.cope");
''','''    let limit = fatigue("t82.9.cope");
    '''+LIM+'\n'),
('''            if gap / height > fatigue("t82.8.gap") {
''','''            let limit = fatigue("t82.8.gap");
            if gap / height > limit {
                '''+LIM+'\n'),
],STR+[(r'\bpositive\(q, ','q.positive('),(r'\bstress\(q, ','q.non_negative(')])

# attachment
P=E+'🧱️attachment-fatigue/🦀️.rs'
drop(P,"fn dimension(q: &Inputs<'_>, key: &str)")
edit(P,[('nominal_direct_checks};','nominal_direct_checks};\nuse semio_s_plugin_norm_compliance::{german_number, Refusal};'),
('''            if length <= 100.0 || !(0.0..fatigue("t84.2.angle")).contains(&angle) {
                return Err("Detail 2 requires attachment length over 100 mm and angle below 45°".into());
            }
''','''            if length <= 100.0 {
                return Err(Refusal::new("en1993.t84.sloped-length", &["weld84_length"], "Table 8.4, detail 2 requires a length over 100 mm", "Tabelle 8.4, Detail 2 verlangt eine Länge über 100 mm"));
            }
            let limit = fatigue("t84.2.angle");
            if !(0.0..limit).contains(&angle) {
                '''+LIM+'''
                return Err(Refusal::new("en1993.t84.sloped-angle", &["weld84_angle"], format!("Table 8.4, detail 2 requires a transition angle from 0° to below {limit}°"), format!("Tabelle 8.4, Detail 2 verlangt einen Übergangswinkel von 0° bis unter {limit_de}°")));
            }
'''),
('''            if radius <= fatigue("t84.3.radius") || weld <= radius {
                return Err("Detail 3 requires a radius over 150 mm and a full-penetration reinforced weld extending beyond that radius".into());
            }
''','''            let limit = fatigue("t84.3.radius");
            if radius <= limit {
                '''+LIM+'''
                return Err(Refusal::new("en1993.t84.radius", &["weld84_radius"], format!("Table 8.4, detail 3 requires a radius over {limit} mm"), format!("Tabelle 8.4, Detail 3 verlangt einen Radius über {limit_de} mm")));
            }
            if weld <= radius {
                return Err(Refusal::new("en1993.t84.reinforcement", &["weld84_reinforced_length", "weld84_radius"], "Table 8.4, detail 3 requires a full-penetration reinforcement longer than the radius", "Tabelle 8.4, Detail 3 verlangt eine durchgeschweißte Verstärkungsnaht, die länger als der Radius ist"));
            }
'''),
('''    let equivalent = q.n("weld84_range")?;
    let frequent = q.n("weld84_frequent")?;
    if ![equivalent, frequent].into_iter().all(|value| value.is_finite() && value >= 0.0) {
        return Err("Enter finite nonnegative stress ranges at the specified section".into());
    }
''','''    let equivalent = q.non_negative("weld84_range")?;
    let frequent = q.non_negative("weld84_frequent")?;
'''),
],STR+[(r'\bdimension\(q, ','q.positive(')])

# node
edit(E+'🧱️lattice-node/🦀️.rs',[('use super::{Inputs, Outcome, fatigue, lattice_factor, nominal_direct_checks};','use super::{Inputs, LATTICE_NODE, Outcome, fatigue, lattice_factor, nominal_direct_checks};\nuse semio_s_plugin_norm_compliance::{german_number, Refusal};\nuse std::ops::Bound;'),
('''        _ => return Err("Select a circular or rectangular hollow-section K or N joint".into()),
''','''        ("chs" | "rhs", _) => return Err(Refusal::not_offered("node_joint", joint)),
        _ => return Err(Refusal::not_offered("node_section", section)),
'''),
('''    let t0 = q.n("node_t0")?;
    let ti = q.n("node_ti")?;
    let width = q.n("node_chord_width")?;
    let depth = if section == "rhs" { q.n("node_chord_height")? } else { width };
    let brace = q.n("node_brace_width")?;
    let angle = q.n("node_angle")?;
    let eip = q.n("node_eip")?;
    let eop = q.n("node_eop")?;
    let ratio = t0 / ti;
''','''    let above_zero = |limit: f64| (Bound::Excluded(0.0), Bound::Included(limit));
'''),
],STR+[(r'(?s)    if ti <= 0\.0 \|\| ti > wall.*?\n    \{\n.*?\n    \}\n','''    let t0 = q.within("node_t0", above_zero(wall))?;
    let ti = q.within("node_ti", above_zero(wall))?;
    let ratio = t0 / ti;
    if ratio < 1.0 {
        return Err(Refusal::new("en1993.t87.wall-ratio", &["node_t0", "node_ti"], "The chord wall t₀ must be at least as thick as the brace wall tᵢ", "Die Gurtwand t₀ muss mindestens so dick wie die Strebenwand tᵢ sein"));
    }
    let width = q.within("node_chord_width", above_zero(max_width))?;
    let depth = if section == "rhs" { q.positive("node_chord_height")? } else { width };
    let limit = fatigue("t87.slenderness");
    if width / ti > limit {
        let limit_de = german_number(limit);
        return Err(Refusal::new("en1993.t87.slenderness", &["node_chord_width", "node_ti"], format!("The chord width may be at most {limit} times the brace wall tᵢ (Table 8.7)"), format!("Die Gurtbreite darf höchstens das {limit_de}-Fache der Strebenwand tᵢ betragen (Tabelle 8.7)")));
    }
    let brace = q.positive("node_brace_width")?;
    if !(min_width_ratio..=1.0).contains(&(brace / width)) {
        let least_de = german_number(min_width_ratio);
        return Err(Refusal::new("en1993.t87.width-ratio", &["node_brace_width", "node_chord_width"], format!("The ratio of brace width to chord width must be between {min_width_ratio} and 1 (Table 8.7)"), format!("Das Verhältnis von Strebenbreite zu Gurtbreite muss zwischen {least_de} und 1 liegen (Tabelle 8.7)")));
    }
    let angle = q.within("node_angle", fatigue("t87.angle-min")..=fatigue("t87.angle-max"))?;
    q.within("node_eip", -0.5 * depth..=0.25 * depth)?;
    let sideways = fatigue("t87.eccentricity-out") * width;
    q.within("node_eop", -sideways..=sideways)?;
'''),
(r'(?s)    let equivalent = q\.n\("node_equiv_range"\)\?;.*?\n    \{\n.*?\n    \}\n','''    let equivalent = q.non_negative("node_equiv_range")?;
    let frequent = q.non_negative("node_frequent_range")?;
    for key in ["fy", "gamma_ff", "gamma_mf"] {
        q.positive(key)?;
    }
'''),
(r'(?s)    \} else if !\(fatigue\("t87\.overlap-min"\)\.\.=1\.0\)\.contains\(&q\.n\("node_overlap"\)\?\) \{\n(.*?)\n    \}\n',r'''    } else {
        let limit = fatigue("t87.overlap-min");
        if !(limit..=1.0).contains(&q.n("node_overlap")?) {
            let limit_de = german_number(limit);
    \1
        }
    }
'''),
(r'lattice_factor\(section, joint','lattice_factor(&LATTICE_NODE, section, joint')])

# transverse
P=E+'🪡️transverse-butt-weld/🦀️.rs'
drop(P,HELP_POS,"fn nonnegative(q: &Inputs<'_>, key: &str)")
edit(P,[('use crate::clauses::bridge_fatigue::size_effect;','use crate::clauses::bridge_fatigue::size_effect;\nuse semio_s_plugin_norm_compliance::{german_number, Refusal};'),
('''    if q.non_negative("weld83_slope")? > maximum {
''','''    if q.non_negative("weld83_slope")? > maximum {
        let maximum_de = german_number(maximum);
'''),
('return Err(format!("Weld convexity exceeds the {}% limit for the selected detail", maximum * 100.0));','let limit = 100.0 * maximum;\n        return Err(Refusal::new("en1993.t83.convexity", &["weld83_reinforcement", "weld83_weld_width"], format!("The weld convexity may be at most {limit:.0} % of the weld width for this detail"), format!("Die Nahtüberhöhung darf bei diesem Detail höchstens {limit:.0} % der Nahtbreite betragen")));'),
('toe_category(length, t)','toe_category(length, t, ["weld83_length", "weld83_thickness"])'),
('fatigue("t83.backing.distance"));\n','fatigue("t83.backing.distance"));\n            '+LIM+'\n'),
],STR+[(r'\bpositive\(q, ','q.positive('),(r'\bnonnegative\(q, ','q.non_negative(')])

# load carrying
P=E+'🪢️load-carrying-weld/🦀️.rs'
drop(P,'fn positive(value: f64) -> bool','fn ranges(values: &[f64]) -> bool')
edit(P,[('nominal_direct_checks};','nominal_direct_checks};\nuse semio_s_plugin_norm_compliance::{german_number, Refusal};\nuse std::ops::Bound;'),
('''pub(super) fn toe_category(length: f64, thickness: f64) -> Result<f64, Refusal> {
    if !positive(length) || !positive(thickness) {
        return Err("Enter positive dimensions ℓ and t for the assessed plate".into());
    }
''','''/// 📏️ Category of detail 1 for the dimension ℓ and the plate thickness; `keys` names the inputs behind the two.
pub(super) fn toe_category(length: f64, thickness: f64, keys: [&str; 2]) -> Result<f64, Refusal> {
    if let Some((key, _)) = keys.into_iter().zip([length, thickness]).find(|(_, value)| !(value.is_finite() && *value > 0.0)) {
        return Err(Refusal::out_of_range(key, (Bound::Excluded(0.0), Bound::Unbounded)));
    }
'''),
('return Err("The published Table 8.5 detail 1 covers ℓ < 50 mm and 50 mm < ℓ ≤ 80 mm. Obtain a documented category for ℓ = 50 mm".into())','return Err(Refusal::new("en1993.t85.l50", &[keys[0]], "Table 8.5, detail 1 gives no category for exactly ℓ = 50 mm, only below and above; use a documented category", "Tabelle 8.5, Detail 1 nennt für genau ℓ = 50 mm keinen Kerbfall, nur darunter und darüber; einen belegten Kerbfall verwenden"))'),
('''    let length = q.n("weld85_length")?;
    let thickness = q.n("weld85_plate")?;
    let cover = q.n("weld85_cover")?;
    if ![length, thickness, cover].into_iter().all(positive) {
        return Err("Enter positive cover-plate length and plate thicknesses".into());
    }
''','''    let length = q.positive("weld85_length")?;
    let thickness = q.positive("weld85_plate")?;
    let cover = q.positive("weld85_cover")?;
'''),
('return toe_category(length, thickness);','return toe_category(length, thickness, TOE);'),
('fn cover_category(','const TOE: [&str; 2] = ["weld85_length", "weld85_plate"];\n\nfn cover_category('),
('toe_category(q.n("weld85_length")?, q.n("weld85_plate")?)','toe_category(q.n(TOE[0])?, q.n(TOE[1])?, TOE)'),
('''    if !distance.is_finite() || distance < fatigue("t85.4-9.end") {
''','''    let limit = fatigue("t85.4-9.end");
    if !distance.is_finite() || distance < limit {
        '''+LIM+'\n'),
('''    let thickness = q.n("weld85_intermediate")?;
    let offset = q.n("weld85_misalignment")?;
    if !positive(thickness) || !(0.0..=fatigue("t85.misalignment") * thickness).contains(&offset) {
        return Err("Load-carrying plate misalignment must be at most 15% of the intermediate plate thickness".into());
    }
''','''    let thickness = q.positive("weld85_intermediate")?;
    let offset = q.n("weld85_misalignment")?;
    let share = fatigue("t85.misalignment");
    if !(0.0..=share * thickness).contains(&offset) {
        let limit = 100.0 * share;
        return Err(Refusal::new("en1993.t85.misalignment", &["weld85_misalignment", "weld85_intermediate"], format!("The misalignment of the loaded plates must be between 0 and {limit:.0} % of the intermediate plate thickness"), format!("Der Versatz der belasteten Bleche muss zwischen 0 und {limit:.0} % der Dicke des Zwischenblechs liegen")));
    }
'''),
('''    let range = q.n("weld85_shear")?;
    let frequent = q.n("weld85_shear_frequent")?;
    if !ranges(&[range, frequent]) {
        return Err("Enter finite nonnegative ranges for longitudinal weld throat shear".into());
    }
''','''    let range = q.non_negative("weld85_shear")?;
    let frequent = q.non_negative("weld85_shear_frequent")?;
'''),
('''    let range = q.n("weld85_root")?;
    let frequent = q.n("weld85_root_frequent")?;
    if !ranges(&[range, frequent]) {
        return Err("Enter finite nonnegative ranges for the transverse weld throat stress".into());
    }
''','''    let range = q.non_negative("weld85_root")?;
    let frequent = q.non_negative("weld85_root_frequent")?;
'''),
('''    if ![q.n("fy")?, q.n("gamma_ff")?, q.n("gamma_mf")?].into_iter().all(positive) {
        return Err("Enter finite positive yield strength and fatigue partial factors".into());
    }
''','''    for key in ["fy", "gamma_ff", "gamma_mf"] {
        q.positive(key)?;
    }
'''),
('''            let cover = q.n("weld85_cover")?;
            let weld = q.n("weld85_reinforcing_length")?;
            if !positive(cover) || !positive(weld) || weld < fatigue("t85.7.length") * cover {
                return Err("The reinforcing end weld must be at least five times the cover-plate thickness".into());
            }
            if cover > fatigue("t85.7.thickness") && !(0.0..fatigue("t85.7.slope")).contains(&q.n("weld85_slope")?) {
''','''            let cover = q.positive("weld85_cover")?;
            let weld = q.positive("weld85_reinforcing_length")?;
            let limit = fatigue("t85.7.length");
            if weld < limit * cover {
                '''+LIM+'''
                return Err(Refusal::new("en1993.t85.reinforcing", &["weld85_reinforcing_length", "weld85_cover"], format!("The reinforcing weld at the end must be at least {limit} times as long as the cover plate is thick"), format!("Die Verstärkungsnaht am Ende muss mindestens {limit_de}-mal so lang sein, wie die Gurtlamelle dick ist")));
            }
            let limit = fatigue("t85.7.thickness");
            if cover > limit && !(0.0..fatigue("t85.7.slope")).contains(&q.n("weld85_slope")?) {
                let slope = fatigue("t85.7.slope");
                let (limit_de, slope_de) = (german_number(limit), german_number(slope));
'''),
('''            if !(fatigue("t85.11.penetration")..=1.0).contains(&q.n("weld85_penetration")?) {
''','''            let least = fatigue("t85.11.penetration");
            if !(least..=1.0).contains(&q.n("weld85_penetration")?) {
                let limit = 100.0 * least;
                '''+LIM+'\n'),
('''    let equivalent = q.n("weld85_range")?;
    let frequent = q.n("weld85_frequent")?;
    if !ranges(&[equivalent, frequent]) {
        return Err("Enter finite nonnegative direct stress ranges for the checked section".into());
    }
''','''    let equivalent = q.non_negative("weld85_range")?;
    let frequent = q.non_negative("weld85_frequent")?;
'''),
],STR)

# catalogue
t=open(B+'🦀️.rs').read()
t=t.replace('use semio_s_plugin_norm_compliance::{record_ndp_reads, AnnexChoice, CheckResult, ClauseId, LocalizedCopy, Quantity, SubjectRef};','use semio_s_plugin_norm_compliance::{record_ndp_reads, AnnexChoice, CheckResult, ClauseId, LocalizedCopy, Quantity, Refusal, SubjectRef};')
t,n=re.subn(r'(?s)            Err\(_\) => vec!\[base\("input".*?\.build\(\)\],\n','            Err(refusal) => refused(refusal),\n',t); assert n==3,n
t,n=re.subn(r'        Err\(reason\) if e\.id == "C93-33" => .*\n        Err\(reason\) => .*\n','        Err(refusal) => refused(refusal),\n',t); assert n==1
a='LocalizedCopy::new(en, de)).annex(annex).ndps(&reads);\n'; assert t.count(a)==1
t=t.replace(a,a+'    let refused = |refusal: Refusal| vec![refusal.row::<En1993Cases>(base("input", e.en.into(), e.de.into()), e.id, Some(&case.id))];\n')
open(B+'🦀️.rs','w').write(t)

t=open(E+'🦀️.rs').read()
t,n=re.subn(r'(return Err\(if location == "web" \{ Refusal.*?\} else \{ Refusal.*?\})\.into\(\)\);',r'\1);',t); assert n==1,n
open(E+'🦀️.rs','w').write(t)
