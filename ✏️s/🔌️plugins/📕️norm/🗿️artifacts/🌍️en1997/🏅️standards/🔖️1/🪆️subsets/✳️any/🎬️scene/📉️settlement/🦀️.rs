//! 📉️ Settlement: the superposed settlement dish of all footings and a settlement label per footing.

use super::kit::*;
use super::mechanics as mech;
use super::scene::*;
use super::tracks;
use super::Ctx;

pub const EXAGGERATION: f64 = 25.0;
pub const COLUMNS: u32 = 21;
pub const ROWS: u32 = 13;
const LIFT: f64 = 0.01;
const ANGULAR: &str = "en1997.6.6.angular.oed.";
/// 🏷️ Largest number of footing pairs labelled with their angular distortion, the largest first; the checks list the others.
pub const DRAWN_PAIRS: usize = 64;

/// 📉️ The settlement trough of one footing under its service pressure: the stress-strain integral of the check of the footing pairs at every point, and the settlement of the footing check at its centre. The difference between both, the stress limit that ends the sum of the check, fades out towards [`REACH`] times the longer side.
pub struct Trough<'a> {
    footing: &'a super::model::SpreadFoundation,
    layers: &'a [super::model::SoilLayer],
    pose: super::layout::Pose,
    pressure: f64,
    beyond: f64,
}

/// 📐️ Reach of the drawn trough from the centre of a footing as a multiple of its longer side.
const REACH: f64 = 1.5;

impl<'a> Trough<'a> {
    pub fn of(ctx: &'a Ctx, footing: &'a super::model::SpreadFoundation) -> Self {
        let d = ctx.input.document;
        let pressure = mech::service_pressure(footing, d.annex);
        let checked = super::checks::oedometric_settlement(d, footing, d.groundwater_level);
        Self { footing, layers: &d.layers, pose: ctx.layout.pose(&footing.id), pressure, beyond: checked - mech::settlement_at(footing, &d.layers, pressure, 0.0, 0.0) }
    }

    /// 🔑️ Every number [`Trough::at`] reads, with the corners of the regular `grid`.
    fn key(&self, grid: &[(f64, f64)]) -> TroughKey {
        let footing = [self.footing.width, self.footing.length, self.footing.embedment, self.pressure, self.beyond, self.pose.origin.x, self.pose.origin.y, self.pose.yaw];
        let ground = self.layers.iter().flat_map(|layer| [layer.depth_top, layer.depth_bottom, layer.oedometric_modulus]);
        let corners = grid.first().into_iter().chain(grid.last()).flat_map(|(x, y)| [*x, *y]);
        footing.into_iter().chain(ground).chain(corners).map(f64::to_bits).collect()
    }

    /// 📉️ Settlement in metres at a world point.
    pub fn at(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = (x - self.pose.origin.x, y - self.pose.origin.y);
        let (s, c) = (-self.pose.yaw).sin_cos();
        let (px, py) = (dx * c - dy * s, dx * s + dy * c);
        let share = (1.0 - (px.hypot(py) / (REACH * self.footing.width.max(self.footing.length))).powi(2)).max(0.0);
        (mech::settlement_at(self.footing, self.layers, self.pressure, px, py) + self.beyond * share).max(0.0)
    }
}

type TroughKey = Vec<u64>;

thread_local! {
    static DRAWN_TROUGHS: std::cell::RefCell<std::collections::HashMap<TroughKey, std::rc::Rc<[f64]>>> = std::cell::RefCell::default();
}

/// 📉️ The superposed depths of `troughs` at the points of `grid`. The share of every trough is kept until the next projection, so dragging one footing integrates that trough alone while the grid stays.
fn superposed(troughs: &[Trough], grid: &[(f64, f64)]) -> Vec<f64> {
    let mut held = DRAWN_TROUGHS.take();
    let mut kept = std::collections::HashMap::with_capacity(troughs.len());
    let mut depths = vec![0.0; grid.len()];
    for trough in troughs {
        let key = trough.key(grid);
        let share = kept.get(&key).cloned().or_else(|| held.remove(&key)).unwrap_or_else(|| grid.iter().map(|(x, y)| trough.at(*x, *y)).collect::<std::rc::Rc<[f64]>>());
        depths.iter_mut().zip(share.iter()).for_each(|(depth, own)| *depth += own);
        kept.insert(key, share);
    }
    DRAWN_TROUGHS.set(kept);
    depths
}

/// 📉️ Elastic settlement in metres of `footing` at a world point, using its pose.
pub fn elastic_settlement_of(ctx: &Ctx, footing: &super::model::SpreadFoundation, x: f64, y: f64) -> f64 {
    let pose = ctx.layout.pose(&footing.id);
    let (dx, dy) = (x - pose.origin.x, y - pose.origin.y);
    let (s, c) = (-pose.yaw).sin_cos();
    mech::elastic_settlement_at(footing, ctx.input.document.annex, &ctx.input.document.layers, dx * c - dy * s, dx * s + dy * c)
}

/// 🎨️ The tone of a settlement drawn next to its limit: the part tone under the check `id`, neutral without that check.
fn part_tone_of(ctx: &Ctx, id: &str, ratio: f64) -> Tone {
    projection_kit::check_with(ctx.input.report, id).map_or(Tone::Neutral, |check| part_tone(check.status, ratio))
}

pub fn project(ctx: &Ctx, out: &mut Out) {
    let d = ctx.input.document;
    let footings: Vec<_> = d.footings.iter().filter(|f| f.width > 1e-6 && f.length > 1e-6).collect();
    if footings.is_empty() {
        return;
    }
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for f in &footings {
        let o = ctx.layout.pose(&f.id).origin;
        let r = REACH * f.width.max(f.length);
        lo = [lo[0].min(o.x - r), lo[1].min(o.y - r)];
        hi = [hi[0].max(o.x + r), hi[1].max(o.y + r)];
    }
    let troughs: Vec<Trough> = footings.iter().map(|f| Trough::of(ctx, f)).collect();
    let grid: Vec<(f64, f64)> = (0..ROWS).flat_map(|j| (0..COLUMNS).map(move |i| (lo[0] + (hi[0] - lo[0]) * f64::from(i) / f64::from(COLUMNS - 1), lo[1] + (hi[1] - lo[1]) * f64::from(j) / f64::from(ROWS - 1)))).collect();
    let depths = superposed(&troughs, &grid);
    let deepest = depths.iter().copied().fold(0.0_f64, f64::max);
    let points: Vec<Vec3> = grid.iter().zip(&depths).map(|((x, y), w)| v3(*x, *y, LIFT - EXAGGERATION * w)).collect();
    let lab_cv = tracks::laboratory_cv(&d.lab_tests).map(|(cv, _)| cv);
    let mut fields = Vec::new();
    let mut stages = Vec::new();
    if let Some(((mut earlier, track), stops)) = footings.first().and_then(|f| tracks::consolidation_track(f, &depths, lab_cv).zip(tracks::stops(f, lab_cv))) {
        fields.append(&mut earlier);
        out.track(track);
        stages = stops;
    }
    fields.push(ScalarField { id: "settlement".into(), unit: QuantityKind::Length, samples: FieldSamples::Vertex { values: depths.clone() } });
    let anchor = points.first().cloned().unwrap_or(Vec3::ZERO);
    out.push(
        Spec::new(EntityKind::Surface, "settlement-field", "@footings", Geometry::Surface(SurfaceGeometry { shape: SurfaceShape::Grid { grid: PointGrid { rows: ROWS, columns: COLUMNS, points: points.clone() } } }), soil("settlement"), loc("Settlement dish", "Setzungsmulde"), LAYER_SETTLEMENT)
            .channel(ColourChannel::Fields { active: "settlement".into(), fields: fields.clone() })
            .opacity(0.8)
            .detail(format!("maximum {:.1} mm, drawn exaggerated x{EXAGGERATION:.0}", deepest * 1000.0), format!("Maximum {} mm, {EXAGGERATION:.0}-fach überhöht dargestellt", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", deepest * 1000.0)))),
        &points,
    );
    let level: Vec<Vec3> = points.iter().map(|p| v3(p.x, p.y, LIFT)).collect();
    out.push(
        Spec::new(EntityKind::Surface, "settlement-field.ghost", "@footings", Geometry::Surface(SurfaceGeometry { shape: SurfaceShape::Grid { grid: PointGrid { rows: ROWS, columns: COLUMNS, points: level.clone() } } }), MaterialRole::Neutral, loc("Ground surface before the settlement", "Geländeoberfläche vor der Setzung"), LAYER_SETTLEMENT)
            .opacity(0.18)
            .detail(format!("original ground level above the settlement dish, maximum settlement {:.1} mm drawn exaggerated x{EXAGGERATION:.0}", deepest * 1000.0), format!("Ursprüngliche Geländehöhe über der Setzungsmulde, Maximalsetzung {} mm {EXAGGERATION:.0}-fach überhöht dargestellt", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", deepest * 1000.0)))),
        &level,
    );
    let ids = tracks::field_ids(&stages);
    for (i, (d, u)) in stages.iter().enumerate().take(stages.len().saturating_sub(1)) {
        let trough: Vec<Vec3> = points.iter().zip(&depths).map(|(p, w)| v3(p.x, p.y, LIFT - EXAGGERATION * w * u)).collect();
        out.push(
            Spec::new(EntityKind::Surface, format!("settlement-field.stage{i}"), "@footings", Geometry::Surface(SurfaceGeometry { shape: SurfaceShape::Grid { grid: PointGrid { rows: ROWS, columns: COLUMNS, points: trough.clone() } } }), soil("settlement"), loc(&format!("Settlement trough after {d:.0} d"), &format!("Setzungsmulde nach {d:.0} d")), STAGE_LAYERS[i].0)
                .channel(ColourChannel::Fields { active: ids[i].clone(), fields: fields.clone() })
                .opacity(0.8)
                .detail(format!("{:.0} % of the final settlement ({:.1} mm), drawn exaggerated x{EXAGGERATION:.0}", u * 100.0, u * deepest * 1000.0), format!("{:.0} % der Endsetzung ({} mm), {EXAGGERATION:.0}-fach überhöht dargestellt", u * 100.0, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", u * deepest * 1000.0)))),
            &trough,
        );
    }
    out.legends.push(Legend { id: "settlement".into(), title: loc("Settlement", "Setzung"), scale: LegendScale::Scalar { field_id: "settlement".into(), map: ColourMapRef { id: "viridis".into(), min: 0.0, max: (deepest * 1000.0).max(1.0) }, unit: QuantityKind::Length } });
    let label_at = anchor.clone();
    out.annotate(Annotation::Label { id: "settlement-field:label".into(), anchor, text: loc(&format!("Settlement, exaggerated x{EXAGGERATION:.0}"), &format!("Setzung, {EXAGGERATION:.0}-fach überhöht")), tone: Tone::Neutral }, &label_at);
    let mut pairs: Vec<(&super::norm::CheckResult, &str, &str)> = ctx.input.report.checks.iter().filter_map(|check| {
        let pair = check.id.strip_prefix(ANGULAR)?;
        footings.iter().find_map(|a| pair.strip_prefix(a.id.as_str())?.strip_prefix('.').and_then(|rest| footings.iter().find(|b| b.id == rest)).map(|b| (check, a.id.as_str(), b.id.as_str())))
    }).collect();
    pairs.sort_by(|a, b| b.0.computed.value.total_cmp(&a.0.computed.value));
    for (check, a, b) in pairs.into_iter().take(DRAWN_PAIRS) {
        let (pa, pb) = (ctx.layout.pose(a).origin, ctx.layout.pose(b).origin);
        let mid = v3(0.5 * (pa.x + pb.x), 0.5 * (pa.y + pb.y), LIFT);
        let text = format!("{a} – {b}: beta = 1/{:.0}", 1.0 / check.computed.value.max(1e-9));
        out.annotate(Annotation::Label { id: format!("{a}-{b}:angular"), anchor: mid.clone(), text: loc(&text, &text), tone: part_tone(check.status, check.utilization) }, &mid);
    }
    for (f, trough) in footings.iter().zip(&troughs) {
        let pose = ctx.layout.pose(&f.id);
        let s = trough.at(pose.origin.x, pose.origin.y) + super::checks::settlement_from_neighbours(d, f).0;
        let ratio = if f.settlement_limit > 0.0 { s / f.settlement_limit } else { 0.0 };
        let at = pose.at(0.0, 0.0, 0.8);
        out.annotate(
            Annotation::Label {
                id: format!("{}:settlement", f.id),
                anchor: at.clone(),
                text: loc(&format!("s = {:.1} mm (limit {:.1} mm)", s * 1000.0, f.settlement_limit * 1000.0), &format!("s = {} mm (Grenzwert {} mm)", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", f.settlement_limit * 1000.0)))),
                tone: part_tone_of(ctx, &format!("en1997.6.6.settlement.{}", f.id), ratio),
            },
            &at,
        );
    }
}
