//! 🌉️ Timber bridges of EN 1995-2 as catalogue entries T-66, T-120 … T-124: footbridge vibration, fatigue, stress-laminated decks, connections and the combined bridge assessment. Units: N, mm, N/mm², SI for dynamics. See [`super`].

use semio_s_plugin_norm_compliance::ndp_common;
use std::f64::consts::PI;

/// 🌊 First vertical bending frequency f₁ = π/(2ℓ²)·√(EI/m) of a simply supported span (ℓ in m, EI in N·m², m in kg/m).
pub fn bridge_f1(span: f64, ei: f64, mass: f64) -> f64 {
    PI / (2.0 * span * span) * (ei / mass).sqrt()
}

/// 🚶 Acceleration of one pedestrian a₁ = 200/(M·ζ) (1.0–2.5 Hz), 100/(M·ζ) (2.5–5 Hz) vertical and 50/(M·ζ) horizontal (EN 1995-2 7.3).
pub fn single_pedestrian_acceleration(f1: f64, modal_mass: f64, zeta: f64, vertical: bool) -> f64 {
    let k = if !vertical {
        ndp_common("ndp.en1995.bridge.pedestrian-horizontal")
    } else if f1 <= ndp_common("ndp.en1995.bridge.pedestrian-vertical-step") {
        ndp_common("ndp.en1995.bridge.pedestrian-vertical-low")
    } else {
        ndp_common("ndp.en1995.bridge.pedestrian-vertical-high")
    };
    k / (modal_mass * zeta)
}

/// 🚶 Harmonic-crowd frequency weighting ψ of the first vertical harmonic: 0 below 0.5 Hz, linear to 1 at 1 Hz, 1 up to 1.7 Hz, linear to 0 at 2.1 Hz; the second harmonic is not modelled (Sétra/HIVOSS style model, to be confirmed against EN 1995-2 7.3 and the national annex).
pub fn crowd_psi(f1: f64) -> f64 {
    let (start, from, to, end) = (ndp_common("ndp.en1995.bridge.crowd-psi-start"), ndp_common("ndp.en1995.bridge.crowd-psi-full-from"), ndp_common("ndp.en1995.bridge.crowd-psi-full-to"), ndp_common("ndp.en1995.bridge.crowd-psi-end"));
    if f1 < start || f1 > end { 0.0 } else if f1 < from { (f1 - start) / (from - start) } else if f1 <= to { 1.0 } else { (end - f1) / (end - to) }
}

/// 🚶 Resonant vertical acceleration in m/s² of a simply supported footbridge under a harmonic crowd of `density` persons/m² on a deck `width` wide: p = d·280 N·10.8·√(ξ/n)·ψ per m² with n = d·ℓ·b persons, a = 2·p·b/(π·ξ·m).
pub fn crowd_acceleration(span: f64, width: f64, density: f64, f1: f64, mass: f64, zeta: f64) -> f64 {
    let n = density * span * width;
    if n <= 0.0 {
        return 0.0;
    }
    let p = density * ndp_common("ndp.en1995.bridge.crowd-force") * ndp_common("ndp.en1995.bridge.crowd-factor") * (zeta / n).sqrt() * crowd_psi(f1);
    2.0 * p * width / (PI * zeta * mass)
}

/// 👥️ The share of the acceleration of one pedestrian that each member of a group adds (EN 1995-2 Annex B): the factor of a_vert,n or of a_hor,n.
pub fn crowd_share(vertical: bool) -> f64 {
    ndp_common(if vertical { "ndp.en1995.bridge.crowd-share-vertical" } else { "ndp.en1995.bridge.crowd-share-horizontal" })
}

/// 👥️ The persons of a distinct group (EN 1995-2 Annex B.2): the least number an acceleration is calculated for.
pub const PEDESTRIAN_GROUP: f64 = 13.0;

/// 👥️ The acceleration of `persons` pedestrians from that `single` one: [`crowd_share`] of it for each, at least for the [`PEDESTRIAN_GROUP`].
pub fn group_acceleration(single: f64, persons: f64, vertical: bool) -> f64 {
    crowd_share(vertical) * single * persons.max(PEDESTRIAN_GROUP)
}

/// 🚶️ A crowd beyond the first vertical harmonic or the density of the model.
pub const CROWD_MODEL: (&str, &str) = (
    "the crowd model holds for the first vertical harmonic and for less than 1 person/m²; above 1.7 Hz the second harmonic and from 1 person/m² the synchronous walking give more",
    "das Modell der Menschenmenge gilt für die erste vertikale Harmonische und weniger als 1 Person/m²; über 1,7 Hz gibt die zweite Harmonische und ab 1 Person/m² das synchrone Gehen mehr",
);

/// 〰️ The damping ratio of a bridge member without an entered one: timber without mechanical joints (EN 1995-2 7).
pub fn default_damping() -> f64 {
    ndp_common("ndp.en1995.bridge.damping")
}

/// 📉️ The largest damage sum D of EN 1995-2 Annex A.
pub fn miner_limit() -> f64 {
    ndp_common("ndp.en1995.fatigue.miner-limit")
}

/// 👥️ The share of the crowd load that the fatigue load of a footbridge takes (EN 1995-2 Annex A).
pub fn fatigue_crowd_share() -> f64 {
    ndp_common("ndp.en1995.fatigue.crowd-share")
}

