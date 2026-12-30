//! 🌉️ EN 1995 bridge catalogue.
use super::*;
pub use semio_s_artifact_norm_en1995_kernel_primitives::bridges::*;
fn t120(c: &Case) -> R {
    let (l, ei, m, z) = (c.n("span_m")?, c.n("ei_nm2")?, c.n("mass_kg_m")?, c.n("zeta")?);
    let f1 = bridge_f1(l, ei, m);
    let big_m = m * l / 2.0;
    let npeds = match c.opt("crowd_density") {
        Some(density) => c.most("n_peds", density * l * c.n("deck_width_m")?),
        None => c.opt("n_peds").ok_or_else(|| Refusal::missing_any(&["crowd_density", "n_peds"]))?,
    };
    let a1v = single_pedestrian_acceleration(f1, big_m, z, true);
    let a1h = single_pedestrian_acceleration(f1, big_m, z, false);
    let (av, ah) = (group_acceleration(a1v, npeds, true), group_acceleration(a1h, npeds, false));
    let persons = npeds.max(PEDESTRIAN_GROUP);
    let limit = |id: &str| ndp_number(id, c.annex);
    let (lim_v, lim_h) = (limit("ndp.en1990.a2.footbridge.acc_v"), limit(if c.choice("comfort", &["normal", "crowd"])? == "crowd" { "ndp.en1990.a2.footbridge.acc_h_crowd" } else { "ndp.en1990.a2.footbridge.acc_h" }));
    let (band_v, band_h) = (limit("ndp.en1991.2.footbridge-band-vertical-max"), limit("ndp.en1991.2.footbridge-band-horizontal-max"));
    let lateral = c.opt("f_lat_hz");
    let (skip_v, skip_h) = (f1 > band_v, lateral.is_some_and(|f_lat| f_lat > band_h));
    let above = |skip: bool, band: f64| if skip { said(|f| format!(" (above {} Hz, no check)", f(band)), |f| format!(" (über {} Hz, kein Nachweis)", f(band))) } else { loc("", "") };
    let horizontal = Outcome::accel("a_hor", "Horizontal acceleration (7.3)", "Horizontale Beschleunigung (7.3)", if skip_h { 0.0 } else { ah }, lim_h, said(|f| format!("a_hor = {} m/s² of {} persons{}", f(ah), f(persons), above(skip_h, band_h).en), |f| format!("a_hor = {} m/s² von {} Personen{}", f(ah), f(persons), above(skip_h, band_h).de)));
    let mut out = vec![
        Outcome::info("f1", "First vertical frequency f₁", "Erste vertikale Eigenfrequenz f₁", QuantityKind::Dimensionless, f1, both(|f| format!("f₁ = {} Hz", f(f1)))),
        Outcome::accel("a_vert", "Vertical acceleration (7.3)", "Vertikale Beschleunigung (7.3)", if skip_v { 0.0 } else { av }, lim_v, said(|f| format!("a_vert = {} m/s² of {} persons{}", f(av), f(persons), above(skip_v, band_v).en), |f| format!("a_vert = {} m/s² von {} Personen{}", f(av), f(persons), above(skip_v, band_v).de))),
        if lateral.is_some() { horizontal } else { horizontal.open("the lateral frequency is not entered, so it is not known whether this check applies", "die horizontale Eigenfrequenz ist nicht eingegeben, daher ist offen, ob dieser Nachweis gilt") },
    ];
    if c.choice("crowd_model", &["en1995-2", "setra"])? == "setra" {
        let (d, b) = (c.n("crowd_density")?, c.n("deck_width_m")?);
        let a = crowd_acceleration(l, b, d, f1, m, z);
        out.push(Outcome::accel("a_crowd", "Vertical acceleration under crowd loading", "Vertikale Beschleunigung unter Menschenmenge", a, c.o_least("a_limit", lim_v), said(|f| format!("n = {} persons, ψ = {}, a = 2 p b/(π ξ m) = {} m/s²", f(d * l * b), f(crowd_psi(f1)), f(a)), |f| format!("n = {} Personen, ψ = {}, a = 2 p b/(π ξ m) = {} m/s²", f(d * l * b), f(crowd_psi(f1)), f(a)))).held(!skip_v && (f1 > ndp_common("ndp.en1995.bridge.crowd-psi-full-to") || d >= 1.0), CROWD_MODEL));
    }
    Ok(out)
}

/// 📉 Miner damage n/N of `cycles` at the stress range `ds` in N/mm² on the S-N curve N = 10^(a − b·log₁₀ Δσ).
pub fn miner_damage(sn_a: f64, sn_b: f64, ds: f64, cycles: f64) -> f64 {
    cycles / 10f64.powf(sn_a - sn_b * ds.max(1e-9).log10())
}

/// 📉 The S-N parameters a and b of a detail whose own values are not entered: an assumption of this repository (`ndp.en1995.fatigue.sn-a`, `ndp.en1995.fatigue.sn-b`), no norm value.
pub fn sn_curve(a: Option<f64>, b: Option<f64>) -> (f64, f64) {
    (a.unwrap_or_else(|| ndp_common("ndp.en1995.fatigue.sn-a")), b.unwrap_or_else(|| ndp_common("ndp.en1995.fatigue.sn-b")))
}

fn t121(c: &Case) -> R {
    let ((a, b), years, cut) = ((c.n("sn_a")?, c.n("sn_b")?), c.n("years")?, c.n("ds_cut")?);
    let mut blocks = Vec::new();
    for k in 1..=6 {
        let (range, count) = (format!("ds{k}"), format!("n{k}"));
        if c.opt(&range).is_some() || c.opt(&count).is_some() {
            let (ds, n) = (c.n(&range)?, c.n(&count)?);
            blocks.push((k, if ds < cut { 0.0 } else { miner_damage(a, b, ds, n * years) }));
        }
    }
    if blocks.is_empty() {
        return Err(Refusal::new("input.missing", &["ds1", "n1"], "Enter at least one load block with its stress range and number of cycles", "Mindestens einen Lastblock mit Spannungsschwingbreite und Lastspielzahl angeben"));
    }
    let damage: f64 = blocks.iter().map(|b| b.1).sum();
    let mut out = vec![Outcome::ratio("miner", "Fatigue damage sum (Miner)", "Schädigungssumme (Miner)", damage, miner_limit(), said(|f| format!("D = Σ n_i/N_i = {} over {} blocks and {} years, N = 10^({} − {}·log Δσ)", f(damage), blocks.len(), f(years), f(a), f(b)), |f| format!("D = Σ n_i/N_i = {} über {} Blöcke und {} Jahre, N = 10^({} − {}·log Δσ)", f(damage), blocks.len(), f(years), f(a), f(b))))];
    out.extend(blocks.iter().map(|(k, d)| Outcome::info(&format!("damage_{k}"), &format!("Damage of block {k}"), &format!("Schädigung Block {k}"), QuantityKind::Dimensionless, *d, both(|f| format!("D_{k} = {}", f(*d))))));
    if damage > 0.0 {
        out.push(Outcome::info("life_years", "Fatigue life until the limit of D", "Ermüdungslebensdauer bis zur Grenze von D", QuantityKind::Time, years * miner_limit() / damage * 31_557_600.0, said(|f| format!("{} years", f(years * miner_limit() / damage)), |f| format!("{} Jahre", f(years * miner_limit() / damage)))));
    }
    Ok(out)
}

fn t122(c: &Case) -> R {
    let loss = match c.together(["loss_relax", "loss_creep", "loss_mc"])? {
        Some(stages) => 1.0 - stages.iter().map(|stage| 1.0 - stage).product::<f64>(),
        None => c.opt("loss").ok_or_else(|| Refusal::missing_any(&["loss", "loss_relax", "loss_creep", "loss_mc"]))?,
    };
    let sp = c.n("sigma_p_0")? * (1.0 - loss);
    let mut out = vec![Outcome::stress("prestress_min", "Minimum prestress after losses", "Mindestvorspannung nach Verlusten", ndp_common("ndp.en1995.deck.min-prestress"), sp, said(|f| format!("σ_p,min = {} N/mm² after a loss of {}", f(sp), f(loss)), |f| format!("σ_p,min = {} N/mm² nach einem Verlust von {}", f(sp), f(loss))))];
    if let Some(tau) = c.opt("tau_h") {
        let mu = c.n("mu")?;
        let held = mu * sp;
        out.push(Outcome::stress("friction", "Friction against slip", "Reibung gegen Gleiten", tau, held, both(|f| format!("μ σ_p = {} · {} = {} N/mm²", f(mu), f(sp), f(held)))));
    }
    if let Some([q, a]) = c.together(["wheel_n", "contact_mm"])? {
        let bef = a + 2.0 * c.n("deck_depth")?;
        out.push(Outcome::stress("wheel_spread", "Wheel load spread (b_ef unverified)", "Radlastverteilung (b_ef ungeprüft)", q / (bef * a), c.n("f_c_90_d")?, said(|f| format!("b_ef = a + 2h = {} mm; unverified: the formula of Annex A.2 is not in the specification of this program, the plate action is not modelled", f(bef)), |f| format!("b_ef = a + 2h = {} mm; ungeprüft: die Formel des Anhangs A.2 steht nicht in der Spezifikation dieses Programms, die Plattenwirkung ist nicht modelliert", f(bef)))).open("the effective width b_ef = a + 2h is a formula of this program", "die mitwirkende Breite b_ef = a + 2h ist eine Formel dieses Programms"));
    }
    if ["bar_spacing", "bar_area", "f_bar_d", "plate_a"].iter().any(|key| c.opt(key).is_some()) {
        let force = c.n("sigma_p_0")? * c.n("bar_spacing")? * c.n("deck_depth")?;
        if let Some([area, fbar]) = c.together(["bar_area", "f_bar_d"])? {
            out.push(Outcome::force("bar_force", "Bar force against bar resistance", "Stabkraft gegen Stabwiderstand", force, area * fbar, both(|f| format!("P = σ_p,0 s h = {} N", f(force)))));
        }
        if let Some(plate) = c.opt("plate_a") {
            let bearing = Outcome::stress("plate_bearing", "Anchor plate bearing on the laminations", "Pressung der Ankerplatte auf den Lamellen", force / plate, c.o_least("k_c90", ndp_common("ndp.en1995.deck.k-c90")) * c.o("f_c_90_d", 1.0), both(|f| format!("σ_c,90 = P/A = {} N/mm²", f(force / plate))));
            out.push(if c.opt("f_c_90_d").is_some() { bearing } else { bearing.open("the design strength f_c,90,d is not entered", "die Bemessungsfestigkeit f_c,90,d ist nicht eingegeben") });
        }
    }
    Ok(out)
}

/// 🔩️ Several fasteners of a bridge connection that are counted in full.
const FULL_COUNT: (&str, &str) = (
    "every fastener is counted in full, but fasteners in a row carry less than their number (n_ef of EN 1995-1-1 8.1.2)",
    "jedes Verbindungsmittel zählt voll, aber hintereinander liegende tragen weniger als ihre Anzahl (n_ef nach EN 1995-1-1 8.1.2)",
);

fn t123(c: &Case) -> R {
    let rd = c.n("kmod")? * c.n("f_v_rk")? * c.n("n")? / gamma_m_for(c.annex, "connection", false).unwrap_or(f64::NAN);
    Ok(vec![Outcome::force("bridge_connection", "Bridge connection resistance", "Verbindungstragfähigkeit Brücke", c.n("f_ed")?, rd, both(|f| format!("F_Rd = {} N", f(rd)))).held(c.n("n")? > 1.0, FULL_COUNT)])
}

fn t124(c: &Case) -> R {
    let mut out = Vec::new();
    for (entered, check) in [("span_m", t120 as fn(&Case) -> R), ("ds1", t121), ("sigma_p_0", t122), ("f_v_rk", t123)] {
        if c.opt(entered).is_some() {
            out.extend(check(c)?);
        }
    }
    if out.is_empty() { Err(Refusal::new("input.missing-any", &["span_m", "ds1", "sigma_p_0", "f_v_rk"], "Enter the values of at least one bridge check; each check starts with one of these: {label}", "Die Werte mindestens eines Brückennachweises angeben; jeder Nachweis beginnt mit einer dieser Eingaben: {label}")) } else { Ok(out) }
}

/// 🗂 Catalogue rows of the bridge group.
pub const ENTRIES: &[Entry] = &[
    Entry { id: "T-66", part: "EN 1995-2", clause: "7.4", en: "Walking excitation of footbridges", de: "Fußgängeranregung von Fußgängerbrücken", inputs: &["span_m", "ei_nm2", "mass_kg_m", "zeta", "n_peds", "comfort", "deck_width_m", "crowd_density", "crowd_model", "a_limit", "f_lat_hz"], eval: t120 },
    Entry { id: "T-120", part: "EN 1995-2", clause: "7.2", en: "Pedestrian dynamics", de: "Fußgängerdynamik", inputs: &["span_m", "ei_nm2", "mass_kg_m", "zeta", "n_peds", "comfort", "deck_width_m", "crowd_density", "crowd_model", "a_limit", "f_lat_hz"], eval: t120 },
    Entry { id: "T-121", part: "EN 1995-2", clause: "6.2", en: "Fatigue", de: "Ermüdung", inputs: &["sn_a", "sn_b", "ds1", "n1", "ds2", "n2", "ds3", "n3", "years", "ds_cut", "ds4", "n4", "ds5", "n5", "ds6", "n6"], eval: t121 },
    Entry { id: "T-122", part: "EN 1995-2", clause: "Annex A", en: "Stress-laminated decks", de: "Vorgespannte Brettstapeldecks", inputs: &["sigma_p_0", "loss", "loss_relax", "loss_creep", "loss_mc", "tau_h", "mu", "bar_spacing", "deck_depth", "bar_area", "f_bar_d", "plate_a", "span_m", "deck_width_m", "wheel_n", "contact_mm", "f_c_90_d"], eval: t122 },
    Entry { id: "T-123", part: "EN 1995-2", clause: "6.1", en: "Connections in bridges", de: "Verbindungen in Brücken", inputs: &["kmod", "f_v_rk", "n", "f_ed"], eval: t123 },
    Entry { id: "T-124", part: "EN 1995-2", clause: "7", en: "Combined bridge assessment", de: "Gesamtnachweis Brücke", inputs: &["span_m", "ei_nm2", "mass_kg_m", "ds1", "n1", "n_peds", "zeta", "comfort", "deck_width_m", "crowd_density", "crowd_model", "a_limit", "f_lat_hz", "ds2", "n2", "ds3", "n3", "ds4", "n4", "ds5", "n5", "ds6", "n6", "sn_a", "sn_b", "years", "ds_cut", "sigma_p_0", "loss", "loss_relax", "loss_creep", "loss_mc", "tau_h", "mu", "bar_spacing", "deck_depth", "bar_area", "f_bar_d", "plate_a", "wheel_n", "contact_mm", "f_c_90_d", "kmod", "f_v_rk", "n", "f_ed"], eval: t124 },
];
