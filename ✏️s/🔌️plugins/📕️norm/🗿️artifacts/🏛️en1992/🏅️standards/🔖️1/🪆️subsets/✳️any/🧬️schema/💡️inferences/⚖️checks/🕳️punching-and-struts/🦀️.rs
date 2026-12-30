//! 🕳️ Punching shear (§6.4), strut-and-tie models (§6.5) and partially loaded areas (§6.7) as catalogue entries P-01 … P-07, ST-01 … ST-04 and PA-01. See [`super`].

use super::*;
use std::f64::consts::PI;

#[path = "🕳️opening-tangents/🦀️.rs"]
pub mod opening_tangents;
pub use opening_tangents::*;

/// 🧭 Column position relative to the slab edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Interior,
    Edge,
    Corner,
    WallEnd,
}

const FULL_PERIMETER_FAILS: (&str, &str) = (
    " [The real control perimeter is shorter than the full one used here and β is at least 1, so the check certainly fails.]",
    " [Der wirkliche Rundschnitt ist kürzer als der hier angesetzte volle und β ist mindestens 1, der Nachweis ist daher sicher nicht erfüllt.]",
);

const PUNCHING_SEPARATELY: (&str, &str) = ("Verify the punching of this column or wall end separately.", "Das Durchstanzen dieser Stütze oder dieses Wandendes gesondert nachweisen.");

/// 🔒️ The punching of a wall end: no source gives its control perimeter, which is a part of the full one around the wall section.
pub const WALL_END: Bound = Bound {
    code: "rule.wall-end-perimeter",
    key: "position",
    open: (
        "The program has no confirmed rule for the control perimeter of a wall end; its punching, including any shear studs, is not verified.",
        "Das Programm hat keine bestätigte Regel für den Rundschnitt eines Wandendes; das Durchstanzen einschließlich vorhandener Dübel ist nicht nachgewiesen.",
    ),
    proven: FULL_PERIMETER_FAILS,
    action: PUNCHING_SEPARATELY,
};

/// 🔒️ The punching of a round column at a free slab edge: only its full circle is known, and the free edge cuts it.
const ROUND_AT_EDGE: Bound = Bound {
    code: "rule.round-edge-perimeter",
    key: "position",
    open: (
        "The program has no confirmed rule for the control perimeter of a round column at a free slab edge; its punching is not verified.",
        "Das Programm hat keine bestätigte Regel für den Rundschnitt einer runden Stütze am freien Plattenrand; ihr Durchstanzen ist nicht nachgewiesen.",
    ),
    proven: FULL_PERIMETER_FAILS,
    action: PUNCHING_SEPARATELY,
};

/// 🔒️ Why the full perimeter is only an upper bound for a case at `pos`, `None` where the perimeter of the position is known.
fn perimeter_bound(c: &Case, pos: Position) -> Option<Bound> {
    match pos {
        Position::WallEnd => Some(WALL_END),
        Position::Edge | Position::Corner if c.o("circular", 0.0) > 0.0 => Some(ROUND_AT_EDGE),
        Position::Interior | Position::Edge | Position::Corner => None,
    }
}

/// 📐 The position whose control perimeter a case uses; one without a known perimeter is refused.
fn perimeter_position(c: &Case) -> Result<Position, Refusal> {
    let pos = position_of(c.so("position", "interior"))?;
    perimeter_bound(c, pos).map_or(Ok(pos), |bound| Err(bound.refusal()))
}

/// 🔤 Position from its text key.
pub fn position_of(s: &str) -> Result<Position, Refusal> {
    match s {
        "interior" => Ok(Position::Interior),
        "edge" => Ok(Position::Edge),
        "corner" => Ok(Position::Corner),
        "wall_end" => Ok(Position::WallEnd),
        _ => Err(Refusal::not_offered("position", s)),
    }
}

/// 📏 Shortest perimeter (mm) at the offset `r` around a rectangular column c1 × c2 with the clear distances `e1`, `e2` from the column faces to the free slab edges, `None` where there is no edge: closed around the column or led straight to one or both edges, without the edges themselves (6.4.2(1), 6.4.2(4), Figure 6.15).
pub fn shortest_perimeter(c1: f64, c2: f64, r: f64, e1: Option<f64>, e2: Option<f64>) -> f64 {
    let quarter = 0.5 * PI * r;
    let around = 2.0 * (c1 + c2) + 4.0 * quarter;
    let first = e1.map(|e| c2 + 2.0 * c1 + 2.0 * quarter + 2.0 * e);
    let second = e2.map(|e| c1 + 2.0 * c2 + 2.0 * quarter + 2.0 * e);
    let both = e1.zip(e2).map(|(a, b)| c1 + c2 + quarter + a + b);
    [first, second, both].into_iter().flatten().fold(around, f64::min)
}

/// 📏 Basic control perimeter u1 at 2d (mm) of a rectangular column at `pos`, see [`shortest_perimeter`]; `e1` counts for an edge and a corner column, `e2` for a corner column.
pub fn u1_rect(pos: Position, c1: f64, c2: f64, d: f64, e1: f64, e2: f64) -> f64 {
    let (first, second) = match pos {
        Position::Interior => (None, None),
        Position::Edge | Position::WallEnd => (Some(e1), None),
        Position::Corner => (Some(e1), Some(e2)),
    };
    shortest_perimeter(c1, c2, 2.0 * d, first, second)
}

/// 📏 [`shortest_perimeter`] of a case at the offset `r` from the loaded area, which a column head widens by `head`: every entered edge distance counts, also one that the position does not ask for, and a head beyond the slab edge is refused.
fn case_perimeter(c: &Case, pos: Position, r: f64, head: f64) -> Result<f64, Refusal> {
    let (c1, c2) = (c.pos("c1")?, c.o("c2", c.pos("c1")?));
    let e1 = if matches!(pos, Position::Edge | Position::Corner) { Some(c.o("e1", 0.0)) } else { c.opt("e1") };
    let e2 = if pos == Position::Corner { Some(c.o("e2", 0.0)) } else { c.opt("e2") };
    for (key, e) in [("e1", e1), ("e2", e2)] {
        if head > 0.0 && e.is_some_and(|e| e < head) {
            return Err(Refusal::new("input.head-beyond-edge", &["capital_l", key], "The column head reaches beyond the slab edge; correct one of these: {label}", "Der Stützenkopf reicht über den Plattenrand hinaus; eine dieser Eingaben berichtigen: {label}"));
        }
    }
    Ok(shortest_perimeter(c1 + 2.0 * head, c2 + 2.0 * head, r, e1.map(|e| e - head), e2.map(|e| e - head)))
}

/// 🔩 Distance factor k of the outermost stud ring from u_out (6.4.5(4)), times d.
pub fn k_out(annex: AnnexChoice) -> f64 {
    ndp(annex, "ndp.en1992.punch-k-out")
}

/// 📏 Perimeter (mm) at the offset `a` from the face of a column flush with its free slab edges: interior all around, edge on three faces, corner on two (u1 is the value at 2d).
pub fn u_at_offset(pos: Position, c1: f64, c2: f64, a: f64) -> f64 {
    match pos {
        Position::Interior => 2.0 * (c1 + c2) + 2.0 * PI * a,
        Position::Edge | Position::WallEnd => c2 + 2.0 * c1 + PI * a,
        Position::Corner => c1 + c2 + 0.5 * PI * a,
    }
}

/// 📐 Offset from the column face at which the perimeter has the length `u` (inverse of [`u_at_offset`]), negative when `u` is shorter than the column perimeter.
pub fn offset_of_perimeter(pos: Position, c1: f64, c2: f64, u: f64) -> f64 {
    (u - u_at_offset(pos, c1, c2, 0.0)) / (u_at_offset(pos, c1, c2, 1.0) - u_at_offset(pos, c1, c2, 0.0))
}

/// 📏 Perimeter u0 at the column face.
pub fn u0_rect(pos: Position, c1: f64, c2: f64, d: f64) -> f64 {
    match pos {
        Position::Interior => 2.0 * (c1 + c2),
        Position::Edge | Position::WallEnd => (c2 + 3.0 * d).min(c2 + 2.0 * c1),
        Position::Corner => (3.0 * d).min(c1 + c2),
    }
}

/// 🧮 W1 of Eq. 6.40 for an interior rectangular column.
pub fn w1_interior(c1: f64, c2: f64, d: f64) -> f64 {
    c1 * c1 / 2.0 + c1 * c2 + 4.0 * c2 * d + 16.0 * d * d + 2.0 * PI * d * c1
}

/// 🧮 W1 for an edge column with the free edge parallel to c2 (6.4.3(4)).
pub fn w1_edge(c1: f64, c2: f64, d: f64) -> f64 {
    c2 * c2 / 4.0 + c1 * c2 + 4.0 * c1 * d + 8.0 * d * d + PI * d * c2
}

/// 🔢 k of Table 6.1 from c1/c2.
pub fn k_table_61(ratio: f64) -> f64 {
    interp(&[(0.5, 0.45), (1.0, 0.60), (2.0, 0.70), (3.0, 0.80)], ratio)
}

/// 📉 Opening shadow: perimeter length lost between the tangents to an opening of width `w` whose near side is `a` from the column centre, for an equivalent perimeter radius `r`, so longer than `w` where the perimeter lies beyond the near side; zero when the clear distance exceeds 6d.
pub fn opening_shadow(w: f64, a: f64, r: f64, clear: f64, d: f64) -> f64 {
    if clear > 6.0 * d { 0.0 } else { w * r / a }
}

/// 🔻 Numerator of C_Rd,c (Eq. 6.47): the NDP value, reduced for interior columns with u_0/d below the NDP limit (DE NA 6.4.4, rows `ndp.en1992.punch-small-u0.*`; the limit is 0 in the EN annex, so nothing changes there).
pub fn c_rd_c_numerator(annex: AnnexChoice, pos: Position, u0_over_d: f64) -> f64 {
    let base = ndp(annex, "ndp.en1992.crd-c-punch");
    if pos == Position::Interior && u0_over_d < ndp(annex, "ndp.en1992.punch-small-u0.limit") {
        (base * (ndp(annex, "ndp.en1992.punch-small-u0.slope") * u0_over_d + ndp(annex, "ndp.en1992.punch-small-u0.offset"))).max(ndp(annex, "ndp.en1992.punch-small-u0.floor"))
    } else {
        base
    }
}

/// 💪 Punching resistance v_Rd,c (MPa) without reinforcement; `u0_over_d` is `f64::INFINITY` when no column perimeter applies; returns (v_Rd,c, v_min, k, ρ_l).
pub fn v_rd_c_punch(annex: AnnexChoice, fck: f64, d: f64, rho_y: f64, rho_z: f64, sigma_cp: f64, pos: Position, u0_over_d: f64, accidental: bool) -> (f64, f64, f64, f64) {
    let gc = gamma_c(annex, accidental);
    let k = (1.0 + (200.0 / d).sqrt()).min(2.0);
    let mut rho = (rho_y * rho_z).sqrt().min(0.02);
    if annex == AnnexChoice::De {
        let cap = 0.5 * f_cd(annex, fck, accidental) / f_yd(annex, 500.0, accidental);
        rho = rho.min(cap);
    }
    let vmin = shear_vmin(annex, d, gc) * k.powf(1.5) * fck.sqrt();
    let k1 = ndp(annex, "ndp.en1992.k1-punch");
    let v = (c_rd_c_numerator(annex, pos, u0_over_d) / gc * k * (100.0 * rho * fck).powf(1.0 / 3.0) + k1 * sigma_cp).max(vmin + k1 * sigma_cp);
    (v, vmin, k, rho)
}

/// 🧱 Crushing limit v_Rd,max = 0.4 ν f_cd (MPa) at the column face, ν = 0.6 (1 − f_ck/250) (6.4.5(3), recommended value of EN 1992-1-1/A1:2014; the number is only in the program and not compared with the printed amendment).
pub fn crushing_en(fck: f64, fcd: f64) -> f64 {
    0.4 * 0.6 * (1.0 - fck / 250.0) * fcd
}

/// 🔝 Largest v_Rd,cs / v_Rd,c with punching reinforcement: k_max = 1.5 of EN 1992-1-1/A1:2014 (6.4.5(1)), in DE the factor of v_Rd,max; the EN number is only in the program and not compared with the printed amendment.
pub fn punching_cs_limit(annex: AnnexChoice) -> f64 {
    match annex {
        AnnexChoice::En => 1.5,
        AnnexChoice::De => ndp(annex, "ndp.en1992.punch-vrdmax-factor"),
    }
}

/// 🔩 Factor κ_sw on the reinforcement that the first row beside the column needs: 2.5 in DE (NA to 6.4.5(1)), none in EN; the number is only in the program and not compared with the printed annex.
pub fn first_row_factor(annex: AnnexChoice) -> f64 {
    match annex {
        AnnexChoice::En => 1.0,
        AnnexChoice::De => 2.5,
    }
}

/// 🔻 Numerator of C_Rd,c for a footing: 0.18 in EN, 0.15 in DE (NA to 6.4.4(2)); the DE number is only in the program and not compared with the printed annex.
fn footing_numerator(annex: AnnexChoice) -> f64 {
    let slab = ndp(annex, "ndp.en1992.crd-c-punch");
    if annex == AnnexChoice::De { slab.min(0.15) } else { slab }
}

fn shear_vmin(annex: AnnexChoice, d: f64, gc: f64) -> f64 {
    super::shear_torsion::vmin_coeff(annex, d, gc)
}

/// 🎯 Punching eccentricity factor β = 1 + k M_Ed/V_Ed u_1/W_1 (Eq. 6.39).
pub fn beta_moment(k: f64, m_ed: f64, v_ed: f64, u1: f64, w1: f64) -> f64 {
    1.0 + k * m_ed / v_ed * u1 / w1
}

/// 🎯 Punching factor β = 1 + 1.8 √((e_y/b_z)² + (e_z/b_y)²) of a rectangular column (Eq. 6.43).
pub fn beta_rectangular(ey: f64, ez: f64, by: f64, bz: f64) -> f64 {
    1.0 + 1.8 * ((ey / bz).powi(2) + (ez / by).powi(2)).sqrt()
}

/// 🎯 Rule of 6.4.3 that fixed the load increase factor β of one column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BetaRule {
    Simplified,
    LowerBound,
    NoEccentricity,
    InteriorOneAxis,
    InteriorBothAxes,
    EdgeInward,
    EdgeInwardParallel,
    EdgeOutward,
    CornerInward,
    CornerOutward,
}

impl BetaRule {
    /// 🏷 Clause and equation of the rule in English and German.
    pub fn label(self) -> (&'static str, &'static str) {
        match self {
            BetaRule::Simplified => ("fixed value of 6.4.3(6)", "fester Wert nach 6.4.3(6)"),
            BetaRule::LowerBound => ("lower bound of β", "Untergrenze von β"),
            BetaRule::NoEccentricity => ("no unbalanced moment, β = 1", "kein Stützenmoment, β = 1"),
            BetaRule::InteriorOneAxis => ("Eq. 6.39", "Gl. 6.39"),
            BetaRule::InteriorBothAxes => ("Eq. 6.43", "Gl. 6.43"),
            BetaRule::EdgeInward => ("Eq. 6.44, u₁/u₁* (reading of Figure 6.20 unverified)", "Gl. 6.44, u₁/u₁* (Lesart von Bild 6.20 ungeprüft)"),
            BetaRule::EdgeInwardParallel => ("Eq. 6.45, u₁/u₁* + k u₁/W₁ e_par (reading of Figure 6.20 unverified)", "Gl. 6.45, u₁/u₁* + k u₁/W₁ e_par (Lesart von Bild 6.20 ungeprüft)"),
            BetaRule::EdgeOutward => ("outward eccentricity: Eq. 6.39 about the perimeter centroid, full u₁, not below u₁/u₁* (reading unverified)", "Ausmitte nach außen: Gl. 6.39 um den Schwerpunkt des Rundschnitts, volles u₁, nicht unter u₁/u₁* (Lesart ungeprüft)"),
            BetaRule::CornerInward => ("Eq. 6.46, u₁/u₁* (reading of Figure 6.20 unverified)", "Gl. 6.46, u₁/u₁* (Lesart von Bild 6.20 ungeprüft)"),
            BetaRule::CornerOutward => ("outward eccentricity: Eq. 6.39 per axis about the perimeter centroid, full u₁, not below u₁/u₁* (reading unverified)", "Ausmitte nach außen: Gl. 6.39 je Achse um den Schwerpunkt des Rundschnitts, volles u₁, nicht unter u₁/u₁* (Lesart ungeprüft)"),
        }
    }
}

/// 🚫 Why 6.4.3(3) to (5) give no β for the column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BetaRefusal {
    NoPunchingForce,
    WallEnd,
}

impl BetaRefusal {
    /// 🏷 The reason in English and German.
    pub fn label(self) -> (&'static str, &'static str) {
        match self {
            BetaRefusal::NoPunchingForce => ("Unbalanced moments need a punching force V_Ed > 0 (e = M_Ed/V_Ed).", "Stützenmomente brauchen eine Durchstanzkraft V_Ed > 0 (e = M_Ed/V_Ed)."),
            BetaRefusal::WallEnd => ("6.4.3 gives no moment rule for wall ends; use the simplified method.", "6.4.3 enthält keine Momentenregel für Wandenden; vereinfachte Methode verwenden."),
        }
    }
}

/// 🎯 Load increase factor β with the rule that fixed it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BetaOutcome {
    pub beta: f64,
    pub rule: BetaRule,
}

/// 📏 Reduced control perimeter u₁* of an edge or corner column (Figure 6.20): the legs along the column sides are cut to min(1.5 d, 0.5 c) beside the rounded corners of radius 2 d; [`u1_rect`] without free-edge distances keeps full legs. Unverified reading of the figure.
pub fn u1_reduced(pos: Position, c1: f64, c2: f64, d: f64) -> f64 {
    let leg = |c: f64| (1.5 * d).min(0.5 * c);
    match pos {
        Position::Edge | Position::WallEnd => c2 + 2.0 * leg(c1) + 2.0 * PI * d,
        Position::Corner => leg(c1) + leg(c2) + PI * d,
        Position::Interior => u1_rect(pos, c1, c2, d, 0.0, 0.0),
    }
}

/// 🧭 W₁ = ∫|e| dl (Eq. 6.40) of the full control perimeter u₁ of a column flush with its free edges about the axis through the perimeter centroid normal to the eccentricity; `c_a` is the column side along the eccentricity, `c_b` the other one. Unverified reading of 6.4.3(3) for an outward eccentricity (M_Ed taken about the perimeter centroid).
pub fn perimeter_w1_centroidal(pos: Position, c_a: f64, c_b: f64, d: f64) -> f64 {
    let (h, r) = (c_a / 2.0, 2.0 * d);
    let arcs = if pos == Position::Corner { 1.0 } else { 2.0 };
    let spans = if pos == Position::Corner { 1.0 } else { 2.0 };
    let (front, arc_len) = (c_b, arcs * r * PI / 2.0);
    let total = spans * c_a + front + arc_len;
    let mean = (front * (h + r) + arc_len * (h + r * 2.0 / PI)) / total;
    let abs_span = |a: f64| spans * span_abs(-h, h, a);
    let abs_arc = |a: f64| {
        let k = h - a;
        let integral = if k >= 0.0 { k * PI / 2.0 + r } else if -k >= r { -(k * PI / 2.0 + r) } else {
            let phi = (-k / r).asin();
            let g = |x: f64| k * x - r * x.cos();
            -(g(phi) - g(0.0)) + (g(PI / 2.0) - g(phi))
        };
        arcs * r * integral
    };
    abs_span(mean) + front * (h + r - mean).abs() + abs_arc(mean)
}

fn span_abs(lo: f64, hi: f64, a: f64) -> f64 {
    if a <= lo { ((hi - a).powi(2) - (lo - a).powi(2)) / 2.0 } else if a >= hi { ((a - lo).powi(2) - (a - hi).powi(2)) / 2.0 } else { ((a - lo).powi(2) + (hi - a).powi(2)) / 2.0 }
}

/// 🎯 β from the unbalanced moments `m1` (eccentricity along c₁, perpendicular to the free edge of an edge column) and `m2` (along c₂) of a rectangular column, all lengths in one unit, `v_ed` and the moments in matching units (6.4.3(3) to (5)): interior columns use Eq. 6.39 for one axis and Eq. 6.43 for both; edge and corner columns with inward eccentricity use u₁/u₁* (Eq. 6.44, 6.46) plus k u₁/W₁ e_par for a moment parallel to the edge (Eq. 6.45); an outward eccentricity (negative moment) uses the general Eq. 6.39 with the full u₁ about the centroid of the perimeter (M_Ed taken about it) and never gives less than the inward value, so the punching check is always verified.
pub fn beta_unbalanced(pos: Position, c1: f64, c2: f64, d: f64, v_ed: f64, m1: f64, m2: f64) -> Result<BetaOutcome, BetaRefusal> {
    let moments = m1 != 0.0 || m2 != 0.0;
    if moments && v_ed <= 0.0 {
        return Err(BetaRefusal::NoPunchingForce);
    }
    let u1 = u1_rect(pos, c1, c2, d, 0.0, 0.0);
    match pos {
        Position::WallEnd => Err(BetaRefusal::WallEnd),
        Position::Interior if !moments => Ok(BetaOutcome { beta: 1.0, rule: BetaRule::NoEccentricity }),
        Position::Interior if m1 != 0.0 && m2 != 0.0 => Ok(BetaOutcome { beta: beta_rectangular(m1.abs() / v_ed, m2.abs() / v_ed, c1 + 4.0 * d, c2 + 4.0 * d), rule: BetaRule::InteriorBothAxes }),
        Position::Interior if m1 != 0.0 => Ok(BetaOutcome { beta: beta_moment(k_table_61(c1 / c2), m1.abs(), v_ed, u1, w1_interior(c1, c2, d)), rule: BetaRule::InteriorOneAxis }),
        Position::Interior => Ok(BetaOutcome { beta: beta_moment(k_table_61(c2 / c1), m2.abs(), v_ed, u1, w1_interior(c2, c1, d)), rule: BetaRule::InteriorOneAxis }),
        Position::Edge => {
            let base = u1 / u1_reduced(pos, c1, c2, d);
            let parallel = if m2 == 0.0 { 0.0 } else { k_table_61(c1 / (2.0 * c2)) * u1 / w1_edge(c1, c2, d) * m2.abs() / v_ed };
            let rule = if m2 == 0.0 { BetaRule::EdgeInward } else { BetaRule::EdgeInwardParallel };
            if m1 >= 0.0 {
                return Ok(BetaOutcome { beta: base + parallel, rule });
            }
            let general = beta_moment(k_table_61(c1 / c2), m1.abs(), v_ed, u1, perimeter_w1_centroidal(pos, c1, c2, d)) + parallel;
            Ok(BetaOutcome { beta: general.max(base + parallel), rule: BetaRule::EdgeOutward })
        }
        Position::Corner => {
            let base = u1 / u1_reduced(pos, c1, c2, d);
            if m1 >= 0.0 && m2 >= 0.0 {
                return Ok(BetaOutcome { beta: base, rule: BetaRule::CornerInward });
            }
            let axis = |c_a: f64, c_b: f64, m: f64| {
                beta_moment(k_table_61(c_a / c_b), (-m).max(0.0), v_ed, u1, perimeter_w1_centroidal(pos, c_a, c_b, d)) - 1.0
            };
            let general = 1.0 + axis(c1, c2, m1) + axis(c2, c1, m2);
            Ok(BetaOutcome { beta: general.max(base), rule: BetaRule::CornerOutward })
        }
    }
}

/// 🎯 Punching shear stress v_Ed = β V_Ed/(u_i d) (Eq. 6.38); any consistent unit system.
pub fn v_ed_punching(beta: f64, v_ed: f64, u: f64, d: f64) -> f64 {
    beta * v_ed / (u * d)
}

/// 🎯 Punching resistance v_Rd,c = max(C_Rd,c k (100 ρ_l f_ck)^(1/3) + k_1 σ_cp, v_min + k_1 σ_cp) (Eq. 6.47) with f_ck in MPa and every stress in MPa.
pub fn v_rd_c_from(c_rd_c: f64, k: f64, rho_l: f64, fck: f64, k1: f64, sigma_cp: f64, v_min: f64) -> f64 {
    (c_rd_c * k * (100.0 * rho_l * fck).powf(1.0 / 3.0) + k1 * sigma_cp).max(v_min + k1 * sigma_cp)
}

pub fn p01(c: &Case) -> R {
    let (c1, d) = (c.pos("c1")?, c.pos("d")?);
    let c2 = c.o("c2", c1);
    let pos = perimeter_position(c)?;
    let circular = c.o("circular", 0.0) > 0.0;
    let head = c.o("capital_l", 0.0).max(0.0);
    let (u0, mut u1) = if circular { (PI * c1, PI * (c1 + 4.0 * d)) } else { (u0_rect(pos, c1, c2, d), case_perimeter(c, pos, 2.0 * d, head)?) };
    if let Some(w) = c.opt("opening_w") {
        let a = c.pos("opening_a")?;
        let clear = c.o("opening_clear", 1.0e9);
        let reach = a - 0.5 * if circular { c1 } else { c1.min(c2) };
        if c.opt("opening_clear").is_some_and(|clear| clear > reach) {
            return Err(Refusal::new("input.opening-clear", &["opening_clear", "opening_a"], "The clear distance of the opening is larger than its distance from the column centre allows; correct one of these: {label}", "Der lichte Abstand der Öffnung ist größer, als ihr Abstand vom Stützenmittelpunkt zulässt; eine dieser Eingaben berichtigen: {label}"));
        }
        u1 -= opening_shadow(w, a, u1 / (2.0 * PI), clear, d);
        if u1 <= 0.0 {
            return Err(Refusal::exceeded("check.opening-perimeter", &["opening_w", "opening_a"], OpeningRefusal::NoEffectivePerimeter.label().0, OpeningRefusal::NoEffectivePerimeter.label().1));
        }
    }
    let mut out = vec![Outcome::mm("u0", "Perimeter u_0", "Rundschnitt u_0", u0, Steps::new("column face", "Stützenrand")), Outcome::mm("u1", "Control perimeter u_1", "Kontrollrundschnitt u_1", u1, Steps::new("2d from the loaded area", "2d von der Lasteinleitungsfläche"))];
    out.push(Outcome::mm("uout_dist", "Outer perimeter offset k d", "Abstand äußerer Rundschnitt k d", c.ndp("ndp.en1992.punch-k-out") * d, "6.4.5(4)".into()));
    Ok(out)
}

/// 🧱 Load increase factor β: simplified NDP value or Eq. 6.38.
fn beta_of(c: &Case, pos: Position, d: f64) -> Result<(f64, Steps), Refusal> {
    if c.o("beta_computed", 0.0) > 0.0 {
        let (c1, c2) = (c.pos("c1")?, c.o("c2", c.pos("c1")?));
        let (med, ved) = (c.n("m_ed")?, c.pos("v_ed")?);
        let u1 = case_perimeter(c, pos, 2.0 * d, 0.0)?;
        let k = k_table_61(c1 / c2);
        return Ok(match pos {
            Position::Corner => (u1 / u1_reduced(pos, c1, c2, d), Steps::new("β = u_1/u_1* (corner column)", "β = u_1/u_1* (Eckstütze)")),
            Position::Interior => (1.0 + k * med.abs() / ved * u1 / w1_interior(c1, c2, d), "β = 1 + k M_Ed u_1/(V_Ed W_1)".into()),
            Position::WallEnd => return Err(WALL_END.refusal()),
            Position::Edge => {
                let reduced = u1_reduced(pos, c1, c2, d);
                let u_red = c.o("u1_reduced", reduced).min(reduced);
                (u1 / u_red + k * u1 / w1_edge(c1, c2, d) * c.o("e_par", med / ved).abs(), "β = u_1/u_1* + k (u_1/W_1) e_par".into())
            }
        });
    }
    let sym = match pos { Position::Interior => "ndp.en1992.beta-interior", Position::Edge => "ndp.en1992.beta-edge", Position::Corner => "ndp.en1992.beta-corner", Position::WallEnd => "ndp.en1992.beta-wall-end" };
    Ok((c.ndp(sym).max(1.0), Steps::from(format!("NDP {sym}").as_str())))
}

pub fn p02(c: &Case) -> R {
    let d = c.pos("d")?;
    let pos = position_of(c.so("position", "interior"))?;
    let (b, why) = beta_of(c, pos, d)?;
    Ok(vec![Outcome::num("beta", "Load increase factor β", "Lasterhöhungsfaktor β", b.max(1.0), why)])
}

pub struct Punch {
    ved_stress: f64,
    vrdc: f64,
    u1: f64,
    d: f64,
    beta: f64,
    fcd: f64,
    fck: f64,
    u0: f64,
    at: Position,
    round: bool,
    bound: Option<Bound>,
}

/// 🧱 Stress, resistance and perimeters of a punching case. Where the perimeter of the position is unknown, the full one with β = 1 and without the reduction for small columns gives an upper bound of the resistance.
pub fn punch_base(c: &Case) -> Result<Punch, Refusal> {
    let (fck, d, ved) = (c.pos("fck")?, c.pos("d")?, c.pos("v_ed")?);
    let relief = c.o("delta_v", 0.0);
    if relief >= ved {
        return Err(Refusal::new("input.punching-relief", &["delta_v", "v_ed"], "The relief is not smaller than the punching force, so the column would punch in the other direction, which is not verified; correct one of these: {label}", "Die Entlastung ist nicht kleiner als die Durchstanzkraft, die Stütze würde also in der anderen Richtung durchstanzen, was nicht nachgewiesen ist; eine dieser Eingaben berichtigen: {label}"));
    }
    let c1 = c.pos("c1")?;
    let c2 = c.o("c2", c1);
    let pos = position_of(c.so("position", "interior"))?;
    let bound = perimeter_bound(c, pos);
    let (at, beta) = if bound.is_some() { (Position::Interior, 1.0) } else { (pos, beta_of(c, pos, d)?.0) };
    let round = c.o("circular", 0.0) > 0.0;
    let u1 = match (round, bound) {
        (true, _) => PI * (c1 + 4.0 * d),
        (false, Some(_)) => u1_rect(at, c1, c2, d, 0.0, 0.0),
        (false, None) => case_perimeter(c, pos, 2.0 * d, 0.0)?,
    };
    let u0 = if round { PI * c1 } else { u0_rect(at, c1, c2, d) };
    let u0_over_d = if bound.is_some() { f64::INFINITY } else { u0 / d };
    let (vrdc, ..) = v_rd_c_punch(c.annex, fck, d, c.n("rho_ly")?, c.n("rho_lz")?, c.o("sigma_cp", 0.0), at, u0_over_d, false);
    Ok(Punch { ved_stress: beta.max(1.0) * (ved - relief) / (u1 * d), vrdc, u1, d, beta: beta.max(1.0), fcd: f_cd(c.annex, fck, false), fck, u0, at, round, bound })
}

pub fn p03(c: &Case) -> R {
    let p = punch_base(c)?;
    let mut out = vec![
        Outcome::mpa("v_ed", "Shear stress v_Ed", "Schubspannung v_Ed", p.ved_stress, bilingual(|f, _| format!("β = {}, u_1 = {}", f(p.beta), f(p.u1)))),
        Outcome::stress("util", "Punching utilisation without reinforcement", "Durchstanzausnutzung ohne Bewehrung", p.ved_stress, p.vrdc, "v_Ed ≤ v_Rd,c".into()),
    ];
    if c.de() {
        out.push(Outcome::stress("util_max", "Punching crushing limit (NA-DE)", "Durchstanz-Druckstrebe (NA-DE)", p.ved_stress, c.ndp("ndp.en1992.punch-vrdmax-factor") * p.vrdc, Steps::new("v_Ed ≤ 1.4 v_Rd,c", "v_Ed ≤ 1,4 v_Rd,c")));
    } else {
        out.push(Outcome::stress("util_max", "Punching crushing limit at u_0", "Durchstanz-Druckstrebe bei u_0", p.beta * c.pos("v_ed")? / (p.u0 * p.d), crushing_en(p.fck, p.fcd), Steps::new("v_Ed ≤ 0.4 ν f_cd", "v_Ed ≤ 0,4 ν f_cd")));
    }
    if c.opt("a").is_some() {
        let (a, c1) = (c.pos("a")?, c.pos("c1")?);
        if a < 2.0 * p.d {
            let near = match (p.round, p.bound) {
                (true, _) => PI * (c1 + 2.0 * a),
                (false, Some(_)) => shortest_perimeter(c1, c.o("c2", c1), a, None, None),
                (false, None) => case_perimeter(c, p.at, a, 0.0)?,
            };
            out.push(Outcome::stress("util_near", "Punching utilisation at perimeter a < 2d", "Durchstanzausnutzung bei Rundschnitt a < 2d", p.ved_stress * p.u1 / near, p.vrdc * 2.0 * p.d / a, bilingual(|f, _| format!("v_Ed = β V_Ed/(u d), u = {}, v_Rd,c 2d/a", f(near)))));
        }
    }
    Ok(out.into_iter().map(|row| row.bounded(p.bound)).collect())
}

/// 🧱 Crushing limit v_Rd,max and the stress it is compared with: DE 1.4 v_Rd,c (1.96 with approval) against v_Ed at u_1, EC 0.4 ν f_cd against v_Ed,0 = β V_Ed/(u_0 d).
fn crushing_limit(c: &Case, p: &Punch, studs: bool) -> Result<(f64, f64), Refusal> {
    if c.de() {
        let f = c.ndp("ndp.en1992.punch-vrdmax-factor") * if studs && c.o("approval", 0.0) > 0.0 { 1.4 } else { 1.0 };
        Ok((f * p.vrdc, p.ved_stress))
    } else {
        Ok((crushing_en(p.fck, p.fcd), p.beta * (c.pos("v_ed")? - c.o("delta_v", 0.0)) / (p.u0 * p.d)))
    }
}

pub fn p04(c: &Case) -> R {
    let p = punch_base(c)?;
    let fyk = c.o("fyk", 500.0);
    let fywd = f_yd(c.annex, fyk, false);
    let fywd_ef = (250.0 + 0.25 * p.d).min(fywd);
    let sr = c.o("sr", 0.75 * p.d);
    let st = c.o("st", 1.5 * p.d);
    let alpha = c.o("alpha_deg", 90.0).to_radians();
    let first = first_row_factor(c.annex);
    let asw_req = (first * (p.ved_stress - 0.75 * p.vrdc) * p.u1 * p.d / (1.5 * (p.d / sr) * fywd_ef * alpha.sin())).max(0.0);
    let u_out = p.beta * c.pos("v_ed")? / (p.vrdc * p.d);
    let c1 = c.pos("c1")?;
    let c2 = c.o("c2", c1);
    let r_out = if p.round { (u_out / PI - c1) / 2.0 } else { offset_of_perimeter(p.at, c1, c2, u_out) };
    let r_last = r_out - c.ndp("ndp.en1992.punch-k-out") * p.d;
    let rings = if r_last <= 0.5 * p.d { 1.0 } else { ((r_last - 0.5 * p.d) / sr).ceil() + 1.0 };
    let asw_min = 0.08 * p.fck.sqrt() / fyk * sr * st / (1.5 * alpha.sin() + alpha.cos());
    let mut out = vec![
        Outcome::num("fywd_ef", "Effective stud strength f_ywd,ef (MPa)", "Wirksame Dübelfestigkeit f_ywd,ef (MPa)", fywd_ef, Steps::new("250 + 0.25 d ≤ f_ywd", "250 + 0,25 d ≤ f_ywd")),
        Outcome::mm2("asw_req", "Required A_sw per perimeter", "Erforderliches A_sw je Dübelkreis", asw_req, bilingual(|_, raw| format!("v_Ed = {} v_Rd,c + {} (d/s_r) A_sw/κ f_ywd,ef/(u_1 d) sin α, κ = {}", raw(0.75), raw(1.5), raw(first)))),
        Outcome::mm2("asw_min", "Minimum A_sw per perimeter", "Mindest-A_sw je Dübelkreis", asw_min, Steps::new("0.08 √f_ck/f_yk s_r s_t/(1.5 sin α + cos α)", "0,08 √f_ck/f_yk s_r s_t/(1,5 sin α + cos α)")),
        Outcome::mm("u_out", "Outer perimeter u_out", "Äußerer Rundschnitt u_out", u_out, "β V_Ed/(v_Rd,c d)".into()),
        Outcome::mm("r_out", "Distance r_out from the column face", "Abstand r_out von der Stützenkante", r_out, "u(r_out) = u_out".into()),
        Outcome::num("rings", "Minimum number of stud rings", "Mindestanzahl Dübelkreise", rings, Steps::new("outermost ring within k d of r_out", "äußerster Kreis höchstens k d vor r_out")),
        Outcome::length("sr", "Radial stud spacing", "Radialer Dübelabstand", sr, 0.75 * p.d, Steps::new("s_r ≤ 0.75 d", "s_r ≤ 0,75 d")),
        Outcome::length("st", "Tangential stud spacing", "Tangentialer Dübelabstand", st, 1.5 * p.d, Steps::new("s_t ≤ 1.5 d inside 2d", "s_t ≤ 1,5 d innerhalb von 2d")),
    ];
    if let Some(asw) = c.opt("asw") {
        let vrdcs = (0.75 * p.vrdc + 1.5 * (p.d / sr) * asw / first * fywd_ef * alpha.sin() / (p.u1 * p.d)).min(punching_cs_limit(c.annex) * if c.de() && c.o("approval", 0.0) > 0.0 { 1.4 } else { 1.0 } * p.vrdc);
        out.push(Outcome::stress("util", "Punching utilisation with reinforcement", "Durchstanzausnutzung mit Bewehrung", p.ved_stress, vrdcs, bilingual(|f, _| format!("v_Rd,cs = {}", f(vrdcs)))));
        out.push(Outcome::area_min("asw_prov", "Provided A_sw against minimum", "Vorhandenes A_sw gegen Minimum", asw, asw_min, "A_sw ≥ A_sw,min".into()));
        let (max, shown) = crushing_limit(c, &p, true)?;
        out.push(Outcome::stress("util_max", "Punching crushing limit", "Durchstanz-Druckstrebe", shown, max, Steps::new("v_Ed ≤ v_Rd,max (DE at u_1, EC at u_0)", "v_Ed ≤ v_Rd,max (DE an u_1, EC an u_0)")));
    }
    let by_perimeter = |key: &str| !matches!(key, "fywd_ef" | "asw_min" | "sr" | "st" | "asw_prov");
    Ok(out.into_iter().map(|row| if by_perimeter(&row.key) { row.bounded(p.bound) } else { row }).collect())
}

pub fn p05(c: &Case) -> R {
    let p = punch_base(c)?;
    let (max, shown) = crushing_limit(c, &p, c.o("approval", 0.0) > 0.0)?;
    Ok(vec![Outcome::stress("util_max", "Stud crushing limit", "Dübel-Druckstrebe", shown, max, bilingual(|f, _| format!("v_Rd,max = {} MPa", f(max)))).bounded(p.bound)])
}

/// 🦶️ Punching of a column in the middle of a footing: of all perimeters up to 2d that lie inside the footing the governing one, also nearer than 0.5d, where a small footing with a high soil pressure governs, closed around the column or led straight across the footing to two opposite edges.
pub fn p06(c: &Case) -> R {
    let (fck, d, ved, sg) = (c.pos("fck")?, c.pos("d")?, c.pos("v_ed")?, c.o("sigma_gd", 0.0));
    let (c1, c2) = (c.pos("c1")?, c.o("c2", c.pos("c1")?));
    let beta = c.o("beta", 1.0);
    let (vrdc, ..) = v_rd_c_punch(c.annex, fck, d, c.n("rho_ly")?, c.n("rho_lz")?, 0.0, Position::Interior, f64::INFINITY, false);
    let vrdc = vrdc * footing_numerator(c.annex) / ndp(c.annex, "ndp.en1992.crd-c-punch");
    let (f1, f2) = (c.o("footing_c1", 1e9), c.o("footing_c2", 1e9));
    for (column, footing, keys) in [(c1, f1, ["c1", "footing_c1"]), (c2, f2, ["c2", "footing_c2"])] {
        if column > footing { return Err(Refusal::inconsistent(&keys)); }
    }
    let (mut worst, mut at) = (f64::NEG_INFINITY, 0.0);
    let n = 400;
    for i in 1..=n {
        let a = 2.0 * d * i as f64 / n as f64;
        let (x, y) = (c1 + 2.0 * a, c2 + 2.0 * a);
        let closed = (x <= f1 && y <= f2).then(|| (2.0 * (c1 + c2) + 2.0 * PI * a, c1 * c2 + 2.0 * a * (c1 + c2) + PI * a * a));
        for (u, inside) in [closed, (y <= f2).then_some((2.0 * f1, f1 * y)), (x <= f1).then_some((2.0 * f2, f2 * x))].into_iter().flatten() {
            let util = beta * (ved - sg * inside) / (u * d) / (vrdc * 2.0 * d / a);
            if util > worst { worst = util; at = a; }
        }
    }
    if worst == f64::NEG_INFINITY {
        return Err(Refusal::unconfirmed("rule.footing-within-half-depth", &["footing_c1", "footing_c2"], "The footing ends at the column; the program has no confirmed rule for its punching", "Das Fundament endet an der Stütze; das Programm hat keine bestätigte Regel für sein Durchstanzen"));
    }
    let worst = worst.max(0.0);
    let mut out = vec![Outcome::ratio("util", "Foundation punching utilisation (governing perimeter)", "Fundament-Durchstanzausnutzung (maßgebender Rundschnitt)", worst, 1.0, Steps::new(format!("governing a = {} mm", f(at)), format!("maßgebend a = {} mm", f_de(at)))), Outcome::mm("a_governing", "Governing perimeter distance a", "Maßgebender Rundschnittabstand a", at, Steps::new("0 … 2d", "0 … 2d"))];
    if !c.de() {
        out.push(Outcome::stress("util_max", "Punching crushing limit at the column", "Durchstanz-Druckstrebe an der Stütze", beta * ved / (2.0 * (c1 + c2) * d), crushing_en(fck, f_cd(c.annex, fck, false)), Steps::new("β V_Ed/(u_0 d) ≤ 0.4 ν f_cd", "β V_Ed/(u_0 d) ≤ 0,4 ν f_cd")));
    }
    Ok(out)
}

pub fn p07(c: &Case) -> R {
    let vp = c.o("p_force", 0.0) * c.o("tendon_angle", 0.0).sin();
    let p = punch_base(&c.clone().with_n("delta_v", c.o("delta_v", 0.0) + vp))?;
    let sigma_cp = c.o("sigma_cp", 0.0);
    Ok(vec![Outcome::stress("util", "Prestressed flat slab punching", "Durchstanzen vorgespannte Flachdecke", p.ved_stress.max(0.0), p.vrdc, bilingual(|f, _| format!("σ_cp = {}, V_p = {}", f(sigma_cp), f(vp)))).bounded(p.bound)])
}

/// 🧱 Strut stress limit σ_Rd,max for the strut kind: `free` (no transverse tension, f_cd) or `cracked` (0.6 ν' f_cd, NDP).
pub fn strut_limit(annex: AnnexChoice, fck: f64, kind: &str, accidental: bool) -> f64 {
    let fcd = f_cd(annex, fck, accidental);
    let nu = 1.0 - fck / 250.0;
    if kind == "cracked" { ndp(annex, "ndp.en1992.strut-cracked") * nu * fcd } else { fcd }
}

pub fn st01(c: &Case) -> R {
    let fck = c.pos("fck")?;
    let lim = strut_limit(c.annex, fck, c.so("kind", "free"), c.is_accidental());
    let mut v = vec![Outcome::mpa("sigma_rd_max", "Strut capacity σ_Rd,max", "Druckstrebentragfähigkeit σ_Rd,max", lim, if c.so("kind", "free") == "cracked" { Steps::new("strut with transverse tension (cracked)", "Druckstrebe mit Querzug (gerissen)") } else { Steps::new("strut without transverse tension", "Druckstrebe ohne Querzug") })];
    c.begun(&["strut_force", "b", "w"], &[]);
    if let (Some(f_c), Some(b), Some(w)) = (c.opt("strut_force"), c.opt("b"), c.opt("w")) { v.push(Outcome::stress("util", "Strut utilisation", "Druckstrebenausnutzung", f_c / (b * w), lim, "σ_c = F_c/(b w)".into())); }
    Ok(v)
}

pub fn st02(c: &Case) -> R {
    let ftd = c.pos("f_td")?;
    let req = ftd / f_yd(c.annex, c.o("fyk", 500.0), c.is_accidental());
    let mut v = vec![Outcome::mm2("as_tie", "Required tie reinforcement", "Erforderliche Zugstrebenbewehrung", req, "F_td/f_yd".into())];
    if let Some(p) = c.opt("as_provided") { v.push(Outcome::area("util", "Tie utilisation", "Zugstrebenausnutzung", req, p, Steps::new("A_s,req ≤ A_s,prov", "A_s,erf ≤ A_s,vorh"))); }
    Ok(v)
}

pub fn st03(c: &Case) -> R {
    let fck = c.pos("fck")?;
    let fcd = f_cd(c.annex, fck, c.is_accidental());
    let nu = 1.0 - fck / 250.0;
    let (sym, name) = match c.so("node", "CCC") { "CCT" => ("ndp.en1992.node-k2", "CCT"), "CTT" => ("ndp.en1992.node-k3", "CTT"), _ => ("ndp.en1992.node-k1", "CCC") };
    let conf = c.o("confinement", 1.0).clamp(1.0, 3.0);
    let lim = c.ndp(sym) * nu * fcd * conf;
    let mut v = vec![Outcome::mpa("sigma_rd_max", &format!("Node capacity {name}"), &format!("Knotentragfähigkeit {name}"), lim, bilingual(|f, _| format!("k = {}", f(c.ndp(sym)))))];
    if let Some(s) = c.opt("sigma_c") { v.push(Outcome::stress("util", "Nodal stress utilisation", "Knotenspannungsausnutzung", s, lim, "σ_c ≤ σ_Rd,max".into())); }
    Ok(v)
}

/// 🧮 Statically determinate (or least-squares) plane truss: member axial forces, tension positive; `None` when the lists do not fit together, a member joins no two nodes, or the truss is not determinate.
pub fn solve_truss(x: &[f64], y: &[f64], mi: &[usize], mj: &[usize], fx: &[f64], fy: &[f64], sup: &[(usize, usize)]) -> Option<Vec<f64>> {
    let (n, m, r) = (x.len(), mi.len(), sup.len());
    if n > model_range::TRUSS_NODE.1 as usize + 1 || 2 * n != m + r || [y.len(), fx.len(), fy.len()] != [n; 3] || mj.len() != m || mi.iter().chain(mj).any(|k| *k >= n) || sup.iter().any(|(node, dof)| *node >= n || *dof > 1) { return None; }
    let mut a = vec![vec![0.0; m + r]; 2 * n];
    for k in 0..m {
        let (i, j) = (mi[k], mj[k]);
        let (dx, dy) = (x[j] - x[i], y[j] - y[i]);
        let l = (dx * dx + dy * dy).sqrt();
        if !(l > 0.0) { return None; }
        a[2 * i][k] += dx / l;
        a[2 * i + 1][k] += dy / l;
        a[2 * j][k] -= dx / l;
        a[2 * j + 1][k] -= dy / l;
    }
    for (k, (nd, dof)) in sup.iter().enumerate() { a[2 * nd + dof][m + k] = 1.0; }
    let mut b: Vec<f64> = (0..n).flat_map(|i| [-fx[i], -fy[i]]).collect();
    let dim = 2 * n;
    for col in 0..dim {
        let piv = (col..dim).max_by(|&p, &q| a[p][col].abs().partial_cmp(&a[q][col].abs()).unwrap_or(std::cmp::Ordering::Equal))?;
        if a[piv][col].abs() < 1e-12 { return None; }
        a.swap(col, piv);
        b.swap(col, piv);
        for row in 0..dim {
            if row != col {
                let fct = a[row][col] / a[col][col];
                for k in col..dim { let v = a[col][k]; a[row][k] -= fct * v; }
                b[row] -= fct * b[col];
            }
        }
    }
    Some((0..m).map(|k| b[k] / a[k][k]).collect())
}

pub fn st04(c: &Case) -> R {
    let (x, y, mi, mj) = (c.l("node_x")?, c.l("node_y")?, c.l("member_i")?, c.l("member_j")?);
    let zero = vec![0.0; x.len()];
    let fxv = c.lo("load_x", zero.clone());
    let fyv = c.lo("load_y", zero);
    let sn = c.l("support_node")?;
    let sd = c.l("support_dof")?;
    let sup: Vec<(usize, usize)> = sn.iter().zip(sd.iter()).map(|(a, b)| Ok((whole("support_node", *a, model_range::TRUSS_NODE)?, whole("support_dof", *b, model_range::TRUSS_DOF)?))).collect::<Result<_, Refusal>>()?;
    let nodes = |key: &str, entered: &[f64]| entered.iter().map(|v| whole(key, *v, model_range::TRUSS_NODE)).collect::<Result<Vec<usize>, Refusal>>();
    let mi = nodes("member_i", mi)?;
    let mj = nodes("member_j", mj)?;
    let forces = solve_truss(x, y, &mi, &mj, &fxv, &fyv, &sup).ok_or_else(|| Refusal::new("input.truss", &["member_i", "member_j", "support_node", "support_dof"], "The truss is unstable or not statically determinate", "Das Fachwerk ist instabil oder nicht statisch bestimmt"))?;
    let fyd = f_yd(c.annex, c.o("fyk", 500.0), false);
    let mut out = Vec::new();
    for (k, fv) in forces.iter().enumerate() {
        let (i, j) = (mi[k], mj[k]);
        let theta = ((y[j] - y[i]).abs()).atan2((x[j] - x[i]).abs()).to_degrees();
        out.push(Outcome::n(&format!("force_{k}"), &format!("Member {k} axial force"), &format!("Stab {k} Normalkraft"), *fv, if *fv >= 0.0 { Steps::new(format!("tie, θ = {}°", f(theta)), format!("Zugstab, θ = {}°", f_de(theta))) } else { Steps::new(format!("strut, θ = {}°", f(theta)), format!("Druckstab, θ = {}°", f_de(theta))) }));
        if *fv > 0.0 { out.push(Outcome::mm2(&format!("as_{k}"), &format!("Tie {k} required area"), &format!("Zugstrebe {k} erforderliche Fläche"), fv / fyd, "F/f_yd".into())); }
    }
    Ok(out)
}

pub fn pa01(c: &Case) -> R {
    let (fck, a0, a1) = (c.pos("fck")?, c.pos("ac0")?, c.pos("ac1")?);
    let fcd = f_cd(c.annex, fck, false);
    let frdu = (a0 * fcd * (a1 / a0).sqrt()).min(3.0 * fcd * a0);
    let mut v = vec![Outcome::n("f_rdu", "Bearing resistance F_Rdu", "Teilflächentragfähigkeit F_Rdu", frdu, Steps::new(format!("A_c1/A_c0 = {}, A_c1 as entered: similar to A_c0, with the same centre, inside the concrete, without overlap with neighbouring areas (6.7(3))", f(a1 / a0)), format!("A_c1/A_c0 = {}, A_c1 wie eingegeben: ähnlich zu A_c0, mit gleichem Schwerpunkt, innerhalb des Betons, ohne Überschneidung mit Nachbarflächen (6.7(3))", f_de(a1 / a0))))];
    if let Some(fed) = c.opt("f_ed") { v.push(Outcome::force("util", "Bearing utilisation", "Teilflächenausnutzung", fed, frdu, "F_Ed ≤ F_Rdu".into())); }
    c.begun(&["a"], &["f_ed", "h"]);
    if let (Some(fed), Some(a), Some(h)) = (c.opt("f_ed"), c.opt("a"), c.opt("h")) {
        plate_within("a", a, "h", h)?;
        let k = if c.o("full_discontinuity", 0.0) > 0.0 { 0.7 } else { 1.0 };
        let t = 0.25 * (1.0 - k * a / h) * fed;
        v.push(Outcome::n("t_split", "Splitting tension T", "Spaltzugkraft T", t, Steps::new("0.25 (1 − k a/h) F", "0,25 (1 − k a/h) F")));
        v.push(Outcome::mm2("as_split", "Splitting reinforcement", "Spaltzugbewehrung", t / f_yd(c.annex, c.o("fyk", 500.0), false), "T/f_yd".into()));
    }
    Ok(v)
}

/// 🗂 Entries of this domain.
pub const ENTRIES: &[Entry] = &[
    entry_of("P-01", "DIN EN 1992-1-1", "6.4.2", "Basic control perimeters", "Rundschnitte", &["c1", "c2", "d", "position", "e1", "e2", "circular", "capital_l", "opening_w", "opening_a", "opening_clear"], &["ndp.en1992.punch-k-out"], p01),
    entry_of("P-02", "DIN EN 1992-1-1", "6.4.3", "Load increase factor beta", "Lasterhöhungsfaktor beta", &["c1", "c2", "d", "position", "beta_computed", "m_ed", "v_ed", "e_par", "u1_reduced"], &["ndp.en1992.beta-interior", "ndp.en1992.beta-edge", "ndp.en1992.beta-corner", "ndp.en1992.beta-wall-end"], p02),
    entry_of("P-03", "DIN EN 1992-1-1", "6.4.4", "Punching without shear reinforcement", "Durchstanzen ohne Durchstanzbewehrung", &["fck", "d", "v_ed", "c1", "c2", "position", "rho_ly", "rho_lz", "sigma_cp", "delta_v", "a", "circular"], &["ndp.en1992.crd-c-punch", "ndp.en1992.k1-punch", "ndp.en1992.m-01.gamma-c-persistent", "ndp.en1992.m-01.alpha-cc-persistent", "ndp.en1992.punch-vrdmax-factor", "ndp.en1992.beta-interior", "ndp.en1992.beta-edge", "ndp.en1992.beta-corner", "ndp.en1992.vmin-shear", "ndp.en1992.vmin-shear-d800"], p03),
    entry_of("P-04", "DIN EN 1992-1-1", "6.4.5", "Punching shear reinforcement", "Durchstanzbewehrung", &["fck", "d", "v_ed", "c1", "c2", "position", "rho_ly", "rho_lz", "fyk", "sr", "st", "asw", "alpha_deg", "circular", "sigma_cp"], &["ndp.en1992.crd-c-punch", "ndp.en1992.k1-punch", "ndp.en1992.m-01.gamma-c-persistent", "ndp.en1992.m-01.alpha-cc-persistent", "ndp.en1992.gamma-s", "ndp.en1992.punch-vrdmax-factor", "ndp.en1992.punch-k-out", "ndp.en1992.beta-interior", "ndp.en1992.beta-edge", "ndp.en1992.beta-corner", "ndp.en1992.vmin-shear", "ndp.en1992.vmin-shear-d800"], p04),
    entry_of("P-05", "DIN EN 1992-1-1", "6.4.5(4)", "Shear studs with approval", "Dübelleiste mit Zulassung", &["fck", "d", "v_ed", "c1", "rho_ly", "rho_lz", "approval", "c2", "circular", "position", "sigma_cp"], &["ndp.en1992.punch-vrdmax-factor", "ndp.en1992.crd-c-punch", "ndp.en1992.k1-punch", "ndp.en1992.m-01.gamma-c-persistent", "ndp.en1992.beta-interior", "ndp.en1992.vmin-shear", "ndp.en1992.vmin-shear-d800"], p05),
    entry_of("P-06", "DIN EN 1992-1-1", "6.4.4(2)", "Punching of foundations", "Durchstanzen von Fundamenten", &["fck", "d", "v_ed", "c1", "c2", "footing_c1", "footing_c2", "rho_ly", "rho_lz", "sigma_gd", "beta"], &["ndp.en1992.crd-c-punch", "ndp.en1992.k1-punch", "ndp.en1992.m-01.gamma-c-persistent", "ndp.en1992.vmin-shear", "ndp.en1992.vmin-shear-d800"], p06),
    entry_of("P-07", "DIN EN 1992-1-1", "6.4.4", "Prestressed flat slab punching", "Durchstanzen vorgespannte Flachdecke", &["fck", "d", "v_ed", "c1", "rho_ly", "rho_lz", "sigma_cp", "p_force", "tendon_angle", "c2", "circular", "position"], &["ndp.en1992.crd-c-punch", "ndp.en1992.k1-punch", "ndp.en1992.m-01.gamma-c-persistent", "ndp.en1992.beta-interior", "ndp.en1992.vmin-shear", "ndp.en1992.vmin-shear-d800"], p07),
    entry_of("ST-01", "DIN EN 1992-1-1", "6.5.2", "Concrete strut capacity", "Druckstreben", &["fck", "kind", "strut_force", "b", "w", "situation"], &["ndp.en1992.strut-cracked", "ndp.en1992.m-01.alpha-cc-persistent", "ndp.en1992.m-01.gamma-c-persistent"], st01),
    entry_of("ST-02", "DIN EN 1992-1-1", "6.5.3", "Ties", "Zugstreben", &["f_td", "fyk", "as_provided", "situation"], &["ndp.en1992.gamma-s"], st02),
    entry_of("ST-03", "DIN EN 1992-1-1", "6.5.4", "Nodes", "Knoten", &["fck", "node", "confinement", "sigma_c", "situation"], &["ndp.en1992.node-k1", "ndp.en1992.node-k2", "ndp.en1992.node-k3", "ndp.en1992.m-01.alpha-cc-persistent", "ndp.en1992.m-01.gamma-c-persistent"], st03),
    entry_of("ST-04", "DIN EN 1992-1-1", "6.5.1", "Strut-and-tie model solver", "Stabwerkmodell-Löser", &["node_x", "node_y", "member_i", "member_j", "load_x", "load_y", "support_node", "support_dof", "fyk"], &["ndp.en1992.gamma-s"], st04),
    entry_of("PA-01", "DIN EN 1992-1-1", "6.7", "Partially loaded areas", "Teilflächenbelastung", &["fck", "ac0", "ac1", "f_ed", "a", "h", "full_discontinuity", "fyk"], &["ndp.en1992.m-01.alpha-cc-persistent", "ndp.en1992.m-01.gamma-c-persistent", "ndp.en1992.gamma-s"], pa01),
];
