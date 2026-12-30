//! 🪨️ Crack pattern: the tension-face elevation of a bending member with one line per predicted crack at the crack spacing s_r,max (EN 1992-1-1 7.3.4), those around the widest one where there are too many to draw, each line coded by its width w_k read from the stations of the crack-width check against the limit w_max, with the table twin.

use super::kit::*;
use super::layout::Class;
use super::mechanics;
use super::norm;
use super::model::RcMember;
use super::scene::*;
use super::scene::projection_kit::diagram_parts::{self, column};
use super::SceneInput;

const MAX_LINES: usize = 40;
const SAMPLES: usize = 200;

/// 🪨️ One predicted crack: position along the span [m], width w_k [m] and its width class against w_max.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crack {
    pub x: f64,
    pub wk: f64,
    pub class: WidthClass,
}

/// 🎨️ Width class of a crack: at most half of the limit, within the limit, above the limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidthClass {
    Fine,
    Near,
    Exceeding,
}

/// 🧮️ The class of a crack width against the limit.
pub fn width_class(wk: f64, w_max: f64) -> WidthClass {
    if wk > w_max {
        WidthClass::Exceeding
    } else if wk > 0.5 * w_max {
        WidthClass::Near
    } else {
        WidthClass::Fine
    }
}

/// 🔢️ How many cracks at the spacing `sr_max` the cracked zone `[lo, hi]` holds.
pub fn crack_count(lo: f64, hi: f64, sr_max: f64) -> usize {
    if sr_max > 0.0 && hi > lo { ((hi - lo) / sr_max).floor() as usize } else { 0 }
}

/// 📐️ The cracks centred inside the cracked zone `[lo, hi]` with spacing `sr_max`; of more than `limit` the neighbours around the position `widest` are kept.
pub fn crack_positions(lo: f64, hi: f64, sr_max: f64, widest: f64, limit: usize) -> Vec<f64> {
    let predicted = crack_count(lo, hi, sr_max);
    let count = predicted.min(limit);
    let start = lo + (hi - lo - sr_max * predicted as f64) / 2.0;
    let first = ((widest - start) / sr_max - limit as f64 / 2.0).round().clamp(0.0, (predicted - count) as f64) as usize;
    (first..first + count).map(|i| start + sr_max * (i as f64 + 0.5)).collect()
}

/// 📍️ The parameter with the largest width; of equally wide ones the nearest to `middle`.
pub fn widest_at(params: &[f64], widths: &[f64], middle: f64) -> f64 {
    let peak = widths.iter().copied().fold(0.0, f64::max);
    params.iter().zip(widths).filter(|(_, w)| **w >= peak * (1.0 - 1e-9)).map(|(s, _)| *s).min_by(|a, b| (a - middle).abs().total_cmp(&(b - middle).abs())).unwrap_or(middle)
}

/// 🪨️ The crack pattern of one member from the crack-width check stations: the cracks that are drawn, how many are `predicted`, the spacing s_r,max, the limit w_max, the neutral-axis depth and whether the top face is in tension.
#[derive(Clone, Debug, PartialEq)]
pub struct CrackPattern {
    pub cracks: Vec<Crack>,
    pub predicted: usize,
    pub sr_max: f64,
    pub w_max: f64,
    pub neutral_axis: f64,
    pub hogging: bool,
}

impl CrackPattern {
    /// ✂️ What the diagram and the scene say when cracks are left out; `None` when all are drawn.
    pub fn shortened(&self) -> Option<LocalizedCopy> {
        let (drawn, predicted) = (self.cracks.len(), self.predicted);
        (predicted > MAX_LINES).then(|| loc(&format!("{drawn} of {predicted} predicted cracks are drawn, those around the widest one"), &format!("{drawn} von {predicted} berechneten Rissen sind gezeichnet, die um den breitesten")))
    }
}

/// 🪨️ The [`CrackPattern`] of one member; `None` without a crack-width check or a cracked zone.
pub fn pattern(input: &SceneInput, m: &RcMember) -> Option<CrackPattern> {
    let id = format!("en1992.7.3.crack.{}", m.id);
    let check = input.report.checks.iter().find(|r| r.id == id && r.status != norm::CheckStatus::NotApplicable && !r.stations.is_empty())?;
    let state = mechanics::crack_state(input.document, m)?;
    let w_max = check.limit.value;
    let params: Vec<f64> = (0..=SAMPLES).map(|i| i as f64 / SAMPLES as f64).collect();
    let widths: Vec<f64> = projection_kit::field_along(check, &params).into_iter().map(|u| u * w_max).collect();
    let zone: Vec<f64> = params.iter().zip(&widths).filter(|(_, w)| **w > 1e-6).map(|(s, _)| *s).collect();
    let (&lo, &hi) = (zone.first()?, zone.last()?);
    let widest = widest_at(&params, &widths, (lo + hi) / 2.0) * m.span;
    let (lo, hi) = (lo * m.span, hi * m.span);
    let cracks = crack_positions(lo, hi, state.sr_max, widest, MAX_LINES)
        .into_iter()
        .map(|x| {
            let wk = widths[((x / m.span) * SAMPLES as f64).round().clamp(0.0, SAMPLES as f64) as usize];
            Crack { x, wk, class: width_class(wk, w_max) }
        })
        .filter(|crack| crack.wk > 1e-6)
        .collect();
    Some(CrackPattern { cracks, predicted: crack_count(lo, hi, state.sr_max), sr_max: state.sr_max, w_max, neutral_axis: state.x, hogging: state.hogging })
}

fn style(class: WidthClass) -> Stroke {
    match class {
        WidthClass::Fine => Stroke { width_px: 1.0, dash: Dash::Dotted, tone: Tone::Info },
        WidthClass::Near => Stroke { width_px: 2.0, dash: Dash::Dashed, tone: Tone::Warning },
        WidthClass::Exceeding => Stroke { width_px: 3.0, dash: Dash::Solid, tone: Tone::Error },
    }
}

/// 📈️ The crack pattern diagram of a bending member with a crack-width check; `None` for columns and members without cracks.
pub fn diagram(input: &SceneInput, m: &RcMember, kind: EntityKind, path: &str, pose_class: Class) -> Option<Diagram2d> {
    if pose_class == Class::Upright {
        return None;
    }
    let shown = pattern(input, m)?;
    let (part_en, part_de) = shown.shortened().map_or_else(Default::default, |part| (format!(" {}.", part.en), format!(" {}.", part.de)));
    let CrackPattern { cracks, sr_max, w_max, neutral_axis, .. } = shown;
    if cracks.is_empty() {
        return None;
    }
    let depth = (m.height - neutral_axis).max(0.05);
    let check_id = format!("en1992.7.3.crack.{}", m.id);
    let mut g = Diagram2d {
        id: format!("crack-pattern:{}", m.id),
        title: loc(&format!("{} - Crack pattern", m.label_en), &format!("{} - Rissbild", m.label_de)),
        description: loc(
            &format!("Tension-face elevation: one line per predicted crack at s_r,max = {} mm up to the neutral axis, coded by w_k against w_max = {:.2} mm (dotted up to half the limit, dashed within, solid above); widths are read from the stations of check {check_id}.{part_en}", mm(sr_max), w_max * 1000.0),
            &format!("Ansicht der Zugseite: eine Linie je berechnetem Riss im Abstand s_r,max = {} mm bis zur Nulllinie, nach w_k gegen w_max = {} mm codiert (gepunktet bis zur halben Grenze, gestrichelt innerhalb, durchgezogen darüber); die Breiten stammen aus den Prüfstellen des Nachweises {check_id}.{part_de}", mm(sr_max), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", w_max * 1000.0))),
        ),
        axes: vec![
            diagram_parts::axis("Position along the span", "Lage entlang der Spannweite", QuantityKind::Length, "m", AxisScale::Linear, None),
            diagram_parts::axis("Depth above the tension face", "Höhe über der Zugseite", QuantityKind::Length, "m", AxisScale::Linear, None),
        ],
        series: Vec::new(),
        markers: Vec::new(),
        annotations: Vec::new(),
        focus: Some(entity_ref(kind, &m.id, path)),
        legend: true,
        table_twin: DataTable { columns: Vec::new() },
    };
    g.series.push(Series::Polyline { id: "tension-face".into(), label: loc("Tension face", "Zugseite"), points: vec![Vec2::new(0.0, 0.0), Vec2::new(m.span, 0.0)], style: Stroke { width_px: 2.0, dash: Dash::Solid, tone: Tone::Neutral } });
    for (class, en, de) in [(WidthClass::Fine, "w_k up to half of w_max", "w_k bis zur Hälfte von w_max"), (WidthClass::Near, "w_k within w_max", "w_k innerhalb w_max"), (WidthClass::Exceeding, "w_k above w_max", "w_k über w_max")] {
        let mut first = true;
        for (i, c) in cracks.iter().enumerate().filter(|(_, c)| c.class == class) {
            let label = if first { loc(en, de) } else { loc(&format!("Crack {}", i + 1), &format!("Riss {}", i + 1)) };
            first = false;
            g.series.push(Series::Polyline { id: format!("crack-{i}"), label, points: vec![Vec2::new(c.x, 0.0), Vec2::new(c.x, depth)], style: style(class) });
        }
    }
    g.table_twin = DataTable { columns: vec![
        column("Crack position", "Rissposition", "m", cracks.iter().map(|c| c.x).collect()),
        column("Crack width w_k", "Rissbreite w_k", "mm", cracks.iter().map(|c| c.wk * 1000.0).collect()),
        column("Utilisation w_k / w_max", "Ausnutzung w_k / w_max", "1", cracks.iter().map(|c| c.wk / w_max).collect()),
        column("Crack spacing s_r,max", "Rissabstand s_r,max", "m", cracks.iter().map(|_| sr_max).collect()),
        column("Crack height", "Risshöhe", "m", cracks.iter().map(|_| depth).collect()),
    ] };
    Some(g)
}
