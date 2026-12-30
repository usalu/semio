//! 🛢️ Circular tank wind and specified internal pressure actions from EN 1991-4:2006 Annex B.

use super::*;

pub(super) fn wind(c: &Case) -> R {
    let internal = match c.s("tank_wind_enclosure")? {
        "open_tank" | "open_basin" => -0.6,
        "small_vents" => -0.4,
        enclosure => return Err(Refusal::not_offered("tank_wind_enclosure", enclosure)),
    };
    let external = c.finite("tank_wind_cpe")?;
    let external_q = c.non_negative("tank_wind_qe")?;
    let internal_q = c.non_negative("tank_wind_qi")?;
    let external_wind = external_q * external;
    let internal_wind = internal_q * internal;
    let net_wind = external_wind - internal_wind;
    if !net_wind.is_finite() {
        return Err(overflow(&["tank_wind_cpe", "tank_wind_qe", "tank_wind_qi"]));
    }
    Ok(vec![
        Outcome::info("c_pi", "Internal wind pressure coefficient c_pi", "Innendruckbeiwert für Wind c_pi", QuantityKind::Dimensionless, internal),
        Outcome::info("external_wind", "External wind pressure w_e", "Äußerer Winddruck w_e", QuantityKind::Pressure, external_wind),
        Outcome::info("internal_wind", "Internal wind pressure w_i", "Innerer Winddruck w_i", QuantityKind::Pressure, internal_wind),
        Outcome::info("net_wind", "Net wind pressure w_e − w_i", "Netto-Winddruck w_e − w_i", QuantityKind::Pressure, net_wind)
            .steps("The external coefficient represents the selected surface and location. Use the applicable catch-basin adjustment when assessing a sheltered shell.")
            .steps_de("Der Außendruckbeiwert gilt für die betrachtete Fläche und Stelle. Für eine abgeschirmte Tankwand die Anpassung infolge des Auffangbeckens berücksichtigen."),
    ])
}

pub(super) fn specified_pressure(c: &Case) -> R {
    let (en, de) = match c.s("tank_pressure_situation")? {
        "operation" => ("Operating pressures, B.2.2(1).", "Betriebsdrücke, B.2.2(1)."),
        "test" => ("Test pressures, B.2.2(2).", "Prüfdrücke, B.2.2(2)."),
        situation => return Err(Refusal::not_offered("tank_pressure_situation", situation)),
    };
    let min = c.finite("tank_pressure_min")?;
    let max = c.finite("tank_pressure_max")?;
    let range = max - min;
    if !range.is_finite() {
        return Err(overflow(&["tank_pressure_min", "tank_pressure_max"]));
    }
    if min > max {
        return Err(Refusal::new("input.inconsistent", &["tank_pressure_min", "tank_pressure_max"], "The minimum pressure must not be higher than the maximum pressure", "Der minimale Druck darf nicht höher als der maximale sein"));
    }
    Ok(vec![
        Outcome::info("min_pressure", "Minimum internal gauge pressure", "Minimaler innerer Relativdruck", QuantityKind::Pressure, min).steps(en).steps_de(de),
        Outcome::info("max_pressure", "Maximum internal gauge pressure", "Maximaler innerer Relativdruck", QuantityKind::Pressure, max).steps(en).steps_de(de),
        Outcome::info("pressure_range", "Span between the specified pressure limits", "Spanne zwischen den festgelegten Druckgrenzen", QuantityKind::Pressure, range),
    ])
}
