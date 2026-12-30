//! 🏛️ Concrete-encased and partially encased I-section columns: the N–M interaction polygon A, C, D, B of EN 1994-1-1, 6.7.3.2 (Fig. 6.19) from the true cross-section by plastic strip integration, so the axes of the polygon are consistent (review finding 31b).

const STRIPS: usize = 800;

/// 📏️ The smallest concrete cover [m] of a flange that needs no check of local buckling (6.7.5.1(2), not compared with the printed standard).
pub const LEAST_FLANGE_COVER_M: f64 = 0.04;

/// 🧱️ Encasement kind: concrete around the whole I-section, or only between its flanges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encasement {
    Full,
    BetweenFlanges,
}

/// 📐️ Geometry (m, m²) of the I-section with its concrete and longitudinal bars, bending about the strong axis with the depth `h_c` along the bending plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EncasedI {
    pub kind: Encasement,
    pub b_c: f64,
    pub h_c: f64,
    pub h: f64,
    pub b: f64,
    pub tw: f64,
    pub tf: f64,
    pub as_m2: f64,
    pub cover: f64,
}

/// 💪️ Design strengths [Pa]: steel f_yd, concrete f_cd including the 0.85 factor, bars f_sd.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strengths {
    pub fyd: f64,
    pub fcd: f64,
    pub fsd: f64,
}

impl EncasedI {
    /// 🧱️ Whether the concrete holds the flanges of a fully encased section, so that no plate can buckle: at least 40 mm and a sixth of the flange width on every side (6.7.5.1(2), not compared with the printed standard).
    pub fn flanges_are_covered(&self) -> bool {
        self.kind == Encasement::Full && ((self.h_c - self.h) / 2.0).min((self.b_c - self.b) / 2.0) >= LEAST_FLANGE_COVER_M.max(self.b / 6.0) - 1e-9
    }

    /// 📐️ Steel area of the I-section.
    pub fn steel_area(&self) -> f64 {
        2.0 * self.b * self.tf + (self.h - 2.0 * self.tf).max(0.0) * self.tw
    }

    fn concrete_extent(&self) -> (f64, f64) {
        match self.kind {
            Encasement::Full => (self.b_c, self.h_c),
            Encasement::BetweenFlanges => (self.b, self.h),
        }
    }

    /// 📐️ Second moment of the sharp-edged I-section about its strong axis.
    pub fn steel_second_moment(&self) -> f64 {
        (self.b * self.h.powi(3) - (self.b - self.tw).max(0.0) * (self.h - 2.0 * self.tf).max(0.0).powi(3)) / 12.0
    }

    /// 📐️ Second moment of the sharp-edged I-section about its weak axis.
    pub fn steel_second_moment_weak(&self) -> f64 {
        (2.0 * self.tf * self.b.powi(3) + (self.h - 2.0 * self.tf).max(0.0) * self.tw.powi(3)) / 12.0
    }

    /// 📐️ Second moments of the whole outline, steel and concrete, about the strong and the weak axis.
    pub fn outline_second_moments(&self) -> (f64, f64) {
        let (width, height) = self.concrete_extent();
        (width * height.powi(3) / 12.0, height * width.powi(3) / 12.0)
    }

    /// 📏️ Distances of the corner bars from the strong and from the weak axis.
    pub fn bar_levels(&self) -> (f64, f64) {
        (self.bar_level(), (self.concrete_extent().0 / 2.0 - self.cover).max(0.0))
    }

    /// 📐️ Concrete area including the space of the bars.
    pub fn concrete_gross(&self) -> f64 {
        match self.kind {
            Encasement::Full => self.b_c * self.h_c - self.steel_area(),
            Encasement::BetweenFlanges => (self.b - self.tw).max(0.0) * (self.h - 2.0 * self.tf).max(0.0),
        }
    }

    /// 📐️ Net concrete area (gross minus steel and bars).
    pub fn concrete_area(&self) -> f64 {
        (self.concrete_gross() - self.as_m2).max(0.0)
    }

    fn bar_level(&self) -> f64 {
        let (_, h) = self.concrete_extent();
        let limit = match self.kind {
            Encasement::Full => h / 2.0,
            Encasement::BetweenFlanges => h / 2.0 - self.tf,
        };
        (h / 2.0 - self.cover).clamp(0.0, limit.max(0.0))
    }

    fn widths(&self, y: f64) -> (f64, f64) {
        let (_, h_ext) = self.concrete_extent();
        let in_flange = y.abs() >= self.h / 2.0 - self.tf && y.abs() <= self.h / 2.0;
        let in_web = y.abs() < self.h / 2.0 - self.tf;
        let steel = if in_flange { self.b } else if in_web { self.tw } else { 0.0 };
        let gross = if y.abs() <= h_ext / 2.0 { self.concrete_extent().0 } else { 0.0 };
        let concrete = match self.kind {
            Encasement::Full => (gross - steel).max(0.0),
            Encasement::BetweenFlanges => if in_web { (self.b - self.tw).max(0.0) } else { 0.0 },
        };
        (steel, concrete)
    }

    /// 🧮️ Resultant `(N, M)` of the plastic stress blocks with the neutral axis at `y_na` above the centroid (compression above, moments about the centroid, N and M positive for compression and counter-clockwise lever arms).
    pub fn resultant(&self, s: &Strengths, y_na: f64) -> (f64, f64) {
        let (_, h_ext) = self.concrete_extent();
        self.stress_blocks(s, y_na, [h_ext / 2.0, self.h / 2.0, self.h / 2.0 - self.tf], self.bar_level(), |y| self.widths(y))
    }

    /// 🧮️ [`Self::resultant`] about the weak axis with the neutral axis at `x_na` beside the web.
    pub fn resultant_weak(&self, s: &Strengths, x_na: f64) -> (f64, f64) {
        let (b_ext, _) = self.concrete_extent();
        self.stress_blocks(s, x_na, [b_ext / 2.0, self.b / 2.0, self.tw / 2.0], self.bar_levels().1, |x| self.depths(x))
    }

    fn depths(&self, x: f64) -> (f64, f64) {
        let (b_ext, h_ext) = self.concrete_extent();
        let (in_web, in_flange) = (x.abs() <= self.tw / 2.0, x.abs() <= self.b / 2.0);
        let steel = if in_web { self.h } else if in_flange { 2.0 * self.tf } else { 0.0 };
        let concrete = match self.kind {
            Encasement::Full => if x.abs() <= b_ext / 2.0 { (h_ext - steel).max(0.0) } else { 0.0 },
            Encasement::BetweenFlanges => if in_flange && !in_web { (self.h - 2.0 * self.tf).max(0.0) } else { 0.0 },
        };
        (steel, concrete)
    }

    fn stress_blocks(&self, s: &Strengths, axis: f64, levels: [f64; 3], bars: f64, widths: impl Fn(f64) -> (f64, f64)) -> (f64, f64) {
        let top = levels[0].max(levels[1]);
        let net = self.concrete_area() / self.concrete_gross().max(1e-12);
        let mut cuts: Vec<f64> = levels.into_iter().flat_map(|level| [-level, level]).chain([axis]).filter(|at| (-top..=top).contains(at)).collect();
        cuts.sort_by(f64::total_cmp);
        let (mut n, mut m) = (0.0, 0.0);
        for span in cuts.windows(2) {
            let (len, at) = (span[1] - span[0], 0.5 * (span[0] + span[1]));
            let (steel, concrete) = widths(at);
            let f = (if at > axis { steel * s.fyd + concrete * net * s.fcd } else { -steel * s.fyd }) * len;
            n += f;
            m += f * at;
        }
        for at in [bars, -bars] {
            let f = self.as_m2 / 2.0 * s.fsd * if at > axis { 1.0 } else { -1.0 };
            n += f;
            m += f * at;
        }
        (n, m)
    }

    /// 🌡️ The section as strips for the strain-compatibility reference curve.
    pub fn strips(&self, s: &Strengths) -> super::strain_curve::Strips {
        let top = self.concrete_extent().1.max(self.h) / 2.0;
        let dy = 2.0 * top / STRIPS as f64;
        let net = self.concrete_area() / self.concrete_gross().max(1e-12);
        let (steel, concrete): (Vec<f64>, Vec<f64>) = (0..STRIPS)
            .map(|k| {
                let (steel, concrete) = self.widths(-top + (k as f64 + 0.5) * dy);
                (steel, concrete * net)
            })
            .unzip();
        let level = self.bar_level();
        super::strain_curve::Strips { top, steel, concrete, bars: [(level, self.as_m2 / 2.0), (-level, self.as_m2 / 2.0)], fyd: s.fyd, fcd: s.fcd, fsd: s.fsd }
    }

    /// 📐️ Plastic resistance N_pl,Rd = A_a·f_yd + A_c·f_cd + A_s·f_sd.
    pub fn n_pl(&self, s: &Strengths) -> f64 {
        self.steel_area() * s.fyd + self.concrete_area() * s.fcd + self.as_m2 * s.fsd
    }

    /// 📐️ Concrete resistance N_pm,Rd = A_c·f_cd.
    pub fn n_pm(&self, s: &Strengths) -> f64 {
        self.concrete_area() * s.fcd
    }
}

/// 🏛️ Polygon vertices A, C, D, B as `(N, M)` [N, N·m] from the true geometry: A `(N_pl, 0)`, C `(N_pm, M_pl)`, D `(N_pm/2, M_max)` and B `(0, M_pl)`.
pub fn interaction_polygon(g: &EncasedI, s: &Strengths) -> [(f64, f64); 4] {
    vertices(g, s, g.concrete_extent().1.max(g.h) / 2.0, |at| g.resultant(s, at))
}

/// 🏛️ [`interaction_polygon`] for bending about the weak axis.
pub fn interaction_polygon_weak(g: &EncasedI, s: &Strengths) -> [(f64, f64); 4] {
    vertices(g, s, g.concrete_extent().0.max(g.b) / 2.0, |at| g.resultant_weak(s, at))
}

fn vertices(g: &EncasedI, s: &Strengths, top: f64, resultant: impl Fn(f64) -> (f64, f64)) -> [(f64, f64); 4] {
    let (mut lo, mut hi) = (-top, top);
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if resultant(mid).0 > 0.0 { lo = mid } else { hi = mid }
    }
    let b = resultant(0.5 * (lo + hi));
    let d = resultant(0.0);
    [(g.n_pl(s), 0.0), (g.n_pm(s), b.1), (0.5 * g.n_pm(s), d.1), (0.0, b.1)]
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
