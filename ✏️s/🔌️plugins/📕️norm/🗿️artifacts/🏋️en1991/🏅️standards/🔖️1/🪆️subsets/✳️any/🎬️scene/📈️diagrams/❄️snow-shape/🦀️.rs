//! ❄️ Snow shape diagrams: the roof of every roof area drawn in section (monopitch, duopitch, multi-span or cylindrical as the model holds it) with the snow load arrangements of EN 1991-1-3 5.3 on top of it, the μ₁ and μ₂ ordinates, the drift at an obstruction or parapet, each with its table twin.

use super::*;
use part_1_3::{mu_2, mu_3, obstruction_drift, roof_mu, shape_mu, slope_mu};

const POINTS: usize = 33;
const LOAD_SCALE: f64 = 0.08;

type Profile = Box<dyn Fn(f64) -> f64>;

struct Shape {
    span: f64,
    roof: Profile,
    cases: Vec<(&'static str, &'static str, &'static str, Profile)>,
}

fn rise(span: f64, pitch_deg: f64) -> f64 {
    span * pitch_deg.clamp(0.0, 60.0).to_radians().tan()
}

fn monopitch(span: f64, pitch: f64, mu: f64) -> Shape {
    let h = rise(span, pitch);
    Shape { span, roof: Box::new(move |x| h * x / span), cases: vec![("uniform", "μ₁ on the whole roof", "μ₁ auf dem ganzen Dach", Box::new(move |_| mu))] }
}

fn duopitch(span: f64, pitch: f64, mu: f64) -> Shape {
    let h = rise(span / 2.0, pitch);
    let roof = move |x: f64| h * (1.0 - ((x - span / 2.0).abs() / (span / 2.0)).min(1.0));
    Shape {
        span,
        roof: Box::new(roof),
        cases: vec![
            ("uniform", "(i) μ₁ on both slopes", "(i) μ₁ auf beiden Dachflächen", Box::new(move |_| mu)),
            ("drift", "(ii) 0.5·μ₁ and μ₁ (drift)", "(ii) 0,5·μ₁ und μ₁ (Verwehung)", Box::new(move |x| if x < span / 2.0 { 0.5 * mu } else { mu })),
        ],
    }
}

fn multispan(span: f64, pitch: f64, mu1: f64, mu2: f64) -> Shape {
    let bay = span / 2.0;
    let h = rise(bay / 2.0, pitch);
    let roof = move |x: f64| {
        let local = (x % bay) / bay;
        h * (1.0 - (2.0 * local - 1.0).abs()).max(0.0)
    };
    let valley = move |x: f64| {
        let near = (1.0 - ((x - bay).abs() / (bay / 2.0)).min(1.0)).max(0.0);
        mu1 + (mu2 - mu1) * near
    };
    Shape { span, roof: Box::new(roof), cases: vec![("uniform", "μ₁ on the slopes", "μ₁ auf den Dachflächen", Box::new(move |_| mu1)), ("valley", "μ₂ in the valley", "μ₂ in der Kehle", Box::new(valley))] }
}

fn cylindrical(span: f64, pitch: f64, mu3: f64) -> Shape {
    let h = rise(span, pitch).min(span / 4.0);
    let roof = move |x: f64| h * (1.0 - (2.0 * x / span - 1.0).powi(2)).max(0.0);
    Shape { span, roof: Box::new(roof), cases: vec![("uniform", "μ₃ on the whole roof", "μ₃ auf dem ganzen Dach", Box::new(move |_| mu3)), ("half", "0.5·μ₃ on one side", "0,5·μ₃ auf einer Seite", Box::new(move |x| if x < span / 2.0 { 0.5 * mu3 } else { mu3 }))] }
}

fn flat_with_drift(span: f64, mu: f64, peak: f64, length: f64) -> Shape {
    Shape { span, roof: Box::new(|_| 0.0), cases: vec![("uniform", "μ₁ on the whole roof", "μ₁ auf dem ganzen Dach", Box::new(move |_| mu)), ("drift", "drift at the obstruction", "Verwehung am Hindernis", Box::new(move |x| (mu + (peak - mu) * (1.0 - x / length).max(0.0)).max(mu)))] }
}

fn shape_of(d: &En1991Snapshot, r: &model::RoofArea) -> Shape {
    let span = d.width.max(2.0);
    let sk = part_1_3::design_ground_snow_pa(d.annex, &d.snow_zone, d.altitude, d.en_sk).unwrap_or(0.0);
    let kind = r.roof_type.as_str();
    if kind.contains("cylind") {
        let mu = mu_3(rise(span, r.pitch_deg).min(span / 4.0), span);
        return cylindrical(span, r.pitch_deg, mu);
    }
    if r.multi_span || kind.contains("multi") {
        return multispan(span * 2.0, r.pitch_deg, slope_mu(d, r), mu_2(r.pitch_deg).min(SNOW_MU2_CAP));
    }
    let obstruction = if r.has_parapet { r.parapet_height.max(r.drift_obstruction_height) } else { r.drift_obstruction_height };
    if kind.contains("flat") || r.pitch_deg < 1.0 {
        let (_, peak, length) = obstruction_drift(obstruction.max(0.0), sk, d.annex);
        let mu = shape_mu(kind, r.pitch_deg, r.has_parapet, r.parapet_height, 0.0, false, sk, d.annex);
        return flat_with_drift(span, mu, if obstruction > 0.0 { peak } else { mu }, length);
    }
    if kind.contains("mono") { monopitch(span, r.pitch_deg, slope_mu(d, r)) } else { duopitch(span, r.pitch_deg, slope_mu(d, r)) }
}

fn diagram_of(d: &En1991Snapshot, report: &CheckReport, r: &model::RoofArea) -> Diagram2d {
    let shape = shape_of(d, r);
    let grid: Vec<f64> = (0..POINTS).map(|i| shape.span * i as f64 / (POINTS - 1) as f64).collect();
    let roof: Vec<Xy> = grid.iter().map(|x| [*x, (shape.roof)(*x)]).collect();
    let tones = [(Tone::Info, Dash::Solid), (Tone::Warning, Dash::Dashed)];
    let mut series = vec![line("roof", "Roof section", "Dachschnitt", roof.clone(), Tone::Neutral, 3.0, Dash::Solid)];
    let mut columns = vec![column("Position x", "Lage x", "m", grid.clone()), column("Roof height", "Dachhöhe", "m", roof.iter().map(|q| q[1]).collect())];
    for (index, (key, en, de, mu)) in shape.cases.iter().enumerate() {
        let top: Vec<Xy> = grid.iter().map(|x| [*x, (shape.roof)(*x) + mu(*x) * shape.span * LOAD_SCALE]).collect();
        let (tone, dash) = tones[index.min(1)];
        series.push(line(&format!("load-{key}"), en, de, top, tone, 2.0, dash));
        columns.push(column(&format!("μ — {en}"), &format!("μ — {de}"), "1", grid.iter().map(|x| mu(*x)).collect()));
    }
    let ridge = roof.iter().copied().fold([0.0, f64::MIN], |best, q| if q[1] > best[1] { q } else { best });
    let sk = part_1_3::design_ground_snow_pa(d.annex, &d.snow_zone, d.altitude, d.en_sk).unwrap_or(0.0);
    let mu = roof_mu(d, r, sk);
    Diagram2d {
        id: format!("snow-shape:{}", r.id),
        title: loc(&format!("Snow on the roof {} ({})", r.id, checks::catalogue::form_word("roofType", &r.roof_type, false)), &format!("Schnee auf dem Dach {} ({})", r.id, checks::catalogue::form_word("roofType", &r.roof_type, true))),
        description: loc("Roof section with the snow load arrangements of EN 1991-1-3 5.3: the thin line is the roof, the lines above it add the snow load ordinate μ·s_k scaled to the span; μ₁ of the pitch, μ₂ in the valleys of multi-span roofs, μ₃ of cylindrical roofs and the drift at an obstruction.", "Dachschnitt mit den Schneelastanordnungen nach EN 1991-1-3 5.3: die dicke Linie ist das Dach, die Linien darüber tragen die Schneelastordinate μ·s_k im Maßstab der Spannweite auf; μ₁ der Neigung, μ₂ in den Kehlen mehrfeldriger Dächer, μ₃ zylindrischer Dächer und die Verwehung am Hindernis."),
        axes: vec![axis("Position x", "Lage x", QuantityKind::Length, "m", AxisScale::Linear, None), axis("Height", "Höhe", QuantityKind::Length, "m", AxisScale::Linear, None)],
        series,
        markers: vec![marker(report, &format!("shape-{}", r.id), ridge, Some(format!("en1991.1-3.snow.{}", r.id)), loc(&format!("{}: α = {:.1}°, μ = {mu:.2}", r.id, r.pitch_deg), &format!("{}: α = {}°, μ = {}", r.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", r.pitch_deg)), semio_s_plugin_norm_compliance::german_number(format_args!("{mu:.2}")))), None)],
        annotations: Vec::new(),
        focus: Some(EntityRef::new(EntityKind::Surface, &r.id, format!("roofs[id={}]", r.id))),
        legend: true,
        table_twin: DataTable { columns },
    }
}

/// ❄️ The roof section diagram of every roof area of the document.
pub fn shapes(d: &En1991Snapshot, report: &CheckReport) -> Vec<Diagram2d> {
    d.roofs.iter().map(|r| diagram_of(d, report, r)).collect()
}
