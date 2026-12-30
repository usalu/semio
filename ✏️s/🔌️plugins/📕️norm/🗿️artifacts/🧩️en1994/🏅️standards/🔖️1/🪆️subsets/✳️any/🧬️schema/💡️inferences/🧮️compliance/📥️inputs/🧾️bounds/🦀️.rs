//! 🧾️ Bounds of the evaluated numbers: mutations and readers accept every finite number, so a value the snapshot schema forbids (`exclusiveMinimum: 0`, `minimum: 0`, `maximum`) can reach the evaluation and make a demand vanish. Each such value fails under its field; a test compares this list with the schema.

use super::*;
use semio_s_artifact_norm_en1994_model::{ProfiledSheeting, SlabAction};

/// 📏️ One bounded number of the document: the schema definition and field that bound it, its value, its document path and its key within the member.
pub struct InputBound {
    pub definition: &'static str,
    pub field: &'static str,
    pub value: f64,
    pub positive: bool,
    pub maximum: Option<f64>,
    pub path: String,
    pub key: String,
}

impl InputBound {
    pub(super) fn violated(&self) -> bool {
        !self.value.is_finite() || self.value < 0.0 || (self.positive && self.value == 0.0) || self.maximum.is_some_and(|limit| self.value > limit)
    }

    /// 🗨️ The demanded range in English and German.
    fn demand(&self) -> (String, String) {
        match (self.positive, self.maximum) {
            (true, None) => ("greater than 0".into(), "größer als 0".into()),
            (false, None) => ("0 or greater".into(), "mindestens 0".into()),
            (true, Some(limit)) => (format!("greater than 0 and at most {limit}"), format!("größer als 0 und höchstens {}", semio_s_plugin_norm_compliance::german_number(limit))),
            (false, Some(limit)) => (format!("between 0 and {limit}"), format!("zwischen 0 und {}", semio_s_plugin_norm_compliance::german_number(limit))),
        }
    }
}

/// 🗂️ Collects the bounds of the rows below one member path.
struct Collector {
    out: Vec<InputBound>,
}

impl Collector {
    fn row(&mut self, definition: &'static str, path: &str, key: &str, positive: &[(&'static str, f64)], not_negative: &[(&'static str, f64)]) {
        let all = positive.iter().map(|entry| (entry, true)).chain(not_negative.iter().map(|entry| (entry, false)));
        self.out.extend(all.map(|(&(field, value), positive)| InputBound { definition, field, value, positive, maximum: None, path: format!("{path}{field}"), key: format!("{key}{field}") }));
    }

    fn at_most(&mut self, field: &str, limit: f64) {
        self.out.iter_mut().filter(|b| b.field == field).for_each(|b| b.maximum = Some(limit));
    }

    fn sheeting(&mut self, path: &str, sheeting: &ProfiledSheeting) {
        self.row("ProfiledSheeting", &format!("{path}sheeting."), "sheeting.", &[], &[("heightM", sheeting.height_m), ("ribWidthM", sheeting.rib_width_m), ("thicknessM", sheeting.thickness_m)]);
    }
}

fn beam_bounds(doc: &En1994Snapshot, beam: &CompositeBeam) -> Vec<InputBound> {
    let mut c = Collector { out: Vec::new() };
    let path = format!("beams[id={}].", beam.id);
    c.row("En1994Snapshot", "", "", &[("steelFYPa", doc.steel_f_y_pa)], &[]);
    c.row(
        "CompositeBeam",
        &path,
        "",
        &[
            ("spanM", beam.span_m),
            ("spacingM", beam.spacing_m),
            ("slabThicknessM", beam.slab_thickness_m),
            ("concreteFCkPa", beam.concrete_f_ck_pa),
            ("concreteECmPa", beam.concrete_e_cm_pa),
            ("ltbLengthM", beam.ltb_length_m),
            ("barSpacingM", beam.bar_spacing_m),
            ("wkLimitM", beam.wk_limit_m),
        ],
        &[
            ("transverseAsM2PerM", beam.transverse_as_m2_per_m),
            ("asHoggingM2PerM", beam.as_hogging_m2_per_m),
            ("nCycles", beam.n_cycles),
            ("adjacentSpanM", beam.adjacent_span_m),
            ("patchBearingLengthM", beam.patch_bearing_length_m),
            ("crackedLengthFraction", beam.cracked_length_fraction),
            ("studTransverseSpacingM", beam.stud_transverse_spacing_m),
            ("studEdgeDistanceM", beam.stud_edge_distance_m),
            ("transverseAsTopM2PerM", beam.transverse_as_top_m2_per_m),
            ("endPlateWidthM", beam.end_plate_width_m),
            ("endPlateHeightM", beam.end_plate_height_m),
            ("endZoneLengthM", beam.end_zone_length_m),
        ],
    );
    c.at_most("crackedLengthFraction", 0.5);
    let s = &beam.steel;
    c.row(
        "SteelSection",
        &format!("{path}steel."),
        "steel.",
        &[("heightM", s.height_m), ("widthM", s.width_m), ("twM", s.tw_m), ("tfM", s.tf_m), ("aM2", s.a_m2), ("wPlYM3", s.w_pl_y_m3), ("iYM4", s.i_y_m4), ("aVM2", s.a_v_m2)],
        &[("rM", s.r_m)],
    );
    c.sheeting(&path, &beam.sheeting);
    for a in &beam.actions {
        c.row("CharacteristicAction", &format!("{path}actions[id={}].", a.id), &format!("actions.{}.", a.id), &[], &[("deltaSigmaKPa", a.delta_sigma_k_pa), ("deltaTauKPa", a.delta_tau_k_pa), ("xM", a.x_m)]);
    }
    for s in doc.studs.iter().filter(|s| s.beam_id == beam.id) {
        c.row("Stud", &format!("studs[id={}].", s.id), &format!("studs.{}.", s.id), &[("diameterM", s.diameter_m), ("heightM", s.height_m), ("fUPa", s.f_u_pa)], &[]);
    }
    c.out
}

fn slab_bounds(slab: &CompositeSlab) -> Vec<InputBound> {
    let mut c = Collector { out: Vec::new() };
    let path = format!("slabs[id={}].", slab.id);
    c.row(
        "CompositeSlab",
        &path,
        "",
        &[("spanM", slab.span_m), ("concreteThicknessM", slab.concrete_thickness_m), ("fCkPa", slab.f_ck_pa)],
        &[("mFactor", slab.m_factor), ("kFactor", slab.k_factor), ("asM2PerM", slab.as_m2_per_m)],
    );
    c.sheeting(&path, &slab.sheeting);
    for a in &slab.actions {
        let a: &SlabAction = a;
        c.row("SlabAction", &format!("{path}actions[id={}].", a.id), &format!("actions.{}.", a.id), &[], &[("deltaSigmaKPa", a.delta_sigma_k_pa), ("deltaTauKPa", a.delta_tau_k_pa), ("xM", a.x_m)]);
    }
    c.out
}

fn column_bounds(col: &CompositeColumn) -> Vec<InputBound> {
    let mut c = Collector { out: Vec::new() };
    c.row(
        "CompositeColumn",
        &format!("columns[id={}].", col.id),
        "",
        &[
            ("lengthM", col.length_m),
            ("outerSizeM", col.outer_size_m),
            ("steelAM2", col.steel_a_m2),
            ("steelFYPa", col.steel_f_y_pa),
            ("concreteAM2", col.concrete_a_m2),
            ("concreteFCkPa", col.concrete_f_ck_pa),
            ("reinforcementFYkPa", col.reinforcement_f_yk_pa),
            ("iM4", col.i_m4),
        ],
        &[
            ("wallThicknessM", col.wall_thickness_m),
            ("reinforcementAsM2", col.reinforcement_as_m2),
            ("introducedForceN", col.introduced_force_n),
            ("sectionHeightM", col.section_height_m),
            ("sectionWidthM", col.section_width_m),
            ("sectionTwM", col.section_tw_m),
            ("sectionTfM", col.section_tf_m),
            ("rebarCoverM", col.rebar_cover_m),
        ],
    );
    c.out
}

fn insulation_bounds(doc: &En1994Snapshot) -> Vec<InputBound> {
    let mut c = Collector { out: Vec::new() };
    c.row("En1994Snapshot", "", "", &[], &[("insulationThicknessM", doc.insulation_thickness_m)]);
    c.out
}

/// 📚️ Every bounded number the evaluation of `doc` guards, in member order.
pub fn input_bounds(doc: &En1994Snapshot) -> Vec<InputBound> {
    let beams = doc.beams.iter().flat_map(|beam| beam_bounds(doc, beam));
    beams.chain(doc.columns.iter().flat_map(column_bounds)).chain(doc.slabs.iter().flat_map(slab_bounds)).chain(insulation_bounds(doc)).collect()
}

impl Member<'_> {
    /// 🚫️ Refuses every value outside its bounds, under the field that holds it.
    fn bounded(&self, report: &mut CheckReport, bounds: Vec<InputBound>) {
        for b in bounds.into_iter().filter(InputBound::violated) {
            let ((field_en, field_de), value, (need_en, need_de)) = (names::field(&b.path), b.value, b.demand());
            let subject = SubjectRef::new(self.id, b.path, self.label.clone());
            report.push(
                head(self.annex, format!("en1994.input.dimension.{}.{}", b.key, self.id), "1990", "6.1", subject.clone(), "Complete input", "Vollständige Eingabe")
                    .utilization(dim(2.0), dim(1.0))
                    .explanation(lc(
                        format!("{field_en} = {value} must be {need_en}; the checks that read it are not valid."),
                        format!("{field_de} = {} muss {need_de} sein; die Nachweise, die den Wert lesen, sind nicht gültig.", semio_s_plugin_norm_compliance::german_number(value)),
                    ))
                    .remedy(Remedy::advisory(subject, lc(format!("Enter a value {need_en}: {field_en}."), format!("Wert {need_de} eingeben: {field_de}."))))
                    .build(),
            );
        }
    }

    pub(super) fn beam_bounded(&self, report: &mut CheckReport, doc: &En1994Snapshot, beam: &CompositeBeam) {
        self.bounded(report, beam_bounds(doc, beam));
    }

    pub(super) fn slab_bounded(&self, report: &mut CheckReport, slab: &CompositeSlab) {
        self.bounded(report, slab_bounds(slab));
    }

    pub(super) fn column_bounded(&self, report: &mut CheckReport, col: &CompositeColumn) {
        self.bounded(report, column_bounds(col));
    }

    pub(super) fn insulation_bounded(&self, report: &mut CheckReport, doc: &En1994Snapshot) {
        self.bounded(report, insulation_bounds(doc));
    }
}
