//! 📅 Slovenian national monthly installed fan power method.
//! @see https://www.gov.si/assets/ministrstva/MOP/MNVP/Dokumenti/Graditev/TSG-1-004_2022_ure.pdf

pub fn monthly_energy_kwh(scope: &str, reference: &str, year: u32, month: u32, hours: Option<f64>, supply: Option<f64>, extract: Option<f64>, factor: Option<f64>) -> Option<f64> {
    if scope != "slovenianSimplified" || reference.trim().is_empty() || year == 0 { return None; }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month { 1 | 3 | 5 | 7 | 8 | 10 | 12 => 31, 4 | 6 | 9 | 11 => 30, 2 if leap => 29, 2 => 28, _ => return None };
    let (hours, supply, extract, factor) = (hours?, supply?, extract?, factor?);
    if ![hours, supply, extract, factor].iter().all(|v| v.is_finite() && *v >= 0.0) || hours > f64::from(days * 24) || ![1.0, 0.95, 0.85, 0.65].contains(&factor) { return None; }
    let energy = hours * (supply + extract) * factor;
    energy.is_finite().then_some(energy)
}

/// 📅 Sum the year only when all twelve monthly calculations are valid.
pub fn annual_energy_kwh(monthly: [Option<f64>; 12]) -> Option<f64> {
    let total = monthly.into_iter().try_fold(0.0, |sum, value| value.map(|value| sum + value))?;
    total.is_finite().then_some(total)
}
