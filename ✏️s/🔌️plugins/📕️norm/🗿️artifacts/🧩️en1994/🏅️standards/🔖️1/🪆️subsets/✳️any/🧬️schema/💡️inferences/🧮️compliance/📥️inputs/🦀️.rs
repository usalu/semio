//! 📥️ Input checks of the members: an entry that is missing, zero or out of reach and would silently remove a demand is reported as `fail` with the field that needs a value, and as `unverifiedBasis` where 0 may be meant ([`Gap`]). Sound documents get no such row.

use super::*;
use semio_s_artifact_norm_en1994_model::{ActionKind, ActionStage, ColumnAction, ConstructionMethod};

#[path = "🧾️bounds/🦀️.rs"]
mod bounds;
pub use bounds::{input_bounds, InputBound};

/// 🕳️ An entry of 0 a check needs: its field and its name in English and German.
pub struct Gap {
    leaf: String,
    en: &'static str,
    de: &'static str,
}

impl Gap {
    pub fn new(leaf: impl Into<String>, en: &'static str, de: &'static str) -> Self {
        Self { leaf: leaf.into(), en, de }
    }
}

const ZERO_M: f64 = 1e-6;

/// 🧩️ The entries of 0 of a group that only counts as a whole; a group without any entry is not declared and has no gap.
pub fn partly_entered(group: &[(&str, f64, &'static str, &'static str)]) -> Vec<Gap> {
    let zero = |value: f64| value.abs() <= ZERO_M;
    if group.iter().all(|entry| zero(entry.1)) {
        return Vec::new();
    }
    group.iter().filter(|entry| zero(entry.1)).map(|&(leaf, _, en, de)| Gap::new(leaf, en, de)).collect()
}

/// 🕳️ Leaves a check that holds open and names the field of every gap; a failure the entered values prove stays a failure.
pub fn open(check: CheckBuilder, holds: bool, subject: impl Fn(&str) -> SubjectRef, gaps: &[Gap]) -> CheckBuilder {
    if !holds {
        return check;
    }
    gaps.iter().fold(check, |check, gap| {
        let action = lc(format!("Zero may be meant or forgotten: check the {}.", gap.en), format!("Null kann gemeint oder vergessen sein, bitte prüfen: {}.", gap.de));
        check.status(CheckStatus::UnverifiedBasis).remedy(Remedy::advisory(subject(&gap.leaf), action))
    })
}

const OWN_WEIGHT_TOLERANCE: f64 = 0.98;
const MIN_CONCRETE_HEIGHT_M: f64 = 0.04;

/// 🪪️ The member an input check belongs to: its id, its document path and its label.
struct Member<'a> {
    annex: AnnexChoice,
    id: &'a str,
    path: String,
    label: LocalizedCopy,
}

impl Member<'_> {
    fn subject(&self, leaf: &str) -> SubjectRef {
        SubjectRef::new(self.id, format!("{}.{leaf}", self.path), self.label.clone())
    }

    /// ⛔️ A failing input check with a notice that names the field.
    fn refuse(&self, report: &mut CheckReport, key: &str, leaf: &str, reason: LocalizedCopy, action: LocalizedCopy) {
        self.refuse_with(report, key, leaf, reason, Remedy::advisory(self.subject(leaf), action));
    }

    fn refuse_with(&self, report: &mut CheckReport, key: &str, leaf: &str, reason: LocalizedCopy, remedy: Remedy) {
        report.push(self.check(key, leaf).utilization(dim(2.0), dim(1.0)).explanation(reason).remedy(remedy).build());
    }

    fn check(&self, key: &str, leaf: &str) -> CheckBuilder {
        head(self.annex, format!("en1994.input.{key}.{}", self.id), "1990", "6.1", self.subject(leaf), "Complete input", "Vollständige Eingabe")
    }

    /// 📍️ Refuses a concentrated force beyond the end of the span, which would act on the support without a span moment.
    fn reachable(&self, report: &mut CheckReport, actions: &[CharacteristicAction], span_m: f64) {
        for a in actions.iter().filter(|a| a.f_k_n.abs() > 1.0 && a.x_m > span_m && span_m > 0.0) {
            let leaf = format!("actions[id={}].xM", a.id);
            let action = lc(format!("Move the force to at most {span_m:.2} m from the first support."), format!("Einzellast höchstens {} m von der ersten Stütze anordnen.", semio_s_plugin_norm_compliance::german_number(format_args!("{span_m:.2}"))));
            self.refuse_with(
                report,
                &format!("position.{}", a.id),
                &leaf,
                lc(format!("Force {} stands at {:.2} m, outside the span of {span_m:.2} m; it would count at the support without a span moment.", a.id, a.x_m), format!("Einzellast {} steht bei {} m außerhalb der Stützweite von {} m; sie würde am Auflager ohne Feldmoment angesetzt.", a.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", a.x_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{span_m:.2}")))),
                Remedy::at_most(self.subject(&leaf), length(a.x_m), length(span_m), action),
            );
        }
    }

    /// 🏋️ Compares the entered permanent load of one stage with the own weight [N/m²] of the member.
    fn own_weight(&self, report: &mut CheckReport, stage: ActionStage, actions: &[CharacteristicAction], own_pa: f64, span_m: f64, width_m: f64, slab: bool) {
        let permanent = || actions.iter().filter(move |a| a.kind == ActionKind::Permanent && (a.stage == stage || a.stage == ActionStage::Any));
        let entered: f64 = permanent().map(|a| if a.q_area_pa.abs() > 1e-12 { a.q_area_pa } else { a.f_k_n / (span_m * width_m) }).sum();
        if entered >= OWN_WEIGHT_TOLERANCE * own_pa {
            return;
        }
        let missing = own_pa - entered;
        let (stage_en, stage_de) = if stage == ActionStage::Construction { ("construction", "Bauzustand") } else { ("composite", "Verbundzustand") };
        let action = lc(
            format!("Enter the missing own weight of {:.2} kN/m² as a permanent action of the {stage_en} stage.", missing / 1e3),
            format!("Fehlendes Eigengewicht von {} kN/m² als ständige Einwirkung im {stage_de} eingeben.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", missing / 1e3))),
        );
        let raised = permanent().filter(|a| a.q_area_pa > 1e-12).max_by(|a, b| a.q_area_pa.total_cmp(&b.q_area_pa));
        let (leaf, remedy) = match raised {
            Some(a) => {
                let leaf = format!("actions[id={}].qAreaPa", a.id);
                let remedy = Remedy::at_least(self.subject(&leaf), stress(a.q_area_pa), stress(a.q_area_pa + missing), action);
                (leaf, remedy)
            }
            None => {
                let id = (0..).map(|n| format!("G-own-{n}")).find(|id| actions.iter().all(|a| &a.id != id)).unwrap_or_default();
                let y = if slab { r#","yM":0"# } else { "" };
                let row = format!(r#"{{"id":"{id}","kind":"permanent","category":"self","stage":"{stage}","qAreaPa":"$required","fKN":0,"deltaSigmaKPa":0,"deltaTauKPa":0,"xM":0{y}}}"#);
                ("actions".to_owned(), Remedy::insert(self.subject("actions"), row, stress(missing), action))
            }
        };
        let mut check = self.check(&format!("own-weight.{stage}"), &leaf).utilization(stress(own_pa), stress(entered.max(0.0)));
        if entered <= 0.0 {
            check = check.utilization(dim(2.0), dim(1.0));
        }
        report.push(
            check
                .explanation(lc(
                    format!("The entered permanent load of the {stage_en} stage of {:.2} kN/m² is below the own weight of about {:.2} kN/m² (steel 78.5 kN/m³, concrete 25 kN/m³); the difference is in no check.", entered / 1e3, own_pa / 1e3),
                    format!("Die eingegebene ständige Last im {stage_de} von {} kN/m² liegt unter dem Eigengewicht von etwa {} kN/m² (Stahl 78,5 kN/m³, Beton 25 kN/m³); die Differenz ist in keinem Nachweis enthalten.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", entered / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", own_pa / 1e3))),
                ))
                .remedy(remedy)
                .build(),
        );
    }

    /// 📏️ Warns about a section value that is more favourable than the outer dimensions allow; the resistance checks use the value of the dimensions.
    fn section_values(&self, report: &mut CheckReport, col: &CompositeColumn) {
        let (shape_en, shape_de) = if col.kind == semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled { (" The comparison assumes a square tube.", " Der Vergleich setzt ein quadratisches Rohr voraus.") } else { ("", "") };
        for v in part_column::section_values(col).iter().filter(|v| v.is_overruled() && v.from_dimensions > 0.0) {
            let quantity = if v.field == "iM4" { dim } else { area };
            let (name_en, name_de) = names::field(&format!("columns[].{}", v.field));
            report.push(
                self.check(&format!("section.{}", v.field), v.field)
                    .utilization(quantity(v.entered), quantity(v.from_dimensions))
                    .status(CheckStatus::Warning)
                    .explanation(lc(
                        format!("{name_en} = {:.3e} is entered, but the outer dimensions of the column give at most {:.3e}; the resistance checks use the smaller value.{shape_en}", v.entered, v.from_dimensions),
                        format!("{name_de} = {} ist eingegeben, die Außenabmessungen der Stütze ergeben aber höchstens {}; die Tragfähigkeitsnachweise verwenden den kleineren Wert.{shape_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3e}", v.entered)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3e}", v.from_dimensions))),
                    ))
                    .remedy(Remedy::at_most(self.subject(v.field), quantity(v.entered), quantity(v.from_dimensions), lc("Correct the section value or the outer dimensions.", "Querschnittswert oder Außenabmessungen korrigieren.")))
                    .build(),
            );
        }
    }

    /// 📉️ Warns that the entered yield strength does not hold for a plate above 40 mm; above 80 mm the table has none and the row is open. The checks use the lower value.
    fn strength(&self, report: &mut CheckReport, field: &str, strength: SubjectRef, thickness_m: f64, entered_pa: f64) {
        let [thin, thickest] = cat::YIELD_THICKNESS_M.map(|limit| limit * 1e3);
        let (used, thickness) = (cat::thick_yield_pa(entered_pa), thickness_m * 1e3);
        if thickness <= thin + 1e-6 {
            return;
        }
        let german = semio_s_plugin_norm_compliance::german_number(format_args!("{thickness:.1}"));
        if let Some(reason) = beyond_plates(thickness_m) {
            let action = lc(format!("Use plates of at most {thickest:.0} mm."), format!("Bleche von höchstens {thickest:.0} mm verwenden."));
            report.push(self.check("strength", field).evidence_only(CheckStatus::UnverifiedBasis).explanation(reason).remedy(Remedy::advisory(self.subject(field), action)).build());
        } else if used < entered_pa {
            let (entered_mpa, used_mpa) = (entered_pa / 1e6, used / 1e6);
            report.push(
                self.check("strength", field)
                    .utilization(stress(entered_pa), stress(used))
                    .status(CheckStatus::Warning)
                    .explanation(lc(
                        format!("f_y = {entered_mpa:.0} MPa is entered, but the steel is {thickness:.1} mm thick; above {thin:.0} mm Table 3.1 of EN 1993-1-1 gives {used_mpa:.0} MPa for this grade. The checks use {used_mpa:.0} MPa."),
                        format!("f_y = {entered_mpa:.0} MPa ist eingegeben, der Stahl ist aber {german} mm dick; über {thin:.0} mm nennt Tabelle 3.1 von EN 1993-1-1 für diese Sorte {used_mpa:.0} MPa. Die Nachweise verwenden {used_mpa:.0} MPa."),
                    ))
                    .remedy(Remedy::at_most(strength, stress(entered_pa), stress(used), lc("Enter the yield strength for this plate thickness.", "Streckgrenze für diese Blechdicke eingeben.")))
                    .build(),
            );
        }
    }

    /// 📏️ Warns about every value of a section that contradicts its catalogue name or its plates and refuses flanges that leave no web; the checks use the smaller value.
    fn plate_values(&self, report: &mut CheckReport, steel: &SteelSection) {
        if steel.tf_m > 0.0 && steel.height_m > 0.0 && 2.0 * steel.tf_m >= steel.height_m {
            let limit = steel.height_m / 2.0;
            let reason = lc(
                format!("Two flanges of {:.1} mm leave no web in a section {:.1} mm high; every result of this beam is meaningless.", steel.tf_m * 1e3, steel.height_m * 1e3),
                format!("Zwei Flansche von {} mm lassen in einem {} mm hohen Profil keinen Steg übrig; alle Ergebnisse dieses Trägers sind ohne Bedeutung.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", steel.tf_m * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", steel.height_m * 1e3))),
            );
            let action = lc("Correct the flange thickness or the section height.", "Flanschdicke oder Profilhöhe korrigieren.");
            self.refuse_with(report, "plates", "steel.tfM", reason, Remedy::at_most(self.subject("steel.tfM"), length(steel.tf_m), length(limit), action));
            return;
        }
        let named = SteelSection::from_catalogue(&steel.designation).is_some();
        for (field, entered, plates) in steel.contradicting_values().into_iter().filter(|(_, entered, plates)| *plates > 0.0 && *entered >= 0.0) {
            let leaf = format!("steel.{field}");
            let (name_en, name_de) = names::field(&format!("beams[].{leaf}"));
            let quantity = if field.ends_with("M2") { area } else if ["heightM", "widthM", "twM", "tfM", "rM"].contains(&field) { length } else { dim };
            if named {
                let (larger, smaller) = (entered.max(plates), entered.min(plates));
                let action = lc(format!("Enter the value of {}, or another section name.", steel.designation), format!("Wert von {} oder eine andere Profilbezeichnung eingeben.", steel.designation));
                let subject = self.subject(&leaf);
                let remedy = if entered > plates { Remedy::at_most(subject, quantity(entered), quantity(plates), action) } else { Remedy::at_least(subject, quantity(entered), quantity(plates), action) };
                report.push(
                    self.check(&format!("section.{field}"), &leaf)
                        .utilization(quantity(larger), quantity(smaller))
                        .status(CheckStatus::Warning)
                        .explanation(lc(
                            format!("{name_en} = {entered:.3e} is entered, but {} has {plates:.3e}. The checks use the smaller value, and no section value above the one of the plates.", steel.designation),
                            format!("{name_de} = {} ist eingegeben, {} hat aber {}. Die Nachweise verwenden den kleineren Wert und keinen Querschnittswert über dem der Bleche.", semio_s_plugin_norm_compliance::german_number(format_args!("{entered:.3e}")), steel.designation, semio_s_plugin_norm_compliance::german_number(format_args!("{plates:.3e}"))),
                        ))
                        .remedy(remedy)
                        .build(),
                );
                continue;
            }
            report.push(
                self.check(&format!("section.{field}"), &leaf)
                    .utilization(quantity(entered), quantity(plates))
                    .status(CheckStatus::Warning)
                    .explanation(lc(
                        format!("{name_en} = {entered:.3e} is entered, but the plates of the steel section and the fillets of its root radius give {plates:.3e}. The checks use the smaller value."),
                        format!("{name_de} = {} ist eingegeben, die Bleche des Stahlprofils und die Ausrundungen seines Radius ergeben aber {}. Die Nachweise verwenden den kleineren Wert.", semio_s_plugin_norm_compliance::german_number(format_args!("{entered:.3e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{plates:.3e}"))),
                    ))
                    .remedy(Remedy::at_most(self.subject(&leaf), quantity(entered), quantity(plates), lc("Correct the section value or the plate dimensions.", "Querschnittswert oder Blechabmessungen korrigieren.")))
                    .build(),
            );
        }
    }

    /// 🕳️ An open row for entries of 0 the checks leave out without a trace.
    fn forgotten(&self, report: &mut CheckReport, key: &str, gaps: &[Gap], reason: LocalizedCopy) {
        if let Some(first) = gaps.first() {
            let check = self.check(key, &first.leaf).evidence_only(CheckStatus::UnverifiedBasis).explanation(reason);
            report.push(open(check, true, |leaf| self.subject(leaf), gaps).build());
        }
    }

    /// 🫙️ A member that carries permanent actions only stays open: the variable action may be forgotten.
    fn variable(&self, report: &mut CheckReport, present: bool) {
        if !present {
            let gap = Gap::new("actions", "variable actions of the member", "veränderliche Einwirkungen des Bauteils");
            self.forgotten(report, "variable", &[gap], lc("No variable action is entered; the member is checked for permanent actions only.", "Keine veränderliche Einwirkung eingegeben; das Bauteil wird nur für ständige Einwirkungen nachgewiesen."));
        }
    }

    /// 🌊️ Sheeting with only some of its dimensions: without the height it counts as a solid slab without stud reduction, without the rib width or the thickness its weight is missing.
    fn sheeting(&self, report: &mut CheckReport, sheeting: &semio_s_artifact_norm_en1994_model::ProfiledSheeting) {
        let gaps = partly_entered(&[
            ("sheeting.heightM", sheeting.height_m, "profile height h_p", "Profilhöhe h_p"),
            ("sheeting.ribWidthM", sheeting.rib_width_m, "rib width b_0", "Rippenbreite b_0"),
            ("sheeting.thicknessM", sheeting.thickness_m, "sheeting thickness t", "Blechdicke t"),
        ]);
        self.forgotten(report, "sheeting", &gaps, lc("The sheeting has only some of its dimensions, the others are 0. Without the height the slab counts as solid and the stud resistance is not reduced; without rib width or thickness a part of the own weight is missing. Enter all three, or 0 for all three for a solid slab.", "Vom Profilblech sind nur einige Abmessungen eingegeben, die übrigen sind 0. Ohne Höhe gilt die Platte als Vollplatte und die Dübeltragfähigkeit wird nicht abgemindert; ohne Rippenbreite oder Blechdicke fehlt ein Teil des Eigengewichts. Alle drei eingeben, oder bei einer Vollplatte alle drei auf 0 setzen."));
    }

    /// 🏛️ An encased I-section with only some of its dimensions, or without the axis distance of its bars.
    fn encased_section(&self, report: &mut CheckReport, col: &CompositeColumn) {
        if col.kind == semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled {
            return;
        }
        let gaps = partly_entered(&[
            ("sectionHeightM", col.section_height_m, "height of the encased I-section", "Höhe des einbetonierten I-Profils"),
            ("sectionWidthM", col.section_width_m, "flange width of the encased I-section", "Flanschbreite des einbetonierten I-Profils"),
            ("sectionTwM", col.section_tw_m, "web thickness of the encased I-section", "Stegdicke des einbetonierten I-Profils"),
            ("sectionTfM", col.section_tf_m, "flange thickness of the encased I-section", "Flanschdicke des einbetonierten I-Profils"),
        ]);
        self.forgotten(report, "encased-section", &gaps, lc("The encased I-section has only some of its dimensions, the others are 0. The checks then use the equivalent section and ignore the entered dimensions. Enter all four, or 0 for all four for the equivalent section.", "Vom einbetonierten I-Profil sind nur einige Abmessungen eingegeben, die übrigen sind 0. Die Nachweise verwenden dann den Ersatzquerschnitt und übergehen die eingegebenen Abmessungen. Alle vier eingeben, oder für den Ersatzquerschnitt alle vier auf 0 setzen."));
        if part_column::true_geometry(col).is_some() && col.reinforcement_as_m2 > 0.0 && col.rebar_cover_m.abs() <= ZERO_M {
            let gap = Gap::new("rebarCoverM", "axis distance of the longitudinal bars from the surface", "Achsabstand der Längsbewehrung von der Oberfläche");
            let assumed = cat::constants::COLUMN_REBAR_EDGE_M * 1e3;
            self.forgotten(report, "rebar-cover", &[gap], lc(format!("The axis distance of the longitudinal bars is 0; the moment resistance and the fire resistance assume {assumed:.0} mm, an own assumption."), format!("Der Achsabstand der Längsbewehrung ist 0; Momententragfähigkeit und Brandwiderstand setzen {assumed:.0} mm an, eine eigene Annahme.")));
        }
    }
}

fn varies(kind: ActionKind) -> bool {
    !matches!(kind, ActionKind::Permanent | ActionKind::Fatigue)
}

fn carries(a: &CharacteristicAction) -> bool {
    a.q_area_pa.abs() > 1e-12 || a.f_k_n.abs() > 1.0
}

fn loads(a: &CharacteristicAction) -> bool {
    a.stage != ActionStage::Construction && varies(a.kind) && carries(a)
}

pub fn beam_inputs(report: &mut CheckReport, doc: &En1994Snapshot, beam: &CompositeBeam) {
    let member = Member { annex: doc.annex, id: &beam.id, path: format!("beams[id={}]", beam.id), label: lc(format!("Composite beam {}", names::short(&beam.id)), format!("Verbundträger {}", names::short(&beam.id))) };
    member.beam_bounded(report, doc, beam);
    member.plate_values(report, &beam.steel);
    let resolved = SteelSection::resolve(&beam.steel);
    let thickest = if resolved.tf_m >= resolved.tw_m { "steel.tfM" } else { "steel.twM" };
    member.strength(report, thickest, SubjectRef::new(beam.id.clone(), "steelFYPa", member.label.clone()), resolved.thickest_plate_m(), doc.steel_f_y_pa);
    let hp = beam.sheeting.height_m;
    let concrete = beam.slab_thickness_m - hp;
    if beam.slab_thickness_m > 0.0 && concrete < MIN_CONCRETE_HEIGHT_M - 1e-9 {
        member.refuse_with(
            report,
            "dimension.slabThicknessM",
            "slabThicknessM",
            lc(format!("The slab leaves {:.0} mm of concrete above the sheeting, but the checks calculate with at least 40 mm.", concrete * 1e3), format!("Die Platte hat {:.0} mm Beton über dem Profilblech, die Nachweise rechnen aber mit mindestens 40 mm.", concrete * 1e3)),
            Remedy::at_least(member.subject("slabThicknessM"), length(beam.slab_thickness_m), length(hp + MIN_CONCRETE_HEIGHT_M), lc("Increase the slab thickness.", "Plattendicke erhöhen.")),
        );
    }
    member.reachable(report, &beam.actions, beam.span_m);
    if beam.span_m > 0.0 && beam.spacing_m > 0.0 {
        let steel = part_1_1::isection(&SteelSection::resolve(&beam.steel));
        let fill = (beam.sheeting.rib_width_m / cat::constants::RIB_PITCH_M).min(1.0);
        let sheeting = if hp > 1e-9 { beam.sheeting.a_p_m2_per_m() } else { 0.0 };
        let own = cat::constants::CONCRETE_DENSITY_N_M3 * (part_1_1::concrete_height_m(beam) + hp * fill) + cat::constants::STEEL_WEIGHT_N_M3 * (steel.area() / beam.spacing_m + sheeting);
        member.own_weight(report, ActionStage::Composite, &beam.actions, own, beam.span_m, beam.spacing_m, false);
        if beam.construction == ConstructionMethod::Unpropped {
            member.own_weight(report, ActionStage::Construction, &beam.actions, own, beam.span_m, beam.spacing_m, false);
        }
    }
    member.sheeting(report, &beam.sheeting);
    member.variable(report, beam.actions.iter().any(loads));
    let builds = |a: &CharacteristicAction| matches!(a.stage, ActionStage::Construction | ActionStage::Any) && varies(a.kind) && carries(a);
    if beam.construction == ConstructionMethod::Unpropped && !beam.actions.iter().any(builds) {
        let gap = Gap::new("actions", "variable actions of the construction stage", "veränderliche Einwirkungen im Bauzustand");
        member.forgotten(report, "variable-construction", &[gap], lc("The beam is built without props, but no variable action of the construction stage is entered; the steel section is checked for the own weight only.", "Der Träger wird ohne Hilfsstützen hergestellt, es ist aber keine veränderliche Einwirkung im Bauzustand eingegeben; das Stahlprofil wird nur für das Eigengewicht nachgewiesen."));
    }
}

pub fn slab_inputs(report: &mut CheckReport, doc: &En1994Snapshot, slab: &CompositeSlab) {
    let member = Member { annex: doc.annex, id: &slab.id, path: format!("slabs[id={}]", slab.id), label: lc(format!("Composite slab {}", names::short(&slab.id)), format!("Verbunddecke {}", names::short(&slab.id))) };
    let actions = slab.statics_actions();
    member.slab_bounded(report, slab);
    member.reachable(report, &actions, slab.span_m);
    if slab.span_m > 0.0 {
        let hp = slab.sheeting.height_m;
        let hc = (slab.concrete_thickness_m - hp).max(MIN_CONCRETE_HEIGHT_M);
        let own = cat::constants::CONCRETE_DENSITY_N_M3 * (hc + hp * part_slab::rib_fill_fraction(slab)) + cat::constants::STEEL_WEIGHT_N_M3 * slab.sheeting.a_p_m2_per_m();
        member.own_weight(report, ActionStage::Composite, &actions, own, slab.span_m, 1.0, true);
    }
    member.sheeting(report, &slab.sheeting);
    member.variable(report, actions.iter().any(loads));
}

pub fn column_inputs(report: &mut CheckReport, doc: &En1994Snapshot, col: &CompositeColumn) {
    let member = Member { annex: doc.annex, id: &col.id, path: format!("columns[id={}]", col.id), label: lc(format!("Column {}", names::short(&col.id)), format!("Stütze {}", names::short(&col.id))) };
    member.column_bounded(report, col);
    member.section_values(report, col);
    let thickest = part_column::true_geometry(col).map_or("wallThicknessM", |g| if g.tf >= g.tw { "sectionTfM" } else { "sectionTwM" });
    member.strength(report, thickest, member.subject("steelFYPa"), part_column::thickest_plate_m(col), col.steel_f_y_pa);
    member.encased_section(report, col);
    let carries = |a: &&ColumnAction| a.n_k_n.abs() > 0.0 || a.m_k_nm.abs() > 0.0;
    let counts = |a: &&ColumnAction| a.stage != ActionStage::Construction && a.kind != ActionKind::Fatigue;
    for a in col.actions.iter().filter(carries).filter(|a| !counts(a)) {
        let leaf = if a.kind == ActionKind::Fatigue { "kind" } else { "stage" };
        member.refuse(
            report,
            &format!("unused.{}", a.id),
            &format!("actions[id={}].{leaf}", a.id),
            lc(format!("Action {} carries N or M but is in no combination: columns are checked in the composite stage without fatigue.", a.id), format!("Einwirkung {} hat N oder M, steht aber in keiner Kombination: Stützen werden im Verbundzustand ohne Ermüdung nachgewiesen.", a.id)),
            lc("Assign the action to the composite stage with a permanent or variable kind, or verify the bare steel column separately and remove the action.", "Einwirkung dem Verbundzustand mit ständiger oder veränderlicher Art zuordnen oder die reine Stahlstütze gesondert nachweisen und die Einwirkung entfernen."),
        );
    }
    for a in col.actions.iter().filter(|a| !carries(a)) {
        let gaps = [
            Gap::new(format!("actions[id={}].nKN", a.id), "axial force of the action", "Normalkraft der Einwirkung"),
            Gap::new(format!("actions[id={}].mKNm", a.id), "moment of the action", "Moment der Einwirkung"),
        ];
        member.forgotten(report, &format!("action.{}", a.id), &gaps, lc(format!("Action {} has neither an axial force nor a moment and adds nothing to any combination.", a.id), format!("Einwirkung {} hat weder Normalkraft noch Moment und trägt zu keiner Kombination bei.", a.id)));
    }
    let effective = || col.actions.iter().filter(carries).filter(counts);
    if effective().next().is_none() {
        member.refuse(
            report,
            "actions",
            "actions",
            lc("The column has no axial force and no moment in the composite stage, so every resistance check would pass without a demand.", "Die Stütze hat im Verbundzustand weder Normalkraft noch Moment, daher wäre jeder Tragfähigkeitsnachweis ohne Beanspruchung erfüllt."),
            lc("Enter the characteristic axial forces and moments of the column.", "Charakteristische Normalkräfte und Momente der Stütze eingeben."),
        );
        return;
    }
    member.variable(report, effective().any(|a| varies(a.kind)));
}

/// 🧯️ The bound of the insulation thickness, reported with the fire rows of the beam it protects.
pub fn fire_inputs(report: &mut CheckReport, doc: &En1994Snapshot, beam: &CompositeBeam) {
    Member { annex: doc.annex, id: &beam.id, path: format!("beams[id={}]", beam.id), label: lc(format!("Composite beam {}", names::short(&beam.id)), format!("Verbundträger {}", names::short(&beam.id))) }.insulation_bounded(report, doc);
}

pub fn bridge_inputs(report: &mut CheckReport, doc: &En1994Snapshot, beam: &CompositeBeam) {
    if beam.n_cycles >= 1.0 {
        return;
    }
    let member = Member { annex: doc.annex, id: &beam.id, path: format!("beams[id={}]", beam.id), label: lc(format!("Composite beam {}", names::short(&beam.id)), format!("Verbundträger {}", names::short(&beam.id))) };
    member.refuse(
        report,
        "cycles",
        "nCycles",
        lc(format!("The bridge girder has {} stress cycles; the fatigue checks would pass for any stress range.", beam.n_cycles), format!("Der Brückenträger hat {} Lastwechsel; die Ermüdungsnachweise wären für jede Schwingbreite erfüllt.", semio_s_plugin_norm_compliance::german_number(beam.n_cycles))),
        lc("Enter the number of stress cycles of the design life.", "Anzahl der Lastwechsel der Nutzungsdauer eingeben."),
    );
}
