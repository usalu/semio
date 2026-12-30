//! 🔩️ The persisted stud collection of one composite beam: the design resistance `P_Rd` of every stud (EN 1994-1-1, 6.6.3.1 with the sheeting reduction `k_t` / `k_l` of 6.6.4), the stations the studs form, the gaps between them (6.6.5.5) and the longitudinal shear force every stud has to carry.

use crate::catalogue as cat;
use crate::AnnexParams;
use semio_s_artifact_norm_en1994_model::{CompositeBeam, Stud};
use semio_s_plugin_norm_compliance::AnnexChoice;

/// 📏️ Studs closer than this along the beam axis share one station (the studs of one rib, `n_r` of EN 1994-1-1, 6.6.4.2).
pub const STATION_TOLERANCE_M: f64 = 1.0e-3;
const EDGE_EPSILON_M: f64 = 1.0e-6;

/// 🔩️ One stud with the design resistances EN 1994-1-1 gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct StudResistance {
    pub id: String,
    pub x_m: f64,
    pub diameter_m: f64,
    pub height_m: f64,
    pub f_u_pa: f64,
    pub station: usize,
    pub n_r: u32,
    pub p_rd1_n: f64,
    pub p_rd2_n: f64,
    pub reduction: f64,
    pub p_rd_n: f64,
}

/// 📏️ One gap between two neighbouring stations of the designed span.
#[derive(Clone, Debug, PartialEq)]
pub struct Gap {
    pub before: String,
    pub after: String,
    pub after_x_m: f64,
    pub gap_m: f64,
    pub diameter_m: f64,
}

/// 🧵️ The tension force [N] of the slab bars over each support of the designed span. The studs between that support and the span middle carry it in addition to the concrete force of the span moment (EN 1994-1-1, 6.6.2.2); on a cantilever all studs up to the free end carry it. The studs of the neighbouring span (`neighbour_m`) anchor the same bars on the other side of the support.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SupportForces {
    pub left_n: f64,
    pub right_n: f64,
    pub cantilever: bool,
    pub neighbour_m: f64,
}

impl SupportForces {
    /// 🧵️ The force beside the left (`true`) or right end of the span.
    pub fn of(&self, left: bool) -> f64 {
        if left { self.left_n } else { self.right_n }
    }

    /// 🧵️ The larger of both forces.
    pub fn largest_n(&self) -> f64 {
        self.left_n.max(self.right_n)
    }
}

/// 🧵️ The bar forces A_s·f_sd over the supports of `beam` for the steel strength `f_y_pa`, at most the plastic force of the steel section that balances them.
pub fn support_forces(beam: &CompositeBeam, f_y_pa: f64, annex: AnnexChoice) -> SupportForces {
    if !beam.has_hogging() {
        return SupportForces::default();
    }
    let params = AnnexParams::for_annex(annex);
    let position = cat::span_position(beam.support);
    let layout = cat::continuous::Layout::of(position, beam.span_m, beam.adjacent_span_m);
    let half = beam.spacing_m / 2.0;
    let width = cat::effective_width_m(cat::le_over_support_m(beam.support, beam.span_m, beam.neighbour_span_m()), 0.0, half, half, false);
    let bars = (beam.as_hogging_m2_per_m * width * cat::constants::REBAR_FSK / params.gamma_s).min(crate::part_1_1::isection(&beam.steel).area() * f_y_pa / params.gamma_m0).max(0.0);
    let at = |internal: bool| if internal { bars } else { 0.0 };
    SupportForces { left_n: at(layout.internal_left(layout.own)), right_n: at(layout.internal_right(layout.own)), cantilever: position == cat::SpanPosition::Cantilever, neighbour_m: beam.neighbour_span_m() }
}

/// 🔩️ The studs of one beam, ascending in `x_m`, with the designed span they are checked against.
#[derive(Clone, Debug, PartialEq)]
pub struct BeamStuds {
    pub rows: Vec<StudResistance>,
    pub origin_m: f64,
    pub span_m: f64,
}

/// 🔩️ The `k_t` / `k_l` reduction (0 when the sheeting is out of scope, more than two studs per rib) and the resistances `P_Rd,1`, `P_Rd,2` of one stud.
pub fn resistance_of(beam: &CompositeBeam, stud: &Stud, n_r: u32, params: &AnnexParams) -> (f64, f64, f64, f64) {
    let (p1, p2, p) = cat::stud_resistance_n(stud.diameter_m, stud.height_m, stud.f_u_pa, beam.concrete_f_ck_pa, beam.concrete_e_cm_pa, params.gamma_v);
    let sh = &beam.sheeting;
    let k = cat::sheeting_reduction(sh.height_m, sh.rib_width_m, stud.height_m, n_r.max(1), sh.ribs_parallel_to_beam, cat::kt_max_of(stud.diameter_m, sh.thickness_m, n_r.max(1))).unwrap_or(0.0);
    (p1, p2, k, p * k)
}

/// 🔩️ The bounds k_t,max of studs welded through the sheeting and of studs in holes, where a stud of `beam` counts with more than the second one.
pub fn fixing_matters(studs: &[Stud], beam: &CompositeBeam) -> Option<(f64, f64)> {
    let sh = &beam.sheeting;
    if sh.height_m <= 1e-9 || sh.ribs_parallel_to_beam {
        return None;
    }
    studs.iter().filter(|stud| stud.beam_id == beam.id).find_map(|stud| {
        let [welded, holes] = [cat::kt_max_of(stud.diameter_m, sh.thickness_m, 1), cat::kt_max(sh.thickness_m, 1, false)];
        cat::sheeting_reduction(sh.height_m, sh.rib_width_m, stud.height_m, 1, false, welded).filter(|counted| *counted > holes + 1e-9).map(|_| (welded, holes))
    })
}

/// 🔩️ The studs `studs` of `beam` (rows of other beams are ignored) with their resistances.
pub fn of(beam: &CompositeBeam, studs: &[Stud], annex: AnnexChoice) -> BeamStuds {
    let params = AnnexParams::for_annex(annex);
    let layout = cat::continuous::Layout::of(cat::span_position(beam.support), beam.span_m, beam.adjacent_span_m);
    let mut own: Vec<&Stud> = studs.iter().filter(|s| s.beam_id == beam.id).collect();
    own.sort_by(|a, b| a.x_m.total_cmp(&b.x_m).then_with(|| a.id.cmp(&b.id)));
    let mut station_of = Vec::with_capacity(own.len());
    let mut sizes: Vec<u32> = Vec::new();
    let mut first_x = f64::NEG_INFINITY;
    for stud in &own {
        if sizes.is_empty() || stud.x_m - first_x > STATION_TOLERANCE_M {
            sizes.push(0);
            first_x = stud.x_m;
        }
        if let Some(last) = sizes.last_mut() {
            *last += 1;
        }
        station_of.push(sizes.len() - 1);
    }
    let rows = own
        .iter()
        .zip(&station_of)
        .map(|(stud, &station)| {
            let n_r = sizes[station];
            let (p_rd1_n, p_rd2_n, reduction, p_rd_n) = resistance_of(beam, stud, n_r, &params);
            StudResistance { id: stud.id.clone(), x_m: stud.x_m, diameter_m: stud.diameter_m, height_m: stud.height_m, f_u_pa: stud.f_u_pa, station, n_r, p_rd1_n, p_rd2_n, reduction, p_rd_n }
        })
        .collect();
    BeamStuds { rows, origin_m: layout.origin(layout.own), span_m: beam.span_m }
}

impl BeamStuds {
    /// 📍️ The middle of the designed span.
    pub fn mid_m(&self) -> f64 {
        self.origin_m + self.span_m / 2.0
    }

    /// 📍️ The end of the designed span.
    pub fn end_m(&self) -> f64 {
        self.origin_m + self.span_m
    }

    fn inside(&self, row: &StudResistance) -> bool {
        row.x_m >= self.origin_m - EDGE_EPSILON_M && row.x_m <= self.end_m() + EDGE_EPSILON_M
    }

    /// 🔩️ The studs inside the designed span.
    pub fn in_span(&self) -> impl Iterator<Item = &StudResistance> {
        self.rows.iter().filter(|r| self.inside(r))
    }

    /// 🔩️ The studs outside the designed span (they carry nothing of it).
    pub fn outside_span(&self) -> impl Iterator<Item = &StudResistance> {
        self.rows.iter().filter(|r| !self.inside(r))
    }

    /// ⚖️ The share `0`, `½` or `1` of a stud that belongs to the left half of the span (a stud on the middle belongs to both halves with half its resistance).
    fn left_weight(&self, row: &StudResistance) -> f64 {
        let d = row.x_m - self.mid_m();
        if d.abs() <= STATION_TOLERANCE_M { 0.5 } else if d < 0.0 { 1.0 } else { 0.0 }
    }

    fn weight(&self, row: &StudResistance, left: bool) -> f64 {
        if left { self.left_weight(row) } else { 1.0 - self.left_weight(row) }
    }

    /// 🔩️ The design resistance `Σ w·P_Rd` of the studs of the left (`true`) or right half of the span.
    pub fn half_resistance_n(&self, left: bool) -> f64 {
        self.in_span().map(|r| self.weight(r, left) * r.p_rd_n).sum()
    }

    /// 🔩️ The resistance of the weaker half of the span, the connection capacity `n·P_Rd` of the shear connection degree.
    pub fn capacity_n(&self) -> f64 {
        self.half_resistance_n(true).min(self.half_resistance_n(false))
    }

    /// 🔩️ The resistance the weaker half keeps for the concrete force of the span moment once the studs carry the bar forces over the supports; the span moment of a cantilever is not carried by studs.
    pub fn span_capacity_n(&self, supports: &SupportForces) -> f64 {
        if supports.cantilever {
            return self.capacity_n();
        }
        [true, false].map(|left| self.half_resistance_n(left) - supports.of(left)).into_iter().fold(f64::INFINITY, f64::min).max(0.0)
    }

    /// ⚖️ The force to transfer and the resistance of the governing part of the span: the half with the larger ratio for the concrete force `nc_req_n` and the bar force of its support, or the whole cantilever for its bar force.
    pub fn governing_transfer_n(&self, nc_req_n: f64, supports: &SupportForces) -> (f64, f64) {
        if supports.cantilever {
            return (supports.largest_n(), self.half_resistance_n(true) + self.half_resistance_n(false));
        }
        let [left, right] = [true, false].map(|left| (nc_req_n + supports.of(left), self.half_resistance_n(left)));
        if right.0 * left.1 > left.0 * right.1 || (right.0 * left.1 == left.0 * right.1 && right.1 < left.1) { right } else { left }
    }

    /// 📍️ The half of the neighbouring span beside the left (`true`) or right support.
    fn beyond(&self, supports: &SupportForces, left: bool) -> (f64, f64) {
        let reach = supports.neighbour_m / 2.0;
        if left { (self.origin_m - reach, self.origin_m) } else { (self.end_m(), self.end_m() + reach) }
    }

    /// 🔩️ The bar force and the resistance of the studs on the other side of every support with a hogging moment, from the entered studs of the neighbouring span up to its middle.
    pub fn beyond_supports_n(&self, supports: &SupportForces) -> Vec<(bool, f64, f64)> {
        [true, false]
            .into_iter()
            .filter(|left| supports.of(*left) > 0.0)
            .map(|left| {
                let (lo, hi) = self.beyond(supports, left);
                (left, supports.of(left), self.outside_span().filter(|row| row.x_m >= lo - EDGE_EPSILON_M && row.x_m <= hi + EDGE_EPSILON_M).map(|row| row.p_rd_n).sum())
            })
            .collect()
    }

    /// 📍️ The middle of the widest gap on the other side of the left (`true`) or right support.
    pub fn next_position_beyond(&self, supports: &SupportForces, left: bool) -> f64 {
        let (lo, hi) = self.beyond(supports, left);
        widest_gap_middle(self.outside_span().map(|row| row.x_m).filter(|x| *x >= lo && *x <= hi), lo, hi)
    }

    /// 🔢️ The studs of the weaker half of the span (a stud on the middle counts half in each half).
    pub fn half_count(&self) -> f64 {
        let count = |left: bool| self.in_span().map(|r| self.weight(r, left)).sum::<f64>();
        count(true).min(count(false))
    }

    /// 🔩️ The mean resistance of the studs inside the span (0 without studs): the single `P_Rd` the required stud count is expressed in.
    pub fn mean_resistance_n(&self) -> f64 {
        let n = self.in_span().count();
        if n == 0 { 0.0 } else { self.in_span().map(|r| r.p_rd_n).sum::<f64>() / n as f64 }
    }

    /// 🔩️ The smallest reduction `k_t` / `k_l` of the studs inside the span (1 without studs).
    pub fn min_reduction(&self) -> f64 {
        self.in_span().map(|r| r.reduction).reduce(f64::min).unwrap_or(1.0)
    }

    /// 🔩️ The largest shank diameter inside the span (0 without studs).
    pub fn max_diameter_m(&self) -> f64 {
        self.in_span().map(|r| r.diameter_m).reduce(f64::max).unwrap_or(0.0)
    }

    /// 🔩️ The smallest overall height inside the span (0 without studs).
    pub fn min_height_m(&self) -> f64 {
        self.in_span().map(|r| r.height_m).reduce(f64::min).unwrap_or(0.0)
    }

    /// 📏️ The gaps between the neighbouring stations of the designed span.
    pub fn gaps(&self) -> Vec<Gap> {
        let mut out = Vec::new();
        let mut previous: Option<&StudResistance> = None;
        for row in self.in_span() {
            if let Some(p) = previous.filter(|p| p.station != row.station) {
                out.push(Gap { before: p.id.clone(), after: row.id.clone(), after_x_m: row.x_m, gap_m: row.x_m - p.x_m, diameter_m: p.diameter_m.max(row.diameter_m) });
            }
            previous = Some(row);
        }
        out
    }

    /// 📍️ [`Self::next_position_beside`] for a span without bar forces over its supports.
    pub fn next_position_m(&self) -> f64 {
        self.next_position_beside(&SupportForces::default())
    }

    /// 📍️ The position of the next stud to insert. Equally strong halves take it on the span middle, where it adds half its resistance to each, as long as no stud stands there: studs at one place reduce each other, and more than two per rib count nothing. Otherwise it goes into the middle of the widest gap of the half that keeps less resistance beside its bar force, or the middle of that half when it holds no stud.
    pub fn next_position_beside(&self, supports: &SupportForces) -> f64 {
        let [left_n, right_n] = [true, false].map(|left| self.half_resistance_n(left) - supports.of(left));
        let taken = self.in_span().any(|row| (row.x_m - self.mid_m()).abs() <= STATION_TOLERANCE_M);
        if !taken && (left_n - right_n).abs() <= 1e-9 * left_n.abs().max(right_n.abs()) {
            return self.mid_m();
        }
        let left = left_n <= right_n;
        let (lo, hi) = if left { (self.origin_m, self.mid_m()) } else { (self.mid_m(), self.end_m()) };
        widest_gap_middle(self.in_span().filter(|r| self.weight(r, left) > 0.0).map(|r| cat::within(r.x_m, lo, hi)), lo, hi)
    }

    /// 🧱️ The cells of the stations of each half of the span: a cell reaches from the middle of the gap to the previous station to the middle of the gap to the next one, the outer cells reach the support and the span middle; a station on the middle is a member of the last cell of the left and of the first cell of the right half with half its resistance.
    pub fn cells(&self) -> Vec<Cell> {
        let index: Vec<usize> = self.rows.iter().enumerate().filter(|(_, r)| self.inside(r)).map(|(i, _)| i).collect();
        let mut out = Vec::new();
        for left in [true, false] {
            let (lo, hi) = if left { (self.origin_m, self.mid_m()) } else { (self.mid_m(), self.end_m()) };
            let mut stations: Vec<Vec<(usize, usize)>> = Vec::new();
            for (k, &i) in index.iter().enumerate().filter(|(_, &i)| self.weight(&self.rows[i], left) > 0.0) {
                let same = stations.last().is_some_and(|l| self.rows[l[0].1].station == self.rows[i].station);
                match stations.last_mut() {
                    Some(last) if same => last.push((k, i)),
                    _ => stations.push(vec![(k, i)]),
                }
            }
            let xs: Vec<f64> = stations.iter().map(|s| cat::within(self.rows[s[0].1].x_m, lo, hi)).collect();
            for (j, station) in stations.iter().enumerate() {
                let a = if j == 0 { lo } else { (xs[j - 1] + xs[j]) / 2.0 };
                let b = if j + 1 == xs.len() { hi } else { (xs[j] + xs[j + 1]) / 2.0 };
                let members: Vec<(usize, f64)> = station.iter().map(|&(k, i)| (k, self.weight(&self.rows[i], left))).collect();
                let resistance_n = station.iter().map(|&(_, i)| self.weight(&self.rows[i], left) * self.rows[i].p_rd_n).sum();
                out.push(Cell { left, a_m: a, b_m: b.max(a), members, resistance_n });
            }
        }
        out
    }

    /// ⚖️ The longitudinal shear force every stud inside the span carries when the shear flow is `flow(x)` [N/m]: the flow acts on the cell of each station and the station shares it between its studs in proportion to their resistance.
    pub fn forces(&self, flow: &dyn Fn(f64) -> f64) -> Vec<StudForce> {
        let inside: Vec<&StudResistance> = self.in_span().collect();
        let mut out: Vec<StudForce> = inside.iter().map(|r| StudForce { id: r.id.clone(), x_m: r.x_m, force_n: 0.0, resistance_n: r.p_rd_n }).collect();
        for cell in self.cells() {
            let force = flow(cell.mid_m()).abs() * cell.length_m();
            for &(k, w) in &cell.members {
                out[k].force_n += if cell.resistance_n > 1e-9 { force * w * inside[k].p_rd_n / cell.resistance_n } else { 0.0 };
            }
        }
        out
    }
}

/// 📍️ The middle of the widest gap the ascending positions `xs` leave between `lo` and `hi`.
fn widest_gap_middle(xs: impl Iterator<Item = f64>, lo: f64, hi: f64) -> f64 {
    let xs: Vec<f64> = std::iter::once(lo).chain(xs).chain([hi]).collect();
    xs.windows(2).map(|w| (w[1] - w[0], (w[0] + w[1]) / 2.0)).fold((-1.0, (lo + hi) / 2.0), |best, g| if g.0 > best.0 { g } else { best }).1
}

/// 🧱️ The cell of one stud station in one half of the span.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub left: bool,
    pub a_m: f64,
    pub b_m: f64,
    pub members: Vec<(usize, f64)>,
    pub resistance_n: f64,
}

impl Cell {
    /// 📏️ The length of the cell [m].
    pub fn length_m(&self) -> f64 {
        self.b_m - self.a_m
    }

    /// 📍️ The middle of the cell.
    pub fn mid_m(&self) -> f64 {
        (self.a_m + self.b_m) / 2.0
    }

    /// 🔩️ The resistance per length `Σ w·P_Rd / length` [N/m] the cell offers to the shear flow.
    pub fn resistance_n_per_m(&self) -> f64 {
        self.resistance_n / self.length_m().max(1e-9)
    }
}

/// ⚖️ The longitudinal shear force one stud carries against its resistance.
#[derive(Clone, Debug, PartialEq)]
pub struct StudForce {
    pub id: String,
    pub x_m: f64,
    pub force_n: f64,
    pub resistance_n: f64,
}

impl StudForce {
    /// 📊️ The utilisation `P_Ed / P_Rd` (infinite for a stud without resistance that has to carry force).
    pub fn utilisation(&self) -> f64 {
        if self.resistance_n > 1e-9 { self.force_n / self.resistance_n } else if self.force_n > 0.0 { f64::INFINITY } else { 0.0 }
    }
}

/// ⚖️ The uniform plastic shear flow of ductile studs (EN 1994-1-1, 6.6.1.2 and 6.6.2.2): the required concrete force `nc_req_n` spread over the half span.
pub fn plastic_flow_n_per_m(nc_req_n: f64, span_m: f64) -> f64 {
    nc_req_n / (span_m / 2.0).max(1e-9)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_norm_en1994_model::En1994Snapshot;

    fn stud(id: &str, x: f64) -> Stud {
        Stud { id: id.into(), beam_id: "beam-B1".into(), x_m: x, diameter_m: 0.019, height_m: 0.095, f_u_pa: 450e6 }
    }

    fn beam() -> CompositeBeam {
        let mut beam = En1994Snapshot::example(AnnexChoice::En).beams[0].clone();
        beam.id = "beam-B1".into();
        beam
    }

    #[test]
    fn studs_at_one_position_form_a_station_and_the_sheeting_reduction_follows_the_station_size() {
        let beam = beam();
        let studs = vec![stud("a", 0.5), stud("b", 0.5), stud("c", 1.0)];
        let rows = of(&beam, &studs, AnnexChoice::En).rows;
        assert_eq!((rows[0].n_r, rows[1].n_r, rows[2].n_r), (2, 2, 1));
        assert_eq!(rows[0].station, rows[1].station);
        assert_ne!(rows[0].station, rows[2].station);
        let params = AnnexParams::for_annex(AnnexChoice::En);
        assert!((rows[2].p_rd_n - resistance_of(&beam, &studs[2], 1, &params).3).abs() < 1e-9);
        assert!(rows[0].p_rd_n <= rows[2].p_rd_n + 1e-9);
    }

    #[test]
    fn the_forces_of_a_uniform_flow_sum_to_the_flow_times_the_span() {
        let beam = beam();
        let origin = of(&beam, &[], AnnexChoice::En).origin_m;
        let span = beam.span_m;
        let studs: Vec<Stud> = (0..10).map(|k| stud(&format!("s{k}"), origin + (k as f64 + 0.5) * span / 10.0)).collect();
        let forces = of(&beam, &studs, AnnexChoice::En).forces(&|_| 1000.0);
        let total: f64 = forces.iter().map(|f| f.force_n).sum();
        assert!((total - 1000.0 * span).abs() < 1e-6, "{total}");
        assert!(forces.iter().all(|f| (f.force_n - 1000.0 * span / 10.0).abs() < 1e-6));
    }

    #[test]
    fn a_stud_on_the_middle_belongs_to_both_halves_with_half_its_resistance() {
        let beam = beam();
        let origin = of(&beam, &[], AnnexChoice::En).origin_m;
        let span = beam.span_m;
        let studs = vec![stud("l", origin + span / 4.0), stud("m", origin + span / 2.0), stud("r", origin + 3.0 * span / 4.0)];
        let set = of(&beam, &studs, AnnexChoice::En);
        let p = set.rows[0].p_rd_n;
        assert!((set.half_resistance_n(true) - 1.5 * p).abs() < 1e-6 * p.max(1.0));
        assert!((set.capacity_n() - 1.5 * p).abs() < 1e-6 * p.max(1.0));
        assert!((set.half_count() - 1.5).abs() < 1e-12);
    }

    #[test]
    fn the_next_stud_goes_into_the_widest_gap_of_the_weaker_half_or_the_middle_of_equal_halves() {
        let beam = beam();
        let origin = of(&beam, &[], AnnexChoice::En).origin_m;
        let span = beam.span_m;
        let mut studs = vec![stud("a", origin + 0.1 * span), stud("b", origin + 0.2 * span), stud("c", origin + 0.7 * span), stud("d", origin + 0.8 * span), stud("e", origin + 0.9 * span)];
        assert!((of(&beam, &studs, AnnexChoice::En).next_position_m() - (origin + 0.35 * span)).abs() < 1e-9);
        studs.pop();
        for equal in [studs.as_slice(), &[]] {
            assert!((of(&beam, equal, AnnexChoice::En).next_position_m() - (origin + 0.5 * span)).abs() < 1e-9);
        }
    }

    #[test]
    fn studs_inserted_one_after_another_never_share_a_place_and_strengthen_both_halves() {
        let beam = beam();
        let origin = of(&beam, &[], AnnexChoice::En).origin_m;
        let mut studs = vec![stud("m", origin + beam.span_m / 2.0)];
        let mut strongest = of(&beam, &studs, AnnexChoice::En).capacity_n();
        for round in 0..20 {
            for step in 0..2 {
                let x = of(&beam, &studs, AnnexChoice::En).next_position_m();
                assert!(studs.iter().all(|s| (s.x_m - x).abs() > STATION_TOLERANCE_M), "{x}");
                studs.push(stud(&format!("n{round}-{step}"), x));
            }
            let capacity = of(&beam, &studs, AnnexChoice::En).capacity_n();
            assert!(capacity > strongest, "{round}: {capacity} {strongest}");
            strongest = capacity;
        }
    }

    /// 🧵️ Bars of 5 cm²/m at 500 MPa / 1.15 over an effective width of 2·min(0.25·(8 + 8)/8, 1.5) = 1 m pull with 217.39 kN; only the end beside the support carries them, on a cantilever all studs.
    #[test]
    fn the_bars_over_a_support_load_the_studs_beside_it() {
        use semio_s_artifact_norm_en1994_model::SupportCondition;
        let mut beam = beam();
        (beam.span_m, beam.adjacent_span_m, beam.spacing_m, beam.as_hogging_m2_per_m) = (8.0, 0.0, 3.0, 5.0e-4);
        let force = 5.0e-4 * 500e6 / 1.15;
        let mut at = |support| {
            beam.support = support;
            support_forces(&beam, 355e6, AnnexChoice::En)
        };
        assert_eq!(at(SupportCondition::SimplySupported), SupportForces::default());
        let end = at(SupportCondition::EndSpan);
        assert!(end.left_n == 0.0 && (end.right_n - force).abs() < 1e-6 * force);
        let interior = at(SupportCondition::InteriorSpan);
        assert!((interior.left_n - force).abs() < 1e-6 * force && interior.left_n == interior.right_n);
        let cantilever = at(SupportCondition::Cantilever);
        assert!(cantilever.cantilever && cantilever.left_n > 0.0);
        beam.support = SupportCondition::EndSpan;
        let origin = of(&beam, &[], AnnexChoice::En).origin_m;
        let set = of(&beam, &[stud("l", origin + 2.0), stud("r", origin + 6.0)], AnnexChoice::En);
        let p = set.rows[0].p_rd_n;
        assert_eq!(set.governing_transfer_n(1e5, &end), (1e5 + end.right_n, p));
        assert_eq!(set.span_capacity_n(&end), (p - end.right_n).max(0.0));
        assert_eq!(set.governing_transfer_n(0.0, &cantilever), (cantilever.left_n, 2.0 * p));
        assert!(set.next_position_beside(&end) > origin + 4.0);
        assert_eq!(set.beyond_supports_n(&end), [(false, end.right_n, 0.0)]);
        let across = of(&beam, &[stud("l", origin + 2.0), stud("r", origin + 6.0), stud("n", origin + 9.0), stud("far", origin + 13.0)], AnnexChoice::En);
        assert_eq!(across.beyond_supports_n(&end), [(false, end.right_n, p)], "the neighbouring span counts up to its middle");
        assert_eq!(across.next_position_beyond(&end, false), origin + 10.5);
    }

    #[test]
    fn the_gaps_join_the_stations_of_the_span_and_the_outside_studs_carry_nothing() {
        let beam = beam();
        let origin = of(&beam, &[], AnnexChoice::En).origin_m;
        let span = beam.span_m;
        let studs = vec![stud("a", origin + 1.0), stud("b", origin + 1.0), stud("c", origin + 1.5), stud("out", origin + span + 2.0)];
        let set = of(&beam, &studs, AnnexChoice::En);
        let gaps = set.gaps();
        assert_eq!(gaps.len(), 1);
        assert!((gaps[0].gap_m - 0.5).abs() < 1e-9 && gaps[0].after == "c");
        assert_eq!(set.outside_span().count(), 1);
        assert_eq!(set.forces(&|_| 1.0).len(), 3);
    }
}
