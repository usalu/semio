//! 🧮️ Evaluators of the EN 1993 design-case catalogue: each entry calls the existing pure clause functions (mm, N, MPa) and returns demand and capacity rows. See [`super`] and [EN 1993](https://eurocodes.jrc.ec.europa.eu/).

use crate::clauses::{bridge_fatigue, fatigue_fire, misc, parts_2_6, resistance};
use semio_s_plugin_norm_compliance::design_case::DesignCase;
use semio_s_plugin_norm_compliance::{german_number, LocalizedCopy, QuantityKind, Refusal, UnitId};
use std::ops::{Bound, RangeBounds};

#[path = "🗣️steps/🦀️.rs"]
mod steps;

use steps::written;

#[path = "thermal-plate.rs"]
pub mod thermal_plate;

#[path = "restrained-fire-bar.rs"]
mod restrained_fire_bar;

#[path = "🧱️lattice-node/🦀️.rs"]
mod lattice_node;

pub use lattice_node::lattice_node_fatigue;

#[path = "🛞️hollow-section/🦀️.rs"]
mod hollow_section;

pub use hollow_section::hollow_section_fatigue;

#[path = "🪢️load-carrying-weld/🦀️.rs"]
mod load_carrying_weld;
pub use load_carrying_weld::load_carrying_weld_fatigue;

#[path = "🧱️attachment-fatigue/🦀️.rs"]
mod attachment_fatigue;
pub use attachment_fatigue::attachment_fatigue;

#[path = "🪡️transverse-butt-weld/🦀️.rs"]
mod transverse_butt_weld;
pub use transverse_butt_weld::transverse_butt_weld_fatigue;

#[path = "🛠️built-up-weld/🦀️.rs"]
mod built_up_weld;
pub use built_up_weld::built_up_weld_fatigue;

#[path = "🔩️plain-fastened/🦀️.rs"]
mod plain_and_fastened_fatigue;
pub use plain_and_fastened_fatigue::plain_and_fastened_fatigue;

#[path = "🕵️fatigue-method/🦀️.rs"]
pub mod fatigue_method;

#[path = "angle-one-leg.rs"]
mod angle_one_leg_formula;

/// 🔖️ A number of EN 1993-1-9 from the registry: its row below `ndp.en1993.1-9.`.
fn fatigue(key: &str) -> f64 {
    semio_s_plugin_norm_compliance::ndp_common(&format!("ndp.en1993.1-9.{key}"))
}

/// 🔁️ The factor of §8(1) that limits the frequent stress range to a multiple of f_y (shear: f_y/√3).
fn frequent_factor() -> f64 {
    fatigue("8.frequent-range")
}

/// 📏️ One verification row: what is demanded, what is available and the worked steps.
pub struct Row {
    pub key: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub kind: QuantityKind,
    pub demand: f64,
    pub capacity: f64,
    pub steps: LocalizedCopy,
}

impl Row {
    pub fn new(key: &'static str, en: &'static str, de: &'static str, kind: QuantityKind, demand: f64, capacity: f64, steps: LocalizedCopy) -> Self {
        Self { key, en, de, kind, demand, capacity, steps }
    }

    pub fn ratio(key: &'static str, en: &'static str, de: &'static str, utilisation: f64, steps: LocalizedCopy) -> Self {
        Self::new(key, en, de, QuantityKind::Dimensionless, utilisation, 1.0, steps)
    }
}

/// 🧾 Rows of one evaluation, or the refusal that names the input to correct.
pub type Outcome = Result<Vec<Row>, Refusal>;

/// 🔢️ The typed numbers of one design case.
pub struct Inputs<'a>(pub &'a DesignCase);

impl Inputs<'_> {
    pub fn n(&self, key: &str) -> Result<f64, Refusal> {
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

    pub fn t(&self, key: &str) -> Result<&str, Refusal> {
        self.0.values.texts.get(key).map(String::as_str).ok_or_else(|| Refusal::missing(key))
    }
}

/// 🌡️ One bounded spatial temperature calculation, without a resistance assessment.
pub fn thermal_plate_case(q: &Inputs<'_>) -> Outcome {
    use thermal_plate::{Fault, Plate, solve};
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
    })?;
    Ok(vec![Row::new("thermal", "Temperature", "Temperatur", QuantityKind::Temperature, temperature, 1.0, written(|_| String::new()))])
}

/// 🔥️ Carbon steel at `theta` °C: the room-temperature properties reduced by EN 1993-1-2 Table 3.1.
fn carbon_steel(theta: f64, e20: f64, fy20: f64) -> restrained_fire_bar::CarbonSteel {
    restrained_fire_bar::CarbonSteel {
        modulus_pa: fatigue_fire::k_e_theta(theta) * e20,
        proportional_limit_pa: fatigue_fire::k_p_theta(theta) * fy20,
        yield_pa: fatigue_fire::k_y_theta(theta) * fy20,
    }
}

/// 🗒️ Refuses a calculation without a named source of its geometry, restraint and heating.
fn documented(q: &Inputs<'_>, key: &str) -> Result<(), Refusal> {
    if q.t(key)?.trim().is_empty() { Err(Refusal::missing(key)) } else { Ok(()) }
}

/// 🔥️ Why the restrained bar has no response, told with the inputs of the case: those that set its `temperature`, then length, area, spring, modulus and yield strength.
fn bar_refusal(fault: restrained_fire_bar::Fault, temperature: &[&str], [length, area, spring, e20, fy20]: [&str; 5]) -> Refusal {
    use restrained_fire_bar::Fault;
    match fault {
        Fault::Temperature => Refusal::new("en1993.fire.temperature", temperature, "The steel temperature must be at least 20 °C and below 1200 °C", "Die Stahltemperatur muss mindestens 20 °C und unter 1200 °C betragen"),
        Fault::HeatingRate => Refusal::new("en1993.fire.heating-rate", temperature, "The heating rate must stay between 2 and 50 K/min; the steel law of EN 1993-1-2 applies only there", "Die Aufheizrate muss zwischen 2 und 50 K/min bleiben; nur dort gilt das Stahlgesetz nach EN 1993-1-2"),
        Fault::Steel => Refusal::new("en1993.fire.steel", &[e20, fy20], "No stress-strain curve follows from this modulus of elasticity and yield strength", "Aus diesem Elastizitätsmodul und dieser Streckgrenze ergibt sich keine Spannungs-Dehnungs-Linie"),
        Fault::Input | Fault::Equilibrium => Refusal::new("en1993.fire.equilibrium", &[length, area, spring], "No equilibrium between the bar and the spring was found for these values", "Für diese Werte wurde kein Gleichgewicht zwischen Stab und Feder gefunden"),
    }
}

/// 🔥️ EN 1993-1-2 §§3.2.1, 3.4.1.1 and 4.3.3: compression, movement and stress of a uniformly heated bar against an axial spring.
pub fn restrained_fire_bar_case(q: &Inputs<'_>) -> Outcome {
    documented(q, "restrained_source")?;
    const BAR: [&str; 5] = ["restrained_length", "restrained_area", "restrained_spring", "restrained_e20", "restrained_fy20"];
    if !(2.0..=50.0).contains(&q.n("restrained_rate")?) {
        return Err(bar_refusal(restrained_fire_bar::Fault::HeatingRate, &["restrained_rate"], BAR));
    }
    let theta = q.n("restrained_temperature")?;
    let steel = carbon_steel(theta, q.positive("restrained_e20")?, q.positive("restrained_fy20")?);
    let response = restrained_fire_bar::solve(theta, q.positive("restrained_length")?, q.positive("restrained_area")?, q.non_negative("restrained_spring")?, steel).map_err(|fault| bar_refusal(fault, &["restrained_temperature"], BAR))?;
    Ok(vec![
        Row::new("force", "Axial compression", "Axiale Druckkraft", QuantityKind::Force, response.force_n, 1.0, written(|_| String::new())),
        Row::new("displacement", "Axial displacement", "Axiale Verschiebung", QuantityKind::Length, response.displacement_m, 1.0, written(|_| String::new())),
        Row::new("stress", "Compressive stress", "Druckspannung", QuantityKind::Stress, response.stress_pa, 1.0, written(|_| String::new())),
    ])
}

/// ⏱️ EN 1993-1-2 §§3.2.1, 3.4.1.1, 4.2.5.1 and 4.3.3: end temperature and greatest sampled restraint response under a constant net flux.
pub fn transient_restrained_bar_case(q: &Inputs<'_>) -> Outcome {
    documented(q, "flux_bar_source")?;
    const BAR: [&str; 5] = ["flux_bar_length", "flux_bar_area", "flux_bar_spring", "flux_bar_e20", "flux_bar_fy20"];
    let (length, area, spring) = (q.positive("flux_bar_length")?, q.positive("flux_bar_area")?, q.non_negative("flux_bar_spring")?);
    let (e20, fy20) = (q.positive("flux_bar_e20")?, q.positive("flux_bar_fy20")?);
    let history = restrained_fire_bar::prescribed_flux_history(
        q.positive("flux_bar_net")?,
        q.within("flux_bar_section", restrained_fire_bar::LEAST_SECTION_FACTOR..)?,
        q.within("flux_bar_duration", (Bound::Excluded(0.0), Bound::Included(restrained_fire_bar::LONGEST_HEATING)))?,
        fatigue_fire::specific_heat_steel,
        |theta| restrained_fire_bar::solve(theta, length, area, spring, carbon_steel(theta, e20, fy20)),
    )
    .map_err(|fault| bar_refusal(fault, &["flux_bar_net", "flux_bar_section", "flux_bar_duration"], BAR))?;
    let end_temperature = history.end_temperature_c + 273.15;
    let peak = history.peak_response;
    Ok(vec![
        Row::new("temperature", "End temperature", "Endtemperatur", QuantityKind::Temperature, end_temperature, 1.0, written(|_| String::new())),
        Row::new("force", "Greatest sampled axial compression", "Größte berechnete axiale Druckkraft", QuantityKind::Force, peak.force_n, 1.0, written(|_| String::new())),
        Row::new("time", "Time of the greatest compression", "Zeitpunkt der größten Druckkraft", QuantityKind::Time, history.peak_time_s, 1.0, written(|_| String::new())),
        Row::new("displacement", "Axial displacement at that time", "Axiale Verschiebung zu diesem Zeitpunkt", QuantityKind::Length, peak.displacement_m, 1.0, written(|_| String::new())),
        Row::new("stress", "Compressive stress at that time", "Druckspannung zu diesem Zeitpunkt", QuantityKind::Stress, peak.stress_pa, 1.0, written(|_| String::new())),
    ])
}

/// 🟦️ EN 1993-1-7: stress σ = k p b²/t² of a plate under transverse pressure against fy/γM0.
pub fn plate_lateral(q: &Inputs<'_>) -> Outcome {
    let sigma = misc::plate_lateral_pressure_stress(q.n("k_plate")?, q.n("p_plate")?, q.n("b_plate")?, q.n("t_plate")?);
    let limit = q.n("fy")? / q.n("gm0")?;
    Ok(vec![Row::new("sigma", "plate stress σ ≤ fy/γM0", "Plattenspannung σ ≤ fy/γM0", QuantityKind::Stress, sigma, limit, written(|w| format!("σ = k p b²/t² = {} N/mm²; fy/γM0 = {} N/mm²", w.n(format_args!("{sigma:.2}")), w.n(format_args!("{limit:.2}")))))])
}

/// 🌉️ EN 1993-2 §9.5: λ = λ1 λ2 λ3 λ4 ≤ λmax, Δσ_E,2 = λ Φ2 Δσp and γFf Δσ_E,2 ≤ Δσc/γMf.
pub fn bridge_fatigue(q: &Inputs<'_>) -> Outcome {
    let lambda = parts_2_6::lambda_equivalence(q.n("lambda_1")?, q.n("lambda_2")?, q.n("lambda_3")?, q.n("lambda_4")?, q.n("lambda_max")?);
    let delta_e2 = fatigue_fire::delta_sigma_e2(lambda, q.n("phi_2")?, q.n("delta_sigma_p")?);
    let u = parts_2_6::bridge_fatigue_utilisation(delta_e2, q.n("delta_sigma_c")?, q.n("gamma_ff")?, q.n("gamma_mf")?);
    Ok(vec![Row::ratio("fatigue", "γFf Δσ_E,2 / (Δσc/γMf) ≤ 1", "γFf Δσ_E,2 / (Δσc/γMf) ≤ 1", u, written(|w| format!("λ = {}; Δσ_E,2 = {} N/mm²; {} {}", w.n(format_args!("{lambda:.3}")), w.n(format_args!("{delta_e2:.2}")), w.say("utilisation", "Ausnutzung"), w.n(format_args!("{u:.3}")))))])
}

/// 🔁 EN 1993-1-9 §8: combined normal and shear stress ranges, (γFf Δσ/(Δσc/γMf))³ + (γFf Δτ/(Δτc/γMf))⁵ ≤ 1.
pub fn fatigue_combined(q: &Inputs<'_>) -> Outcome {
    let u = fatigue_fire::combined_normal_shear(q.n("delta_sigma")?, q.n("delta_sigma_c")?, q.n("delta_tau")?, q.n("delta_tau_c")?, q.n("gamma_ff")?, q.n("gamma_mf")?);
    Ok(vec![Row::ratio("interaction", "(γFf Δσ/(Δσc/γMf))³ + (γFf Δτ/(Δτc/γMf))⁵ ≤ 1", "(γFf Δσ/(Δσc/γMf))³ + (γFf Δτ/(Δτc/γMf))⁵ ≤ 1", u, written(|w| format!("{} {}", w.say("interaction sum", "Interaktionssumme"), w.n(format_args!("{u:.3}")))))])
}

const HOT_SPOT_DETAILS: [(&str, &str, bool); 7] = [
    ("ground-butt", "annex-b.ground-butt", false),
    ("as-welded-butt", "annex-b.as-welded-butt", false),
    ("full-penetration-cruciform", "annex-b.cruciform-full", true),
    ("non-load-bearing-fillet", "annex-b.fillet-non-load", true),
    ("bracket-stiffener-end", "annex-b.bracket-end", true),
    ("cover-plate-end", "annex-b.cover-plate-end", true),
    ("load-bearing-fillet-cruciform", "annex-b.cruciform-fillet", true),
];

/// 🔩 EN 1993-1-9:2005 Annex B resistance with weld-toe structural stresses.
pub fn hot_spot_fatigue(q: &Inputs<'_>) -> Outcome {
    let detail = q.t("hot_spot_detail")?;
    let Some((row, &(_, key, check_angle))) = HOT_SPOT_DETAILS.iter().enumerate().find(|(_, item)| item.0 == detail) else {
        return Err(Refusal::not_offered("hot_spot_detail", detail));
    };
    if q.t("hot_spot_crack")? != "toe" {
        return Err(Refusal::new("en1993.hot-spot.crack", &["hot_spot_crack"], "Table B.1 covers only cracks starting at the weld toe, not at the root", "Tabelle B.1 gilt nur für Risse, die am Nahtübergang beginnen, nicht an der Wurzel"));
    }
    if q.t("hot_spot_basis")? != "confirmed" {
        return Err(Refusal::new("en1993.hot-spot.basis", &["hot_spot_basis"], "Confirm the fabrication conditions of Table B.1 and that the structural stress includes misalignment", "Die Ausführungsbedingungen nach Tabelle B.1 bestätigen und dass die Strukturspannung den Versatz enthält"));
    }
    if check_angle && !(0.0..=fatigue("annex-b.toe-angle")).contains(&q.n("hot_spot_angle")?) {
        let limit = fatigue("annex-b.toe-angle");
        let limit_de = german_number(limit);
        return Err(Refusal::new("en1993.hot-spot.angle", &["hot_spot_angle"], format!("This detail of Table B.1 requires a weld toe angle of 0° to {limit}°"), format!("Dieses Detail nach Tabelle B.1 verlangt einen Nahtanstiegswinkel von 0° bis {limit_de}°")));
    }

    let gamma_ff = q.positive("gamma_ff")?;
    let gamma_mf = q.positive("gamma_mf")?;
    let range = q.non_negative("hot_spot_range")?;
    let frequent = q.non_negative("hot_spot_frequent")?;
    let fy = q.positive("fy")?;
    let demand = range * gamma_ff;
    let category = fatigue(key);
    let capacity = category / gamma_mf;
    let factor = frequent_factor();
    let frequent_limit = factor * fy;
    Ok(vec![
        Row::new("fatigue", "Weld toe fatigue resistance", "Ermüdungsfestigkeit am Nahtübergang", QuantityKind::Stress, demand * 1e6, capacity * 1e6, written(|w| format!("B.1({}): γ_Ff Δσ_E,2 = {} MPa ≤ Δσ_C/γ_Mf = {} MPa (Δσ_C = {category:.0} MPa).", row + 1, w.n(format_args!("{demand:.2}")), w.n(format_args!("{capacity:.2}"))))),
        Row::new("frequent-range", "Frequent direct stress range", "Häufige Normalspannungsschwingbreite", QuantityKind::Stress, frequent * 1e6, frequent_limit * 1e6, written(|w| format!("Δσ(ψ₁ Q_k) = {} MPa ≤ {} f_y = {} MPa.", w.n(format_args!("{frequent:.2}")), w.n(factor), w.n(format_args!("{frequent_limit:.2}"))))),
    ])
}

const RUNWAY_DETAILS: [(&str, &str, &str); 7] = [
    ("rolled", "t810.1", "web"),
    ("full-tee", "t810.2", "web"),
    ("partial-tee", "t810.3", "throat"),
    ("fillet", "t810.4", "throat"),
    ("t-full", "t810.5", "web"),
    ("t-partial", "t810.6", "throat"),
    ("t-fillet", "t810.7", "throat"),
];

/// 🚋 EN 1993-1-9:2005+AC:2009 Table 8.10 and §8(1)–(2), using equivalent and frequent wheel-load stress ranges.
pub fn runway_junction_fatigue(q: &Inputs<'_>) -> Outcome {
    let detail = q.t("runway_detail")?;
    let Some((row, &(_, key, location))) = RUNWAY_DETAILS.iter().enumerate().find(|(_, item)| item.0 == detail) else {
        return Err(Refusal::not_offered("runway_detail", detail));
    };
    if q.t("runway_basis")? != "confirmed" {
        return Err(Refusal::new("en1993.runway.basis", &["runway_basis"], "Confirm the geometry of Table 8.10 and the wheel-load stress; effective full penetration must also comply with EN 1993-1-8", "Die Geometrie nach Tabelle 8.10 und die Radlastspannung bestätigen; wirksam durchgeschweißte Nähte müssen auch EN 1993-1-8 entsprechen"));
    }
    if q.t("runway_location")? != location {
        return Err(if location == "web" { Refusal::new("en1993.runway.web", &["runway_location"], "This detail is assessed in the web: select the web and enter its vertical compressive stress range", "Dieses Detail wird im Steg nachgewiesen: den Steg wählen und dessen vertikale Druckspannungsschwingbreite eingeben") } else { Refusal::new("en1993.runway.throat", &["runway_location"], "This detail is assessed in the weld throat: select the throat and enter its vertical compressive stress range", "Dieses Detail wird im Nahtquerschnitt nachgewiesen: die Naht wählen und deren vertikale Druckspannungsschwingbreite eingeben") });
    }
    let range = q.non_negative("runway_range")?;
    let frequent = q.non_negative("runway_frequent")?;
    let gamma_ff = q.positive("gamma_ff")?;
    let gamma_mf = q.positive("gamma_mf")?;
    let fy = q.positive("fy")?;

    let (en, de, mark) = if location == "web" {
        ("Web fatigue resistance", "Ermüdungsfestigkeit des Stegs", "")
    } else {
        ("Weld-throat fatigue resistance", "Ermüdungsfestigkeit des Nahtquerschnitts", "*")
    };
    let demand = range * gamma_ff;
    let category = fatigue(key);
    let capacity = category / gamma_mf;
    let factor = frequent_factor();
    let frequent_limit = factor * fy;
    Ok(vec![
        Row::new("fatigue", en, de, QuantityKind::Stress, demand * 1e6, capacity * 1e6, written(|w| format!("8.10({}): Δσ_C = {category:.0}{mark} MPa. γ_Ff Δσ_E,2 = {} MPa ≤ Δσ_C/γ_Mf = {} MPa.", row + 1, w.n(format_args!("{demand:.2}")), w.n(format_args!("{capacity:.2}"))))),
        Row::new("frequent-range", "Frequent direct stress range", "Häufige Normalspannungsschwingbreite", QuantityKind::Stress, frequent * 1e6, frequent_limit * 1e6, written(|w| format!("Δσ(ψ₁ Q_k) = {} MPa ≤ {} f_y = {} MPa.", w.n(format_args!("{frequent:.2}")), w.n(factor), w.n(format_args!("{frequent_limit:.2}"))))),
    ])
}

/// 🚧 EN 1993-1-9 Table 8.9 detail 1, with the category selected at the thickness boundary of `t89.1.limit`.
pub fn open_stringer_fatigue(q: &Inputs<'_>) -> Outcome {
    if q.t("deck_open_end_basis")? != "confirmed" {
        return Err(Refusal::new("en1993.deck.open-end", &["deck_open_end_basis"], "Confirm the geometry of the open stringer and the direct stress for Table 8.9, detail 1", "Die Geometrie der offenen Längsrippe und die Normalspannung für Tabelle 8.9, Detail 1 bestätigen"));
    }
    let thickness = q.positive("deck_open_thickness")?;
    let category = fatigue(if thickness <= fatigue("t89.1.limit") { "t89.1.thin" } else { "t89.1.thick" });
    nominal_direct_checks(q, q.n("deck_open_range")?, q.n("deck_open_frequent_direct")?, category, written(|w| format!("8.9(1): t = {} mm", w.n(thickness))))
}

/// 🌁 EN 1993-1-9 Table 8.9 detail 2, using the combined cross-girder stress range before damage equivalence.
pub fn continuous_open_stringer_fatigue(q: &Inputs<'_>) -> Outcome {
    if q.t("deck_open_cross_basis")? != "confirmed" {
        return Err(Refusal::new("en1993.deck.open-cross", &["deck_open_cross_basis"], "Confirm that the open stringer is continuous and that the stresses are those in the cross-girder web, for Table 8.9, detail 2", "Bestätigen, dass die offene Längsrippe durchläuft und die Spannungen im Steg des Querträgers gelten, für Tabelle 8.9, Detail 2"));
    }
    let normal = q.n("deck_cross_direct")?;
    let shear = q.n("deck_cross_shear")?;
    let equivalence = q.positive("deck_cross_equivalence")?;

    let combined = 0.5 * (normal + normal.hypot(2.0 * shear));
    let mut rows = nominal_direct_checks(q, equivalence * combined, q.n("deck_open_frequent_direct")?, fatigue("t89.2"), written(|w| format!("8.9(2): Δσ_eq = ½(Δσ + √(Δσ² + 4 Δτ²)) = {} MPa", w.n(format_args!("{combined:.2}")))))?;
    let frequent_shear = q.n("deck_cross_frequent_shear")?;
    let factor = frequent_factor();
    let shear_limit = factor * q.n("fy")? / 3.0_f64.sqrt();
    rows.push(Row::new("frequent-shear", "Frequent shear stress range", "Häufige Schubspannungsschwingbreite", QuantityKind::Stress, frequent_shear * 1e6, shear_limit * 1e6, written(|w| format!("Δτ(ψ₁ Q_k) = {} MPa ≤ {} f_y / √3 = {} MPa.", w.n(format_args!("{frequent_shear:.2}")), w.n(factor), w.n(format_args!("{shear_limit:.2}"))))));
    let between = q.n("deck_between_utilization")?;
    rows.push(Row::ratio("between-stringers", "Separate deck fatigue check between stringers", "Separater Ermüdungsnachweis zwischen den Längsrippen", between, written(|w| format!("EN 1993-2: η = {} ≤ 1.", w.n(format_args!("{between:.3}"))))));
    Ok(rows)
}

fn nominal_direct_checks(q: &Inputs<'_>, equivalent: f64, frequent: f64, category: f64, reference: LocalizedCopy) -> Outcome {
    let demand = q.n("gamma_ff")? * equivalent;
    let capacity = category / q.n("gamma_mf")?;
    let factor = frequent_factor();
    let frequent_limit = factor * q.n("fy")?;
    Ok(vec![
        Row::new("fatigue", "Fatigue resistance", "Ermüdungsfestigkeit", QuantityKind::Stress, demand * 1e6, capacity * 1e6, written(|w| format!("{}. γ_Ff Δσ_E,2 = {} MPa ≤ Δσ_C,red/γ_Mf = {} MPa.", w.of(&reference), w.n(format_args!("{demand:.2}")), w.n(format_args!("{capacity:.2}"))))),
        Row::new("frequent-range", "Frequent direct stress range", "Häufige Normalspannungsschwingbreite", QuantityKind::Stress, frequent * 1e6, frequent_limit * 1e6, written(|w| format!("Δσ(ψ₁ Q_k) = {} MPa ≤ {} f_y = {} MPa.", w.n(format_args!("{frequent:.2}")), w.n(factor), w.n(format_args!("{frequent_limit:.2}"))))),
    ])
}

/// 🚉 EN 1993-1-9 Table 8.8 details 1 to 4 with longitudinal stress ranges in the closed stringer.
pub fn closed_stringer_fatigue(q: &Inputs<'_>) -> Outcome {
    let detail = q.t("closed_connection_detail")?;
    let required_confirmation = if detail == "backed" { "backed-confirmed" } else { "confirmed" };
    let (detail_number, key) = match detail {
        "cutout" | "continuous" => {
            let thickness = q.positive("closed_web_thickness")?;
            let number = if detail == "cutout" { 1 } else { 2 };
            (number, if thickness <= fatigue("t88.1-2.limit") { "t88.1-2.thin" } else { "t88.1-2.thick" })
        }
        "separate" => (3, "t88.3"),
        "backed" => (4, "t88.4"),
        _ => return Err(Refusal::not_offered("closed_connection_detail", detail)),
    };
    closed_stringer_direct_checks(q, required_confirmation, fatigue(key), written(|_| format!("8.8({detail_number})")))
}

/// 🕳️ EN 1993-1-9 Table 8.8 detail 6 using the qualified critical-section stress range.
pub fn closed_stringer_cutout_fatigue(q: &Inputs<'_>) -> Outcome {
    let method = q.t("closed_cutout_method")?;
    let category = match method {
        "vierendeel" | "bridge-method" => fatigue(&format!("t88.6.{method}")),
        _ => return Err(Refusal::not_offered("closed_cutout_method", method)),
    };
    closed_stringer_direct_checks(q, "confirmed", category, LocalizedCopy::new("8.8(6)", "8.8(6)"))
}

/// 🪚 EN 1993-1-9 Table 8.8 detail 5 with the size factor of the qualified Table 8.3 weld group.
pub fn closed_stringer_splice_fatigue(q: &Inputs<'_>) -> Outcome {
    let group = q.t("closed_splice_group")?;
    let category = match group {
        "ground" | "flat" | "as-welded" => fatigue(&format!("t88.5.{group}")),
        _ => return Err(Refusal::not_offered("closed_splice_group", group)),
    };
    let thickness = q.positive("closed_splice_thickness")?;
    let size_factor = bridge_fatigue::size_effect(thickness);
    closed_stringer_direct_checks(q, "confirmed", size_factor * category, written(|w| format!("8.8(5): Δσ_C = {category:.0} MPa; k_s = {}", w.n(format_args!("{size_factor:.4}")))))
}

fn closed_stringer_direct_checks(q: &Inputs<'_>, confirmation: &str, category: f64, reference: LocalizedCopy) -> Outcome {
    if q.t("closed_geometry")? != confirmation {
        return Err(Refusal::new("en1993.closed.basis", &["closed_geometry"], "Confirm geometry, fabrication and stresses of this detail in Table 8.8; for detail 4 also the position of the tack welds of the backing strip", "Geometrie, Ausführung und Spannungen dieses Details nach Tabelle 8.8 bestätigen; bei Detail 4 auch die Lage der Heftnähte der Schweißbadsicherung"));
    }
    nominal_direct_checks(q, q.n("closed_range")?, q.n("closed_frequent")?, category, reference)
}

/// 🛣️ EN 1993-1-9 Table 8.8 details 7 and 8 with the weld-section bending stress.
pub fn closed_stringer_deck_weld_fatigue(q: &Inputs<'_>) -> Outcome {
    if q.t("closed_geometry")? != "confirmed" {
        return Err(Refusal::new("en1993.closed.weld-basis", &["closed_geometry"], "Confirm the geometry of rib and weld and that the moment gives the bending stress in the weld", "Die Geometrie von Rippe und Naht bestätigen und dass das Moment die Biegespannung in der Naht ergibt"));
    }
    let rib = q.positive("closed_weld_rib_thickness")?;
    let throat = q.positive("closed_weld_throat")?;
    let gap = q.n("closed_weld_gap")?;
    let root = q.n("closed_weld_root_face")?;
    let kind = q.t("closed_weld_type")?;
    let (detail, category, thickness) = match kind {
        "recessed" if throat >= rib && gap <= fatigue("t88.7.gap") && root <= fatigue("t88.7.gap") => (7, fatigue("t88.7"), rib),
        "recessed" | "fillet" if gap <= fatigue("t88.8.gap") => (8, fatigue("t88.8"), throat),
        "recessed" | "fillet" => {
            let limit = fatigue("t88.8.gap");
            let limit_de = german_number(limit);
            return Err(Refusal::new("en1993.closed.fit-up", &["closed_weld_gap"], format!("The root gap may be at most {limit} mm for Table 8.8, detail 8"), format!("Der Wurzelspalt darf für Tabelle 8.8, Detail 8 höchstens {limit_de} mm betragen")));
        }
        _ => return Err(Refusal::not_offered("closed_weld_type", kind)),
    };
    let modulus = thickness.powi(2) / 6.0;
    let equivalent = q.n("closed_weld_moment")? / modulus;
    let frequent = q.n("closed_weld_frequent_moment")? / modulus;
    nominal_direct_checks(q, equivalent, frequent, category, written(|w| format!("8.8({detail}): W_w = {} mm²", w.n(format_args!("{modulus:.3}")))))
}

/// 🏷️ The place of the input labels in a sentence, English and German.
const LABEL: (&str, &str) = ("“{label}”", "„{label}“");

/// 🗝️ The inputs that give a lattice factor in one catalogue entry; the wall ratio τ may come from two of them.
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
fn lattice_factor(keys: &LatticeKeys, section: &str, joint: &str, member: &str, [beta, gamma, tau, angle]: [f64; 4]) -> Result<(&'static str, f64), Refusal> {
    let (table, prefix, beta_range, gamma_range) = match section {
        "chs" => ("4.1", "t41", 0.30..=0.60, 12.0..=30.0),
        "rhs" => ("4.2", "t42", 0.40..=0.60, 6.25..=12.5),
        _ => return Err(Refusal::not_offered(keys.section, section)),
    };
    let row = match joint {
        "gap-k" | "overlap-k" => joint,
        "gap-n" | "gap-n-kt" => "gap-n",
        "overlap-n" | "overlap-n-kt" => "overlap-n",
        _ => return Err(Refusal::not_offered(keys.joint, joint)),
    };
    if !matches!(member, "chord" | "vertical" | "diagonal") {
        return Err(Refusal::not_offered(keys.member, member));
    }
    if member == "vertical" && row.ends_with("-k") {
        return Err(Refusal::new("en1993.lattice.vertical", &[keys.member, keys.joint], "A K joint has no vertical; select the chord or a diagonal, or a joint with a vertical", "Ein K-Knoten hat keinen Pfosten; Gurt oder Diagonale wählen oder einen Knoten mit Pfosten"));
    }
    let tau_text = ("the wall ratio τ = tᵢ/t₀", "das Wanddickenverhältnis τ = tᵢ/t₀");
    for (fields, value, range, (en, de)) in [(&[keys.beta][..], beta, beta_range, LABEL), (&[keys.gamma][..], gamma, gamma_range, LABEL), (keys.tau, tau, 0.25..=1.0, tau_text), (&[keys.angle][..], angle, 30.0..=60.0, LABEL)] {
        if !range.contains(&value) {
            let (least, most) = (range.start(), range.end());
            return Err(Refusal::new("en1993.lattice.bounds", fields, format!("For Table {table} {en} must be between {least} and {most}"), format!("Für Tabelle {table} muss {de} zwischen {} und {} liegen", german_number(least), german_number(most))));
        }
    }
    Ok((table, fatigue(&format!("{prefix}.{row}.{member}"))))
}

/// 🔲 EN 1993-1-9:2005 with AC:2009, Tables 4.1 and 4.2 and Eq. (6.3).
pub fn lattice_joint_fatigue(q: &Inputs<'_>) -> Outcome {
    if q.t("lattice_basis")? != "confirmed" {
        return Err(Refusal::new("en1993.lattice.basis", &["lattice_basis"], "Confirm the pinned model in the plane of the truss, the external member loads and a detail of Table 8.7", "Das Gelenkmodell in der Fachwerkebene, die äußeren Stablasten und ein Detail nach Tabelle 8.7 bestätigen"));
    }
    let (table, k_1) = lattice_factor(&LATTICE_JOINT, q.t("lattice_section")?, q.t("lattice_joint")?, q.t("lattice_member")?, [
        q.n("lattice_beta")?, q.n("lattice_gamma")?, q.n("lattice_tau")?, q.n("lattice_angle")?,
    ])?;
    let range = q.non_negative("lattice_range")?;
    let category = q.positive("delta_sigma_c")?;
    let gamma_ff = q.positive("gamma_ff")?;
    let gamma_mf = q.positive("gamma_mf")?;
    let demand = k_1 * gamma_ff * range;
    let capacity = category / gamma_mf;
    Ok(vec![Row::new("fatigue", "Lattice joint fatigue resistance", "Ermüdungsfestigkeit des Fachwerkknotens", QuantityKind::Stress, demand * 1e6, capacity * 1e6, written(|w| format!("{table}: k₁ = {}; k₁ γ_Ff Δσ_E,2 = {} MPa ≤ Δσ_C/γ_Mf = {} MPa.", w.n(format_args!("{k_1:.2}")), w.n(format_args!("{demand:.2}")), w.n(format_args!("{capacity:.2}")))))])
}

/// 🪵 EN 1993-5 §5.2.2: sheet pile bending resistance βB Wel fy/γM0 against MEd.
pub fn sheet_pile_bending(q: &Inputs<'_>) -> Outcome {
    let m_rd = parts_2_6::sheet_pile_bending_rd(q.n("beta_b")?, q.n("w_el")?, q.n("fy")?, q.n("gm0")?);
    let m_ed = q.n("m_ed")?;
    Ok(vec![Row::new("bending", "MEd ≤ MRd = βB Wel fy/γM0", "MEd ≤ MRd = βB Wel fy/γM0", QuantityKind::Moment, m_ed, m_rd, written(|_| format!("MRd = {m_rd:.0} N·mm; MEd = {m_ed:.0} N·mm")))])
}

/// 🪢 EN 1993-1-11 §6.2: cable resistance FRd = min(Fuk/γR, Fk) against FEd.
pub fn cable_tension(q: &Inputs<'_>) -> Outcome {
    let f_rd = parts_2_6::cable_resistance(q.n("f_uk")?, q.n("f_k")?, q.n("gamma_r")?);
    let f_ed = q.n("f_ed")?;
    Ok(vec![Row::new("tension", "FEd ≤ FRd = min(Fuk/γR, Fk)", "FEd ≤ FRd = min(Fuk/γR, Fk)", QuantityKind::Force, f_ed, f_rd, written(|_| format!("FRd = {f_rd:.0} N; FEd = {f_ed:.0} N")))])
}

/// 🗼 EN 1993-3-1 §5: wind-amplified shaft compression NEd κ/(χ A fy/γM1) ≤ 1.
pub fn tower_leg(q: &Inputs<'_>) -> Outcome {
    let u = parts_2_6::tower_leg_utilisation(q.n("n_ed")?, q.n("amplification")?, q.n("chi")?, q.n("area")?, q.n("fy")?, q.n("gm1")?);
    Ok(vec![Row::ratio("compression", "NEd κ/(χ A fy/γM1) ≤ 1", "NEd κ/(χ A fy/γM1) ≤ 1", u, written(|w| format!("{} {}", w.say("utilisation", "Ausnutzung"), w.n(format_args!("{u:.3}")))))])
}

/// 🏗️ EN 1993-1-8 §6.2.8: base plate T-stub compression resistance FC,Rd = fjd beff leff with c = t √(fy/(3 fjd γM0)).
pub fn base_plate(q: &Inputs<'_>) -> Outcome {
    let fjd = parts_2_6::base_plate_fjd(q.n("beta_j")?, q.n("k_j")?, q.n("f_cd")?);
    let c = parts_2_6::base_plate_c(q.n("t_plate")?, q.n("fy")?, fjd, q.n("gm0")?);
    let (b_eff, l_eff) = (q.n("t_flange")? + 2.0 * c, q.n("b_flange")? + 2.0 * c);
    let f_rd = parts_2_6::base_plate_fc_rd(fjd, b_eff, l_eff);
    let f_ed = q.n("f_ed")?;
    Ok(vec![Row::new("bearing", "FEd ≤ FC,Rd = fjd beff leff", "FEd ≤ FC,Rd = fjd beff leff", QuantityKind::Force, f_ed, f_rd, written(|w| format!("fjd = {} N/mm²; c = {} mm; beff = {} mm; leff = {} mm; FC,Rd = {f_rd:.0} N", w.n(format_args!("{fjd:.2}")), w.n(format_args!("{c:.1}")), w.n(format_args!("{b_eff:.1}")), w.n(format_args!("{l_eff:.1}")))))])
}

/// 🚜️ EN 1993-6 §5.7.1: local vertical web stress σoz,Ed = Fz,Ed/(leff tw) with leff = k (Irf/tw)^(1/3) against fy/γM0.
pub fn crane_web(q: &Inputs<'_>) -> Outcome {
    let l_eff = parts_2_6::crane_l_eff(q.n("i_rf")?, q.n("t_web")?);
    let sigma = parts_2_6::crane_sigma_oz(q.n("fz_ed")?, l_eff, q.n("t_web")?);
    let limit = q.n("fy")? / q.n("gm0")?;
    Ok(vec![Row::new("sigma-oz", "σoz,Ed ≤ fy/γM0", "σoz,Ed ≤ fy/γM0", QuantityKind::Stress, sigma, limit, written(|w| format!("leff = {} mm; σoz,Ed = {} N/mm²; fy/γM0 = {} N/mm²", w.n(format_args!("{l_eff:.1}")), w.n(format_args!("{sigma:.2}")), w.n(format_args!("{limit:.2}")))))])
}

/// 🧪️ EN 1993-1-1 §6.2.1(5): von Mises yield criterion (σx/f)² + (σz/f)² − (σx/f)(σz/f) + 3 (τ/f)² ≤ 1.
pub fn von_mises(q: &Inputs<'_>) -> Outcome {
    let u = resistance::von_mises_utilisation(q.n("sigma_x")?, q.n("sigma_z")?, q.n("tau")?, q.n("fy")?, q.n("gm0")?);
    Ok(vec![Row::ratio("yield", "von Mises criterion ≤ 1", "Fließbedingung nach von Mises ≤ 1", u, written(|w| format!("{} {}", w.say("utilisation", "Ausnutzung"), w.n(format_args!("{u:.3}")))))])
}

/// 📐️ EN 1993-1-1 §6.2.9.2: class 3 maximum fibre stress |NEd/A + My,Ed/Wel,y + Mz,Ed/Wel,z| ≤ fy/γM0.
pub fn class3_stress(q: &Inputs<'_>) -> Outcome {
    let u = resistance::class3_utilisation(q.n("n_ed")?, q.n("area")?, q.n("my_ed")?, q.n("w_el_y")?, q.n("mz_ed")?, q.n("w_el_z")?, q.n("fy")?, q.n("gm0")?);
    Ok(vec![Row::ratio("fibre-stress", "σx,Ed ≤ fy/γM0", "σx,Ed ≤ fy/γM0", u, written(|w| format!("{} {}", w.say("utilisation", "Ausnutzung"), w.n(format_args!("{u:.3}")))))])
}

/// 🧱️ EN 1993-1-1 §6.2.9.1: I or H section under axial force and biaxial bending, (My,Ed/MN,y,Rd)^α + (Mz,Ed/MN,z,Rd)^β ≤ 1 (Eq. 6.41).
pub fn biaxial_bending(q: &Inputs<'_>) -> Outcome {
    let (fy, gm0, a_web) = (q.n("fy")?, q.n("gm0")?, q.n("a_web")?);
    let n = (q.n("n_ed")? / resistance::n_pl_rd(q.n("area")?, fy, gm0)).abs();
    let m_n_y = resistance::m_n_y_rd_i(q.n("w_pl_y")? * fy / gm0, n, a_web);
    let m_n_z = resistance::m_n_z_rd_i(q.n("w_pl_z")? * fy / gm0, n, a_web);
    let (alpha, beta) = resistance::biaxial_exponents(0, n);
    let u = resistance::biaxial_utilisation(q.n("my_ed")?, q.n("mz_ed")?, m_n_y, m_n_z, alpha, beta);
    Ok(vec![Row::ratio("interaction", "(My,Ed/MN,y,Rd)^α + (Mz,Ed/MN,z,Rd)^β ≤ 1", "(My,Ed/MN,y,Rd)^α + (Mz,Ed/MN,z,Rd)^β ≤ 1", u, written(|w| format!("n = {}; MN,y,Rd = {m_n_y:.0} N·mm; MN,z,Rd = {m_n_z:.0} N·mm; α = {}; β = {}", w.n(format_args!("{n:.3}")), w.n(format_args!("{alpha:.2}")), w.n(format_args!("{beta:.2}")))))])
}

/// 🛡️ EN 1993-1-5 §7.1: interaction of bending and shear, η̄1 + (1 − Mf,Rd/Mpl,Rd)(2 η̄3 − 1)² ≤ 1.
pub fn bending_shear_interaction(q: &Inputs<'_>) -> Outcome {
    let u = resistance::bending_shear_buckling_utilisation(q.n("m_ed")?, q.n("m_pl_rd")?, q.n("m_f_rd")?, q.n("v_ed")?, q.n("v_bw_rd")?);
    Ok(vec![Row::ratio("interaction", "η̄1 + (1 − Mf,Rd/Mpl,Rd)(2 η̄3 − 1)² ≤ 1", "η̄1 + (1 − Mf,Rd/Mpl,Rd)(2 η̄3 − 1)² ≤ 1", u, written(|w| format!("{} {}", w.say("utilisation", "Ausnutzung"), w.n(format_args!("{u:.3}")))))])
}

/// 🔥️ EN 1993-1-2 §4.2.4 and §4.2.5: critical temperature θcr from μ0 against the unprotected steel temperature at the end of the ISO 834 exposure.
pub fn critical_temperature(q: &Inputs<'_>) -> Outcome {
    let mu0 = fatigue_fire::mu0(q.n("e_fi_d")?, q.n("r_fi_d_0")?);
    let theta_cr = fatigue_fire::theta_critical(mu0);
    let history = fatigue_fire::unprotected_steel_temperature(&fatigue_fire::standard_fire(), q.n("k_sh")?, q.n("am_over_v")?, q.n("t_fire")? * 60.0, fatigue_fire::fire_row("4.2.5.time-step"), q.n("eps_m")?, q.n("eps_f")?);
    let theta = history.last().map_or_else(|| fatigue_fire::fire_row("standard-fire.start"), |(_, theta)| *theta);
    Ok(vec![Row::new("temperature", "θa ≤ θcr", "θa ≤ θcr", QuantityKind::Temperature, UnitId::Celsius.to_si(theta), UnitId::Celsius.to_si(theta_cr), written(|w| format!("μ0 = {}; θcr = {theta_cr:.0} °C; θa = {theta:.0} °C", w.n(format_args!("{mu0:.3}")))))])
}

/// 🛢️ EN 1993-4-3: required wall thickness t = p d/(2 fy/γM0) of a pipe under internal pressure against the provided thickness.
pub fn pipe_hoop(q: &Inputs<'_>) -> Outcome {
    let t_req = misc::hoop_thickness_barlow(q.n("p_int")?, q.n("d_pipe")?, q.n("fy")?, q.n("gm0")?);
    let t = q.n("t_pipe")?;
    Ok(vec![Row::new("thickness", "treq ≤ t", "treq ≤ t", QuantityKind::Length, t_req, t, written(|w| format!("treq = {} mm; t = {} mm", w.n(format_args!("{t_req:.2}")), w.n(format_args!("{t:.2}")))))])
}

/// 🥫️ EN 1993-4-3: Spangler ovalisation Δd/d of a buried pipe against the permissible ratio.
pub fn pipe_ovalisation(q: &Inputs<'_>) -> Outcome {
    let d = q.n("d_pipe")?;
    let delta = misc::spangler_ovalisation(q.n("k_b")?, q.n("w_line")?, d, q.n("e_pipe")?, q.n("i_wall")?, q.n("e_soil")?);
    let limit = q.n("ovalisation_limit")?;
    Ok(vec![Row::new("ovalisation", "Δd/d ≤ limit", "Δd/d ≤ Grenzwert", QuantityKind::Dimensionless, delta / d, limit, written(|w| format!("Δd = {} mm; Δd/d = {}", w.n(format_args!("{delta:.2}")), w.n(format_args!("{:.4}", delta / d)))))])
}

/// 📐 EN 1993-1-8:2005 §3.10.3, a documented single angle connected by one leg and one bolt row.
pub fn angle_one_leg(q: &Inputs<'_>) -> Outcome {
    let resistance = angle_one_leg_formula::angle_resistance(q)?;
    let demand = q.non_negative("angle_one_leg_demand")?;
    Ok(vec![Row::new("net-section", "Net-section tensile resistance", "Nettoquerschnitts-Zugwiderstand", QuantityKind::Force, demand, resistance, written(|w| format!("N_Ed = {} N; N_u,Rd = {} N. {}", w.n(format_args!("{demand:.3}")), w.n(format_args!("{resistance:.3}")), w.say("Other joint and member limit states are not assessed.", "Weitere Anschluss- und Bauteilgrenzzustände sind nicht bewertet."))))])
}
