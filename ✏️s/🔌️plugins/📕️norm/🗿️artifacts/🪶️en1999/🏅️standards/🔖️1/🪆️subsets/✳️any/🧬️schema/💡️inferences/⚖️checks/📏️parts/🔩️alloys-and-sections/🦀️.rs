//! 🔩️ EN 1999-1-1 alloys, HAZ, classification, effective sections and member stability: pure clause functions. See [`super`].

use crate::*;
use semio_s_artifact_norm_en1999_model::{AluminiumSection, PlateElement};
use semio_s_plugin_norm_mechanics as mechanics;
use semio_s_plugin_norm_compliance::ndp_common;
use std::f64::consts::PI;

//#region 🔖️Alloys
/// 🔩 EN 1999-1-1 Table 3.2 properties of one alloy temper and thickness band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlloyProps {
    pub f_o_pa: f64,
    pub f_u_pa: f64,
    pub buckling_class_a: bool,
    pub rho_o_haz: f64,
    pub rho_u_haz: f64,
    pub t_max_m: f64,
    pub rows: &'static AlloyRows,
}

/// 🔖️ Registry rows of one alloy temper in one thickness band of Table 3.2; the buckling class is 1 for A and 2 for B.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlloyRows {
    pub key: &'static str,
    pub t_max: &'static str,
    pub f_o: &'static str,
    pub f_u: &'static str,
    pub buckling_class: &'static str,
    pub rho_o_haz: &'static str,
    pub rho_u_haz: &'static str,
    pub forms: &'static [ProductForm],
    pub haz_reduction: Option<HazReduction>,
}

/// 🔥️ Further reduction of the HAZ strengths of Table 3.2 (its footnote on the welding process and the thickness): the registry row of the factor, and whether a TIG weld takes it at every thickness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HazReduction {
    pub factor: &'static str,
    pub every_tig: bool,
}

impl AlloyProps {
    /// 🔥️ These properties beside a weld in a plate of thickness `t_m`: the HAZ strengths of Table 3.2 hold for MIG welds up to one thickness and for TIG welds up to a smaller one and fall by the registered factor beyond, for a TIG weld in a heat-treated alloy also below it.
    pub fn beside_a_weld(self, t_m: f64, tig: bool) -> Self {
        let Some(reduction) = self.rows.haz_reduction else { return self };
        let factor = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
            let covered = ndp_common(if tig { HAZ_STRENGTH_T_TIG } else { HAZ_STRENGTH_T_MIG });
            let times = i32::from(tig && reduction.every_tig) + i32::from(t_m > covered + 1e-12);
            ndp_common(reduction.factor).powi(times)
        }).0;
        Self { rho_o_haz: self.rho_o_haz * factor, rho_u_haz: self.rho_u_haz * factor, ..self }
    }
}

/// 🔖️ Largest thickness [m] the HAZ strengths of Table 3.2 hold for, by welding process.
pub const HAZ_STRENGTH_T_MIG: &str = "ndp.en1999.haz-strength.t-max-mig";
pub const HAZ_STRENGTH_T_TIG: &str = "ndp.en1999.haz-strength.t-max-tig";

impl AlloyRows {
    fn read(&'static self) -> AlloyProps {
        semio_s_plugin_norm_compliance::record_ndp_reads(|| AlloyProps {
            f_o_pa: ndp_common(self.f_o),
            f_u_pa: ndp_common(self.f_u),
            buckling_class_a: ndp_common(self.buckling_class) == 1.0,
            rho_o_haz: ndp_common(self.rho_o_haz),
            rho_u_haz: ndp_common(self.rho_u_haz),
            t_max_m: ndp_common(self.t_max),
            rows: self,
        }).0
    }

    /// 🔖️ The rows a check on f_o rests on: the strength and the band it holds for.
    pub fn yielding(&self) -> Vec<&'static str> { vec![self.f_o, self.t_max] }

    /// 🔖️ The rows a check on f_u rests on: the strength and the band it holds for.
    pub fn ultimate(&self) -> Vec<&'static str> { vec![self.f_u, self.t_max] }

    /// 🔖️ The rows of a classified section or plate: the strength, its band and the buckling class.
    pub fn classified(&self) -> Vec<&'static str> { vec![self.f_o, self.t_max, self.buckling_class] }

    /// 🔖️ The rows of a plate beside a weld: both strengths, their band and both HAZ factors.
    pub fn welded(&self) -> Vec<&'static str> { [vec![self.f_o, self.f_u, self.t_max, self.rho_u_haz], self.haz_yielding()].concat() }

    /// 🔖️ The rows of the HAZ factor on f_o: the factor of the table and, where the alloy has one, its further reduction with the thickness limits.
    pub fn haz_yielding(&self) -> Vec<&'static str> { self.with_reduction(self.rho_o_haz) }

    /// 🔖️ The rows of the HAZ factor on f_u, as [`Self::haz_yielding`].
    pub fn haz_ultimate(&self) -> Vec<&'static str> { self.with_reduction(self.rho_u_haz) }

    fn with_reduction(&self, factor: &'static str) -> Vec<&'static str> { std::iter::once(factor).chain(self.haz_reduction.iter().flat_map(|r| [r.factor, HAZ_STRENGTH_T_MIG, HAZ_STRENGTH_T_TIG])).collect() }
}

macro_rules! alloy_rows {
    ($key:literal, $band:literal, $forms:expr, $haz:expr) => {
        AlloyRows {
            key: $key,
            t_max: concat!("ndp.en1999.alloy.", $key, ".", $band, ".t-max"),
            f_o: concat!("ndp.en1999.alloy.", $key, ".", $band, ".f-o"),
            f_u: concat!("ndp.en1999.alloy.", $key, ".", $band, ".f-u"),
            buckling_class: concat!("ndp.en1999.alloy.", $key, ".", $band, ".buckling-class"),
            rho_o_haz: concat!("ndp.en1999.alloy.", $key, ".", $band, ".rho-o-haz"),
            rho_u_haz: concat!("ndp.en1999.alloy.", $key, ".", $band, ".rho-u-haz"),
            forms: $forms,
            haz_reduction: $haz,
        }
    };
}

use semio_s_artifact_norm_en1999_model::ProductForm;
const EXTRUDED: &[ProductForm] = &[ProductForm::ExtrudedProfile, ProductForm::ExtrudedTube, ProductForm::ExtrudedBar];
const HOLLOW_OR_OPEN: &[ProductForm] = &[ProductForm::ExtrudedProfile, ProductForm::ExtrudedTube];
const PROFILE: &[ProductForm] = &[ProductForm::ExtrudedProfile];
const BAR: &[ProductForm] = &[ProductForm::ExtrudedBar];
const DRAWN: &[ProductForm] = &[ProductForm::DrawnTube];
const SHEET: &[ProductForm] = &[ProductForm::Sheet];
const FORGED: &[ProductForm] = &[ProductForm::Forging];

/// 🔥️ Heat-treated alloys (6xxx): the HAZ strengths of Table 3.2 fall once for a TIG weld and once more above the thickness they are given for.
const HEAT: Option<HazReduction> = Some(HazReduction { factor: "ndp.en1999.haz-strength.heat-treated", every_tig: true });
/// 🔥️ Strain-hardened alloys (5xxx): the HAZ strengths fall only above the thickness they are given for.
const STRAIN: Option<HazReduction> = Some(HazReduction { factor: "ndp.en1999.haz-strength.strain-hardened", every_tig: false });
/// 🔥️ The annealed temper O loses nothing.
const ANNEALED: Option<HazReduction> = None;

/// 🧱 Thickness bands per alloy key and product form of Tables 3.2a (sheet and plate), 3.2b (extrusions and drawn tubes) and 3.2c (forgings), ascending in thickness within a form (unverified rows).
pub static ALLOY_BANDS: [AlloyRows; 25] = [
    alloy_rows!("aw6060-t6", "up-to-15", EXTRUDED, HEAT),
    alloy_rows!("aw6060-t6", "drawn-up-to-20", DRAWN, HEAT),
    alloy_rows!("aw6060-t66", "up-to-3", EXTRUDED, HEAT),
    alloy_rows!("aw6060-t66", "profile-up-to-25", PROFILE, HEAT),
    alloy_rows!("aw6061-t6", "up-to-25", EXTRUDED, HEAT),
    alloy_rows!("aw6061-t6", "drawn-up-to-20", DRAWN, HEAT),
    alloy_rows!("aw6061-t6", "sheet-up-to-80", SHEET, HEAT),
    alloy_rows!("aw6063-t6", "up-to-25", EXTRUDED, HEAT),
    alloy_rows!("aw6063-t6", "drawn-up-to-20", DRAWN, HEAT),
    alloy_rows!("aw6082-t6", "up-to-5", HOLLOW_OR_OPEN, HEAT),
    alloy_rows!("aw6082-t6", "up-to-15", HOLLOW_OR_OPEN, HEAT),
    alloy_rows!("aw6082-t6", "bar-up-to-20", BAR, HEAT),
    alloy_rows!("aw6082-t6", "bar-up-to-150", BAR, HEAT),
    alloy_rows!("aw6082-t6", "drawn-up-to-5", DRAWN, HEAT),
    alloy_rows!("aw6082-t6", "drawn-up-to-20", DRAWN, HEAT),
    alloy_rows!("aw6082-t6", "sheet-up-to-6", SHEET, HEAT),
    alloy_rows!("aw6082-t6", "sheet-up-to-12-5", SHEET, HEAT),
    alloy_rows!("aw6082-t6", "sheet-up-to-100", SHEET, HEAT),
    alloy_rows!("aw6082-t6", "forged-up-to-100", FORGED, HEAT),
    alloy_rows!("aw5083-o", "sheet-up-to-50", SHEET, ANNEALED),
    alloy_rows!("aw5083-o", "sheet-up-to-80", SHEET, ANNEALED),
    alloy_rows!("aw5083-o", "extruded-up-to-200", EXTRUDED, ANNEALED),
    alloy_rows!("aw5083-h111", "sheet-up-to-50", SHEET, STRAIN),
    alloy_rows!("aw5083-h111", "sheet-up-to-80", SHEET, STRAIN),
    alloy_rows!("aw5083-h111", "extruded-up-to-200", EXTRUDED, STRAIN),
];

pub const CATALOGUE_ALLOYS: &[&str] = &["aw6060-t6", "aw6060-t66", "aw6061-t6", "aw6063-t6", "aw6082-t6", "aw5083-o", "aw5083-h111"];

fn alloy_key(designation: &str) -> String {
    let key = designation.to_ascii_lowercase().replace('_', "-");
    match key.as_str() {
        "aw6060t6" | "en-aw-6060-t6" => "aw6060-t6".into(),
        "aw6060t66" => "aw6060-t66".into(),
        "aw6061t6" => "aw6061-t6".into(),
        "aw6063t6" => "aw6063-t6".into(),
        "aw6082t6" => "aw6082-t6".into(),
        "aw5083o" => "aw5083-o".into(),
        "aw5083h111" => "aw5083-h111".into(),
        _ => key,
    }
}

fn bands_of(designation: &str, form: ProductForm) -> impl Iterator<Item = &'static AlloyRows> {
    let key = alloy_key(designation);
    ALLOY_BANDS.iter().filter(move |band| band.key == key && band.forms.contains(&form))
}

/// 🔩 The thickest band of the alloy in this product form; `None` when Table 3.2 lists none.
pub fn resolve_alloy(designation: &str, form: ProductForm) -> Option<AlloyProps> { bands_of(designation, form).last().map(AlloyRows::read) }

/// 🗂️ The catalogue alloys that Table 3.2 lists in this product form.
pub fn catalogue_alloys_in(form: ProductForm) -> Vec<&'static str> { CATALOGUE_ALLOYS.iter().copied().filter(|key| bands_of(key, form).next().is_some()).collect() }

/// 🔩 One catalogue row per alloy: the extruded profile in its thickest band, as [`resolve_alloy`] gives it.
pub fn catalogue_alloys() -> Vec<(&'static str, AlloyProps)> { CATALOGUE_ALLOYS.iter().filter_map(|key| resolve_alloy(key, ProductForm::ExtrudedProfile).map(|alloy| (*key, alloy))).collect() }

/// 📏 The band of the product form whose upper thickness limit holds `t` (a thickness exactly on the limit belongs to the lower band), with the HAZ strengths of a MIG weld at `t`; `None` above the thickest band, whose strength does not hold there, and for a form the table does not list.
pub fn resolve_alloy_for_thickness(designation: &str, form: ProductForm, t_m: f64) -> Option<AlloyProps> { band_at(designation, form, t_m).map(|band| band.beside_a_weld(t_m, false)) }

fn band_at(designation: &str, form: ProductForm, t_m: f64) -> Option<AlloyProps> {
    let bands: Vec<AlloyProps> = bands_of(designation, form).map(AlloyRows::read).collect();
    bands.into_iter().find(|p| t_m <= p.t_max_m + 1e-12)
}

/// 📐️ Clear width and thickness [m] that the dimensions of the section give the plate `el`; `None` for a tube, a free outline and a section without these dimensions.
pub fn clear_plate(section: &AluminiumSection, el: &PlateElement) -> Option<(f64, f64)> {
    use semio_s_artifact_norm_en1999_model::SectionKind as K;
    let (h, b, tf, tw) = (section.height, section.width, section.flange_thickness, section.web_thickness);
    let web = (h - 2.0 * tf, tw);
    let (width, thickness) = match section.kind {
        K::Chs | K::Free => return None,
        K::Box | K::Rhs => if el.id.to_ascii_lowercase().contains("web") { web } else { (b - 2.0 * tw, tf) },
        K::Angle => {
            let (t, legs) = (tf.max(tw), section.elements.iter().filter(|e| e.outstand).count());
            (if legs < 2 { h.max(b) - t } else if section.elements.iter().find(|e| e.outstand).is_some_and(|first| first.id == el.id) { h - t } else { b - t }, t)
        }
        K::Channel => if el.outstand { (b - tw, tf) } else { web },
        _ => if el.outstand { (0.5 * (b - tw), tf) } else { web },
    };
    (width > 0.0 && thickness > 0.0).then_some((width, thickness))
}

/// 🏷️ The plate `el` as its class and local buckling are judged: the larger of the entered and the [`clear_plate`] width and the smaller thickness, so an entry that did not follow a change of the section never makes a plate look stockier than it is.
pub fn judged_plate(section: &AluminiumSection, el: &PlateElement) -> PlateElement {
    clear_plate(section, el).map_or_else(|| el.clone(), |(width, thickness)| PlateElement { width: el.width.max(width), thickness: el.thickness.min(thickness), ..el.clone() })
}

/// 🪶️ The section as its resistance is calculated: a flange or web thickness that one of its plates undercuts takes the thickness of that plate, so a plate entered thinner than the section never counts with the thicker wall.
pub fn resisting_section(section: &AluminiumSection) -> AluminiumSection {
    use semio_s_artifact_norm_en1999_model::SectionKind as K;
    let mut out = section.clone();
    for (el, entered) in undercutting_plates(section) {
        let web = is_web_plate(section, el);
        let angle = section.kind == K::Angle;
        if web || angle { out.web_thickness = out.web_thickness.min(entered); }
        if !web || angle { out.flange_thickness = out.flange_thickness.min(entered); }
    }
    out
}

/// 🕸️ Whether the wall of the plate `el` is the web thickness of the section: by its name in a hollow section, else every plate that is no outstand.
pub fn is_web_plate(section: &AluminiumSection, el: &PlateElement) -> bool {
    use semio_s_artifact_norm_en1999_model::SectionKind as K;
    if matches!(section.kind, K::Box | K::Rhs) { el.id.to_ascii_lowercase().contains("web") } else { !el.outstand }
}

/// 🪶️ The plates entered thinner than the wall the section gives them, with their thickness [m].
pub fn undercutting_plates(section: &AluminiumSection) -> Vec<(&PlateElement, f64)> {
    section.elements.iter().filter(|el| el.thickness > 0.0 && clear_plate(section, el).is_some_and(|(_, wall)| el.thickness < wall - 1e-9)).map(|el| (el, el.thickness)).collect()
}

/// 📏️ The thickness [m] a remedy may ask for instead of `wanted`: large enough to make up for a strength that falls with the thickness from `from` on, `None` where Table 3.2 has no strength for it.
pub fn thickness_with_strength(designation: &str, form: ProductForm, welded: bool, from: f64, wanted: f64) -> Option<f64> {
    let strength = |t: f64| resolve_alloy_for_thickness(designation, form, t).map(|a| a.f_o_pa * if welded { a.rho_o_haz } else { 1.0 });
    let start = strength(from)?;
    let mut t = wanted;
    for _ in 0..ALLOY_BANDS.len() {
        let needed = wanted * start / strength(t)?;
        if needed <= t * (1.0 + 1e-9) { return Some(t); }
        t = needed;
    }
    None
}

/// 🔩 The weakest band over every wall thickness of the section (f_o rises with thickness for 6082-T6), so a thin web is never credited with the thick flange's strength; the HAZ strengths are those of the thickest wall and of TIG as soon as one welded plate is TIG-welded.
pub fn resolve_alloy_for_section(designation: &str, form: ProductForm, section: &AluminiumSection) -> Option<AlloyProps> {
    let mut thicknesses: Vec<f64> = section.elements.iter().map(|e| e.thickness).collect();
    thicknesses.push(section.flange_thickness);
    thicknesses.push(section.web_thickness);
    thicknesses.retain(|t| *t > 0.0);
    let weakest = thicknesses.iter().map(|t| band_at(designation, form, *t)).collect::<Option<Vec<_>>>()?.into_iter().min_by(|a, b| a.f_o_pa.total_cmp(&b.f_o_pa))?;
    let tig = section.elements.iter().any(|e| e.welded && e.weld_process == semio_s_artifact_norm_en1999_model::WeldProcess::Tig);
    Some(weakest.beside_a_weld(thicknesses.iter().copied().fold(0.0, f64::max), tig))
}

pub fn max_thickness(section: &AluminiumSection) -> f64 {
    let el = section.elements.iter().map(|e| e.thickness).fold(0.0, f64::max);
    el.max(section.flange_thickness).max(section.web_thickness)
}
//#endregion 🔖️Alloys

//#region 🔖️Classification
pub fn epsilon(f_o_pa: f64) -> f64 { (ndp_common("ndp.en1999.epsilon-reference") / f_o_pa).sqrt() }

/// 🔥 HAZ extent b_haz [m] on each side of a MIG weld (EN 1999-1-1 §6.1.6.3).
pub fn haz_width(t_m: f64) -> f64 {
    let step = if t_m <= 0.006 { "up-to-6" } else if t_m <= 0.012 { "up-to-12" } else if t_m <= 0.025 { "up-to-25" } else { "above-25" };
    semio_s_plugin_norm_compliance::ndp_common(&format!("ndp.en1999.haz-mig-width.{step}"))
}

/// 🔥 Factor on the MIG step value of b_haz (§6.1.6.3): the registry factor of a TIG weld times that of a T-junction, each read only where it applies.
pub fn haz_factor(process: semio_s_artifact_norm_en1999_model::WeldProcess, t_junction: bool) -> f64 {
    let process = if process == semio_s_artifact_norm_en1999_model::WeldProcess::Tig { semio_s_plugin_norm_compliance::ndp_common("ndp.en1999.haz-tig-factor") } else { 1.0 };
    let junction = if t_junction { semio_s_plugin_norm_compliance::ndp_common("ndp.en1999.haz-t-junction-factor") } else { 1.0 };
    process * junction
}

/// 🔥 HAZ extent of one welded element: the MIG step value times [`haz_factor`].
pub fn haz_width_for(el: &PlateElement) -> f64 {
    haz_width(el.thickness) * haz_factor(el.weld_process, el.weld_t_junction)
}

/// 📐 An outstand with a complete edge stiffener (lip depth ≥ k·t_s with k from `ndp.en1999.edge-stiffener-min-depth-ratio`, t_s ≥ t) behaves like an internal element (unverified rule for §6.1.4.3).
pub fn stiffened_outstand(el: &PlateElement) -> bool {
    el.outstand && el.edge_stiffener_thickness > 0.0 && el.edge_stiffener_thickness >= el.thickness && el.edge_stiffener_depth >= ndp_common("ndp.en1999.edge-stiffener-min-depth-ratio") * el.edge_stiffener_thickness
}

/// 🧭 Whether the element is classified and reduced as an outstand.
pub fn behaves_outstand(el: &PlateElement) -> bool { el.outstand && !stiffened_outstand(el) }

/// 🧭 β1, β2, β3 of Table 6.2 by buckling class, element support and weld state.
pub fn class_limits(class_a: bool, outstand: bool, welded: bool) -> [f64; 3] {
    CLASS_LIMIT_ROWS[plate_case(class_a, outstand, welded)].map(ndp_common)
}

/// 🔖 Registry rows of β1/ε, β2/ε and β3/ε of Table 6.2, indexed by [`plate_case`].
const CLASS_LIMIT_ROWS: [[&str; 3]; 8] = [
    ["ndp.en1999.class-limit.a.internal.unwelded.beta-1", "ndp.en1999.class-limit.a.internal.unwelded.beta-2", "ndp.en1999.class-limit.a.internal.unwelded.beta-3"],
    ["ndp.en1999.class-limit.a.internal.welded.beta-1", "ndp.en1999.class-limit.a.internal.welded.beta-2", "ndp.en1999.class-limit.a.internal.welded.beta-3"],
    ["ndp.en1999.class-limit.a.outstand.unwelded.beta-1", "ndp.en1999.class-limit.a.outstand.unwelded.beta-2", "ndp.en1999.class-limit.a.outstand.unwelded.beta-3"],
    ["ndp.en1999.class-limit.a.outstand.welded.beta-1", "ndp.en1999.class-limit.a.outstand.welded.beta-2", "ndp.en1999.class-limit.a.outstand.welded.beta-3"],
    ["ndp.en1999.class-limit.b.internal.unwelded.beta-1", "ndp.en1999.class-limit.b.internal.unwelded.beta-2", "ndp.en1999.class-limit.b.internal.unwelded.beta-3"],
    ["ndp.en1999.class-limit.b.internal.welded.beta-1", "ndp.en1999.class-limit.b.internal.welded.beta-2", "ndp.en1999.class-limit.b.internal.welded.beta-3"],
    ["ndp.en1999.class-limit.b.outstand.unwelded.beta-1", "ndp.en1999.class-limit.b.outstand.unwelded.beta-2", "ndp.en1999.class-limit.b.outstand.unwelded.beta-3"],
    ["ndp.en1999.class-limit.b.outstand.welded.beta-1", "ndp.en1999.class-limit.b.outstand.welded.beta-2", "ndp.en1999.class-limit.b.outstand.welded.beta-3"],
];

/// 🔖 Registry rows of C1 and C2 of Table 6.3, indexed by [`plate_case`].
const LOCAL_BUCKLING_ROWS: [[&str; 2]; 8] = [
    ["ndp.en1999.local-buckling.a.internal.unwelded.c1", "ndp.en1999.local-buckling.a.internal.unwelded.c2"],
    ["ndp.en1999.local-buckling.a.internal.welded.c1", "ndp.en1999.local-buckling.a.internal.welded.c2"],
    ["ndp.en1999.local-buckling.a.outstand.unwelded.c1", "ndp.en1999.local-buckling.a.outstand.unwelded.c2"],
    ["ndp.en1999.local-buckling.a.outstand.welded.c1", "ndp.en1999.local-buckling.a.outstand.welded.c2"],
    ["ndp.en1999.local-buckling.b.internal.unwelded.c1", "ndp.en1999.local-buckling.b.internal.unwelded.c2"],
    ["ndp.en1999.local-buckling.b.internal.welded.c1", "ndp.en1999.local-buckling.b.internal.welded.c2"],
    ["ndp.en1999.local-buckling.b.outstand.unwelded.c1", "ndp.en1999.local-buckling.b.outstand.unwelded.c2"],
    ["ndp.en1999.local-buckling.b.outstand.welded.c1", "ndp.en1999.local-buckling.b.outstand.welded.c2"],
];

fn plate_case(class_a: bool, outstand: bool, welded: bool) -> usize { 4 * usize::from(!class_a) + 2 * usize::from(outstand) + usize::from(welded) }

/// 🕳️ Factor of the net-section fracture N_u,Rd = k·A_net·f_u/γ_M2 (EN 1999-1-1 6.2.3).
pub fn net_section_factor() -> f64 { ndp_common("ndp.en1999.net-section.factor") }

/// 📈 η of an internal element under a stress gradient ψ (EN 1999-1-1 Table 6.2 note).
pub fn stress_gradient_eta(psi: f64) -> f64 {
    if psi > -1.0 { ndp_common("ndp.en1999.stress-gradient.base") + ndp_common("ndp.en1999.stress-gradient.slope") * psi } else { ndp_common("ndp.en1999.stress-gradient.reversed") / (1.0 - psi) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SectionClass { Class1 = 1, Class2 = 2, Class3 = 3, Class4 = 4 }

pub fn class_of(beta_over_eps: f64, limits: [f64; 3]) -> SectionClass {
    if beta_over_eps <= limits[0] { SectionClass::Class1 }
    else if beta_over_eps <= limits[1] { SectionClass::Class2 }
    else if beta_over_eps <= limits[2] { SectionClass::Class3 }
    else { SectionClass::Class4 }
}

pub fn beta(element: &PlateElement) -> f64 {
    if element.thickness <= 0.0 { f64::INFINITY } else { element.width / element.thickness }
}

pub fn element_beta_over_eps(element: &PlateElement, f_o_pa: f64, eta: f64) -> f64 {
    let eta = if !element.outstand && element.id.to_ascii_lowercase().contains("web") { eta } else { 1.0 };
    eta * beta(element) / epsilon(f_o_pa)
}

pub fn classify_element(element: &PlateElement, f_o_pa: f64, class_a: bool, eta: f64) -> SectionClass {
    class_of(element_beta_over_eps(element, f_o_pa, eta), class_limits(class_a, behaves_outstand(element), element.welded))
}

/// 📉 C1, C2 of Table 6.3 for the local buckling reduction.
pub fn rho_constants(class_a: bool, outstand: bool, welded: bool) -> (f64, f64) {
    let [c1, c2] = LOCAL_BUCKLING_ROWS[plate_case(class_a, outstand, welded)].map(ndp_common);
    (c1, c2)
}

/// 📉 ρ_c = C1/(β/ε) − C2/(β/ε)² for class 4 elements, else 1 (EN 1999-1-1 §6.1.5).
pub fn rho_c(beta_over_eps: f64, class_a: bool, outstand: bool, welded: bool) -> f64 {
    if beta_over_eps <= ndp_common(CLASS_LIMIT_ROWS[plate_case(class_a, outstand, welded)][2]) { return 1.0; }
    let (c1, c2) = rho_constants(class_a, outstand, welded);
    (c1 / beta_over_eps - c2 / (beta_over_eps * beta_over_eps)).clamp(0.0, 1.0)
}

/// 🔵 Round tube slenderness β = 3·√(D/t) classified with the internal limits.
pub fn tube_beta(section: &AluminiumSection) -> f64 {
    let d = section.outer_diameter.max(section.width);
    let t = section.web_thickness.max(section.flange_thickness);
    if t <= 0.0 { f64::INFINITY } else { 3.0 * (d / t).sqrt() }
}

pub fn is_tube(section: &AluminiumSection) -> bool { matches!(section.kind, semio_s_artifact_norm_en1999_model::SectionKind::Chs) }

/// 🏷️ The class of the plate with the highest class; a section without plate elements gives class 1, which proves nothing: the checks keep the rows of its members open.
pub fn section_class(section: &AluminiumSection, f_o_pa: f64, class_a: bool, eta: f64) -> SectionClass {
    if is_tube(section) {
        return class_of(tube_beta(section) / epsilon(f_o_pa), class_limits(class_a, false, false));
    }
    section.elements.iter().map(|e| classify_element(&judged_plate(section, e), f_o_pa, class_a, eta)).max().unwrap_or(SectionClass::Class1)
}

/// 🧭 The element with the largest β/ε relative to its class-3 limit, with that ratio.
pub fn governing_element(section: &AluminiumSection, f_o_pa: f64, class_a: bool, eta: f64) -> Option<(usize, f64, [f64; 3])> {
    section.elements.iter().enumerate().map(|(i, e)| {
        let lim = class_limits(class_a, behaves_outstand(e), e.welded);
        (i, element_beta_over_eps(&judged_plate(section, e), f_o_pa, eta), lim)
    }).max_by(|a, b| (a.1 / a.2[2]).partial_cmp(&(b.1 / b.2[2])).unwrap_or(std::cmp::Ordering::Equal))
}
//#endregion 🔖️Classification

//#region 🔖️Geometry
/// 📐 Analytic gross properties (A, I_y, I_z, W_el,y, W_el,z, I_t, I_w).
pub fn section_geometry(section: &AluminiumSection) -> (f64, f64, f64, f64, f64, f64, f64) {
    let h = section.height; let b = section.width; let tf = section.flange_thickness; let tw = section.web_thickness;
    let hw = (h - 2.0 * tf).max(0.0);
    match section.kind {
        semio_s_artifact_norm_en1999_model::SectionKind::Chs => {
            let d = section.outer_diameter.max(section.width);
            let t = section.web_thickness.max(section.flange_thickness);
            let di = (d - 2.0 * t).max(0.0);
            let a = PI / 4.0 * (d * d - di * di);
            let i = PI / 64.0 * (d.powi(4) - di.powi(4));
            let wel = if d > 0.0 { 2.0 * i / d } else { 0.0 };
            let it = PI / 32.0 * (d.powi(4) - di.powi(4));
            (a, i, i, wel, wel, it, 0.0)
        }
        semio_s_artifact_norm_en1999_model::SectionKind::Box | semio_s_artifact_norm_en1999_model::SectionKind::Rhs => {
            let a = 2.0 * b * tf + 2.0 * hw * tw;
            let iy = (b * h.powi(3) - (b - 2.0 * tw).max(0.0) * hw.powi(3)) / 12.0;
            let iz = (h * b.powi(3) - hw * (b - 2.0 * tw).max(0.0).powi(3)) / 12.0;
            let wy = if h > 0.0 { 2.0 * iy / h } else { 0.0 };
            let wz = if b > 0.0 { 2.0 * iz / b } else { 0.0 };
            let am = (b - tw).max(0.0) * (h - tf).max(0.0);
            let s_over_t = 2.0 * (b - tw).max(0.0) / tf.max(1e-12) + 2.0 * (h - tf).max(0.0) / tw.max(1e-12);
            let bredt = 4.0 * am * am / s_over_t.max(1e-12);
            (a, iy, iz, wy, wz, solid_constants(section).map_or(bredt, |c| c.j), 0.0)
        }
        semio_s_artifact_norm_en1999_model::SectionKind::Angle => {
            let t = tf.max(tw);
            let a = (b + h - t) * t;
            let iy = t * h.powi(3) / 12.0 + b * t.powi(3) / 12.0;
            let iz = t * b.powi(3) / 12.0 + h * t.powi(3) / 12.0;
            let wy = if h > 0.0 { iy / (h * 0.5) } else { 0.0 };
            let wz = if b > 0.0 { iz / (b * 0.5) } else { 0.0 };
            let (it, iw) = torsion_constants(section);
            (a, iy, iz, wy, wz, it, iw)
        }
        semio_s_artifact_norm_en1999_model::SectionKind::Channel => {
            let a = 2.0 * b * tf + hw * tw;
            let iy = (b * h.powi(3) - (b - tw).max(0.0) * hw.powi(3)) / 12.0;
            let yg = (2.0 * b * tf * (b * 0.5 - tw * 0.5) ) / a.max(1e-12);
            let iz = 2.0 * tf * b.powi(3) / 12.0 + hw * tw.powi(3) / 12.0 + 2.0 * b * tf * (b * 0.5 - tw * 0.5 - yg).powi(2) + hw * tw * yg * yg;
            let wy = if h > 0.0 { 2.0 * iy / h } else { 0.0 };
            let wz = iz / (b - tw * 0.5 - yg).max(1e-12);
            let (it, iw) = torsion_constants(section);
            (a, iy, iz, wy, wz, it, iw)
        }
        _ => {
            let a = 2.0 * b * tf + hw * tw;
            let iy = (b * h.powi(3) - (b - tw).max(0.0) * hw.powi(3)) / 12.0;
            let iz = 2.0 * (tf * b.powi(3) / 12.0) + hw * tw.powi(3) / 12.0;
            let wy = if h > 0.0 { 2.0 * iy / h } else { 0.0 };
            let wz = if b > 0.0 { 2.0 * iz / b } else { 0.0 };
            let (it, iw) = torsion_constants(section);
            (a, iy, iz, wy, wz, it, iw)
        }
    }
}

/// 🔲️ Outline `(outer, holes)` of an extruded section kind in metres (sharp corners, the plate sizes of the snapshot); `None` for round tubes and degenerate sizes.
pub fn solid_outline(section: &AluminiumSection) -> Option<mechanics::section::profiles::Outline> {
    use mechanics::section::profiles as p;
    let (h, b, tf, tw) = (section.height, section.width, section.flange_thickness, section.web_thickness);
    if h <= 0.0 || b <= 0.0 || tw <= 0.0 || tf < 0.0 { return None; }
    match section.kind {
        semio_s_artifact_norm_en1999_model::SectionKind::Chs => None,
        semio_s_artifact_norm_en1999_model::SectionKind::Box | semio_s_artifact_norm_en1999_model::SectionKind::Rhs if tf > 0.0 && (tf - tw).abs() < 1e-12 && 2.0 * tf < h.min(b) => Some(p::rectangular_hollow_section(h, b, tf, 0.0, 2)),
        semio_s_artifact_norm_en1999_model::SectionKind::Box | semio_s_artifact_norm_en1999_model::SectionKind::Rhs => None,
        semio_s_artifact_norm_en1999_model::SectionKind::Angle => Some(p::angle_section(h, b, tf.max(tw), 0.0, 0.0, 2)),
        semio_s_artifact_norm_en1999_model::SectionKind::Channel if tf > 0.0 => Some(p::channel_section(h, b, tf, tw, 0.0, 2)),
        semio_s_artifact_norm_en1999_model::SectionKind::Channel => None,
        _ if tf > 0.0 && 2.0 * tf < h => Some(p::i_section(h, b, tf, tw, 0.0, 2)),
        _ => None,
    }
}

/// 🗃️ [`mechanics::analyse_section`] of an outline in the alloy of this standard, solved once per outline: rows, diagrams and threads that ask for the same outline share one solution, and a second caller waits for the first instead of solving again.
pub fn analysed(outer: &[[f64; 2]], holes: &[Vec<[f64; 2]>]) -> Option<mechanics::SectionConstants> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock, PoisonError};
    type Solution = Arc<OnceLock<Option<mechanics::SectionConstants>>>;
    const KEPT: usize = 512;
    static CACHE: OnceLock<Mutex<HashMap<Vec<u64>, Solution>>> = OnceLock::new();
    let key: Vec<u64> = std::iter::once(outer).chain(holes.iter().map(Vec::as_slice)).flat_map(|ring| std::iter::once(ring.len() as u64).chain(ring.iter().flatten().map(|value| value.to_bits()))).collect();
    let solution = {
        let mut cache = CACHE.get_or_init(Default::default).lock().unwrap_or_else(PoisonError::into_inner);
        if cache.len() >= KEPT && !cache.contains_key(&key) { cache.clear(); }
        cache.entry(key).or_default().clone()
    };
    let alloy = mechanics::Material { id: "alloy".into(), e: na_de::E_PA, g: na_de::G_PA, rho: 2700.0 };
    solution.get_or_init(|| mechanics::analyse_section(outer, holes, &alloy).ok()).clone()
}

/// 🔲️ Exact St-Venant torsion constant, warping constant, shear centre and shear areas of an extruded section by the finite-element solver [`mechanics::analyse_section`] (EN 1999-1-1 Annex I.1 and 6.3.2.2 take I_t and I_w of the gross section; the thin-walled sum Σ b·t³/3 overestimates fillet-free junctions by 1-4 %). Solved once per outline, see [`analysed`].
pub fn solid_constants(section: &AluminiumSection) -> Option<mechanics::SectionConstants> {
    solid_outline(section).and_then(|(outer, holes)| analysed(&outer, &holes))
}

/// 🔲️ Points per quarter arc of the filleted extrusion outlines (the discretisation of the blessed `sectionproperties` cases).
pub const ARC_POINTS: usize = 16;

/// 🔲️ Elastic and plastic constants, shear centre and principal moments of a filleted or elliptical extrusion outline by the finite-element solver [`mechanics::analyse_section`]; the profile constructors below take the root and toe radii the sharp-corner [`section_geometry`] ignores.
pub fn outline_constants(outline: &mechanics::section::profiles::Outline) -> Option<mechanics::SectionConstants> {
    analysed(&outline.0, &outline.1)
}

/// 🏗️ Constants of an extruded mono-symmetric I-section of depth `h` with the top flange `top` and the bottom flange `bottom` (`[width, thickness]`), web `tw` and root radius `r`.
pub fn mono_i_constants(h: f64, top: [f64; 2], bottom: [f64; 2], tw: f64, r: f64) -> Option<mechanics::SectionConstants> {
    outline_constants(&mechanics::section::profiles::mono_i_section(h, top, bottom, tw, r, ARC_POINTS))
}

/// 🔱️ Constants of an extruded tee (flange `b` x `tf` on top, stem `tw`, overall depth `h`, root radius `r`).
pub fn tee_constants(h: f64, b: f64, tf: f64, tw: f64, r: f64) -> Option<mechanics::SectionConstants> {
    outline_constants(&mechanics::section::profiles::tee_section(h, b, tf, tw, r, ARC_POINTS))
}

/// ⭕️ Constants of an extruded elliptical hollow section with outer axes `d_x` x `d_y` and wall `t`.
pub fn elliptical_constants(d_x: f64, d_y: f64, t: f64) -> Option<mechanics::SectionConstants> {
    outline_constants(&mechanics::section::profiles::elliptical_hollow_section(d_x, d_y, t, 8 * ARC_POINTS))
}

/// 🚪️ Constants of an extruded channel with root radius `r`; `shear_centre_y - centroid_y` is the shear-centre offset y_sc.
pub fn channel_constants(h: f64, b: f64, tf: f64, tw: f64, r: f64) -> Option<mechanics::SectionConstants> {
    outline_constants(&mechanics::section::profiles::channel_section(h, b, tf, tw, r, ARC_POINTS))
}

/// 📐️ Constants of an extruded angle with root radius `r_root` and toe radius `r_toe`; `i_major` and `i_minor` are the principal moments.
pub fn angle_constants(h: f64, b: f64, t: f64, r_root: f64, r_toe: f64) -> Option<mechanics::SectionConstants> {
    outline_constants(&mechanics::section::profiles::angle_section(h, b, t, r_root, r_toe, ARC_POINTS))
}

/// 🔲️ `(I_t, I_w)` of an extruded section: the finite-element solution of [`solid_constants`], else the thin-walled centreline routine.
pub fn torsion_constants(section: &AluminiumSection) -> (f64, f64) {
    solid_constants(section).map_or_else(|| thin_walled_torsion(section), |c| (c.j, c.iw))
}

/// 📜 `(I_t, I_w)` by the thin-walled plate idealisation the worked example E2-07 prescribes: I_t = Σ b·t³/3 over the plates (web clear height h − 2·t_f) and I_w = t_f·b³/24·(h − t_f)² for the doubly symmetric I; other open kinds use [`thin_walled_torsion`]. Overestimates the exact [`torsion_constants`] by 1-4 %.
pub fn thin_walled_idealisation(section: &AluminiumSection) -> (f64, f64) {
    let (h, b, tf, tw) = (section.height, section.width, section.flange_thickness, section.web_thickness);
    match section.kind {
        semio_s_artifact_norm_en1999_model::SectionKind::Channel | semio_s_artifact_norm_en1999_model::SectionKind::Angle | semio_s_artifact_norm_en1999_model::SectionKind::Chs | semio_s_artifact_norm_en1999_model::SectionKind::Box | semio_s_artifact_norm_en1999_model::SectionKind::Rhs => thin_walled_torsion(section),
        _ => ((2.0 * b * tf.powi(3) + (h - 2.0 * tf).max(0.0) * tw.powi(3)) / 3.0, tf * b.powi(3) / 24.0 * (h - tf).powi(2)),
    }
}

/// 🪶️ Centreline walls of an open thin-walled extrusion (`extrudedI` and the default I/H, `channel`, `angle`) in the axes of [`mechanics::ThinWall`] (y horizontal, z up); `None` for closed and round sections.
pub fn thin_walls(section: &AluminiumSection) -> Option<Vec<mechanics::ThinWall>> {
    let (h, b, tf, tw) = (section.height, section.width, section.flange_thickness, section.web_thickness);
    if h <= 0.0 || b <= 0.0 || tw <= 0.0 { return None; }
    let wall = |y1: f64, z1: f64, y2: f64, z2: f64, thickness: f64| mechanics::ThinWall { y1, z1, y2, z2, thickness };
    let zt = 0.5 * (h - tf);
    match section.kind {
        semio_s_artifact_norm_en1999_model::SectionKind::Chs | semio_s_artifact_norm_en1999_model::SectionKind::Box | semio_s_artifact_norm_en1999_model::SectionKind::Rhs => None,
        semio_s_artifact_norm_en1999_model::SectionKind::Angle => {
            let t = tf.max(tw);
            Some(vec![wall(b, 0.5 * t, 0.5 * t, 0.5 * t, t), wall(0.5 * t, 0.5 * t, 0.5 * t, h, t)])
        }
        semio_s_artifact_norm_en1999_model::SectionKind::Channel if tf > 0.0 => Some(vec![wall(b, -zt, 0.5 * tw, -zt, tf), wall(0.5 * tw, -zt, 0.5 * tw, zt, tw), wall(0.5 * tw, zt, b, zt, tf)]),
        semio_s_artifact_norm_en1999_model::SectionKind::Channel => None,
        _ if tf > 0.0 => Some(vec![wall(-0.5 * b, -zt, 0.5 * b, -zt, tf), wall(0.0, -zt, 0.0, zt, tw), wall(-0.5 * b, zt, 0.5 * b, zt, tf)]),
        _ => None,
    }
}

/// 🪶️ Section constants of an open thin-walled extrusion from [`mechanics::analyse_thin_walled`]: St Venant I_t, warping I_w about the shear centre and the shear centre itself.
pub fn thin_walled_constants(section: &AluminiumSection) -> Option<mechanics::SectionConstants> {
    let alloy = mechanics::Material { id: "alloy".into(), e: na_de::E_PA, g: na_de::G_PA, rho: 2700.0 };
    mechanics::analyse_thin_walled(&thin_walls(section)?, &alloy).ok()
}

/// 🪶️ `(I_t, I_w)` of an open thin-walled extrusion by the mechanics kernel; `(0, 0)` for a degenerate wall set.
pub fn thin_walled_torsion(section: &AluminiumSection) -> (f64, f64) {
    thin_walled_constants(section).map_or((0.0, 0.0), |c| (c.j, c.iw))
}

/// 🪶️ Distance `(e_y, e_z)` [m] from the centroid to the shear centre of an extrusion (finite-element solution, thin-walled walls as fallback); zero for doubly symmetric and closed sections.
pub fn shear_centre_offset(section: &AluminiumSection) -> (f64, f64) {
    solid_constants(section).or_else(|| thin_walled_constants(section)).map_or((0.0, 0.0), |c| (c.shear_centre_y - c.centroid_y, c.shear_centre_z - c.centroid_z))
}

/// 🧮 Plastic moduli (W_pl,y, W_pl,z); sections without a closed form return their elastic moduli.
pub fn plastic_moduli(section: &AluminiumSection) -> (f64, f64) {
    let h = section.height; let b = section.width; let tf = section.flange_thickness; let tw = section.web_thickness;
    let hw = (h - 2.0 * tf).max(0.0);
    let (_, _, _, wy, wz, _, _) = section_geometry(section);
    match section.kind {
        semio_s_artifact_norm_en1999_model::SectionKind::Chs => {
            let d = section.outer_diameter.max(section.width);
            let t = section.web_thickness.max(section.flange_thickness);
            let w = (d.powi(3) - (d - 2.0 * t).max(0.0).powi(3)) / 6.0;
            (w, w)
        }
        semio_s_artifact_norm_en1999_model::SectionKind::Box | semio_s_artifact_norm_en1999_model::SectionKind::Rhs => (b * tf * (h - tf) + tw * hw * hw / 2.0, hw * tw * (b - tw) + tf * b * b / 2.0),
        semio_s_artifact_norm_en1999_model::SectionKind::Angle => (wy, wz),
        semio_s_artifact_norm_en1999_model::SectionKind::Channel => (b * tf * (h - tf) + tw * hw * hw / 4.0, wz),
        _ => (b * tf * (h - tf) + tw * hw * hw / 4.0, tf * b * b / 2.0 + hw * tw * tw / 4.0),
    }
}
//#endregion 🔖️Geometry

//#region 🔖️EffectiveSection
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role { Flange, Web, Solid }

/// 🟫️ A rectangular strip of the section; `thin_z` names the direction in which the effective thickness reduces.
#[derive(Clone, Copy, Debug)]
pub struct Strip { pub yc: f64, pub zc: f64, pub dy: f64, pub dz: f64, pub thin_z: bool, pub factor: f64, pub role: Role }

impl Strip {
    fn extents(&self) -> (f64, f64) {
        if self.thin_z { (self.dy, self.dz * self.factor) } else { (self.dy * self.factor, self.dz) }
    }
}

/// 🎛️ What reduces the thickness of a strip: local buckling (ρ_c) and/or a HAZ factor on the strips inside the HAZ; `haz_extents` lists the plate elements whose weld runs declare their own b_haz [m]; it governs where it is wider than the §6.1.6.3 table value.
#[derive(Clone, Copy, Debug)]
pub struct EffCtx<'a> { pub f_o_pa: f64, pub class_a: bool, pub eta_web: f64, pub local: bool, pub haz_rho: Option<f64>, pub haz_extents: &'a [(String, f64)] }

impl EffCtx<'_> {
    pub fn gross(f_o_pa: f64, class_a: bool) -> Self { Self { f_o_pa, class_a, eta_web: 1.0, local: false, haz_rho: None, haz_extents: &[] } }

    /// 🔥 b_haz [m] per side of one welded element: the wider of the §6.1.6.3 table value and the declared extent of its weld run.
    pub fn haz_extent_of(&self, el: &PlateElement) -> f64 {
        self.haz_extents.iter().find(|(id, _)| *id == el.id).map_or(0.0, |(_, b)| *b).max(haz_width_for(el))
    }
}

/// 🔥 How far [m] the heat of the welds beside a junction reaches into a plate from its root and from its far end; `None` where no weld is near.
type Reach = [Option<f64>; 2];

/// 🔥 How far the HAZ of the plate `el` of clear width `w` reaches past its root and its far end; a transverse weld only touches the junction.
fn haz_past(el: Option<&PlateElement>, w: f64, ctx: &EffCtx) -> Reach {
    let Some(el) = el.filter(|e| e.welded && ctx.haz_rho.is_some()) else { return [None, None] };
    if el.weld_direction == semio_s_artifact_norm_en1999_model::WeldDirection::Transverse { return [Some(0.0), Some(0.0)]; }
    let b_haz = ctx.haz_extent_of(el);
    [b_haz - el.weld_position, b_haz - (w - el.weld_position)].map(|past| (past > 0.0).then_some(past))
}

fn farthest(reaches: &[Option<f64>]) -> Option<f64> { reaches.iter().flatten().copied().reduce(f64::max) }

/// 📏️ The parts `(from, to, factor)` of a plate along its clear width `clear` with the thickness `t`: ρ_c of the [`judged_plate`] and, in the HAZ of its own weld or of a weld behind its ends (`near`), at most ρ_haz; neighbours with the same factor are one part.
fn element_factors(section: &AluminiumSection, el: &PlateElement, ctx: &EffCtx, clear: f64, near: Reach) -> Vec<(f64, f64, f64)> {
    let w = el.width.min(clear).max(0.0);
    let rho = if ctx.local { rho_c(element_beta_over_eps(&judged_plate(section, el), ctx.f_o_pa, ctx.eta_web), ctx.class_a, behaves_outstand(el), el.welded) } else { 1.0 };
    let Some(rho_haz) = ctx.haz_rho else { return vec![(0.0, w, rho)] };
    let own = el.welded.then(|| if el.weld_direction == semio_s_artifact_norm_en1999_model::WeldDirection::Transverse { (0.0, w) } else { (el.weld_position - ctx.haz_extent_of(el), el.weld_position + ctx.haz_extent_of(el)) });
    let heated: Vec<(f64, f64)> = [own, near[0].map(|r| (0.0, r)), near[1].map(|r| (w - r, w))].into_iter().flatten().map(|(a, b)| (a.clamp(0.0, w), b.clamp(0.0, w))).filter(|(a, b)| b > a).collect();
    let mut cuts: Vec<f64> = [0.0, w].into_iter().chain(heated.iter().flat_map(|(a, b)| [*a, *b])).collect();
    cuts.sort_by(f64::total_cmp);
    let parts = cuts.windows(2).filter(|c| c[1] - c[0] > 1e-12).map(|c| {
        let middle = 0.5 * (c[0] + c[1]);
        (c[0], c[1], if heated.iter().any(|(a, b)| *a <= middle && middle <= *b) { rho.min(rho_haz) } else { rho })
    }).fold(Vec::<(f64, f64, f64)>::new(), |mut parts, next| {
        match parts.last_mut() {
            Some(last) if last.2 == next.2 => last.1 = next.1,
            _ => parts.push(next),
        }
        parts
    });
    if parts.is_empty() { vec![(0.0, w, rho)] } else { parts }
}

fn pick<'a>(elements: &'a [PlateElement], outstand: bool, which: usize) -> Option<&'a PlateElement> {
    let list: Vec<&PlateElement> = elements.iter().filter(|e| e.outstand == outstand).collect();
    list.get(which).or_else(|| list.first()).copied()
}

fn pick_named<'a>(elements: &'a [PlateElement], web: bool, which: usize) -> Option<&'a PlateElement> {
    let list: Vec<&PlateElement> = elements.iter().filter(|e| e.id.to_ascii_lowercase().contains("web") == web).collect();
    list.get(which).or_else(|| list.first()).copied()
}

#[allow(clippy::too_many_arguments)]
fn flange_strips(out: &mut Vec<Strip>, section: &AluminiumSection, el: Option<&PlateElement>, ctx: &EffCtx, near: Reach, root: f64, dir: f64, zc: f64, t: f64, width: f64) {
    match el {
        Some(e) => {
            for (s0, s1, f) in element_factors(section, e, ctx, width, near) {
                let (a, b) = (root + dir * s0, root + dir * s1);
                out.push(Strip { yc: 0.5 * (a + b), zc, dy: (s1 - s0).abs(), dz: t, thin_z: true, factor: f, role: Role::Flange });
            }
        }
        None => out.push(Strip { yc: root + dir * 0.5 * width, zc, dy: width, dz: t, thin_z: true, factor: 1.0, role: Role::Flange }),
    }
}

#[allow(clippy::too_many_arguments)]
fn web_strips(out: &mut Vec<Strip>, section: &AluminiumSection, el: Option<&PlateElement>, ctx: &EffCtx, near: Reach, yc: f64, z_root: f64, t: f64, height: f64) {
    match el {
        Some(e) => {
            for (s0, s1, f) in element_factors(section, e, ctx, height, near) {
                let (a, b) = (z_root - s0, z_root - s1);
                out.push(Strip { yc, zc: 0.5 * (a + b), dy: t, dz: (s1 - s0).abs(), thin_z: false, factor: f, role: Role::Web });
            }
        }
        None => out.push(Strip { yc, zc: z_root - 0.5 * height, dy: t, dz: height, thin_z: false, factor: 1.0, role: Role::Web }),
    }
}

/// 🧩️ Decomposes an open or box section into strips whose thickness carries the element reduction; the HAZ of a weld near a junction covers the junction and reaches into every plate that meets there, at both ends of a web.
pub fn strips(section: &AluminiumSection, ctx: &EffCtx) -> Vec<Strip> {
    let h = section.height; let b = section.width; let tf = section.flange_thickness; let tw = section.web_thickness;
    let hw = (h - 2.0 * tf).max(0.0);
    let els = &section.elements;
    let junction = |heat: Option<f64>| heat.map_or(1.0, |_| ctx.haz_rho.unwrap_or(1.0));
    let solid = |yc: f64, zc: f64, dy: f64, dz: f64, heat: Option<f64>| Strip { yc, zc, dy, dz, thin_z: true, factor: junction(heat), role: Role::Solid };
    let mut out = Vec::new();
    match section.kind {
        semio_s_artifact_norm_en1999_model::SectionKind::Box | semio_s_artifact_norm_en1999_model::SectionKind::Rhs => {
            let clear = (b - 2.0 * tw).max(0.0);
            let (flanges, webs) = ([0, 1].map(|i| pick_named(els, false, i)), [0, 1].map(|i| pick_named(els, true, i)));
            let (from_flange, from_web) = (flanges.map(|e| haz_past(e, clear, ctx)), webs.map(|e| haz_past(e, hw, ctx)));
            let corner = |i: usize, side: usize| farthest(&[from_flange[i][side], from_web[side][i]]);
            for (i, sign) in [(0usize, 1.0f64), (1, -1.0)] {
                let zc = sign * (h - tf) * 0.5;
                flange_strips(&mut out, section, flanges[i], ctx, [corner(i, 0), corner(i, 1)], -clear * 0.5, 1.0, zc, tf, clear);
                for (side, y) in [(0usize, -1.0f64), (1, 1.0)] { out.push(solid(y * (b - tw) * 0.5, zc, tw, tf, corner(i, side))); }
            }
            for (side, y) in [(0usize, -1.0f64), (1, 1.0)] {
                web_strips(&mut out, section, webs[side], ctx, [corner(0, side), corner(1, side)], y * (b - tw) * 0.5, hw * 0.5, tw, hw);
            }
        }
        semio_s_artifact_norm_en1999_model::SectionKind::Angle => {
            let t = tf.max(tw);
            let (upright, lying) = (pick(els, true, 0), pick(els, true, 1));
            let heel = farthest(&[haz_past(upright, h - t, ctx)[0], haz_past(lying, b - t, ctx)[0]]);
            out.push(solid(t * 0.5, t * 0.5, t, t, heel));
            match upright {
                Some(e) => {
                    for (s0, s1, f) in element_factors(section, e, ctx, h - t, [heel, None]) {
                        out.push(Strip { yc: t * 0.5, zc: t + 0.5 * (s0 + s1), dy: t, dz: s1 - s0, thin_z: false, factor: f, role: Role::Web });
                    }
                }
                None => out.push(Strip { yc: t * 0.5, zc: t + 0.5 * (h - t), dy: t, dz: (h - t).max(0.0), thin_z: false, factor: 1.0, role: Role::Web }),
            }
            flange_strips(&mut out, section, lying, ctx, [heel, None], t, 1.0, t * 0.5, t, (b - t).max(0.0));
        }
        kind => {
            let channel = kind == semio_s_artifact_norm_en1999_model::SectionKind::Channel;
            let outstand = if channel { (b - tw).max(0.0) } else { ((b - tw) * 0.5).max(0.0) };
            let (flanges, web) = ([0, 1].map(|i| pick(els, true, i)), pick(els, false, 0));
            let from_web = haz_past(web, hw, ctx);
            let root = |i: usize| farthest(&[haz_past(flanges[i], outstand, ctx)[0], from_web[i]]);
            for (i, sign) in [(0usize, 1.0f64), (1, -1.0)] {
                let zc = sign * (h - tf) * 0.5;
                flange_strips(&mut out, section, flanges[i], ctx, [root(i), None], tw * 0.5, 1.0, zc, tf, outstand);
                if !channel { flange_strips(&mut out, section, flanges[i], ctx, [root(i), None], -tw * 0.5, -1.0, zc, tf, outstand); }
                out.push(solid(0.0, zc, tw, tf, root(i)));
            }
            web_strips(&mut out, section, web, ctx, [root(0), root(1)], 0.0, hw * 0.5, tw, hw);
        }
    }
    out
}

/// 📊 Effective properties of a section: areas, second moments about the centroid, elastic moduli to the nominal outer fibres and the shear area.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Props { pub a: f64, pub iy: f64, pub iz: f64, pub wy: f64, pub wz: f64, pub yg: f64, pub zg: f64, pub a_v: f64, pub a_f: f64 }

pub fn props(section: &AluminiumSection, ctx: &EffCtx) -> Props {
    if is_tube(section) {
        let f = if ctx.local {
            let b = tube_beta(section) / epsilon(ctx.f_o_pa);
            rho_c(b, ctx.class_a, false, false)
        } else { 1.0 };
        let (a, i, _, w, _, _, _) = section_geometry(section);
        return Props { a: a * f, iy: i * f, iz: i * f, wy: w * f, wz: w * f, yg: 0.0, zg: 0.0, a_v: 2.0 * a * f / PI, a_f: 2.0 * a * f / PI };
    }
    let ss = strips(section, ctx);
    let (mut a, mut sy, mut sz, mut a_v, mut a_f) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut ymin, mut ymax, mut zmin, mut zmax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for s in &ss {
        let (dy, dz) = s.extents();
        let ar = dy * dz;
        a += ar; sy += ar * s.yc; sz += ar * s.zc;
        if s.role == Role::Web { a_v += ar; } else { a_f += ar; }
        ymin = ymin.min(s.yc - s.dy * 0.5); ymax = ymax.max(s.yc + s.dy * 0.5);
        zmin = zmin.min(s.zc - s.dz * 0.5); zmax = zmax.max(s.zc + s.dz * 0.5);
    }
    if a <= 0.0 { return Props::default(); }
    let (yg, zg) = (sy / a, sz / a);
    let (mut iy, mut iz) = (0.0, 0.0);
    for s in &ss {
        let (dy, dz) = s.extents();
        let ar = dy * dz;
        iy += dy * dz.powi(3) / 12.0 + ar * (s.zc - zg).powi(2);
        iz += dz * dy.powi(3) / 12.0 + ar * (s.yc - yg).powi(2);
    }
    let wy = iy / (zmax - zg).max(zg - zmin).max(1e-12);
    let wz = iz / (ymax - yg).max(yg - ymin).max(1e-12);
    Props { a, iy, iz, wy, wz, yg, zg, a_v, a_f }
}

/// 🧮 Plastic-to-elastic shape factor α of §6.2.5 (class 1/2: W_pl/W_el capped at `alpha_max`, class 3: interpolation on β, class 4: 1).
pub fn shape_factor(class: SectionClass, w_pl: f64, w_el: f64, beta_over_eps: f64, limits: [f64; 3]) -> f64 {
    let alpha_max = semio_s_plugin_norm_compliance::ndp_common("ndp.en1999.alpha-max");
    let a12 = if w_el > 0.0 { (w_pl / w_el).max(1.0).min(alpha_max) } else { 1.0 };
    match class {
        SectionClass::Class1 | SectionClass::Class2 => a12,
        SectionClass::Class3 => {
            let span = (limits[2] - limits[1]).max(1e-12);
            (1.0 + (limits[2] - beta_over_eps) / span * (a12 - 1.0)).max(1.0).min(a12)
        }
        SectionClass::Class4 => 1.0,
    }
}
//#endregion 🔖️EffectiveSection

//#region 🔖️Stability
/// 📈 Buckling curve of Table 6.6: (α, λ̄0) for flexural buckling.
pub fn buckling_curve(class_a: bool) -> (f64, f64) {
    let (alpha, lambda_0) = if class_a { ("ndp.en1999.buckling-curve.a.alpha", "ndp.en1999.buckling-curve.a.lambda-0") } else { ("ndp.en1999.buckling-curve.b.alpha", "ndp.en1999.buckling-curve.b.lambda-0") };
    (ndp_common(alpha), ndp_common(lambda_0))
}

/// 🌀 Torsional buckling curve: α of the buckling class and a λ̄0 of its own.
pub fn torsional_curve(class_a: bool) -> (f64, f64) {
    (ndp_common(if class_a { "ndp.en1999.buckling-curve.a.alpha" } else { "ndp.en1999.buckling-curve.b.alpha" }), ndp_common("ndp.en1999.torsional-curve.lambda-0"))
}

/// 🌀 Curve (α, λ̄0) of Table 6.7 for torsional and torsional-flexural buckling of general sections.
pub fn torsional_curve_general() -> (f64, f64) { (ndp_common("ndp.en1999.torsional-curve.general.alpha"), ndp_common("ndp.en1999.torsional-curve.general.lambda-0")) }

/// 🌀 Lateral-torsional buckling curve of §6.3.2: (α, λ̄0) of the classes 1 and 2 or of the classes 3 and 4.
pub fn ltb_curve(class: SectionClass) -> (f64, f64) {
    let (alpha, lambda_0) = if class <= SectionClass::Class2 { ("ndp.en1999.ltb-curve.class-1-2.alpha", "ndp.en1999.ltb-curve.class-1-2.lambda-0") } else { ("ndp.en1999.ltb-curve.class-3-4.alpha", "ndp.en1999.ltb-curve.class-3-4.lambda-0") };
    (ndp_common(alpha), ndp_common(lambda_0))
}

/// 📉 Reduction χ from λ̄ (EN 1999-1-1 §6.3.1) — never an input.
pub fn chi_from_lambda(lambda_bar: f64, alpha: f64, lambda_0: f64) -> f64 {
    if lambda_bar <= lambda_0 { return 1.0; }
    let phi = 0.5 * (1.0 + alpha * (lambda_bar - lambda_0) + lambda_bar * lambda_bar);
    let denom = phi + (phi * phi - lambda_bar * lambda_bar).max(0.0).sqrt();
    if denom <= 0.0 { 1.0 } else { (1.0 / denom).min(1.0) }
}

pub fn n_cr(e: f64, i: f64, l_cr: f64) -> f64 {
    if l_cr <= 0.0 { return f64::INFINITY; }
    PI.powi(2) * e * i / (l_cr * l_cr)
}

/// 📏 Relative slenderness λ̄ = √(A·f_o/N_cr) from the buckling length, the second moment and the area.
pub fn lambda_bar(l_cr: f64, i: f64, a: f64, f_o_pa: f64) -> f64 {
    if i <= 0.0 || a <= 0.0 { return 0.0; }
    let n = n_cr(na_de::E_PA, i, l_cr);
    if !n.is_finite() { return 0.0; }
    (a * f_o_pa / n).sqrt()
}

/// 🌀 N_cr,T = (G·I_t + π²·E·I_w/L²)/i_0² with i_0² = (I_y + I_z)/A + e_y² + e_z² (`offset` = centroid to shear centre, see [`shear_centre_offset`]).
pub fn n_cr_torsional(a: f64, i_t: f64, i_w: f64, i_y: f64, i_z: f64, offset: (f64, f64), l_cr_t: f64) -> f64 {
    let i0_sq = (i_y + i_z) / a.max(1e-18) + offset.0 * offset.0 + offset.1 * offset.1;
    if l_cr_t <= 0.0 || i0_sq <= 0.0 { return f64::INFINITY; }
    (na_de::G_PA * i_t + PI.powi(2) * na_de::E_PA * i_w / (l_cr_t * l_cr_t)) / i0_sq
}

/// 📐 M_cr = C1·π²·E·I_z/L²·√(I_w/I_z + L²·G·I_t/(π²·E·I_z)) of a doubly symmetric section with fork supports and the load at the shear centre; see [`m_cr_general`].
pub fn m_cr_ltb(c1: f64, e: f64, i_z: f64, i_w: f64, i_t: f64, l_lt: f64) -> f64 {
    m_cr_general(c1, 0.0, 0.0, e, i_z, i_w, i_t, l_lt, 0.0, 0.0)
}

/// ⚠️ UNVERIFIED SIGN CONVENTION: `📐️specs/en1994-en1999-target.md` line 358 prints only `M_cr = C1·π²·E·I_z/L²·√(I_w/I_z + L²·G·I_t/(π²·E·I_z))` plus "za/zg terms from Annex I"; neither the C2/C3 factors nor the sign of z_g and z_j are stated there, so the convention below (z up from the centroid, compression flange on top, z_j positive towards the compression flange) is the EN 1993 / SN003 one and is not confirmed against EN 1999-1-1 Annex I.
/// 📐 General elastic critical moment of a mono-symmetric section with fork supports (EN 1999-1-1 Annex I.1, form of NCCI SN003 / EN 1993-1-1 Annex F, unverified for EN 1999): M_cr = C1·π²·E·I_z/L²·{√(I_w/I_z + L²·G·I_t/(π²·E·I_z) + (C2·z_g − C3·z_j)²) − (C2·z_g − C3·z_j)}, `z_g` = load level above the shear centre, `z_j` from [`wagner_zj`]; z_g = z_j = 0 gives the doubly symmetric formula.
pub fn m_cr_general(c1: f64, c2: f64, c3: f64, e: f64, i_z: f64, i_w: f64, i_t: f64, l_lt: f64, z_g: f64, z_j: f64) -> f64 {
    if l_lt <= 0.0 || i_z <= 0.0 { return f64::INFINITY; }
    let x = c2 * z_g - c3 * z_j;
    let root = (i_w / i_z + (l_lt * l_lt * na_de::G_PA * i_t) / (PI.powi(2) * e * i_z) + x * x).max(0.0).sqrt();
    c1 * (PI.powi(2) * e * i_z / (l_lt * l_lt)) * (root - x)
}

/// 📐 Monosymmetry constant z_j = z_s − ½/I_y·∫z·(y²+z²) dA [m] of a polygon with holes (`z` up from the centroid, the compression flange on top, `shear_centre_z` in the polygon's own coordinates); the integral is exact (degree-3 triangle rule on the fan from the centroid). Positive when the larger flange is compressed.
pub fn wagner_zj(outer: &[[f64; 2]], holes: &[Vec<[f64; 2]>], shear_centre_z: f64) -> f64 {
    let signed = |r: &[[f64; 2]]| -> f64 { (0..r.len()).map(|i| { let (a, b) = (r[i], r[(i + 1) % r.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>() / 2.0 };
    let rings: Vec<(Vec<[f64; 2]>, f64)> = std::iter::once((outer.to_vec(), 1.0)).chain(holes.iter().map(|h| (h.clone(), -1.0))).map(|(r, w)| { let s = signed(&r).signum(); (r, w * s) }).collect();
    let (mut area, mut cy, mut cz) = (0.0, 0.0, 0.0);
    for (r, w) in &rings {
        for i in 0..r.len() {
            let (a, b) = (r[i], r[(i + 1) % r.len()]);
            let cross = a[0] * b[1] - b[0] * a[1];
            area += w * cross / 2.0; cy += w * cross * (a[0] + b[0]) / 6.0; cz += w * cross * (a[1] + b[1]) / 6.0;
        }
    }
    let (cy, cz) = (cy / area, cz / area);
    let rule = |a: [f64; 2], b: [f64; 2], f: &dyn Fn(f64, f64) -> f64| -> f64 {
        let tri = ((a[0] * b[1] - b[0] * a[1]) / 2.0).abs();
        let mid = f((a[0] + b[0]) / 3.0, (a[1] + b[1]) / 3.0);
        let pts = [[0.6, 0.2, 0.2], [0.2, 0.6, 0.2], [0.2, 0.2, 0.6]];
        let sum: f64 = pts.iter().map(|w| f(w[1] * a[0] + w[2] * b[0], w[1] * a[1] + w[2] * b[1])).sum();
        tri * (-27.0 / 48.0 * mid + 25.0 / 48.0 * sum)
    };
    let (mut iy, mut cubic) = (0.0, 0.0);
    for (r, w) in &rings {
        for i in 0..r.len() {
            let a = [r[i][0] - cy, r[i][1] - cz];
            let b = [r[(i + 1) % r.len()][0] - cy, r[(i + 1) % r.len()][1] - cz];
            let side = w * ((a[0] * b[1] - b[0] * a[1]).signum());
            iy += side * rule(a, b, &|_, z| z * z);
            cubic += side * rule(a, b, &|y, z| z * (y * y + z * z));
        }
    }
    (shear_centre_z - cz) - 0.5 * cubic / iy
}

/// 📐 z_j of an extruded section from its finite-element shear centre and outline; zero for doubly symmetric sections and for channels and tees bent about their axis of symmetry, `0` without an outline.
pub fn section_zj(section: &AluminiumSection) -> f64 {
    match (solid_outline(section), solid_constants(section)) {
        (Some((outer, holes)), Some(c)) => wagner_zj(&outer, &holes, c.shear_centre_z),
        _ => 0.0,
    }
}

/// 🌀 Reduction χ_T of torsional buckling: the lower of the registered curve ([`torsional_curve`]) and the curve of Table 6.7 for general sections ([`torsional_curve_general`]).
pub fn chi_torsional(lambda_bar: f64, class_a: bool) -> f64 {
    let ((alpha, lambda_0), general) = (torsional_curve(class_a), torsional_curve_general());
    chi_from_lambda(lambda_bar, alpha, lambda_0).min(chi_from_lambda(lambda_bar, general.0, general.1))
}

/// 📐 `(M_cr, z_j)` of a free outline (`outer`, `holes` in metres, `z` up, compression flange on top) with fork supports of length `l_lt` and the load at the shear centre, from the finite-element I_z, I_t, I_w and shear centre; `None` when the solver refuses the outline.
pub fn m_cr_of_outline(outer: &[[f64; 2]], holes: &[Vec<[f64; 2]>], c1: f64, l_lt: f64) -> Option<(f64, f64)> {
    let c = analysed(outer, holes)?;
    let zj = wagner_zj(outer, holes, c.shear_centre_z);
    Some((m_cr_general(c1, 0.0, 1.0, na_de::E_PA, c.iz, c.iw, c.j, l_lt, 0.0, zj), zj))
}

/// 📐 M_cr of an extruded section under the given moment shape factor `c1` and fork-support length `l_lt`: gross I_z, I_t, I_w of [`section_geometry`] with the monosymmetry term z_j of [`section_zj`], load at the shear centre.
pub fn m_cr_of(section: &AluminiumSection, c1: f64, l_lt: f64) -> f64 {
    let (_, _, i_z, _, _, i_t, i_w) = section_geometry(section);
    m_cr_general(c1, 0.0, 1.0, na_de::E_PA, i_z, i_w, i_t, l_lt, 0.0, section_zj(section))
}

/// 🔗 κ of members with longitudinal welds, `None` without one (κ = 1): the lowest of the registered interpolation from κ0 = A_eff,haz/A_eff at λ̄ ≤ 0.2 to 1 at `kappa-end-lambda` and the formula of Table 6.5 for the buckling class with its registered coefficients.
pub fn kappa(kappa_0: Option<f64>, lambda_bar: f64, class_a: bool) -> f64 {
    let Some(k0) = kappa_0.map(|k| k.clamp(0.0, 1.0)) else { return 1.0 };
    let s = ((lambda_bar - 0.2) / (semio_s_plugin_norm_compliance::ndp_common("ndp.en1999.kappa-end-lambda") - 0.2)).clamp(0.0, 1.0);
    let of = |key: &str| ndp_common(&format!("ndp.en1999.kappa-table.{key}"));
    let table = if class_a {
        1.0 - (1.0 - k0) * 10.0f64.powf(-lambda_bar) - (of("a.constant") + of("a.share") * k0) * lambda_bar.powf(of("a.exponent") * (1.0 - lambda_bar))
    } else if lambda_bar <= of("b.limit") {
        1.0
    } else {
        1.0 + of("b.first") * (of("b.base") * lambda_bar).powf(of("b.shift") - lambda_bar) - of("b.second") * lambda_bar.powf(of("b.exponent") * (1.0 - lambda_bar))
    };
    (k0 + (1.0 - k0) * s).min(table).max(0.0)
}

/// 🔗 ω_x of a localized transverse weld at distance `xs_from_end` from the nearest end of a buckling length `lc`: the section at the weld keeps ρ_o,haz of the resistance, which governs a stocky member (κ·χ near 1) and fades for a slender one; the effect is weighted by sin(π·xs/lc)^c with the registered exponent `omega-x-exponent` (unverified, replaces the spec formula that cannot drop below 1).
pub fn omega_x(kappa_chi: f64, rho_haz: f64, xs_from_end: f64, lc: f64) -> f64 {
    if lc <= 0.0 { return 1.0; }
    let local = (rho_haz / kappa_chi.max(1e-9)).min(1.0);
    let s = (PI * xs_from_end / lc).sin().abs().powf(semio_s_plugin_norm_compliance::ndp_common("ndp.en1999.omega-x-exponent"));
    1.0 - (1.0 - local) * s
}

/// 🔀 Exponents (ψ, η, ξ) of the class 1/2 interaction (N/N_Rd)^ψ + (M_y/M_y,Rd)^η + (M_z/M_z,Rd)^ξ ≤ 1 (§6.2.9), never above either formula of the clause: for an I-section ψ = α_y² between 1 and its registered limit, the exponent of (6.40), which is not above that of (6.41) because α_z ≥ 1; for a round tube the registered exponent of hollow sections; every other shape ψ = 1; η = ξ = 1.
pub fn section_interaction_exponents(kind: semio_s_artifact_norm_en1999_model::SectionKind, alpha_y: f64) -> (f64, f64, f64) {
    use semio_s_artifact_norm_en1999_model::SectionKind as K;
    match kind {
        K::Chs => (ndp_common("ndp.en1999.psi-section-tube"), 1.0, 1.0),
        K::ExtrudedI => ((alpha_y * alpha_y).min(ndp_common("ndp.en1999.psi-section-i")).max(1.0), 1.0, 1.0),
        _ => (1.0, 1.0, 1.0),
    }
}

/// 🔀 η0, γ0, ξ0 of §6.3.3 from the registry (unverified; the same base for all classes until the table is transcribed).
pub fn member_interaction_base(_class: SectionClass) -> (f64, f64, f64) {
    (semio_s_plugin_norm_compliance::ndp_common("ndp.en1999.eta-0"), semio_s_plugin_norm_compliance::ndp_common("ndp.en1999.gamma-0"), semio_s_plugin_norm_compliance::ndp_common("ndp.en1999.xi-0"))
}

/// 🔀 η_c, γ_c, ξ_c of §6.3.3.1: η_c and ξ_c are the registered η0 and ξ0 (0.8), at most 1, because an exponent below 1 raises a ratio below 1; γ_c is never below 1.
pub fn member_interaction_exponents(class: SectionClass) -> (f64, f64, f64) {
    let (e0, g0, x0) = member_interaction_base(class);
    (e0.min(1.0), g0.max(1.0), x0.min(1.0))
}

/// 🛡️ Shear buckling factor ρ_v of a web (§6.7.4): λ̄_w = 0.35·(h_w/t_w)·√(f_o/E)·√(5.34/k_τ) with k_τ = 5.34 + 4·(h_w/a)² for transverse stiffeners at spacing `a` (a = 0: none).
pub fn shear_buckling_rho(hw_over_tw: f64, f_o_pa: f64, hw: f64, a: f64) -> f64 {
    let (flat, panel) = (ndp_common("ndp.en1999.shear-buckling-k-tau"), ndp_common("ndp.en1999.shear-buckling.k-tau-panel"));
    let k_tau = if a > 0.0 && a >= hw { flat + panel * (hw / a).powi(2) } else if a > 0.0 { panel + flat * (hw / a).powi(2) } else { flat };
    let lw = ndp_common("ndp.en1999.shear-buckling.slenderness-factor") * hw_over_tw * (f_o_pa / na_de::E_PA).sqrt() * (flat / k_tau).sqrt();
    let limit = ndp_common("ndp.en1999.shear-buckling.slenderness-limit");
    if lw <= limit { 1.0 } else { limit / lw }
}

/// 🌀 Torsion modulus W_t [m³]: closed sections 2·A_m·t_min (round tube 2π·r_m²·t), open sections I_t/t_max (St. Venant only, warping neglected).
pub fn torsion_modulus(section: &AluminiumSection) -> f64 {
    let (tf, tw) = (section.flange_thickness, section.web_thickness);
    match section.kind {
        semio_s_artifact_norm_en1999_model::SectionKind::Chs => {
            let d = section.outer_diameter.max(section.width);
            let t = tw.max(tf);
            2.0 * PI * ((d - t) * 0.5).powi(2) * t
        }
        semio_s_artifact_norm_en1999_model::SectionKind::Box | semio_s_artifact_norm_en1999_model::SectionKind::Rhs => 2.0 * (section.width - tw).max(0.0) * (section.height - tf).max(0.0) * tf.min(tw),
        _ => {
            let (_, _, _, _, _, it, _) = section_geometry(section);
            it / tf.max(tw).max(1e-12)
        }
    }
}

/// 📍 Patch load resistance F_Rd = χ_F·ℓ_y·t_w·f_o/γ_M1 of an unstiffened (or `a`-stiffened) web (EN 1999-1-1 §6.7.5, form of the plate-buckling patch rule; unverified coefficients).
pub fn patch_load_resistance(hw: f64, tw: f64, bf: f64, tf: f64, ss: f64, a: f64, f_o_pa: f64, gamma_m1: f64) -> f64 {
    if hw <= 0.0 || tw <= 0.0 { return 0.0; }
    let constants = crate::part_1_4_1_5::TRANSVERSE_LOAD_ROWS.map(ndp_common);
    crate::part_1_4_1_5::transverse_load_resistance(hw, tw, tf, bf, f_o_pa, ss, a, constants, gamma_m1).f_rd
}
//#endregion 🔖️Stability

/// 🏭️ Product forms of Table 3.2 (sheet/strip/plate, extruded profile, extruded tube, extruded rod/bar, drawn tube, forging).
/// 🏭️ Whether a product form can supply a hollow circular section (extruded hollow profile, extruded tube or drawn tube).
pub fn form_supplies_tube(form: semio_s_artifact_norm_en1999_model::ProductForm) -> bool { matches!(form, semio_s_artifact_norm_en1999_model::ProductForm::ExtrudedProfile | semio_s_artifact_norm_en1999_model::ProductForm::ExtrudedTube | semio_s_artifact_norm_en1999_model::ProductForm::DrawnTube) }
