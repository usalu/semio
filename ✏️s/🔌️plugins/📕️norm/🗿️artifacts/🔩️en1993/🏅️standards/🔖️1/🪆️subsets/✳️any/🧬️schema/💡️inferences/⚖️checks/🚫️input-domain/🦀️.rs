//! 🚫️ Input domain of the EN 1993 rows: a zero or missing input never removes a check without a notice.
//! A block of fields counts as declared once one of its own fields is set; every field its check needs is then a finite positive number or the row fails and names the field, without a default. Blocks that are not declared and demands of zero are listed in one not applicable notice per row. See [EN 1993](https://eurocodes.jrc.ec.europa.eu/).

use super::forgotten_entries::push_forgotten_entries;
use super::input_bounds::push_input_bounds;
use super::model_range::push_model_range;
use super::{kind_allows_ltb, loc, member_kind, part_1_1, push_dangling_ref};
use semio_s_artifact_norm_en1993_model::{BuiltUpKind, En1993Snapshot, FabricationToleranceClass, JointKind, LatticeKind, PatchLoadType, SheetPileEnvironment, StiffnessClass};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport, CheckResult, CheckStatus, ClauseId, Remedy, SubjectRef};

/// 🏷️ One input of a row: its path leaf below the row, its value and its English and German label.
pub(super) type Input<'a> = (&'a str, f64, &'a str, &'a str);

/// 🏷️ The English and German name of the check a block of fields feeds.
pub(super) type Check<'a> = (&'a str, &'a str);

/// 🔢 The inputs that are not finite positive numbers.
pub fn non_positive<'a>(inputs: &[Input<'a>]) -> Vec<Input<'a>> {
    inputs.iter().copied().filter(|(_, value, _, _)| !(value.is_finite() && *value > 0.0)).collect()
}

pub(super) fn set(values: &[f64]) -> bool {
    values.iter().any(|value| *value != 0.0)
}

pub(super) fn flag(given: bool) -> f64 {
    f64::from(u8::from(given))
}

/// 📋️ The inputs of one row on their way into the report.
pub(super) struct Row<'r> {
    report: &'r mut CheckReport,
    annex: AnnexChoice,
    collection: &'static str,
    id: &'r str,
    part: &'static str,
    open: Vec<(String, String)>,
}

impl<'r> Row<'r> {
    pub(super) fn new(report: &'r mut CheckReport, annex: AnnexChoice, collection: &'static str, id: &'r str, part: &'static str) -> Self {
        Self { report, annex, collection, id, part, open: Vec::new() }
    }

    fn subject(&self, leaf: &str, en: &str, de: &str) -> SubjectRef {
        SubjectRef::new(self.id, format!("{}[id={}].{leaf}", self.collection, self.id), loc(en, de))
    }

    /// 🚫 Fails the row for every input that is not positive.
    pub(super) fn needs(&mut self, block: &str, check: Check<'_>, inputs: &[Input<'_>]) {
        self.incomplete(CheckStatus::Fail, false, block, check, inputs);
    }

    /// ❔ Leaves the basis of the row unverified for every input that is not positive: the effect is entered, but one check of it cannot be made.
    pub(super) fn unverified(&mut self, block: &str, check: Check<'_>, inputs: &[Input<'_>]) {
        self.incomplete(CheckStatus::UnverifiedBasis, false, block, check, inputs);
    }

    /// ❔ Leaves the row open for every input that is zero although zero may be meant.
    pub(super) fn confirm(&mut self, block: &str, check: Check<'_>, inputs: &[Input<'_>]) {
        self.incomplete(CheckStatus::UnverifiedBasis, true, block, check, inputs);
    }

    fn incomplete(&mut self, status: CheckStatus, may_be_meant: bool, block: &str, check: Check<'_>, inputs: &[Input<'_>]) {
        let missing = non_positive(inputs);
        let Some((leaf, _, en, de)) = missing.first().copied() else { return };
        let list = |german: bool| missing.iter().map(|(_, _, en, de)| if german { *de } else { *en }).collect::<Vec<_>>().join(", ");
        let mut builder = CheckResult::assess(format!("en1993.input.{}.{}.{block}", self.collection, self.id), self.part, ClauseId::new("EN 1993", "§1", "input"), self.subject(leaf, en, de), loc(&format!("Inputs complete: {}", check.0), &format!("Eingaben vollständig: {}", check.1)))
            .annex(self.annex)
            .explanation(if may_be_meant { loc(
                &format!("Zero is entered for: {}. It may be meant or forgotten, so this check is neither passed nor failed; a check that computes with it proves nothing here.", list(false)),
                &format!("Null ist eingegeben für: {}. Das kann gemeint oder vergessen sein, der Nachweis gilt daher weder als erfüllt noch als nicht erfüllt; eine Prüfung, die damit rechnet, beweist hier nichts.", list(true)),
            ) } else { loc(
                &format!("A valid value is needed for: {}; numbers must be above zero. Without it this check is missing or too favourable; no default is assumed.", list(false)),
                &format!("Ein gültiger Wert wird benötigt für: {}; Zahlen müssen über null liegen. Ohne ihn fehlt dieser Nachweis oder er ist zu günstig; es wird kein Ersatzwert angenommen.", list(true)),
            ) })
            .status(status);
        for (leaf, _, en, de) in &missing {
            builder = builder.remedy(Remedy::advisory(self.subject(leaf, en, de), loc(&format!("Enter a valid value for the {en}."), &format!("Gültigen Wert eingeben für: {de}."))));
        }
        self.report.push(builder.build());
    }

    /// 🧩 Needs the inputs once the block is declared, lists it as not checked otherwise.
    fn block(&mut self, declared: bool, block: &str, check: Check<'_>, inputs: &[Input<'_>]) {
        if declared { self.needs(block, check, inputs) } else { self.idle(check, inputs.iter().find(|input| input.1 == 0.0).or(inputs.first()).map_or(check, |input| (input.2, input.3))) }
    }

    fn idle(&mut self, check: Check<'_>, field: (&str, &str)) {
        self.open.push((format!("{} ({})", check.0, field.0), format!("{} ({})", check.1, field.1)));
    }

    /// ℹ️ Lists the checks of the row that no input asks for.
    fn close(self) {
        if self.open.is_empty() {
            return;
        }
        let join = |german: bool| self.open.iter().map(|(en, de)| if german { de.as_str() } else { en.as_str() }).collect::<Vec<_>>().join(", ");
        self.report.push(
            CheckResult::assess(format!("en1993.unchecked.{}.{}", self.collection, self.id), self.part, ClauseId::new("EN 1993", "§1", "input"), self.subject("id", "Row", "Zeile"), loc("Checks without an input", "Nachweise ohne Eingabe"))
                .annex(self.annex)
                .not_applicable(loc(
                    &format!("Not checked, because the entry in brackets is zero or empty: {}. Enter a value if the effect exists.", join(false)),
                    &format!("Nicht nachgewiesen, weil die Eingabe in Klammern null oder leer ist: {}. Einen Wert eingeben, wenn die Wirkung vorhanden ist.", join(true)),
                ))
                .build(),
        );
    }
}

/// 🚫️ Appends the input checks of every row of the document.
pub fn push_input_domain(report: &mut CheckReport, document: &En1993Snapshot) {
    push_references(report, document);
    push_base(report, document);
    push_members(report, document);
    push_joints(report, document);
    push_fatigue_and_fire(report, document);
    push_thin_walled(report, document);
    push_shells(report, document);
    push_structures(report, document);
    push_forgotten_entries(report, document);
    push_input_bounds(report, document);
    push_model_range(report, document);
}

fn push_references(report: &mut CheckReport, document: &En1993Snapshot) {
    let annex = document.annex;
    let ids = |rows: Vec<&String>| rows.into_iter().cloned().collect::<Vec<String>>();
    let joints = ids(document.joints.iter().map(|r| &r.id).collect());
    let members = ids(document.members.iter().map(|r| &r.id).collect());
    let cold = ids(document.cold_formed_members.iter().map(|r| &r.id).collect());
    let materials = ids(document.materials.iter().map(|r| &r.id).collect());
    let details = ids(document.fatigue_details.iter().map(|r| &r.id).collect());
    let cases = ids(document.load_cases.iter().map(|r| &r.id).collect());
    let sections = ids(document.sections.iter().map(|r| &r.id).collect());
    let mut check = |collection: &str, id: &str, leaf: &str, en: &str, de: &str, current: &str, options: &[String]| {
        if !options.iter().any(|option| option == current) {
            push_dangling_ref(report, annex, format!("en1993.integrity.{collection}.{id}.{leaf}"), format!("{collection}[id={id}].{leaf}"), id, en, de, current, options.to_vec());
        }
    };
    for r in &document.joint_plates {
        check("jointPlates", &r.id, "jointId", "Joint of the joint plate", "Anschluss des Anschlussblechs", &r.joint_id, &joints);
    }
    for r in &document.foundation_blocks {
        check("foundationBlocks", &r.id, "jointId", "Joint of the foundation block", "Anschluss des Fundamentblocks", &r.joint_id, &joints);
    }
    for r in &document.fatigue_stresses {
        check("fatigueStresses", &r.id, "detailId", "Fatigue detail of the stress range", "Kerbfalldetail der Spannungsschwingbreite", &r.detail_id, &details);
        check("fatigueStresses", &r.id, "maxCaseId", "Load case of the maximum of the stress range", "Lastfall des Maximums der Spannungsschwingbreite", &r.max_case_id, &cases);
        check("fatigueStresses", &r.id, "minCaseId", "Load case of the minimum of the stress range", "Lastfall des Minimums der Spannungsschwingbreite", &r.min_case_id, &cases);
    }
    for r in &document.forming_gains {
        check("formingGains", &r.id, "memberId", "Member of the forming gain", "Bauteil der Kaltverfestigung", &r.member_id, &cold);
    }
    for r in &document.buckling_lengths {
        check("bucklingLengths", &r.id, "memberId", "Member of the buckling length", "Bauteil der Knicklänge", &r.member_id, &members);
    }
    for r in &document.parametric_sections {
        check("parametricSections", &r.id, "sectionId", "Section of the parametric section", "Querschnitt des parametrischen Querschnitts", &r.section_id, &sections);
    }
    for r in &document.material_ductility {
        check("materialDuctility", &r.id, "materialId", "Material of the ductility certificate", "Werkstoff des Duktilitätsnachweises", &r.material_id, &materials);
    }
    for r in document.members.iter().filter(|r| !r.web_material_id.is_empty()) {
        check("members", &r.id, "webMaterialId", "Web material of the member", "Stegwerkstoff des Bauteils", &r.web_material_id, &materials);
    }
}

fn push_base(report: &mut CheckReport, document: &En1993Snapshot) {
    for m in &document.materials {
        Row::new(report, document.annex, "materials", &m.id, "DIN EN 1993-1-1").needs("strength", ("material strength and stiffness", "Festigkeit und Steifigkeit des Werkstoffs"), &[
            ("fy", m.fy, "yield strength f_y", "Streckgrenze f_y"),
            ("fu", m.fu, "tensile strength f_u", "Zugfestigkeit f_u"),
            ("eModulus", m.e_modulus, "modulus of elasticity E", "Elastizitätsmodul E"),
            ("gModulus", m.g_modulus, "shear modulus G", "Schubmodul G"),
        ]);
    }
    for s in &document.sections {
        Row::new(report, document.annex, "sections", &s.id, "DIN EN 1993-1-1").needs("properties", ("section properties", "Querschnittswerte"), &[
            ("h", s.h, "section height h", "Querschnittshöhe h"),
            ("b", s.b, "section width b", "Querschnittsbreite b"),
            ("tw", s.tw, "web thickness t_w", "Stegdicke t_w"),
            ("tf", s.tf, "flange thickness t_f", "Flanschdicke t_f"),
            ("area", s.area, "area A", "Fläche A"),
            ("iy", s.iy, "second moment of area I_y", "Flächenmoment I_y"),
            ("iz", s.iz, "second moment of area I_z", "Flächenmoment I_z"),
            ("it", s.it, "torsion constant I_t", "Torsionsflächenmoment I_t"),
            ("wElY", s.w_el_y, "elastic modulus W_el,y", "elastisches Widerstandsmoment W_el,y"),
            ("wElZ", s.w_el_z, "elastic modulus W_el,z", "elastisches Widerstandsmoment W_el,z"),
            ("wPlY", s.w_pl_y, "plastic modulus W_pl,y", "plastisches Widerstandsmoment W_pl,y"),
            ("wPlZ", s.w_pl_z, "plastic modulus W_pl,z", "plastisches Widerstandsmoment W_pl,z"),
        ]);
    }
    for d in &document.material_ductility {
        Row::new(report, document.annex, "materialDuctility", &d.id, "DIN EN 1993-1-1").needs("certificate", ("ductility certificate", "Duktilitätsnachweis"), &[
            ("elongation", d.elongation, "elongation at failure", "Bruchdehnung"),
            ("ultimateStrain", d.ultimate_strain, "ultimate strain ε_u", "Gleichmaßdehnung ε_u"),
        ]);
    }
}

fn push_members(report: &mut CheckReport, document: &En1993Snapshot) {
    let annex = document.annex;
    for m in &document.members {
        let mut row = Row::new(report, annex, "members", &m.id, "DIN EN 1993-1-1");
        row.needs("lengths", ("flexural buckling and deflection", "Biegeknicken und Verformung"), &[
            ("length", m.length, "member length", "Bauteillänge"),
            ("bucklingLengthY", m.buckling_length_y, "buckling length L_cr,y", "Knicklänge L_cr,y"),
            ("bucklingLengthZ", m.buckling_length_z, "buckling length L_cr,z", "Knicklänge L_cr,z"),
            ("deflectionLimitRatio", m.deflection_limit_ratio, "deflection limit ratio L/n", "Verformungsgrenze L/n"),
        ]);
        let angle = document.sections.iter().find(|s| s.id == m.section_id).is_some_and(part_1_1::ltb_not_applicable);
        let bent = document.member_actions.iter().any(|a| a.member_id == m.id && a.action.my != 0.0);
        if (kind_allows_ltb(&member_kind(m.member_type.as_str())) || bent) && !angle {
            row.needs("ltb", ("lateral-torsional buckling", "Biegedrillknicken"), &[("ltbLength", m.ltb_length.max(m.ltb_restraint_spacing), "lateral-torsional buckling length", "Biegedrillknicklänge")]);
        }
    }
    for r in &document.restraints {
        let mut row = Row::new(report, annex, "restraints", &r.id, "DIN EN 1993-1-1");
        row.block(r.design_moment != 0.0 || r.general_method == 1, "moment", ("lateral-torsional buckling with restraints", "Biegedrillknicken mit Halterungen"), &[("designMoment", r.design_moment, "design moment M_Ed", "Bemessungsmoment M_Ed")]);
        row.block(r.hinge_to_restraint != 0.0, "hinge", ("stable length at the plastic hinge", "stabile Länge am Fließgelenk"), &[("hingeToRestraint", r.hinge_to_restraint, "distance from the hinge to the restraint", "Abstand vom Fließgelenk zur Halterung")]);
        row.close();
    }
    for r in &document.built_up_members {
        let mut row = Row::new(report, annex, "builtUpMembers", &r.id, "DIN EN 1993-1-1");
        let chord = [
            ("chordArea", r.chord_area, "chord area", "Gurtfläche"),
            ("chordInertia", r.chord_inertia, "second moment of area of the chord", "Flächenmoment des Gurts"),
            ("chordDistance", r.chord_distance, "chord distance h_0", "Gurtabstand h_0"),
            ("panelSpacing", r.panel_spacing, "panel spacing a", "Feldlänge a"),
        ];
        let web: Vec<Input<'_>> = match r.kind {
            BuiltUpKind::Laced => vec![("diagonalArea", r.diagonal_area, "diagonal area", "Diagonalenfläche"), ("diagonalLength", r.diagonal_length, "diagonal length", "Diagonalenlänge")],
            BuiltUpKind::Battened => vec![("battenInertia", r.batten_inertia, "second moment of area of the battens", "Flächenmoment der Bindebleche")],
            BuiltUpKind::Closely => Vec::new(),
        };
        row.block(r.design_axial > 0.0, "chord", ("chord force of the built-up member in compression", "Gurtkraft des mehrteiligen Druckstabs"), &[&[("designAxial", r.design_axial, "design axial force N_Ed", "Bemessungsnormalkraft N_Ed")][..], &chord[..], &web[..]].concat());
        if r.kind == BuiltUpKind::Closely {
            if r.batten_inertia == 0.0 {
                row.idle(("shear flexibility of the connections", "Schubnachgiebigkeit der Verbindungen"), ("second moment of area of the battens", "Flächenmoment der Bindebleche"));
            }
            row.needs("closely", ("spacing of closely spaced chords", "Abstand der Verbindungen bei geringem Gurtabstand"), &[
                ("minRadius", r.min_radius, "minimum radius of gyration", "kleinster Trägheitsradius"),
                ("chainSpacing", r.chain_spacing, "spacing of the connections", "Abstand der Verbindungen"),
            ]);
        }
        row.close();
    }
}

fn push_joints(report: &mut CheckReport, document: &En1993Snapshot) {
    let annex = document.annex;
    for j in &document.joints {
        let mut row = Row::new(report, annex, "joints", &j.id, "DIN EN 1993-1-8");
        if j.actions.is_empty() {
            row.idle(("shear and tension on the joint", "Querkraft und Zug am Anschluss"), ("actions of the joint", "Einwirkungen des Anschlusses"));
        }
        if j.kind != JointKind::Welded {
            row.needs("bolts", ("bolts in shear, bearing and tension", "Schrauben auf Abscheren, Lochleibung und Zug"), &[
                ("boltDiameter", j.bolt_diameter, "bolt diameter d", "Schraubendurchmesser d"),
                ("boltRows", f64::from(j.bolt_rows), "number of bolt rows", "Anzahl der Schraubenreihen"),
                ("boltsPerRow", f64::from(j.bolts_per_row), "number of bolts per row", "Anzahl der Schrauben je Reihe"),
                ("shearPlanes", f64::from(j.shear_planes), "number of shear planes", "Anzahl der Scherfugen"),
                ("endDistance", j.end_distance, "end distance e_1", "Randabstand e_1"),
                ("edgeDistance", j.edge_distance, "edge distance e_2", "Randabstand e_2"),
                ("plateThickness", j.plate_thickness, "plate thickness", "Blechdicke"),
                ("plateFu", j.plate_fu, "tensile strength of the plate", "Zugfestigkeit des Blechs"),
            ]);
            if j.bolt_rows > 1 {
                row.needs("pitch", ("bolt spacing p_1", "Lochabstand p_1"), &[("pitch", j.pitch, "pitch p_1", "Lochabstand p_1")]);
            }
            if j.bolts_per_row > 1 {
                row.needs("gauge", ("bolt spacing p_2", "Lochabstand p_2"), &[("gauge", j.gauge, "gauge p_2", "Lochabstand p_2")]);
            }
        } else {
            row.needs("weld", ("weld resistance", "Tragfähigkeit der Schweißnaht"), &[
                ("weldThroat", j.weld_throat, "weld throat a", "Nahtdicke a"),
                ("weldLength", j.weld_length, "weld length", "Nahtlänge"),
                ("weldFu", j.weld_fu, "tensile strength of the welded part", "Zugfestigkeit des geschweißten Teils"),
            ]);
        }
        if j.kind == JointKind::EndPlate {
            row.needs("components", ("components of the end plate joint", "Komponenten des Stirnplattenanschlusses"), &[
                ("columnFlangeThickness", j.column_flange_thickness, "column flange thickness", "Stützenflanschdicke"),
                ("columnWebThickness", j.column_web_thickness, "column web thickness", "Stützenstegdicke"),
                ("columnFy", j.column_fy, "yield strength of the column", "Streckgrenze der Stütze"),
                ("plateFy", j.plate_fy, "yield strength of the plate", "Streckgrenze des Blechs"),
                ("compressionLever", j.compression_lever, "lever arm of the compression centre", "Hebelarm des Druckpunkts"),
                ("boltToWeb", j.bolt_to_web, "distance from the bolt to the web", "Abstand der Schraube vom Steg"),
                ("boltStressArea", j.bolt_stress_area, "tensile stress area of the bolt", "Spannungsquerschnitt der Schraube"),
            ]);
            row.block(j.beam_web_thickness != 0.0 || j.beam_web_fy != 0.0, "beamWeb", ("beam web in tension", "Trägersteg auf Zug"), &[("beamWebThickness", j.beam_web_thickness, "beam web thickness", "Trägerstegdicke"), ("beamWebFy", j.beam_web_fy, "yield strength of the beam web", "Streckgrenze des Trägerstegs")]);
            row.block(j.moment_demand != 0.0, "moment", ("moment resistance of the joint", "Momententragfähigkeit des Anschlusses"), &[("momentDemand", j.moment_demand.abs(), "design moment M_j,Ed", "Bemessungsmoment M_j,Ed")]);
            row.block(j.assumed_class != StiffnessClass::Unset, "stiffness", ("assumed stiffness class", "angenommene Steifigkeitsklasse"), &[("beamInertia", j.beam_inertia, "second moment of area of the beam", "Flächenmoment des Trägers"), ("beamSpan", j.beam_span, "beam span", "Trägerspannweite")]);
        }
        if j.kind == JointKind::BasePlate {
            row.needs("base", ("base plate on concrete", "Fußplatte auf Beton"), &[
                ("basePlateLength", j.base_plate_length, "base plate length", "Fußplattenlänge"),
                ("plateWidth", j.plate_width, "base plate width", "Fußplattenbreite"),
                ("plateFy", j.plate_fy, "yield strength of the plate", "Streckgrenze des Blechs"),
                ("concreteFcd", j.concrete_fcd, "design strength of the concrete f_cd", "Bemessungsfestigkeit des Betons f_cd"),
                ("concreteAreaA0", j.concrete_area_a0, "loaded concrete area A_c0", "belastete Betonfläche A_c0"),
                ("concreteAreaA1", j.concrete_area_a1, "distribution area A_c1", "Verteilungsfläche A_c1"),
            ]);
        }
        row.close();
    }
    for r in &document.joint_rows {
        let mut row = Row::new(report, annex, "jointRows", &r.id, "DIN EN 1993-1-8");
        let end_plate = document.joints.iter().find(|j| j.id == r.joint_id).is_none_or(|j| j.kind == JointKind::EndPlate);
        if !end_plate {
            row.unverified("joint", ("tension resistance of the bolt row", "Zugtragfähigkeit der Schraubenreihe"), &[("jointId", 0.0, "end plate joint that owns the row", "Stirnplattenanschluss, zu dem die Reihe gehört")]);
            continue;
        }
        row.needs("components", ("tension resistance of the bolt row", "Zugtragfähigkeit der Schraubenreihe"), &[
            ("lever", r.lever, "lever arm of the row", "Hebelarm der Reihe"),
            ("boltToWeb", r.bolt_to_web, "distance from the bolt to the web", "Abstand der Schraube vom Steg"),
            ("edgeDistance", r.edge_distance, "edge distance", "Randabstand"),
            ("bolts", f64::from(r.bolts), "number of bolts", "Anzahl der Schrauben"),
            ("boltStressArea", r.bolt_stress_area, "tensile stress area of the bolt", "Spannungsquerschnitt der Schraube"),
        ]);
    }
    for p in &document.joint_plates {
        let mut row = Row::new(report, annex, "jointPlates", &p.id, "DIN EN 1993-1-8");
        row.needs("bolts", ("bolt group and block tearing of the plate", "Schraubengruppe und Blockversagen des Blechs"), &[
            ("plateThickness", p.plate_thickness, "plate thickness", "Blechdicke"),
            ("plateFy", p.plate_fy, "yield strength of the plate", "Streckgrenze des Blechs"),
            ("plateFu", p.plate_fu, "tensile strength of the plate", "Zugfestigkeit des Blechs"),
            ("boltDiameter", p.bolt_diameter, "bolt diameter d", "Schraubendurchmesser d"),
            ("holeDiameter", p.hole_diameter, "hole diameter d_0", "Lochdurchmesser d_0"),
            ("boltRows", f64::from(p.bolt_rows), "number of bolt rows", "Anzahl der Schraubenreihen"),
            ("boltsPerRow", f64::from(p.bolts_per_row), "number of bolts per row", "Anzahl der Schrauben je Reihe"),
            ("endDistance", p.end_distance, "end distance e_1", "Randabstand e_1"),
            ("edgeDistance", p.edge_distance, "edge distance e_2", "Randabstand e_2"),
        ]);
        if p.bolt_rows > 1 {
            row.needs("pitch", ("bolt spacing p_1", "Lochabstand p_1"), &[("pitch", p.pitch, "pitch p_1", "Lochabstand p_1")]);
        }
        if p.bolts_per_row > 1 {
            row.needs("gauge", ("bolt spacing p_2", "Lochabstand p_2"), &[("gauge", p.gauge, "gauge p_2", "Lochabstand p_2")]);
        }
        if p.role == "finPlate" {
            row.needs("weld", ("weld of the fin plate", "Schweißnaht des Fahnenblechs"), &[
                ("weldThroat", p.weld_throat, "weld throat a", "Nahtdicke a"),
                ("weldFu", p.weld_fu, "tensile strength of the welded part", "Zugfestigkeit des geschweißten Teils"),
                ("weldBetaW", p.weld_beta_w, "correlation factor β_w", "Korrelationsbeiwert β_w"),
                ("plateHeight", p.plate_height, "plate height", "Blechhöhe"),
            ]);
        }
        if p.role == "flangeCover" {
            row.needs("net", ("net section of the cover plate", "Nettoquerschnitt der Lasche"), &[("plateWidth", p.plate_width, "plate width", "Blechbreite")]);
        }
    }
    for b in &document.foundation_blocks {
        let mut row = Row::new(report, annex, "foundationBlocks", &b.id, "DIN EN 1993-1-8");
        row.needs("bearing", ("grout and concrete bearing", "Vergussmörtel und Betonpressung"), &[
            ("blockLength", b.block_length, "block length", "Blocklänge"),
            ("blockWidth", b.block_width, "block width", "Blockbreite"),
            ("concreteFck", b.concrete_fck, "concrete strength f_ck", "Betonfestigkeit f_ck"),
            ("groutFck", b.grout_fck, "grout strength", "Festigkeit des Vergussmörtels"),
        ]);
        let Some(j) = document.joints.iter().find(|j| j.id == b.joint_id) else { continue };
        let loaded = j.base_moment != 0.0 || j.base_normal_force > 0.0 || !j.actions.is_empty();
        row.block(loaded, "anchors", ("anchors in tension and shear", "Anker auf Zug und Abscheren"), &[
            ("jointId", flag(loaded), "joint with a base moment, base tension or actions", "Anschluss mit Fußmoment, Fußzug oder Einwirkungen"),
            ("anchorCount", f64::from(b.anchor_count), "number of anchors", "Anzahl der Anker"),
            ("anchorStressArea", b.anchor_stress_area, "tensile stress area of the anchor", "Spannungsquerschnitt des Ankers"),
            ("anchorEmbedment", b.anchor_embedment, "embedment depth", "Einbindetiefe"),
        ]);
        row.close();
        Row::new(report, annex, "joints", &j.id, "DIN EN 1993-1-8").needs(&format!("foundation.{}", b.id), ("base plate on the foundation block", "Fußplatte auf dem Fundamentblock"), &[
            ("basePlateLength", j.base_plate_length, "base plate length", "Fußplattenlänge"),
            ("plateWidth", j.plate_width, "base plate width", "Fußplattenbreite"),
            ("plateThickness", j.plate_thickness, "plate thickness", "Blechdicke"),
            ("plateFy", j.plate_fy, "yield strength of the plate", "Streckgrenze des Blechs"),
        ]);
    }
    for g in &document.weld_groups {
        let mut row = Row::new(report, annex, "weldGroups", &g.id, "DIN EN 1993-1-8");
        row.block(g.shear_force != 0.0, "resistance", ("weld group under shear and torsion", "Schweißnahtgruppe unter Querkraft und Torsion"), &[
            ("shearForce", g.shear_force.abs(), "shear force F_Ed", "Querkraft F_Ed"),
            ("throat", g.throat, "weld throat a", "Nahtdicke a"),
            ("depth", g.depth, "depth of the weld group", "Höhe der Nahtgruppe"),
            ("steelFu", g.steel_fu, "tensile strength f_u", "Zugfestigkeit f_u"),
            ("betaW", g.beta_w, "correlation factor β_w", "Korrelationsbeiwert β_w"),
        ]);
        row.close();
    }
    for f in &document.fastened_joints {
        let mut row = Row::new(report, annex, "fastenedJoints", &f.id, "DIN EN 1993-1-3");
        row.needs("resistance", ("resistance of the fasteners", "Tragfähigkeit der Verbindungsmittel"), &[
            ("diameter", f.diameter, "fastener diameter", "Durchmesser des Verbindungsmittels"),
            ("count", f64::from(f.count), "number of fasteners", "Anzahl der Verbindungsmittel"),
            ("headThickness", f.head_thickness, "sheet thickness at the head", "Blechdicke am Kopf"),
            ("baseThickness", f.base_thickness, "thickness of the base sheet", "Dicke des Grundblechs"),
            ("headStrength", f.head_strength, "strength of the sheet at the head", "Festigkeit des Blechs am Kopf"),
            ("baseStrength", f.base_strength, "strength of the base sheet", "Festigkeit des Grundblechs"),
        ]);
        row.block(f.shear_force != 0.0, "shear", ("fasteners in shear and net section", "Verbindungsmittel auf Abscheren und Nettoquerschnitt"), &[("shearForce", f.shear_force.abs(), "shear force", "Querkraft"), ("sheetWidth", f.sheet_width, "sheet width", "Blechbreite"), ("perRow", f64::from(f.per_row), "number of fasteners across the sheet", "Anzahl der Verbindungsmittel im Schnitt")]);
        if f.shear_force != 0.0 && f.shear_resistance == 0.0 {
            row.unverified("fastener", ("shear resistance of the fastener itself; only bearing of the sheets is checked", "Abschertragfähigkeit des Verbindungsmittels selbst; nur die Lochleibung der Bleche ist nachgewiesen"), &[("shearResistance", f.shear_resistance, "shear resistance F_v,Rd of the fastener", "Abschertragfähigkeit F_v,Rd des Verbindungsmittels")]);
        }
        if f.tension_force == 0.0 {
            row.idle(("fasteners in tension", "Verbindungsmittel auf Zug"), ("tension force", "Zugkraft"));
        }
        row.close();
    }
    for j in &document.hollow_joints {
        Row::new(report, annex, "hollowJoints", &j.id, "DIN EN 1993-1-8").needs("gap", ("hollow section joint", "Hohlprofilknoten"), &[
            ("chordWidth", j.chord_width, "chord width", "Gurtbreite"),
            ("chordHeight", j.chord_height, "chord height", "Gurthöhe"),
            ("chordThickness", j.chord_thickness, "chord thickness", "Gurtwanddicke"),
            ("chordFy", j.chord_fy, "yield strength of the chord", "Streckgrenze des Gurts"),
            ("brace1Width", j.brace1_width, "width of brace 1", "Breite der Strebe 1"),
            ("brace1Height", j.brace1_height, "height of brace 1", "Höhe der Strebe 1"),
            ("brace1Thickness", j.brace1_thickness, "thickness of brace 1", "Wanddicke der Strebe 1"),
            ("brace1Angle", j.brace1_angle, "angle of brace 1", "Winkel der Strebe 1"),
            ("brace2Width", j.brace2_width, "width of brace 2", "Breite der Strebe 2"),
            ("brace2Height", j.brace2_height, "height of brace 2", "Höhe der Strebe 2"),
            ("brace2Thickness", j.brace2_thickness, "thickness of brace 2", "Wanddicke der Strebe 2"),
            ("brace2Angle", j.brace2_angle, "angle of brace 2", "Winkel der Strebe 2"),
            ("braceFy", j.brace_fy, "yield strength of the braces", "Streckgrenze der Streben"),
        ]);
    }
}

fn push_fatigue_and_fire(report: &mut CheckReport, document: &En1993Snapshot) {
    let annex = document.annex;
    for d in &document.fatigue_details {
        let tokens = d.stress_history.split_whitespace().count();
        let points = d.stress_history.split_whitespace().filter(|v| v.parse::<f64>().is_ok_and(f64::is_finite)).count();
        let bands = !d.spectrum.is_empty() && d.spectrum.iter().all(|b| b.delta_sigma >= 0.0 && b.cycles >= 0.0) && d.spectrum.iter().any(|b| b.delta_sigma * b.cycles > 0.0);
        let mut row = Row::new(report, annex, "fatigueDetails", &d.id, "DIN EN 1993-1-9");
        let ranged = document.fatigue_stresses.iter().any(|s| s.detail_id == d.id);
        if tokens > 0 {
            row.needs("history", ("damage from the stress history", "Schädigung aus der Spannungsgeschichte"), &[("stressHistory", flag(points == tokens && points >= 2), "stress history of at least two numbers", "Spannungsgeschichte aus mindestens zwei Zahlen")]);
        }
        if tokens == 0 || !d.spectrum.is_empty() {
            row.block(!ranged || !d.spectrum.is_empty(), "spectrum", ("damage from the stress spectrum", "Schädigung aus dem Spannungskollektiv"), &[("spectrum", flag(bands), "stress spectrum with ranges and cycles", "Spannungskollektiv mit Schwingbreiten und Lastspielen")]);
        }
        row.close();
    }
    for s in &document.fatigue_stresses {
        let mut row = Row::new(report, annex, "fatigueStresses", &s.id, "DIN EN 1993-1-9");
        row.needs("cycles", ("fatigue damage of the stress range", "Ermüdungsschädigung der Schwingbreite"), &[("cycles", s.cycles, "number of cycles", "Lastspielzahl")]);
        if let Some(detail) = document.fatigue_details.iter().find(|d| d.id == s.detail_id) {
            let acts = |case: &str| flag(document.member_actions.iter().any(|a| a.member_id == detail.member_id && a.load_case_id == case));
            row.needs("actions", ("stress range of the two load cases", "Schwingbreite der beiden Lastfälle"), &[
                ("maxCaseId", acts(&s.max_case_id), "upper load case with an action on the member", "oberer Lastfall mit einer Einwirkung auf das Bauteil"),
                ("minCaseId", acts(&s.min_case_id), "lower load case with an action on the member", "unterer Lastfall mit einer Einwirkung auf das Bauteil"),
            ]);
        }
        row.unverified("factors", ("size effect and stress concentration of the detail", "Größeneinfluss und Spannungskonzentration am Kerbdetail"), &[("thickness", s.thickness, "plate thickness at the detail", "Blechdicke am Kerbdetail"), ("concentration", s.concentration, "stress concentration factor", "Spannungskonzentrationsfaktor")]);
    }
    for f in &document.fire_exposures {
        Row::new(report, annex, "fireExposures", &f.id, "DIN EN 1993-1-2").needs("exposure", ("fire resistance", "Feuerwiderstand"), &[
            ("sectionFactor", f.section_factor, "section factor A_m/V", "Profilfaktor A_m/V"),
            ("mu0", f.mu0, "degree of utilisation μ_0", "Ausnutzungsgrad μ_0"),
        ]);
    }
}

fn push_thin_walled(report: &mut CheckReport, document: &En1993Snapshot) {
    let annex = document.annex;
    for c in &document.cold_formed_members {
        let mut row = Row::new(report, annex, "coldFormedMembers", &c.id, "DIN EN 1993-1-3");
        let web = ("webHeight", c.web_height, "web height h_w", "Steghöhe h_w");
        let flange = ("flangeWidth", c.flange_width, "flange width", "Flanschbreite");
        let resistance = ("momentResistance", c.moment_resistance, "moment resistance M_c,Rd", "Momententragfähigkeit M_c,Rd");
        row.needs("section", ("effective section", "wirksamer Querschnitt"), &[
            ("bBar", c.b_bar, "plate width b", "Plattenbreite b"),
            ("thickness", c.thickness, "sheet thickness t", "Blechdicke t"),
            ("kSigma", c.k_sigma, "buckling factor k_σ", "Beulwert k_σ"),
            ("fy", c.fy, "yield strength f_y", "Streckgrenze f_y"),
            ("grossResistance", c.gross_resistance, "resistance of the gross section", "Tragfähigkeit des Bruttoquerschnitts"),
        ]);
        row.block(c.lip_length != 0.0 && c.flange_stress != 0.0, "lip", ("distortional buckling of the lipped flange", "Forminstabilität des Flanschs mit Lippe"), &[("flangeStress", c.flange_stress, "flange stress", "Flanschspannung"), ("lipLength", c.lip_length, "lip length", "Lippenlänge"), flange]);
        row.block(c.shear_force != 0.0, "shear", ("shear buckling of the web", "Schubbeulen des Stegs"), &[("shearForce", c.shear_force, "shear force as a magnitude", "Querkraft als Betrag"), web]);
        row.block(c.support_reaction != 0.0, "support", ("local transverse force at the support", "örtliche Querkraft am Auflager"), &[("supportReaction", c.support_reaction, "support reaction as a magnitude", "Auflagerkraft als Betrag"), ("supportLength", c.support_length, "bearing length", "Auflagerlänge"), web]);
        row.block(c.bending_moment != 0.0, "bending", ("bending with axial force or support reaction", "Biegung mit Normalkraft oder Auflagerkraft"), &[("bendingMoment", c.bending_moment, "bending moment as a magnitude", "Biegemoment als Betrag"), resistance]);
        row.block(set(&[c.sheeting_stiffness, c.required_restraint_stiffness]), "sheeting", ("restraint by the sheeting", "Halterung durch die Profilbleche"), &[("sheetingStiffness", c.sheeting_stiffness, "stiffness of the sheeting", "Steifigkeit der Profilbleche"), ("requiredRestraintStiffness", c.required_restraint_stiffness, "required restraint stiffness", "erforderliche Halterungssteifigkeit"), web]);
        row.block(set(&[c.purlin_span, c.purlin_load]), "purlin", ("free flange of the purlin", "freier Flansch der Pfette"), &[("purlinLoad", c.purlin_load, "purlin load as a magnitude", "Pfettenlast als Betrag"), ("purlinSpan", c.purlin_span, "purlin span", "Pfettenspannweite"), web, flange, resistance]);
        row.close();
    }
    for g in &document.forming_gains {
        let mut row = Row::new(report, annex, "formingGains", &g.id, "DIN EN 1993-1-3");
        let Some(m) = document.cold_formed_members.iter().find(|m| m.id == g.member_id) else { continue };
        row.needs("average", ("average yield strength", "mittlere Streckgrenze"), &[("grossArea", g.gross_area, "gross area A_g", "Bruttofläche A_g"), ("ultimateStrength", g.ultimate_strength - m.fy, "tensile strength f_u above the yield strength of the member", "Zugfestigkeit f_u über der Streckgrenze des Bauteils")]);
    }
    for p in &document.parametric_sections {
        Row::new(report, annex, "parametricSections", &p.id, "DIN EN 1993-1-1").needs("shape", ("section values from the shape", "Querschnittswerte aus der Form"), &[
            ("height", p.height, "height", "Höhe"),
            ("webThickness", p.web_thickness, "web thickness", "Stegdicke"),
            ("tolerance", p.tolerance, "permitted deviation", "zulässige Abweichung"),
        ]);
    }
    for p in &document.plated_panels {
        let mut row = Row::new(report, annex, "platedPanels", &p.id, "DIN EN 1993-1-5");
        let area = ("stiffenerArea", p.stiffener_area, "stiffener area", "Steifenfläche");
        let inertia = ("stiffenerInertia", p.stiffener_inertia, "second moment of area of the stiffener", "Flächenmoment der Steife");
        let compressed = p.compression_stress > 0.0;
        row.needs("panel", ("plate buckling", "Plattenbeulen"), &[
            ("a", p.a, "panel length a", "Feldlänge a"),
            ("b", p.b, "panel width b", "Feldbreite b"),
            ("thickness", p.thickness, "plate thickness t", "Blechdicke t"),
            ("fy", p.fy, "yield strength f_y", "Streckgrenze f_y"),
            ("kSigma", p.k_sigma, "buckling factor k_σ", "Beulwert k_σ"),
        ]);
        if !compressed {
            row.idle(("plate under compression stress", "Blech unter Druckspannung"), ("compression stress of the plate", "Druckspannung des Blechs"));
        }
        if compressed {
            row.block(set(&[p.stiffener_area, p.stiffener_inertia]), "stiffener", ("stiffened plate", "ausgesteiftes Blech"), &[area, inertia]);
            row.block(p.stiffener_spacing != 0.0, "stiffeners", ("several longitudinal stiffeners", "mehrere Längssteifen"), &[("stiffenerSpacing", p.stiffener_spacing, "stiffener spacing", "Steifenabstand"), area, inertia]);
            row.block(set(&[p.half_width, p.equivalent_span]), "shearLag", ("shear lag", "Schubverzerrung"), &[("halfWidth", p.half_width, "flange width b_0", "Gurtbreite b_0"), ("equivalentSpan", p.equivalent_span, "equivalent span L_e", "wirksame Länge L_e")]);
        }
        row.block(p.patch_force != 0.0, "patch", ("transverse force on the web", "Querlast am Steg"), &[("patchForce", p.patch_force, "transverse force as a magnitude", "Querlast als Betrag"), ("patchType", flag(p.patch_type != PatchLoadType::Unset), "type of load introduction", "Art der Lasteinleitung"), ("flangeThickness", p.flange_thickness, "flange thickness", "Flanschdicke")]);
        row.block(p.patch_moment != 0.0, "patchMoment", ("transverse force with bending", "Querlast mit Biegung"), &[("patchMoment", p.patch_moment.abs(), "moment with the transverse force", "Moment bei der Querlast"), ("patchMomentResistance", p.patch_moment_resistance, "moment resistance", "Momententragfähigkeit")]);
        row.block(p.shear_force != 0.0 && p.bending_moment != 0.0, "shearBending", ("shear with bending", "Querkraft mit Biegung"), &[("shearForce", p.shear_force, "shear force as a magnitude", "Querkraft als Betrag"), ("bendingMoment", p.bending_moment, "bending moment as a magnitude", "Biegemoment als Betrag"), ("plasticMoment", p.plastic_moment, "plastic moment resistance", "plastische Momententragfähigkeit")]);
        if p.transverse_stiffener_inertia == 0.0 {
            row.idle(("rigid transverse stiffener", "starre Quersteife"), ("second moment of area of the transverse stiffener", "Flächenmoment der Quersteife"));
        }
        row.block(set(&[p.lateral_pressure, p.lateral_pressure_coefficient]), "lateral", ("plate under lateral pressure", "Blech unter Flächenlast"), &[("lateralPressure", p.lateral_pressure, "lateral pressure as a magnitude", "Flächenlast als Betrag"), ("lateralPressureCoefficient", p.lateral_pressure_coefficient, "bending coefficient of the plate", "Biegebeiwert der Platte")]);
        row.block(set(&[p.flange_induced_k, p.flange_area]), "flangeInduced", ("flange induced buckling", "flanschinduziertes Stegbeulen"), &[("flangeInducedK", p.flange_induced_k, "factor k", "Beiwert k"), ("flangeArea", p.flange_area, "area of the compression flange", "Fläche des Druckflanschs"), ("flangeFy", p.flange_fy, "yield strength of the flange", "Streckgrenze des Flanschs")]);
        if p.alpha_cr == 0.0 {
            row.idle(("reduced stress method", "Methode der reduzierten Spannungen"), ("critical load amplifier α_cr", "kritischer Laststeigerungsfaktor α_cr"));
        }
        row.block(p.shear_force != 0.0 && set(&[p.corrugation_flat, p.corrugation_depth, p.corrugation_projection]), "corrugated", ("shear of the corrugated web", "Schub des profilierten Stegs"), &[("shearForce", p.shear_force.abs(), "shear force", "Querkraft"), ("corrugationFlat", p.corrugation_flat, "flat width of the corrugation", "gerade Breite der Profilierung"), ("corrugationDepth", p.corrugation_depth, "depth of the corrugation", "Tiefe der Profilierung"), ("webHeight", p.web_height, "web height h_w", "Steghöhe h_w")]);
        row.close();
    }
}

fn push_shells(report: &mut CheckReport, document: &En1993Snapshot) {
    for s in &document.silo_shells {
        let mut row = Row::new(report, document.annex, "siloShells", &s.id, "DIN EN 1993-1-6");
        let class = ("fabricationClass", flag(s.fabrication_class != FabricationToleranceClass::Unset), "fabrication tolerance quality class", "Herstelltoleranz-Qualitätsklasse");
        row.needs("shell", ("shell wall", "Schalenwand"), &[
            ("thickness", s.thickness, "wall thickness t", "Wanddicke t"),
            ("radius", s.radius, "radius r", "Radius r"),
            ("fy", s.fy, "yield strength f_y", "Streckgrenze f_y"),
        ]);
        let stressed = set(&[s.meridional_stress, s.hoop_stress, s.shell_shear_stress]);
        let mut stresses = vec![("meridionalStress", flag(stressed), "shell stress", "Schalenspannung"), ("length", s.length, "length of the shell segment", "Länge des Schalenschusses"), class];
        if s.meridional_stress != 0.0 {
            stresses.push(("boundaryFactorAxial", s.boundary_factor_axial, "boundary factor C_x", "Randbedingungsbeiwert C_x"));
        }
        if s.hoop_stress != 0.0 {
            stresses.push(("boundaryFactorHoop", s.boundary_factor_hoop, "boundary factor C_θ", "Randbedingungsbeiwert C_θ"));
        }
        if s.shell_shear_stress != 0.0 {
            stresses.push(("boundaryFactorShear", s.boundary_factor_shear, "boundary factor C_τ", "Randbedingungsbeiwert C_τ"));
        }
        row.block(stressed, "stresses", ("shell buckling", "Schalenbeulen"), &stresses);
        row.block(set(&[s.wall_friction, s.plan_area, s.plan_perimeter]), "filling", ("pressure of the stored solid", "Schüttgutdruck"), &[("wallFriction", s.wall_friction, "wall friction coefficient μ", "Wandreibungsbeiwert μ"), ("planArea", s.plan_area, "plan area", "Grundrissfläche"), ("planPerimeter", s.plan_perimeter, "plan perimeter", "Grundrissumfang")]);
        row.block(set(&[s.liquid_density, s.liquid_height]), "liquid", ("liquid pressure of the tank", "Flüssigkeitsdruck des Tanks"), &[("liquidDensity", s.liquid_density, "liquid density", "Flüssigkeitsdichte"), ("liquidHeight", s.liquid_height, "filling height", "Füllhöhe")]);
        let external = [("externalPressure", s.external_pressure, "external pressure as a magnitude", "Außendruck als Betrag"), ("ringSpacing", s.ring_spacing.max(s.length), "ring spacing or shell length", "Ringabstand oder Schalenlänge"), class];
        if s.external_pressure > 0.0 && s.fabrication_class == FabricationToleranceClass::Unset && !set(&[s.ring_spacing, s.length]) {
            row.unverified("external", ("buckling under external pressure over the shell length; only the long pipe is checked", "Beulen unter Außendruck über die Schalenlänge; nur das lange Rohr ist nachgewiesen"), &external);
        } else {
            row.block(s.external_pressure != 0.0, "external", ("buckling under external pressure", "Beulen unter Außendruck"), &external);
        }
        row.block(set(&[s.ring_area, s.ring_inertia]), "ring", ("ring stiffener", "Ringsteife"), &[("ringArea", s.ring_area, "ring area", "Ringfläche"), ("ringInertia", s.ring_inertia, "second moment of area of the ring", "Flächenmoment des Rings"), ("ringSpacing", s.ring_spacing, "ring spacing", "Ringabstand")]);
        row.close();
    }
}

fn push_structures(report: &mut CheckReport, document: &En1993Snapshot) {
    let annex = document.annex;
    for c in &document.tension_components {
        let mut row = Row::new(report, annex, "tensionComponents", &c.id, "DIN EN 1993-1-11");
        row.block(set(&[c.partial_factor, c.cable_length, c.cable_weight, c.cable_horizontal_force, c.cable_modulus, c.cable_stress, c.cable_unit_weight]), "cable", ("cable", "Seil"), &[("partialFactor", c.partial_factor, "partial factor γ_R", "Teilsicherheitsbeiwert γ_R"), ("fUk", c.f_uk, "characteristic breaking force", "charakteristische Bruchkraft"), ("cableModulus", c.cable_modulus, "modulus of the cable", "Elastizitätsmodul des Seils")]);
        row.block(set(&[c.thread_factor, c.rod_stress_area, c.rod_fu]), "rod", ("threaded rod", "Gewindestange"), &[("rodStressArea", c.rod_stress_area, "tensile stress area of the rod", "Spannungsquerschnitt der Stange"), ("threadFactor", c.thread_factor, "thread factor", "Gewindebeiwert"), ("rodFu", c.rod_fu, "tensile strength of the rod", "Zugfestigkeit der Stange")]);
        row.block(set(&[c.pin_diameter, c.pin_plate_thickness, c.pin_gap, c.pin_outer_thickness, c.pin_inner_thickness, c.pin_fup, c.pin_fyp, c.pin_plate_fy]), "pin", ("pin connection", "Bolzenverbindung"), &[
            ("pinDiameter", c.pin_diameter, "pin diameter", "Bolzendurchmesser"),
            ("pinPlateThickness", c.pin_plate_thickness, "plate thickness at the pin", "Blechdicke am Bolzen"),
            ("pinOuterThickness", c.pin_outer_thickness, "thickness of the outer plates", "Dicke der äußeren Bleche"),
            ("pinInnerThickness", c.pin_inner_thickness, "thickness of the inner plate", "Dicke des inneren Blechs"),
            ("pinFup", c.pin_fup, "tensile strength of the pin", "Zugfestigkeit des Bolzens"),
            ("pinFyp", c.pin_fyp, "yield strength of the pin", "Streckgrenze des Bolzens"),
            ("pinPlateFy", c.pin_plate_fy, "yield strength of the plate at the pin", "Streckgrenze des Blechs am Bolzen"),
        ]);
        row.close();
    }
    for b in &document.bridge_fatigue {
        let mut row = Row::new(report, annex, "bridgeFatigue", &b.id, "DIN EN 1993-2");
        let vehicle = [("heavyVehicleWeight", b.heavy_vehicle_weight, "mean weight of the heavy vehicles Q_m1", "mittleres Gewicht der Schwerfahrzeuge Q_m1"), ("referenceWeight", b.reference_weight, "reference weight Q_0", "Bezugsgewicht Q_0")];
        row.block(set(&[b.heavy_vehicle_weight, b.reference_weight, b.observed_traffic, b.design_life, b.lambda_1]), "traffic", ("fatigue from the traffic data", "Ermüdung aus den Verkehrsdaten"), &[&vehicle[..], &[
            ("observedTraffic", b.observed_traffic, "heavy vehicles per year N_obs", "Schwerfahrzeuge je Jahr N_obs"),
            ("designLife", b.design_life, "design life", "Nutzungsdauer"),
            ("lambda1", b.lambda_1, "damage equivalent factor λ_1", "Schadensäquivalenzfaktor λ_1"),
            ("plateThickness", b.plate_thickness, "plate thickness at the detail", "Blechdicke am Kerbdetail"),
        ][..]].concat());
        let clear = if b.trough_spacing > 0.0 { b.trough_spacing - b.trough_width } else { 0.0 };
        row.block(set(&[b.deck_thickness, b.trough_spacing, b.trough_width, b.trough_thickness, b.crossbeam_spacing, b.wheel_load, b.wheel_patch]), "deck", ("orthotropic deck", "orthotrope Fahrbahnplatte"), &[&[
            ("deckThickness", b.deck_thickness, "deck plate thickness", "Deckblechdicke"),
            ("troughSpacing", clear, "trough spacing above the trough width", "Trogabstand über der Trogbreite"),
            ("troughWidth", b.trough_width, "trough width", "Trogbreite"),
            ("troughThickness", b.trough_thickness, "trough thickness", "Trogblechdicke"),
            ("wheelLoad", b.wheel_load, "wheel load", "Radlast"),
            ("wheelPatch", b.wheel_patch, "wheel contact length", "Radaufstandslänge"),
        ][..], &vehicle[..]].concat());
        row.close();
    }
    for t in &document.tower_legs {
        let mut row = Row::new(report, annex, "towerLegs", &t.id, "DIN EN 1993-3-1");
        row.block(t.lattice_kind != LatticeKind::Unset || t.slenderness != 0.0, "lattice", ("slenderness of the lattice member", "Schlankheit des Gitterstabs"), &[("slenderness", t.slenderness, "slenderness λ", "Schlankheit λ"), ("latticeKind", flag(t.lattice_kind != LatticeKind::Unset), "kind of lattice member", "Art des Gitterstabs")]);
        row.block(set(&[t.diameter, t.strouhal, t.height, t.permitted_amplitude_ratio]), "vortex", ("vortex shedding", "Wirbelablösung"), &[
            ("diameter", t.diameter, "diameter b", "Durchmesser b"),
            ("height", t.height, "height h", "Höhe h"),
            ("strouhal", t.strouhal, "Strouhal number", "Strouhalzahl"),
            ("permittedAmplitudeRatio", t.permitted_amplitude_ratio, "permitted amplitude ratio", "zulässiges Amplitudenverhältnis"),
            ("bendingStiffness", t.bending_stiffness, "bending stiffness", "Biegesteifigkeit"),
            ("massPerLength", t.mass_per_length, "mass per length", "Masse je Länge"),
            ("logDecrement", t.log_decrement, "logarithmic decrement", "logarithmisches Dekrement"),
            ("airDensity", t.air_density, "air density", "Luftdichte"),
            ("kFactor", t.k_factor, "mode shape factor K", "Beiwert der Schwingungsform K"),
            ("kwFactor", t.kw_factor, "correlation length factor K_W", "Beiwert der Wirkungslänge K_W"),
            ("lateralForceCoefficient", t.lateral_force_coefficient, "lateral force coefficient c_lat", "Erregerkraftbeiwert c_lat"),
        ]);
        row.block(set(&[t.shell_thickness, t.ring_mode]), "ovalling", ("ovalling of the shell", "Ovalisieren der Schale"), &[("shellThickness", t.shell_thickness, "shell thickness", "Schalendicke"), ("ringMode", (t.ring_mode - 1.0).floor(), "ring mode of at least 2", "Ringmode von mindestens 2")]);
        row.close();
    }
    for p in &document.piles {
        let mut row = Row::new(report, annex, "piles", &p.id, "DIN EN 1993-5");
        row.block(p.environment != SheetPileEnvironment::Unset || set(&[p.design_moment, p.design_shear, p.interlock_shear, p.wall_thickness, p.section_modulus, p.shear_area]), "sheet", ("sheet pile wall with corrosion", "Spundwand mit Korrosion"), &[
            ("environment", flag(p.environment != SheetPileEnvironment::Unset), "environment", "Umgebung"),
            ("wallThickness", p.wall_thickness, "wall thickness", "Wanddicke"),
            ("sectionModulus", p.section_modulus, "section modulus", "Widerstandsmoment"),
            ("shearArea", p.shear_area, "shear area", "Schubfläche"),
        ]);
        row.close();
    }
    for c in &document.crane_runways {
        let mut row = Row::new(report, annex, "craneRunways", &c.id, "DIN EN 1993-6");
        row.needs("web", ("web of the crane runway girder", "Steg des Kranbahnträgers"), &[
            ("webThickness", c.web_thickness, "web thickness", "Stegdicke"),
            ("fy", c.fy, "yield strength f_y", "Streckgrenze f_y"),
            ("phi", c.phi, "dynamic factor φ", "Schwingbeiwert φ"),
        ]);
        row.block(set(&[c.max_wheel_load, c.load_factor, c.rail_inertia, c.flange_effective_width, c.flange_thickness, c.wheel_eccentricity, c.torsion_constant, c.longitudinal_stress]), "wheel", ("web under the wheel load", "Steg unter der Radlast"), &[
            ("maxWheelLoad", c.max_wheel_load, "largest wheel load", "größte Radlast"),
            ("loadFactor", c.load_factor, "partial factor of the load", "Teilsicherheitsbeiwert der Last"),
            ("flangeEffectiveWidth", c.flange_effective_width, "effective flange width", "wirksame Flanschbreite"),
            ("flangeThickness", c.flange_thickness, "flange thickness", "Flanschdicke"),
            ("torsionConstant", c.torsion_constant, "torsion constant of the flange", "Torsionsflächenmoment des Flanschs"),
        ]);
        row.block(set(&[c.stress_range, c.detail_category_stress, c.crane_nu]), "fatigue", ("fatigue under the crane", "Ermüdung unter dem Kran"), &[
            ("stressRange", c.stress_range, "stress range", "Schwingbreite"),
            ("detailCategoryStress", c.detail_category_stress, "detail category", "Kerbfall"),
            ("craneNu", c.crane_nu, "number ratio ν", "Verhältniswert ν"),
            ("craneKq", c.crane_kq, "load spectrum factor k_Q", "Lastkollektivbeiwert k_Q"),
            ("damageExponent", c.damage_exponent, "damage exponent m", "Schädigungsexponent m"),
            ("fatiguePhi", c.fatigue_phi, "dynamic factor for fatigue", "Schwingbeiwert für Ermüdung"),
        ]);
        row.close();
    }
    for s in &document.storeys {
        let mut row = Row::new(report, annex, "storeys", &s.id, "DIN EN 1993-1-1");
        let sway = [
            ("verticalLoad", s.vertical_load, "vertical load V_Ed", "Vertikallast V_Ed"),
            ("buildingHeight", s.building_height, "building height h", "Gebäudehöhe h"),
            ("height", s.height, "storey height", "Geschosshöhe"),
            ("columns", f64::from(s.columns), "number of columns", "Anzahl der Stützen"),
            ("horizontalLoad", s.horizontal_load, "horizontal load H_Ed", "Horizontallast H_Ed"),
            ("drift", s.drift, "storey drift δ_H", "Geschossverschiebung δ_H"),
        ];
        row.needs("sway", ("sway stability of the storey", "Seitenstabilität des Geschosses"), &sway);
        row.block(set(&[s.bracing_load, s.bracing_length, s.bracing_deflection]), "bracing", ("bracing system", "Aussteifung"), &[("bracingLoad", s.bracing_load, "load on the bracing", "Last auf die Aussteifung"), ("bracingLength", s.bracing_length, "length of the bracing", "Länge der Aussteifung")]);
        row.close();
    }
}
