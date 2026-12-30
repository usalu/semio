//! 🧮️ Profile: the vertical state of one wall under one load case (design actions at top, middle and bottom, eccentricities, reduction factors Φ and utilisation per station),
//! computed through the same public `masonry` functions and the same EN 1990 combinations as the compression checks, so zones and diagrams agree with the report.

extern crate semio_s_artifact_norm_en1996_model as model;
extern crate semio_s_artifact_norm_en1996_schema as schema;
extern crate semio_s_plugin_norm_compliance as norm;

use model::{ConcentratedLoad, En1996Snapshot, MasonryWall, WallLoadCase};
use norm::{AnnexChoice, DesignSituation};
use schema::checks::masonry as m;
use std::cell::RefCell;
use std::collections::HashMap;

/// ⚖️ One EN 1990 combination: vertical design force `n` at top, middle and bottom, design shear `v` and design wind pressure `w`.
#[derive(Clone, Debug, PartialEq)]
pub struct Effects {
    pub n: [f64; 3],
    pub v: f64,
    pub w: f64,
}

/// ⚖️ The ULS combinations of a load case for the annex: the design effects of the shared EN 1990 combination (`m::design_effects`) at top, middle and bottom.
pub fn effects(annex: AnnexChoice, wall: &MasonryWall, lc: &WallLoadCase, default: DesignSituation, reliability_class: norm::ReliabilityClass) -> Vec<Effects> {
    m::design_effects(annex, wall, lc, default, reliability_class).into_iter().map(|d| Effects { n: [d.n_top, d.n_mid, d.n_bot], v: d.v, w: d.w_pa }).collect()
}

/// 🧱️ The vertical state of a wall under one load case; station order is top, middle, bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub load_case: String,
    pub gamma_m: f64,
    pub f_d: f64,
    pub area: f64,
    pub n: [f64; 3],
    pub e_top: f64,
    pub e_bottom: f64,
    pub e_init: f64,
    pub e_hm: f64,
    pub e_k: f64,
    pub e_mk: f64,
    pub e_slab: f64,
    pub e_theta: f64,
    pub phi: [f64; 3],
    pub phi2: f64,
    pub utilisation: [f64; 3],
    pub lambda: f64,
    pub wind: f64,
    pub shear_sigma: f64,
    /// 🌬️ Design moment of wind and earth pressure per metre of wall [N·m/m].
    pub lateral_moment: f64,
    pub n_min: f64,
}

impl Profile {
    pub fn governing_station(&self) -> usize {
        (0..3).max_by(|a, b| self.utilisation[*a].total_cmp(&self.utilisation[*b])).unwrap_or(0)
    }

    /// 📏️ The eccentricity Φ takes at the head or the base of a wall of thickness `t`: the acting one with the initial part, at least 0.05 t, drawn within the wall.
    pub fn design_eccentricity(&self, acting: f64, t: f64) -> f64 {
        (acting + self.e_init).max(0.05 * t).min(0.5 * t)
    }

    pub fn resistance(&self, station: usize) -> f64 {
        self.phi[station] * self.f_d * self.area
    }
}

/// 🧮️ The profile of `wall` under `lc` for the document annex, masonry class and design situation.
pub fn profile(document: &En1996Snapshot, wall: &MasonryWall, lc: &WallLoadCase) -> Profile {
    let gamma_m = m::AnnexParams::for_load_case(document.annex, document.masonry_class, document.design_situation, lc).gamma_m();
    let f_d = m::f_d_pa(document.annex, wall, gamma_m, m::exceptional_situation(lc, document.design_situation));
    let area = m::bearing_area_m2(document.annex, wall);
    let all = m::design_effects(document.annex, wall, lc, document.design_situation, document.reliability_class);
    let (ends, middle) = (m::governing_compression(document.annex, wall, lc, &all), m::governing_middle(document.annex, wall, lc, &all));
    let gs = m::governing_shear(wall, &all);
    let n = [ends.n_top, if middle.n_mid < 0.0 { middle.n_mid } else { middle.n_peak }, ends.n_bot];
    let m::CompressionStations { phi: [phi_top, _, phi_bottom], phi2, e_top, e_bottom, e_init, e_slab, e_theta, .. } = m::compression_stations(document.annex, wall, lc, ends);
    let m::CompressionStations { phi: [_, phi_middle, _], e_hm, e_k, e_mk, .. } = m::compression_stations(document.annex, wall, lc, middle);
    let pressed = [phi_top, phi_middle, phi_bottom];
    let phi = [0, 1, 2].map(|i| if n[i] < 0.0 { 0.0 } else { pressed[i] });
    let utilisation = [0, 1, 2].map(|i| (n[i].abs() / (phi[i] * f_d * area).max(1e-9)).min(semio_s_plugin_norm_compliance::UTILIZATION_CAP));
    Profile {
        load_case: lc.id.clone(),
        gamma_m,
        f_d,
        area,
        n,
        e_top,
        e_bottom,
        e_init,
        e_hm,
        e_k,
        e_mk,
        e_slab,
        e_theta,
        phi,
        phi2,
        utilisation,
        lambda: m::slenderness(document.annex, wall),
        wind: m::governing_lateral(&all).w_pa * m::strip_load_factor(wall),
        shear_sigma: gs.n_mid / m::area_m2(wall).max(1e-9),
        lateral_moment: m::lateral_moment_nm(wall, all.iter().map(|e| e.w_pa).fold(0.0, f64::max), m::gamma_q(document.annex, document.reliability_class, m::exceptional_situation(lc, document.design_situation)) * m::earth_moment_nm(lc.h_k_earth_n, wall.height_m)) / m::effective_length_m(wall),
        n_min: all.iter().map(|e| e.n_mid).fold(f64::INFINITY, f64::min),
    }
}

type Basis = (AnnexChoice, model::MasonryClass, DesignSituation, norm::ReliabilityClass, MasonryWall);

fn basis_of(document: &En1996Snapshot, wall: &MasonryWall) -> Basis {
    (document.annex, document.masonry_class, document.design_situation, document.reliability_class, wall.clone())
}

const MEMO_CAPACITY: usize = 4096;

fn memoised<T: Clone>(memo: &'static std::thread::LocalKey<RefCell<HashMap<String, (Basis, T)>>>, document: &En1996Snapshot, wall: &MasonryWall, compute: impl FnOnce() -> T) -> T {
    let basis = basis_of(document, wall);
    if let Some(known) = memo.with(|memo| memo.borrow().get(&wall.id).filter(|(known, _)| *known == basis).map(|(_, value)| value.clone())) {
        return known;
    }
    let value = compute();
    memo.with(|memo| {
        let mut memo = memo.borrow_mut();
        if memo.len() >= MEMO_CAPACITY {
            memo.clear();
        }
        memo.insert(wall.id.clone(), (basis, value.clone()));
    });
    value
}

thread_local! {
    static GOVERNING: RefCell<HashMap<String, (Basis, Option<Profile>)>> = RefCell::new(HashMap::new());
    static LATERAL: RefCell<HashMap<String, (Basis, Option<Lateral>)>> = RefCell::new(HashMap::new());
}

/// 🧮️ The profile of the load case with the largest station utilisation; `None` for a wall without load cases. Memoised per wall on the document basis (annex, class, situation, reliability class) and the wall row: every module of one projection asks for it again.
pub fn governing(document: &En1996Snapshot, wall: &MasonryWall) -> Option<Profile> {
    memoised(&GOVERNING, document, wall, || {
        wall.load_cases
            .iter()
            .map(|lc| profile(document, wall, lc))
            .max_by(|a, b| a.utilisation[a.governing_station()].total_cmp(&b.utilisation[b.governing_station()]))
    })
}

/// 🧱️ The lateral resistance of a wall panel: design moments of resistance per metre in the two directions, the edge conditions of the held sides and the design wind pressure of the governing load case.
#[derive(Clone, Debug, PartialEq)]
pub struct Lateral {
    pub load_case: String,
    pub m1: f64,
    pub m2: f64,
    pub edges: m::numerical_models::Edges,
    pub l_ef: f64,
    pub w_ed: f64,
}

impl Lateral {
    pub fn pressure(&self, l: f64, h: f64) -> f64 {
        m::numerical_models::yield_line_pressure(self.edges, l, h, self.m1, self.m2)
    }
}

/// 🧱️ The lateral resistance of `wall` under the load case with the largest wind pressure; `None` when no load case carries wind.
pub fn lateral(document: &En1996Snapshot, wall: &MasonryWall) -> Option<Lateral> {
    memoised(&LATERAL, document, wall, || lateral_of(document, wall))
}

fn lateral_of(document: &En1996Snapshot, wall: &MasonryWall) -> Option<Lateral> {
    let lc = wall.load_cases.iter().filter(|lc| m::wind_pressure_pa(lc) > 0.0).max_by(|a, b| m::wind_pressure_pa(a).total_cmp(&m::wind_pressure_pa(b)))?;
    let gamma_m = m::AnnexParams::for_document(document.annex, document.masonry_class, document.design_situation).gamma_m();
    let z = wall.thickness_m * wall.thickness_m / 6.0;
    let sigma = governing(document, wall).map_or(0.0, |p| (p.n_min / m::area_m2(wall).max(1e-9)).min(0.2 * p.f_d).max(0.0));
    let code = match wall.support_sides {
        0..=2 => "SSFF",
        3 => "SSSF",
        _ => "SSSS",
    };
    let yq = m::gamma_q(document.annex, document.reliability_class, m::exceptional_situation(lc, document.design_situation));
    Some(Lateral {
        load_case: lc.id.clone(),
        m1: (m::f_xk_pa(document.annex, 1, wall) / gamma_m + sigma) * z,
        m2: m::f_xk_pa(document.annex, 2, wall) / gamma_m * z,
        edges: m::numerical_models::Edges::parse(code)?,
        l_ef: wall.length_m,
        w_ed: yq * m::wind_pressure_pa(lc) * m::strip_load_factor(wall),
    })
}

/// 📐️ The bearing area A_b, the effective area A_ef = l_efm·t (60° spread to mid-height, ending at the wall ends, at most the net loaded length) and the enhancement β of Eq. 6.10 of a concentrated load, the same terms the check evaluates.
pub fn bearing_terms(wall: &MasonryWall, c: &ConcentratedLoad) -> (f64, f64, f64) {
    let ab = if c.bearing_area_m2 > 0.0 { m::bearing_contact_m2(wall, c) } else { c.bearing_length_m * wall.thickness_m };
    let a_ef = m::effective_bearing_length_m(wall, c) * wall.thickness_m;
    (ab, a_ef, m::concentrated_beta(wall.unit_group, m::end_distance_m(wall, c), wall.height_m, ab, a_ef))
}
