//! ☀️ Standard crystalline photovoltaic mean peak power.

/// 🔬 The crystalline module technology used for the standard peak estimate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PvCrystallineCell { Mono, Poly }

/// ⚡ Converts retained Table B.2 peak coefficients to 25-year mean power from module area and manufacture year.
pub fn standard_photovoltaic_mean_peak_kw(area_m2: f64, cell: PvCrystallineCell, manufacture_year: u16) -> Option<f64> {
    if !area_m2.is_finite() || area_m2 <= 0.0 || manufacture_year == 0 { return None; }
    let specific_kw_m2 = match (cell, manufacture_year <= 2016) {
        (PvCrystallineCell::Mono, true) => 0.135,
        (PvCrystallineCell::Mono, false) => 0.182,
        (PvCrystallineCell::Poly, true) => 0.125,
        (PvCrystallineCell::Poly, false) => 0.166,
    };
    let result = area_m2 * specific_kw_m2 * 0.9;
    (result.is_finite() && result > 0.0).then_some(result)
}
