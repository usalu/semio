//! 🧲️ Behaviour factor and support action effects for non-isolated welded steel pipelines.

pub struct Assessment {
    pub maximum_q: f64,
    pub selected_q: Option<f64>,
    pub amplification: Option<f64>,
    pub support: Option<(f64, f64)>,
}

/// 🧮️ Uses the selected admissible pipeline factor to amplify the matching support action effect.
pub fn assess(scope: &str, source: &str, dimensions: Option<(f64, f64)>, selected_q: Option<f64>,
    support_force: Option<f64>, support_resistance: Option<f64>) -> Option<Assessment>
{
    let (radius, thickness) = dimensions?;
    if scope != "welded" || source.trim().is_empty() || !radius.is_finite() || !thickness.is_finite()
        || thickness <= 0.0 || radius <= thickness {
        return None;
    }
    let ratio = radius / thickness;
    let maximum_q = if ratio < 50.0 { 3.0 } else if ratio < 100.0 { 2.0 } else { 1.5 };
    let selected_q = selected_q.filter(|value| value.is_finite() && *value >= 1.0);
    let amplification = selected_q.filter(|q| *q <= maximum_q).map(|q| (1.0 + q) / 2.0);
    let support = (|| {
        let force = support_force.filter(|value| value.is_finite() && *value >= 0.0)?;
        let resistance = support_resistance.filter(|value| value.is_finite() && *value >= 0.0)?;
        let demand = force * amplification?;
        demand.is_finite().then_some((demand, resistance))
    })();
    Some(Assessment { maximum_q, selected_q, amplification, support })
}
