//! 🕳️ Forgotten entries of the EN 1993 rows: an input that was never entered is stored as zero, and a check that computes with it loses its demand, gains resistance or is not made.
//! Each [`Group`] names the inputs of one row that a check needs. A zero leaves the row open and names the field, and [`open`] keeps the check itself from passing; a failure the entered values prove stays a failure. See [EN 1993](https://eurocodes.jrc.ec.europa.eu/).

use super::input_domain::{flag, non_positive, set, Check, Input, Row};
use super::{loc, part_1_1};
use semio_s_artifact_norm_en1993_model::{
    BridgeFatigue, BucklingLength, ColdFormedMember, CraneRunway, En1993Snapshot, FatigueDetail, FatigueStress, FireExposure, ForceAction, FoundationBlock, HollowJoint, JointKind, JointRow, JointRowType, MaterialKind, MemberAction, MemberForceBasis, NodeARestraint, NodeBRestraint, PlatedPanel, Restraint, SheetPileEnvironment, SiloShell, SteelJoint, SteelMember, SteelPile, SteelSection, StiffenerShape,
    StiffnessClass, Storey, TensionComponent, TorsionLoad, TowerLeg,
};
use semio_s_plugin_norm_compliance::{CheckBuilder, CheckReport, CheckResult, CheckStatus, LocalizedCopy, Remedy, SubjectRef};

/// 🕳️ The inputs of one row that one check needs; `meant` when zero can also be a true value.
pub struct Group<'d> {
    collection: &'static str,
    id: &'d str,
    part: &'static str,
    block: &'static str,
    check: Check<'static>,
    meant: bool,
    inputs: Vec<Input<'static>>,
}

/// 🕳️ Leaves `check` open and names the field for every input of `groups` that is not entered; a check that does not hold stays as it is.
pub fn open(check: CheckBuilder, holds: bool, groups: &[Group<'_>]) -> CheckBuilder {
    if !holds {
        return check;
    }
    groups.iter().flat_map(|group| non_positive(&group.inputs).into_iter().map(move |input| (group, input))).fold(check, |check, (group, (leaf, _, en, de))| {
        let target = SubjectRef::new(group.id, format!("{}[id={}].{leaf}", group.collection, group.id), loc(en, de));
        let action = if group.meant {
            loc(&format!("Zero may be meant or forgotten: check the {en}."), &format!("Null kann gemeint oder vergessen sein, bitte prüfen: {de}."))
        } else {
            loc(&format!("Enter a valid value for the {en}."), &format!("Gültigen Wert eingeben für: {de}."))
        };
        check.status(CheckStatus::UnverifiedBasis).remedy(Remedy::advisory(target, action))
    })
}

/// 🚧️ Keeps a check without a failure open and appends the reason in both languages; a proven failure stays a failure.
pub fn held_open(mut check: CheckResult, en: &str, de: &str) -> CheckResult {
    if matches!(check.status, CheckStatus::Pass | CheckStatus::Warning) {
        check.status = CheckStatus::UnverifiedBasis;
    }
    check.explanation = loc(&format!("{} Open: {en}.", check.explanation.en), &format!("{} Offen: {de}.", check.explanation.de));
    check
}

/// 🔏️ [`held_open`] for a check that rests on numbers of the standard which only the program states: without an entry in the registry of norm values nobody can confirm them.
pub fn unregistered(check: CheckResult, en: &str, de: &str) -> CheckResult {
    held_open(check, &format!("set in the program without an entry in the registry of norm values: {en}"), &format!("im Programm gesetzt ohne Eintrag im Verzeichnis der Normwerte: {de}"))
}

fn acting(actions: &[ForceAction]) -> Vec<Input<'static>> {
    vec![("actions", flag(actions.iter().any(|a| a.force != 0.0)), "force of the actions", "Kraft der Einwirkungen")]
}

fn twisted(document: &En1993Snapshot, member: &str) -> bool {
    document.member_actions.iter().any(|a| a.member_id == member && a.action.t != 0.0)
}

/// 🕳️ The warping constant of an I section under torsion.
pub fn warping<'d>(document: &En1993Snapshot, s: &'d SteelSection) -> Group<'d> {
    Group { collection: "sections", id: &s.id, part: "DIN EN 1993-1-1", block: "warping", check: ("warping normal stress under torsion", "Wölbnormalspannung unter Torsion"), meant: false, inputs: if part_1_1::is_i_section(s.kind) && document.members.iter().any(|m| m.section_id == s.id && twisted(document, &m.id)) { vec![("iw", s.iw, "warping constant I_w", "Wölbflächenmoment I_w")] } else { Vec::new() } }
}

/// 🕳️ The position of a point torque.
pub fn torque<'d>(m: &'d SteelMember) -> Group<'d> {
    Group { collection: "members", id: &m.id, part: "DIN EN 1993-1-1", block: "torque", check: ("warping normal stress under a point torque", "Wölbnormalspannung unter einem Einzeltorsionsmoment"), meant: true, inputs: if m.torsion_load == TorsionLoad::Point { vec![("torquePosition", m.torque_position, "position of the point torque, zero is on the support", "Lage des Einzeltorsionsmoments, null liegt auf dem Auflager")] } else { Vec::new() } }
}

/// 🕳️ The internal forces of a member whose actions are all entered as zero; one zero action among others is a load case that does not act on the member.
fn effects<'d>(document: &'d En1993Snapshot, m: &SteelMember) -> Option<Group<'d>> {
    let mut actions = document.member_actions.iter().filter(|a| a.member_id == m.id);
    let first = actions.next()?;
    let acts = |a: &MemberAction| set(&[a.action.n, a.action.vy, a.action.vz, a.action.my, a.action.mz, a.action.t]);
    let inputs = vec![("action", flag(acts(first) || actions.any(acts)), "internal forces of the member actions", "Schnittgrößen der Bauteileinwirkungen")];
    Some(Group { collection: "memberActions", id: &first.id, part: "DIN EN 1993-1-1", block: "effects", check: ("member under its actions", "Bauteil unter seinen Einwirkungen"), meant: true, inputs })
}

/// 🕳️ The column stiffness at the framed ends of a buckling length.
pub fn stiffness<'d>(b: &'d BucklingLength) -> Group<'d> {
    let mut inputs = Vec::new();
    if b.restraint_a == NodeARestraint::Framed {
        inputs.push(("columnStiffnessA", b.column_stiffness_a, "column stiffness at node A", "Stützensteifigkeit am Knoten A"));
    }
    if b.restraint_b == NodeBRestraint::Framed {
        inputs.push(("columnStiffnessB", b.column_stiffness_b, "column stiffness at node B", "Stützensteifigkeit am Knoten B"));
    }
    Group { collection: "bucklingLengths", id: &b.id, part: "DIN EN 1993-1-1", block: "stiffness", check: ("buckling length from the end restraint", "Knicklänge aus der Endeinspannung"), meant: false, inputs }
}

/// 🕳️ A band of the spectrum without stress range or cycles.
pub fn bands<'d>(d: &'d FatigueDetail) -> Group<'d> {
    Group { collection: "fatigueDetails", id: &d.id, part: "DIN EN 1993-1-9", block: "band", check: ("damage of every band of the spectrum", "Schädigung jeder Stufe des Kollektivs"), meant: true, inputs: vec![("spectrum", flag(d.spectrum.iter().all(|b| b.delta_sigma != 0.0 && b.cycles != 0.0)), "stress range and cycles of every band", "Schwingbreite und Lastspiele jeder Stufe")] }
}

/// 🕳️ The place of the detail in the section; at the centroid no bending moment reaches it.
pub fn fibre<'d>(s: &'d FatigueStress) -> Group<'d> {
    Group { collection: "fatigueStresses", id: &s.id, part: "DIN EN 1993-1-9", block: "fibre", check: ("stress range at the detail", "Spannungsschwingbreite am Kerbdetail"), meant: true, inputs: vec![("fibreZ", flag(s.fibre_z != 0.0 || s.fibre_y != 0.0), "fibre distance z, or y beside it", "Faserabstand z oder daneben y")] }
}

/// 🕳️ The axial force beside the moment for the general method and the stable length next to a plastic hinge.
pub fn restraint_axial<'d>(r: &'d Restraint) -> Group<'d> {
    Group { collection: "restraints", id: &r.id, part: "DIN EN 1993-1-1", block: "axial", check: ("stability under axial force and moment", "Stabilität unter Normalkraft und Moment"), meant: true, inputs: if r.hinge_to_restraint > 0.0 || r.general_method == 1 && r.design_moment > 0.0 { vec![("designAxial", flag(r.design_axial != 0.0), "design axial force N_Ed", "Bemessungsnormalkraft N_Ed")] } else { Vec::new() } }
}

/// 🕳️ The conductivity of an entered fire protection.
pub fn protection<'d>(f: &'d FireExposure) -> Group<'d> {
    Group { collection: "fireExposures", id: &f.id, part: "DIN EN 1993-1-2", block: "conductivity", check: ("temperature of the protected section", "Temperatur des geschützten Querschnitts"), meant: false, inputs: if f.protection_thickness > 0.0 { vec![("protectionConductivity", f.protection_conductivity, "thermal conductivity λ_p of the protection", "Wärmeleitfähigkeit λ_p der Bekleidung")] } else { Vec::new() } }
}

/// 🕳️ The steel temperature of a stainless member in fire.
pub fn stainless<'d>(document: &En1993Snapshot, f: &'d FireExposure) -> Group<'d> {
    Group { collection: "fireExposures", id: &f.id, part: "DIN EN 1993-1-2", block: "stainless", check: ("strength of stainless steel in fire", "Festigkeit des nichtrostenden Stahls im Brandfall"), meant: false, inputs: if document.members.iter().any(|m| m.id == f.member_id && document.materials.iter().any(|x| x.id == m.material_id && x.kind == MaterialKind::Stainless)) { vec![("designTemperature", f.design_temperature, "steel temperature in fire", "Stahltemperatur im Brandfall")] } else { Vec::new() } }
}

/// 🕳️ The deflection of a loaded bracing.
pub fn deflection<'d>(s: &'d Storey) -> Group<'d> {
    Group { collection: "storeys", id: &s.id, part: "DIN EN 1993-1-1", block: "deflection", check: ("equivalent force on the bracing", "Ersatzkraft auf die Aussteifung"), meant: false, inputs: if s.bracing_load > 0.0 && s.bracing_length > 0.0 { vec![("bracingDeflection", s.bracing_deflection, "deflection δ_q of the bracing", "Durchbiegung δ_q der Aussteifung")] } else { Vec::new() } }
}

/// 🕳️ The actions of a bolted or welded joint.
pub fn joint_actions<'d>(j: &'d SteelJoint) -> Group<'d> {
    let inputs = if matches!(j.kind, JointKind::Bolted | JointKind::Welded) {
        vec![("actions", flag(set(&[j.weld_force_longitudinal, j.weld_force_transverse]) || j.actions.iter().any(|a| set(&[a.shear, a.tension]))), "shear and tension of the actions", "Querkraft und Zug der Einwirkungen")]
    } else {
        Vec::new()
    };
    Group { collection: "joints", id: &j.id, part: "DIN EN 1993-1-8", block: "actions", check: ("joint under its actions", "Anschluss unter seinen Einwirkungen"), meant: true, inputs }
}

/// 🕳️ The geometry of an end plate joint; the bolt grid only counts without explicit rows.
pub fn end_plate<'d>(document: &En1993Snapshot, j: &'d SteelJoint) -> Group<'d> {
    let mut inputs = Vec::new();
    if j.kind == JointKind::EndPlate {
        inputs.push(("columnWebDepth", j.column_web_depth, "clear depth d_c of the column web", "lichte Höhe d_c des Stützenstegs"));
        if !document.joint_rows.iter().any(|r| r.joint_id == j.id && r.bolts > 0 && r.lever > 0.0) {
            inputs.push(("extensionToFlange", j.extension_to_flange, "distance m_x from the bolt to the beam flange", "Abstand m_x der Schraube vom Trägerflansch"));
            inputs.push(("extensionEdge", j.extension_edge, "edge distance e_x of the extended plate", "Randabstand e_x der überstehenden Platte"));
            inputs.push(("boltGripLength", j.bolt_grip_length, "elongation length L_b of the bolt", "Dehnlänge L_b der Schraube"));
        }
        if j.moment_demand < 0.0 {
            inputs.push(("momentDemand", j.moment_demand, "design moment M_j,Ed as a magnitude", "Bemessungsmoment M_j,Ed als Betrag"));
        }
    }
    Group { collection: "joints", id: &j.id, part: "DIN EN 1993-1-8", block: "endplate", check: ("T-stubs and column web of the end plate joint", "T-Stummel und Stützensteg des Stirnplattenanschlusses"), meant: false, inputs }
}

/// 🕳️ The transformation parameter of an end plate joint.
pub fn transformation<'d>(j: &'d SteelJoint) -> Group<'d> {
    Group { collection: "joints", id: &j.id, part: "DIN EN 1993-1-8", block: "transformation", check: ("column web panel in shear", "Stützenstegfeld auf Schub"), meant: true, inputs: if j.kind == JointKind::EndPlate { vec![("transformationParameter", j.transformation_parameter, "transformation parameter β, zero holds only for equal and opposite moments", "Übertragungsparameter β, null gilt nur für gleich große gegenläufige Momente")] } else { Vec::new() } }
}

/// 🕳️ The stiffness ratio of a rigid joint in an unbraced frame.
pub fn ratio<'d>(j: &'d SteelJoint) -> Group<'d> {
    Group { collection: "joints", id: &j.id, part: "DIN EN 1993-1-8", block: "ratio", check: ("rigid joint of an unbraced frame", "starrer Anschluss eines unausgesteiften Rahmens"), meant: false, inputs: if j.kind == JointKind::EndPlate && j.assumed_class == StiffnessClass::Rigid && j.braced_frame == 0 { vec![("stiffnessRatio", j.stiffness_ratio, "stiffness ratio K_b/K_c", "Steifigkeitsverhältnis K_b/K_c")] } else { Vec::new() } }
}

/// 🕳️ The anchor geometry of a loaded column base.
pub fn anchorage<'d>(j: &'d SteelJoint) -> Group<'d> {
    Group { collection: "joints", id: &j.id, part: "DIN EN 1993-1-8", block: "anchorage", check: ("anchor T-stub and moment resistance of the column base", "Anker-T-Stummel und Momententragfähigkeit des Stützenfußes"), meant: false, inputs: if j.kind == JointKind::BasePlate && j.base_moment != 0.0 { vec![("boltToWeb", j.bolt_to_web, "distance m from the anchor to the column", "Abstand m des Ankers von der Stütze"), ("anchorLength", j.anchor_length, "elongation length L_b of the anchor", "Dehnlänge L_b des Ankers")] } else { Vec::new() } }
}

/// 🕳️ The T-stub geometry of an explicit bolt row.
pub fn bolt_row<'d>(r: &'d JointRow) -> Group<'d> {
    let mut inputs = vec![("gripLength", r.grip_length, "elongation length L_b of the bolt", "Dehnlänge L_b der Schraube")];
    if r.row_type == JointRowType::Extended {
        inputs.push(("extensionToFlange", r.extension_to_flange, "distance m_x from the bolt to the beam flange", "Abstand m_x der Schraube vom Trägerflansch"));
        inputs.push(("extensionEdge", r.extension_edge, "edge distance e_x of the extended plate", "Randabstand e_x der überstehenden Platte"));
    }
    Group { collection: "jointRows", id: &r.id, part: "DIN EN 1993-1-8", block: "tstub", check: ("T-stub of the bolt row", "T-Stummel der Schraubenreihe"), meant: false, inputs }
}

/// 🕳️ Everything the component method of an end plate joint needs.
pub fn component_method<'d>(document: &'d En1993Snapshot, j: &'d SteelJoint) -> Vec<Group<'d>> {
    let mut groups = vec![end_plate(document, j), transformation(j)];
    groups.extend(document.joint_rows.iter().filter(|r| r.joint_id == j.id && r.bolts > 0 && r.lever > 0.0).map(bolt_row));
    groups
}

/// 🕳️ The grout thickness of a foundation block.
pub fn grout<'d>(b: &'d FoundationBlock) -> Group<'d> {
    Group { collection: "foundationBlocks", id: &b.id, part: "DIN EN 1993-1-8", block: "grout", check: ("thickness limit of the grout", "Dickengrenze des Vergussmörtels"), meant: true, inputs: vec![("groutThickness", b.grout_thickness, "grout thickness", "Dicke des Vergussmörtels")] }
}

/// 🕳️ The edge distance of the anchors.
pub fn cone<'d>(b: &'d FoundationBlock) -> Group<'d> {
    Group { collection: "foundationBlocks", id: &b.id, part: "DIN EN 1993-1-8", block: "cone", check: ("concrete cone of the anchors near an edge", "Betonausbruch der Anker am Rand"), meant: false, inputs: if b.anchor_count > 0 && b.anchor_embedment > 0.0 { vec![("anchorEdgeDistance", b.anchor_edge_distance, "edge distance c_1 of the anchors", "Randabstand c_1 der Anker")] } else { Vec::new() } }
}

/// 🕳️ The forces in the braces of a hollow section joint.
pub fn braces<'d>(j: &'d HollowJoint) -> Group<'d> {
    Group { collection: "hollowJoints", id: &j.id, part: "DIN EN 1993-1-8", block: "braces", check: ("braces of the hollow section joint", "Streben des Hohlprofilknotens"), meant: true, inputs: vec![("brace1Force", j.brace1_force.abs(), "force in brace 1", "Kraft in Strebe 1"), ("brace2Force", j.brace2_force.abs(), "force in brace 2", "Kraft in Strebe 2")] }
}

/// 🕳️ The actions of a cold-formed member.
pub fn cold_formed_actions<'d>(c: &'d ColdFormedMember) -> Group<'d> {
    Group { collection: "coldFormedMembers", id: &c.id, part: "DIN EN 1993-1-3", block: "actions", check: ("section under axial force", "Querschnitt unter Normalkraft"), meant: true, inputs: acting(&c.actions) }
}

/// 🕳️ The category of the local transverse force.
pub fn crippling<'d>(c: &'d ColdFormedMember) -> Group<'d> {
    Group { collection: "coldFormedMembers", id: &c.id, part: "DIN EN 1993-1-3", block: "category", check: ("local transverse force at the support", "örtliche Querkraft am Auflager"), meant: false, inputs: if c.support_reaction > 0.0 { vec![("cripplingCategory", flag(matches!(c.crippling_category, 1 | 2)), "category 1 or 2 of the transverse force", "Kategorie 1 oder 2 der Querkraft")] } else { Vec::new() } }
}

/// 🕳️ The corner radius of a cold-formed member.
pub fn corner<'d>(document: &En1993Snapshot, c: &'d ColdFormedMember) -> Group<'d> {
    Group { collection: "coldFormedMembers", id: &c.id, part: "DIN EN 1993-1-3", block: "corner", check: ("web crippling and yield strength of the corners", "Stegkrüppeln und Streckgrenze der Ecken"), meant: true, inputs: if c.support_reaction > 0.0 || document.forming_gains.iter().any(|g| g.member_id == c.id && g.bends > 0) { vec![("cornerRadius", c.corner_radius, "corner radius r, zero is a sharp corner", "Eckradius r, null ist eine scharfe Ecke")] } else { Vec::new() } }
}

/// 🕳️ The opposite flange of an edge stiffener with a spring.
pub fn opposite_flange<'d>(c: &'d ColdFormedMember) -> Group<'d> {
    Group { collection: "coldFormedMembers", id: &c.id, part: "DIN EN 1993-1-3", block: "spring", check: ("spring stiffness of the flange", "Federsteifigkeit des Flanschs"), meant: false, inputs: if c.lip_length > 0.0 && c.flange_stress > 0.0 && c.spring_factor > 0.0 { vec![("oppositeFlangeWidth", c.opposite_flange_width, "width b_2 of the opposite flange", "Breite b_2 des gegenüberliegenden Flanschs")] } else { Vec::new() } }
}

/// 🕳️ The lateral load share of a purlin.
pub fn purlin<'d>(c: &'d ColdFormedMember) -> Group<'d> {
    Group { collection: "coldFormedMembers", id: &c.id, part: "DIN EN 1993-1-3", block: "lateral", check: ("lateral bending of the free flange", "Querbiegung des freien Flanschs"), meant: true, inputs: if c.purlin_span > 0.0 { vec![("purlinLateralRatio", c.purlin_lateral_ratio.abs(), "lateral load ratio k_h", "Querlastanteil k_h")] } else { Vec::new() } }
}

/// 🕳️ The actions of a plated panel.
pub fn plate_actions<'d>(p: &'d PlatedPanel) -> Group<'d> {
    Group { collection: "platedPanels", id: &p.id, part: "DIN EN 1993-1-5", block: "actions", check: ("plate buckling under the actions", "Plattenbeulen unter den Einwirkungen"), meant: true, inputs: acting(&p.actions) }
}

/// 🕳️ The imperfection of a longitudinal stiffener.
pub fn imperfection<'d>(p: &'d PlatedPanel) -> Group<'d> {
    Group { collection: "platedPanels", id: &p.id, part: "DIN EN 1993-1-5", block: "imperfection", check: ("column-like buckling of the stiffener", "knickstabähnliches Verhalten der Steife"), meant: false, inputs: if p.stiffener_inertia > 0.0 && p.stiffener_area > 0.0 && p.compression_stress > 0.0 { vec![("stiffenerEccentricity", p.stiffener_eccentricity, "eccentricity e of the stiffener", "Exzentrizität e der Steife"), ("stiffenerAlpha", p.stiffener_alpha, "imperfection factor α of the stiffener", "Imperfektionsbeiwert α der Steife")] } else { Vec::new() } }
}

/// 🕳️ The stresses of the reduced stress method.
pub fn stress_field<'d>(p: &'d PlatedPanel) -> Group<'d> {
    Group { collection: "platedPanels", id: &p.id, part: "DIN EN 1993-1-5", block: "field", check: ("reduced stress method", "Methode der reduzierten Spannungen"), meant: true, inputs: if p.alpha_cr > 0.0 { vec![("stressX", flag(set(&[p.stress_x, p.stress_z, p.shear_stress])), "stress σ_x,Ed, σ_z,Ed or τ_Ed", "Spannung σ_x,Ed, σ_z,Ed oder τ_Ed")] } else { Vec::new() } }
}

/// 🕳️ The inclined fold of a corrugated web.
pub fn fold<'d>(p: &'d PlatedPanel) -> Group<'d> {
    Group { collection: "platedPanels", id: &p.id, part: "DIN EN 1993-1-5", block: "fold", check: ("shear of the corrugated web", "Schub des profilierten Stegs"), meant: true, inputs: if p.shear_force != 0.0 && p.corrugation_flat > 0.0 && p.corrugation_depth > 0.0 { vec![("corrugationProjection", p.corrugation_projection, "projected width a_1 of the inclined fold, zero is a right angle", "projizierte Breite a_1 der geneigten Falte, null ist ein rechter Winkel")] } else { Vec::new() } }
}

/// 🕳️ The outline of a declared transverse stiffener.
pub fn outline<'d>(p: &'d PlatedPanel) -> Group<'d> {
    let mut inputs = Vec::new();
    if p.stiffener_shape != StiffenerShape::None {
        inputs.push(("stiffenerDepth", p.stiffener_depth, "depth of the stiffener", "Höhe der Steife"));
        inputs.push(("stiffenerThickness", p.stiffener_thickness, "thickness of the stiffener", "Dicke der Steife"));
    }
    if matches!(p.stiffener_shape, StiffenerShape::Tee | StiffenerShape::Angle) {
        inputs.push(("stiffenerFlangeWidth", p.stiffener_flange_width, "flange width of the stiffener", "Flanschbreite der Steife"));
        inputs.push(("stiffenerFlangeThickness", p.stiffener_flange_thickness, "flange thickness of the stiffener", "Flanschdicke der Steife"));
    }
    Group { collection: "platedPanels", id: &p.id, part: "DIN EN 1993-1-5", block: "outline", check: ("torsional buckling of the stiffener", "Drillknicken der Steife"), meant: false, inputs }
}

/// 🕳️ The stored solid of a silo.
pub fn stored_solid<'d>(s: &'d SiloShell) -> Group<'d> {
    Group { collection: "siloShells", id: &s.id, part: "DIN EN 1993-1-6", block: "solid", check: ("shell wall under the stored solid", "Schalenwand unter dem Schüttgut"), meant: true, inputs: vec![("gamma", s.gamma, "unit weight γ of the solid", "Wichte γ des Schüttguts"), ("depth", s.depth, "depth of the solid", "Tiefe des Schüttguts"), ("k", s.k, "lateral pressure ratio K", "Horizontallastverhältnis K")] }
}

/// 🕳️ A shell stress whose boundary factor is entered.
pub fn shell_stresses<'d>(s: &'d SiloShell) -> Group<'d> {
    Group { collection: "siloShells", id: &s.id, part: "DIN EN 1993-1-6", block: "component", check: ("shell buckling under every declared stress", "Schalenbeulen unter jeder angegebenen Spannung"), meant: true, inputs: if set(&[s.meridional_stress, s.hoop_stress, s.shell_shear_stress]) { vec![("meridionalStress", flag(s.meridional_stress != 0.0 || s.boundary_factor_axial == 0.0), "meridional stress σ_x,Ed", "Meridianspannung σ_x,Ed"), ("hoopStress", flag(s.hoop_stress != 0.0 || s.boundary_factor_hoop == 0.0), "hoop stress σ_θ,Ed", "Umfangsspannung σ_θ,Ed"), ("shellShearStress", flag(s.shell_shear_stress != 0.0 || s.boundary_factor_shear == 0.0), "shear stress τ_Ed", "Schubspannung τ_Ed")] } else { Vec::new() } }
}

/// 🕳️ The pressure of a heated pipe.
pub fn pipe_pressure<'d>(s: &'d SiloShell) -> Group<'d> {
    Group { collection: "siloShells", id: &s.id, part: "DIN EN 1993-4-3", block: "pipe", check: ("pipe under internal pressure and temperature", "Rohr unter Innendruck und Temperatur"), meant: true, inputs: if s.temperature_change != 0.0 { vec![("internalPressure", s.internal_pressure, "internal pressure", "Innendruck")] } else { Vec::new() } }
}

/// 🕳️ The actions of a tension component.
pub fn tension_actions<'d>(c: &'d TensionComponent) -> Group<'d> {
    Group { collection: "tensionComponents", id: &c.id, part: "DIN EN 1993-1-11", block: "actions", check: ("tension component under its actions", "Zugglied unter seinen Einwirkungen"), meant: true, inputs: acting(&c.actions) }
}

/// 🕳️ The factors of the damage equivalent stress range.
pub fn stress_range<'d>(b: &'d BridgeFatigue) -> Group<'d> {
    Group { collection: "bridgeFatigue", id: &b.id, part: "DIN EN 1993-2", block: "range", check: ("damage equivalent stress range", "schadensäquivalente Schwingbreite"), meant: false, inputs: vec![("deltaSigmaP", b.delta_sigma_p, "stress range Δσ_p", "Schwingbreite Δσ_p"), ("phi2", b.phi2, "dynamic factor φ_2", "Schwingbeiwert φ_2")] }
}

/// 🕳️ The damage equivalence factor of a bridge detail.
pub fn equivalence<'d>(b: &'d BridgeFatigue) -> Group<'d> {
    Group { collection: "bridgeFatigue", id: &b.id, part: "DIN EN 1993-2", block: "equivalence", check: ("damage equivalent stress range", "schadensäquivalente Schwingbreite"), meant: false, inputs: vec![("lambda", b.lambda, "damage equivalence factor λ", "Schadensäquivalenzfaktor λ")] }
}

/// 🕳️ The traffic of a declared second lane.
pub fn second_lane<'d>(b: &'d BridgeFatigue) -> Group<'d> {
    Group { collection: "bridgeFatigue", id: &b.id, part: "DIN EN 1993-2", block: "lane", check: ("effect of the second lane", "Einfluss des zweiten Fahrstreifens"), meant: false, inputs: if set(&[b.second_lane_traffic, b.second_lane_weight]) { vec![("secondLaneTraffic", b.second_lane_traffic, "heavy vehicles per year on the second lane", "Schwerfahrzeuge je Jahr auf dem zweiten Fahrstreifen"), ("secondLaneWeight", b.second_lane_weight, "mean weight of the vehicles on the second lane", "mittleres Fahrzeuggewicht auf dem zweiten Fahrstreifen")] } else { Vec::new() } }
}

/// 🕳️ The wind factors of a tower leg.
pub fn wind_factors<'d>(t: &'d TowerLeg) -> Group<'d> {
    Group { collection: "towerLegs", id: &t.id, part: "DIN EN 1993-3-1", block: "wind", check: ("wind amplification of the tower leg", "Windvergrößerung des Turmstiels"), meant: false, inputs: vec![("forceCoefficient", t.force_coefficient, "force coefficient c_f", "Kraftbeiwert c_f"), ("dynamicFactor", t.dynamic_factor, "dynamic factor c_d", "dynamischer Beiwert c_d")] }
}

/// 🕳️ The actions of a tower leg.
pub fn tower_actions<'d>(t: &'d TowerLeg) -> Group<'d> {
    Group { collection: "towerLegs", id: &t.id, part: "DIN EN 1993-3-1", block: "actions", check: ("tower leg under its actions", "Turmstiel unter seinen Einwirkungen"), meant: true, inputs: acting(&t.actions) }
}

/// 🕳️ The wind speed of a shell that can oval.
pub fn wind_speed<'d>(t: &'d TowerLeg) -> Group<'d> {
    Group { collection: "towerLegs", id: &t.id, part: "DIN EN 1993-3-2", block: "speed", check: ("ovalling of the shell", "Ovalisieren der Schale"), meant: false, inputs: if t.shell_thickness > 0.0 && t.ring_mode >= 2.0 { vec![("meanWindSpeed", t.mean_wind_speed, "mean wind speed", "mittlere Windgeschwindigkeit")] } else { Vec::new() } }
}

/// 🕳️ The driving stress of a pile.
pub fn driving<'d>(p: &'d SteelPile) -> Group<'d> {
    Group { collection: "piles", id: &p.id, part: "DIN EN 1993-5", block: "driving", check: ("driving stress and its effect on the resistance", "Rammspannung und ihr Einfluss auf die Tragfähigkeit"), meant: true, inputs: vec![("drivingStress", p.driving_stress, "driving stress", "Rammspannung")] }
}

/// 🕳️ The embedment of a pile.
pub fn ground<'d>(p: &'d SteelPile) -> Group<'d> {
    Group { collection: "piles", id: &p.id, part: "DIN EN 1993-5", block: "ground", check: ("compression resistance in the ground", "Drucktragfähigkeit im Baugrund"), meant: false, inputs: vec![("embeddedLength", p.embedded_length, "embedded length", "Einbindelänge"), ("shaftPerimeter", p.shaft_perimeter, "shaft perimeter", "Schaftumfang")] }
}

/// 🕳️ The actions of a pile.
pub fn pile_actions<'d>(p: &'d SteelPile) -> Group<'d> {
    Group { collection: "piles", id: &p.id, part: "DIN EN 1993-5", block: "actions", check: ("pile under its actions", "Pfahl unter seinen Einwirkungen"), meant: true, inputs: acting(&p.actions) }
}

/// 🕳️ The design life of a sheet pile that corrodes.
pub fn design_life<'d>(p: &'d SteelPile) -> Group<'d> {
    Group { collection: "piles", id: &p.id, part: "DIN EN 1993-5", block: "corrosion", check: ("corrosion loss of the sheet pile", "Korrosionsverlust der Spundwand"), meant: false, inputs: if p.environment != SheetPileEnvironment::Unset && p.section_modulus > 0.0 { vec![("designLife", p.design_life, "design life", "Nutzungsdauer")] } else { Vec::new() } }
}

/// 🕳️ The design moment of a sheet pile.
pub fn wall_moment<'d>(p: &'d SteelPile) -> Group<'d> {
    Group { collection: "piles", id: &p.id, part: "DIN EN 1993-5", block: "moment", check: ("bending of the sheet pile", "Biegung der Spundwand"), meant: true, inputs: if p.environment != SheetPileEnvironment::Unset && p.section_modulus > 0.0 { vec![("designMoment", p.design_moment, "design moment M_Ed", "Bemessungsmoment M_Ed")] } else { Vec::new() } }
}

/// 🕳️ The design shear force of a sheet pile.
pub fn wall_shear<'d>(p: &'d SteelPile) -> Group<'d> {
    Group { collection: "piles", id: &p.id, part: "DIN EN 1993-5", block: "shear", check: ("shear of the sheet pile", "Querkraft der Spundwand"), meant: true, inputs: if p.environment != SheetPileEnvironment::Unset && p.section_modulus > 0.0 { vec![("designShear", p.design_shear, "design shear force V_Ed", "Bemessungsquerkraft V_Ed")] } else { Vec::new() } }
}

/// 🕳️ The shear flow in the interlock of a sheet pile.
pub fn interlock<'d>(p: &'d SteelPile) -> Group<'d> {
    Group { collection: "piles", id: &p.id, part: "DIN EN 1993-5", block: "interlock", check: ("shear in the interlock", "Schub im Schloss"), meant: true, inputs: if p.environment != SheetPileEnvironment::Unset && p.section_modulus > 0.0 { vec![("interlockShear", p.interlock_shear, "shear flow in the interlock", "Schubfluss im Schloss")] } else { Vec::new() } }
}

/// 🕳️ The wheel actions of a crane runway.
pub fn crane_actions<'d>(c: &'d CraneRunway) -> Group<'d> {
    Group { collection: "craneRunways", id: &c.id, part: "DIN EN 1993-6", block: "actions", check: ("web under the wheel actions", "Steg unter den Radeinwirkungen"), meant: true, inputs: acting(&c.actions) }
}

/// 🕳️ The eccentricity of the wheel load.
pub fn wheel_offset<'d>(c: &'d CraneRunway) -> Group<'d> {
    Group { collection: "craneRunways", id: &c.id, part: "DIN EN 1993-6", block: "eccentricity", check: ("torsion from the eccentric wheel load", "Torsion aus der ausmittigen Radlast"), meant: false, inputs: if c.max_wheel_load > 0.0 { vec![("wheelEccentricity", c.wheel_eccentricity, "eccentricity of the wheel load", "Ausmitte der Radlast")] } else { Vec::new() } }
}

/// 🕳️ The bending stress of the crane girder.
pub fn girder_stress<'d>(c: &'d CraneRunway) -> Group<'d> {
    Group { collection: "craneRunways", id: &c.id, part: "DIN EN 1993-6", block: "global", check: ("web under wheel load and girder bending", "Steg unter Radlast und Trägerbiegung"), meant: true, inputs: if c.max_wheel_load > 0.0 { vec![("longitudinalStress", c.longitudinal_stress.abs(), "longitudinal stress σ_x,Ed", "Längsspannung σ_x,Ed")] } else { Vec::new() } }
}

/// ❄️ The minimum temperature of a member whose thickness was shown only for the assumed 0 °C.
pub fn temperature<'d>(m: &'d SteelMember) -> Group<'d> {
    Group { collection: "members", id: &m.id, part: "DIN EN 1993-1-10", block: "temperature", check: ("permissible thickness at the minimum temperature", "Zulässige Dicke bei der Mindesttemperatur"), meant: true, inputs: vec![("designTemperature", m.design_temperature.abs(), "minimum member temperature T_md", "Mindest-Bauteiltemperatur T_md")] }
}

/// 🧊 The reference temperature of a plate whose thickness was shown only for the assumed 0 °C.
pub fn plate_temperature<'d>(p: &'d PlatedPanel) -> Group<'d> {
    Group { collection: "platedPanels", id: &p.id, part: "DIN EN 1993-1-10", block: "temperature", check: ("permissible thickness at the reference temperature", "Zulässige Dicke bei der Bezugstemperatur"), meant: true, inputs: vec![("designTemperature", p.design_temperature.abs(), "reference temperature T_Ed of the plate", "Bezugstemperatur T_Ed der Platte")] }
}

/// 🔕 The member effects a check rests on, by the family of its id.
pub fn effects_of(id: &str) -> &'static [&'static str] {
    const FAMILIES: &[(&str, &[&str])] = &[
        ("6.2.3.nt.", &["n"]),
        ("6.2.4.n.", &["n"]),
        ("6.3.1.nb.", &["n"]),
        ("6.3.1.tf.", &["n"]),
        ("5.3.2.bow.", &["n"]),
        ("1-2.nfi.", &["n"]),
        ("6.2.5.my.", &["my"]),
        ("6.3.2.mb.", &["my"]),
        ("6.3.2.3.rolled.", &["my"]),
        ("6.3.2.4.cf.", &["my"]),
        ("7.sls.", &["my"]),
        ("7.2.3.freq.", &["my"]),
        ("1-4.ss.", &["my"]),
        ("1-12.hss.", &["my"]),
        ("6.2.5.mz.", &["mz"]),
        ("6.2.6.vy.", &["vy"]),
        ("6.2.6.vz.", &["vz"]),
        ("1-5.5.vbw.", &["vz"]),
        ("6.2.7.t.", &["t"]),
        ("6.2.7.w.", &["n", "my", "mz", "t"]),
        ("6.2.9.mn.", &["n", "my", "mz"]),
        ("6.3.3.inta.", &["n", "my", "mz"]),
        ("6.3.3.intb.", &["n", "my", "mz"]),
        ("1-4.5.5.", &["n", "my", "mz"]),
        ("1-10.t.", &["n", "my", "mz"]),
        ("1-9.5.range.", &["n", "my", "mz"]),
        ("2.int.", &["n", "my"]),
        ("3-1.tower.nm.", &["my", "mz"]),
    ];
    let family = id.strip_prefix("en1993.").unwrap_or(id);
    FAMILIES.iter().find(|(prefix, _)| family.starts_with(prefix)).map_or(&[], |(_, effects)| effects)
}

fn zero_note(document: &En1993Snapshot, member: &str, effect: &str, counts: impl Fn(&MemberAction) -> bool) -> Option<LocalizedCopy> {
    let value = |a: &MemberAction| match effect {
        "n" => a.action.n,
        "vy" => a.action.vy,
        "vz" => a.action.vz,
        "my" => a.action.my,
        "mz" => a.action.mz,
        _ => a.action.t,
    };
    let actions: Vec<&MemberAction> = document.member_actions.iter().filter(|a| a.member_id == member && counts(a)).collect();
    let zero: Vec<&str> = actions.iter().filter(|a| value(a) == 0.0).map(|a| a.id.as_str()).collect();
    let ids = zero.join(", ");
    let symbol = match effect {
        "n" => "N",
        "vy" => "V_y",
        "vz" => "V_z",
        "my" => "M_y",
        "mz" => "M_z",
        _ => "T",
    };
    match zero.len() {
        0 => None,
        n if n == actions.len() => None,
        1 => Some(loc(&format!(" Action {ids} has {symbol} = 0 beside other values; 0 is taken as none."), &format!(" Einwirkung {ids} hat {symbol} = 0 neben anderen Werten; 0 gilt als keine."))),
        _ => Some(loc(&format!(" Actions {ids} have {symbol} = 0 beside other values; 0 is taken as none."), &format!(" Einwirkungen {ids} haben {symbol} = 0 neben anderen Werten; 0 gilt als keine."))),
    }
}

/// 🔕 Names, in the checks of `report` from index `from` on, the entered actions of `member` that are 0 in an effect the check rests on while another action has it; status and utilisation stay. Forces that follow from the frame are not entered, so they get no note.
pub fn note_zero_actions(report: &mut CheckReport, from: usize, document: &En1993Snapshot, member: &str, counts: impl Fn(&MemberAction) -> bool) {
    if document.frame_member_bases.iter().any(|b| b.member_id == member && b.basis == MemberForceBasis::FrameDerived) {
        return;
    }
    for check in report.checks.iter_mut().skip(from) {
        for note in effects_of(&check.id).iter().filter_map(|effect| zero_note(document, member, effect, &counts)) {
            check.explanation.en.push_str(&note.en);
            check.explanation.de.push_str(&note.de);
        }
    }
}

/// 🕳️ Appends one row per group of forgotten entries, also where the check itself is not made without them.
pub(super) fn push_forgotten_entries(report: &mut CheckReport, document: &En1993Snapshot) {
    let mut groups: Vec<Group<'_>> = Vec::new();
    groups.extend(document.sections.iter().map(|r| warping(document, r)));
    groups.extend(document.members.iter().filter(|m| twisted(document, &m.id)).map(torque));
    groups.extend(document.members.iter().filter_map(|m| effects(document, m)));
    groups.extend(document.buckling_lengths.iter().map(stiffness));
    groups.extend(document.fatigue_details.iter().map(bands));
    groups.extend(document.fatigue_stresses.iter().map(fibre));
    groups.extend(document.restraints.iter().map(restraint_axial));
    groups.extend(document.fire_exposures.iter().map(protection));
    groups.extend(document.fire_exposures.iter().map(|r| stainless(document, r)));
    groups.extend(document.storeys.iter().map(deflection));
    groups.extend(document.joints.iter().map(joint_actions));
    groups.extend(document.joints.iter().map(|r| end_plate(document, r)));
    groups.extend(document.joints.iter().map(transformation));
    groups.extend(document.joints.iter().map(ratio));
    groups.extend(document.joints.iter().map(anchorage));
    groups.extend(document.joint_rows.iter().map(bolt_row));
    groups.extend(document.foundation_blocks.iter().map(grout));
    groups.extend(document.foundation_blocks.iter().map(cone));
    groups.extend(document.hollow_joints.iter().map(braces));
    groups.extend(document.cold_formed_members.iter().map(cold_formed_actions));
    groups.extend(document.cold_formed_members.iter().map(crippling));
    groups.extend(document.cold_formed_members.iter().map(|r| corner(document, r)));
    groups.extend(document.cold_formed_members.iter().map(opposite_flange));
    groups.extend(document.cold_formed_members.iter().map(purlin));
    groups.extend(document.plated_panels.iter().map(plate_actions));
    groups.extend(document.plated_panels.iter().map(imperfection));
    groups.extend(document.plated_panels.iter().map(stress_field));
    groups.extend(document.plated_panels.iter().map(fold));
    groups.extend(document.plated_panels.iter().map(outline));
    groups.extend(document.silo_shells.iter().map(stored_solid));
    groups.extend(document.silo_shells.iter().map(shell_stresses));
    groups.extend(document.silo_shells.iter().map(pipe_pressure));
    groups.extend(document.tension_components.iter().map(tension_actions));
    groups.extend(document.bridge_fatigue.iter().map(stress_range));
    groups.extend(document.bridge_fatigue.iter().map(equivalence));
    groups.extend(document.bridge_fatigue.iter().map(second_lane));
    groups.extend(document.tower_legs.iter().map(wind_factors));
    groups.extend(document.tower_legs.iter().map(tower_actions));
    groups.extend(document.tower_legs.iter().map(wind_speed));
    groups.extend(document.piles.iter().map(driving));
    groups.extend(document.piles.iter().map(ground));
    groups.extend(document.piles.iter().map(pile_actions));
    groups.extend(document.piles.iter().map(design_life));
    groups.extend(document.piles.iter().map(wall_moment));
    groups.extend(document.piles.iter().map(wall_shear));
    groups.extend(document.piles.iter().map(interlock));
    groups.extend(document.crane_runways.iter().map(crane_actions));
    groups.extend(document.crane_runways.iter().map(wheel_offset));
    groups.extend(document.crane_runways.iter().map(girder_stress));
    for g in &groups {
        let mut row = Row::new(report, document.annex, g.collection, g.id, g.part);
        if g.meant {
            row.confirm(g.block, g.check, &g.inputs);
        } else {
            row.unverified(g.block, g.check, &g.inputs);
        }
    }
}
