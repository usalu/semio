//! 🚫️ Entries of EN 1999 that cannot be negative (sizes, cycle numbers, slopes): the one place that refuses them. A row that reads such an entry is not calculated; it is replaced by one failing row that names the field. Positions along a part, forces and temperatures keep their sign and are judged by their own checks, and a buckling length of zero or below stands for the system length.

use super::*;
use semio_s_plugin_norm_compliance::CheckStatus;

//#region 🔖️ComplianceHelpers
/// 🚫️ One negative entry: its document path, the id of the row that holds it and its value.
#[derive(Clone, Debug, PartialEq)]
pub struct NegativeInput {
    pub path: String,
    pub owner: String,
    pub value: f64,
}

fn negatives(collection: &str, owner: &str, entries: &[(&str, f64)]) -> Vec<NegativeInput> {
    entries.iter().filter(|(_, value)| *value < 0.0).map(|(field, value)| NegativeInput { path: format!("{collection}[id={owner}].{field}"), owner: owner.to_owned(), value: *value }).collect()
}

fn of_section(s: &AluminiumSection) -> Vec<NegativeInput> {
    let mut out = negatives("sections", &s.id, &[("height", s.height), ("width", s.width), ("flangeThickness", s.flange_thickness), ("webThickness", s.web_thickness), ("outerDiameter", s.outer_diameter)]);
    for e in &s.elements {
        for (field, value) in [("width", e.width), ("thickness", e.thickness), ("weldPosition", e.weld_position), ("edgeStiffenerDepth", e.edge_stiffener_depth), ("edgeStiffenerThickness", e.edge_stiffener_thickness)] {
            out.extend(negatives("sections", &s.id, &[(format!("elements[id={}].{field}", e.id).as_str(), value)]));
        }
    }
    out
}

fn of_member(doc: &En1999Snapshot, m: &AluminiumMember) -> Vec<NegativeInput> {
    let own = negatives("members", &m.id, &[("length", m.length), ("c1", m.c1), ("bearingLength", m.bearing_length), ("transverseWeldOffset", m.transverse_weld_offset)]);
    own.into_iter().chain(doc.sections.iter().find(|s| s.id == m.section_id).map(of_section).unwrap_or_default()).collect()
}

fn of_member_id(doc: &En1999Snapshot, id: &str) -> Vec<NegativeInput> {
    doc.members.iter().find(|m| m.id == id).map(|m| of_member(doc, m)).unwrap_or_default()
}

fn of_connection(doc: &En1999Snapshot, c: &AluminiumConnection) -> Vec<NegativeInput> {
    use semio_s_artifact_norm_en1999_model::ConnectionKind as K;
    let (b, w) = (&c.bolts, &c.welds);
    let mut entries = vec![("bolts.plateThickness", b.plate_thickness)];
    if c.kind != K::Welded { entries.extend([("bolts.diameter", b.diameter), ("bolts.edgeDistance", b.edge_distance), ("bolts.pitch", b.pitch), ("bolts.gauge", b.gauge), ("holeStagger", c.hole_stagger)]); }
    if matches!(c.kind, K::Welded | K::Combined) { entries.extend([("welds.throat", w.throat), ("welds.length", w.length), ("welds.betaW", w.beta_w), ("welds.hazExtent", w.haz_extent)]); }
    let length = doc.members.iter().find(|m| m.id == c.member_id).map(|m| negatives("members", &m.id, &[("length", m.length)])).unwrap_or_default();
    negatives("connections", &c.id, &entries).into_iter().chain(length).collect()
}

fn of_detail(f: &FatigueDetail) -> Vec<NegativeInput> {
    negatives("fatigueDetails", &f.id, &[("deltaSigmaC", f.delta_sigma_c), ("nCycles", f.n_cycles), ("m1", f.m1), ("m2", f.m2)])
}

fn of_sheet(doc: &En1999Snapshot, s: &ColdFormedSheet) -> Vec<NegativeInput> {
    let profile = doc.sheet_profiles.iter().find(|p| p.sheet_id == s.id).map(|p| negatives("sheetProfiles", &p.id, &[("pitch", p.pitch), ("topFlange", p.top_flange), ("bottomFlange", p.bottom_flange), ("webHeight", p.web_height)])).unwrap_or_default();
    negatives("coldFormed", &s.id, &[("thickness", s.thickness), ("width", s.width), ("span", s.span)]).into_iter().chain(profile).collect()
}

fn of_shell(s: &AluminiumShell) -> Vec<NegativeInput> {
    negatives("shells", &s.id, &[("radius", s.radius), ("thickness", s.thickness), ("length", s.length)])
}

/// 🔎️ The id of row `index` of the unit `tag` with every negative entry its checks read; `None` for a row without checks of its own or beyond the list.
fn read_by(doc: &En1999Snapshot, tag: &str, index: usize) -> Option<(String, Vec<NegativeInput>)> {
    Some(match tag {
        "members" => doc.members.get(index).map(|m| (m.id.clone(), of_member(doc, m)))?,
        "connections" => doc.connections.get(index).map(|c| (c.id.clone(), of_connection(doc, c)))?,
        "fireScenarios" => {
            let f = doc.fire_scenarios.get(index)?;
            let cover = doc.fire_insulations.iter().find(|i| i.fire_id == f.id).map(|i| negatives("fireInsulations", &i.id, &[("thickness", i.thickness), ("conductivity", i.conductivity), ("specificHeat", i.specific_heat), ("density", i.density)])).unwrap_or_default();
            (f.id.clone(), [negatives("fireScenarios", &f.id, &[("durationS", f.duration_s)]), cover, of_member_id(doc, &f.member_id)].concat())
        }
        "fatigueDetails" => {
            let spectrum = part_1_3::spectrum_groups(&doc.fatigue_details).into_iter().find(|group| group.contains(&index))?;
            (doc.fatigue_details[index].id.clone(), spectrum.into_iter().flat_map(|row| of_detail(&doc.fatigue_details[row])).collect())
        }
        "fatigueCategories" => {
            let c = doc.fatigue_categories.get(index)?;
            let blocks = doc.fatigue_details.iter().filter(|f| f.member_id == c.member_id && f.detail_category == c.detail_category).flat_map(of_detail);
            (c.id.clone(), negatives("fatigueCategories", &c.id, &[("m1", c.m1), ("m2", c.m2)]).into_iter().chain(blocks).collect())
        }
        "patchLoads" => {
            let p = doc.patch_loads.get(index)?;
            let web = doc.cold_formed.iter().find(|s| s.id == p.subject_id).map_or_else(|| of_member_id(doc, &p.subject_id), |s| of_sheet(doc, s));
            (p.id.clone(), negatives("patchLoads", &p.id, &[("bearingLength", p.bearing_length), ("webHeight", p.web_height), ("webAngle", p.web_angle), ("cornerRadius", p.corner_radius)]).into_iter().chain(web).collect())
        }
        "ringStiffeners" => {
            let r = doc.ring_stiffeners.get(index)?;
            (r.id.clone(), negatives("ringStiffeners", &r.id, &[("depth", r.depth), ("thickness", r.thickness)]).into_iter().chain(doc.shells.iter().filter(|s| s.id == r.shell_id).flat_map(of_shell)).collect())
        }
        "transverseStiffeners" => {
            let s = doc.transverse_stiffeners.get(index)?;
            (s.id.clone(), [negatives("transverseStiffeners", &s.id, &[("width", s.width), ("thickness", s.thickness)]), of_member_id(doc, &s.girder_id)].concat())
        }
        "coldFormed" => doc.cold_formed.get(index).map(|s| (s.id.clone(), of_sheet(doc, s)))?,
        "shells" => doc.shells.get(index).map(|s| (s.id.clone(), of_shell(s)))?,
        "weldRuns" => doc.weld_runs.get(index).map(|r| (r.id.clone(), of_member_id(doc, &r.member_id)))?,
        "sectionOutlines" => doc.sections.get(index).map(|s| (s.id.clone(), of_section(s)))?,
        _ => return None,
    })
}

fn rule_of(tag: &str) -> (&'static str, ClauseId) {
    let (part, clause) = match tag {
        "connections" => ("1", "8.5"),
        "fireScenarios" => ("2", "4.2"),
        "fatigueDetails" | "fatigueCategories" => ("3", "7.1"),
        "coldFormed" => ("4", "5.4"),
        "shells" | "ringStiffeners" => ("5", "5.3"),
        "patchLoads" => ("1", "6.7.5"),
        "transverseStiffeners" => ("1", "6.7.6"),
        _ => ("1", "6.1.4"),
    };
    let din = match part { "2" => "DIN EN 1999-1-2", "3" => "DIN EN 1999-1-3", "4" => "DIN EN 1999-1-4", "5" => "DIN EN 1999-1-5", _ => "DIN EN 1999-1-1" };
    (din, ClauseId::new(format!("EN 1999-1-{part}"), format!("§{clause}"), clause))
}

/// 🚫️ The row that stands for all checks of row `index` of the unit `tag` while they would read a negative entry: it fails, names every such field and proposes no value; `None` while there is none.
pub fn refused_row(doc: &En1999Snapshot, tag: &str, index: usize) -> Option<CheckResult> {
    let (owner, found) = read_by(doc, tag, index)?;
    let first = found.first()?;
    let title = loc("Entry that cannot be negative", "Eingabe, die nicht negativ sein kann");
    let (part, clause) = rule_of(tag);
    let names: Vec<(String, String)> = found.iter().map(|n| field_name(&n.path)).collect();
    let en = found.iter().zip(&names).map(|(n, name)| format!("'{}' of '{}' is {}", name.0, n.owner, n.value)).collect::<Vec<_>>().join("; ");
    let de = found.iter().zip(&names).map(|(n, name)| format!("'{}' von '{}' ist {}", name.1, n.owner, semio_s_plugin_norm_compliance::german_number(n.value))).collect::<Vec<_>>().join("; ");
    let subject = |path: &str| SubjectRef::new(&owner, path.to_owned(), title.clone());
    let row = CheckResult::assess(format!("en1999.ref.input.negative-{tag}.{owner}"), part, clause, subject(&first.path), title.clone())
        .status(CheckStatus::Fail)
        .annex(doc.annex)
        .explanation(loc(&format!("{en}. This entry cannot be negative, so nothing of '{owner}' is calculated."), &format!("{de}. Diese Eingabe kann nicht negativ sein, daher wird für '{owner}' nichts berechnet.")));
    Some(found.iter().zip(&names).fold(row, |row, (n, name)| row.remedy(Remedy::advisory(subject(&n.path), loc(&format!("Enter '{}' of '{}' with a value that is not negative.", name.0, n.owner), &format!("'{}' von '{}' mit einem nicht negativen Wert eingeben.", name.1, n.owner))))).build())
}

/// 🚫️ Whether any row of the document reads a negative entry.
pub fn has_refused_rows(doc: &En1999Snapshot) -> bool {
    [
        ("members", doc.members.len()), ("connections", doc.connections.len()), ("fireScenarios", doc.fire_scenarios.len()), ("fatigueDetails", doc.fatigue_details.len()), ("fatigueCategories", doc.fatigue_categories.len()), ("patchLoads", doc.patch_loads.len()),
        ("ringStiffeners", doc.ring_stiffeners.len()), ("transverseStiffeners", doc.transverse_stiffeners.len()), ("coldFormed", doc.cold_formed.len()), ("shells", doc.shells.len()), ("weldRuns", doc.weld_runs.len()), ("sectionOutlines", doc.sections.len()),
    ]
    .into_iter()
    .any(|(tag, rows)| (0..rows).any(|index| read_by(doc, tag, index).is_some_and(|(_, found)| !found.is_empty())))
}
//#endregion 🔖️ComplianceHelpers
