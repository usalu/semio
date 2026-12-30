//! 📏️ Lengths no structure can have (zero, negative, very large): the document is evaluated and drawn without a crash, and nothing stands on a host without a length. See [`super::layout::laid_out`].

use super::*;
use super::unit::filed;
use scene::projection_kit::test_support::revision;
use scene::tessellation::{Lod, Tessellate, Tolerance};
use scene::{Annotation, Validate};

/// 🧊️ The most vertices any document may put into the 3D view: about 20 MB of positions, normals and triangles, a twelfth of the 256 MiB aimed at for a browser tab.
pub(super) const MOST_VERTICES: usize = 400_000;

pub(super) fn vertices_of(scene: &StructuralScene) -> usize {
    scene.entities.iter().map(|entity| entity.geometry.mesh(Tolerance::default(), Lod::Lod2).positions.len()).sum()
}

pub(super) const LENGTHS: [f64; 3] = [0.0, -2.0, 1.0e6];

pub(super) type Edit = fn(&mut En1999Snapshot, f64);

pub(super) const EDITS: [(&str, Edit); 18] = [
    ("characteristic actions", |d, v| {
        let actions = d.members.iter_mut().flat_map(|m| &mut m.actions).chain(d.connections.iter_mut().flat_map(|c| &mut c.actions)).chain(d.cold_formed.iter_mut().flat_map(|s| &mut s.actions)).chain(d.shells.iter_mut().flat_map(|s| &mut s.actions));
        actions.for_each(|a| (a.g_k_line, a.q_k_line, a.n_k, a.v_y_k, a.v_z_k, a.m_y_k, a.m_z_k) = (v, v, v, v, v, v, v));
        d.patch_loads.iter_mut().for_each(|l| l.load = v);
    }),
    ("member length", |d, v| d.members.iter_mut().for_each(|m| m.length = v)),
    ("member buckling lengths", |d, v| d.members.iter_mut().for_each(|m| (m.buckling_length_y, m.buckling_length_z, m.buckling_length_t) = (v, v, v))),
    ("member lateral-torsional length", |d, v| d.members.iter_mut().for_each(|m| m.ltb_length = v)),
    ("member bearing length and weld offset", |d, v| d.members.iter_mut().for_each(|m| (m.bearing_length, m.transverse_weld_offset) = (v, v))),
    ("section dimensions", |d, v| d.sections.iter_mut().for_each(|s| (s.height, s.width, s.flange_thickness, s.web_thickness, s.outer_diameter) = (v, v, v, v, v))),
    ("plate elements", |d, v| d.sections.iter_mut().flat_map(|s| &mut s.elements).for_each(|e| (e.width, e.thickness, e.weld_position, e.edge_stiffener_depth, e.edge_stiffener_thickness) = (v, v, v, v, v))),
    ("bolt group", |d, v| d.connections.iter_mut().for_each(|c| (c.bolts.diameter, c.bolts.edge_distance, c.bolts.pitch, c.bolts.gauge, c.bolts.plate_thickness, c.load_eccentricity, c.hole_stagger) = (v, v, v, v, v, v, v))),
    ("weld group", |d, v| d.connections.iter_mut().for_each(|c| (c.welds.throat, c.welds.length, c.welds.haz_extent) = (v, v, v))),
    ("weld runs", |d, v| d.weld_runs.iter_mut().for_each(|r| (r.start, r.length, r.offset, r.throat, r.haz_extent) = (v, v, v, v, v))),
    ("sheet span", |d, v| d.cold_formed.iter_mut().for_each(|s| s.span = v)),
    ("sheet width and thickness", |d, v| d.cold_formed.iter_mut().for_each(|s| (s.width, s.thickness) = (v, v))),
    ("sheet profiles and insulations", |d, v| {
        d.sheet_profiles.iter_mut().for_each(|p| (p.pitch, p.top_flange, p.bottom_flange, p.web_height) = (v, v, v, v));
        d.fire_insulations.iter_mut().for_each(|i| i.thickness = v);
    }),
    ("shell length", |d, v| d.shells.iter_mut().for_each(|s| s.length = v)),
    ("shell radius and thickness", |d, v| d.shells.iter_mut().for_each(|s| (s.radius, s.thickness) = (v, v))),
    ("sites and patch loads", |d, v| {
        d.fatigue_categories.iter_mut().for_each(|c| c.location_x = v);
        d.patch_loads.iter_mut().for_each(|l| (l.x, l.bearing_length, l.web_height, l.corner_radius) = (v, v, v, v));
    }),
    ("stiffeners", |d, v| {
        d.ring_stiffeners.iter_mut().for_each(|r| (r.x, r.depth, r.thickness) = (v, v, v));
        d.transverse_stiffeners.iter_mut().for_each(|s| (s.position, s.width, s.thickness) = (v, v, v));
    }),
    ("outline and placements", |d, v| {
        d.outline_vertices.iter_mut().for_each(|p| (p.y, p.z) = (v, v));
        d.placements.iter_mut().for_each(|p| (p.x, p.y, p.z) = (v, v, v));
    }),
];

/// 🎬️ Evaluates and draws the document, builds every diagram and grip, and drags each grip past both ends of its range.
fn rendered(what: &str, document: &En1999Snapshot) -> StructuralScene {
    let report = filed(document);
    let scene = project(&SceneInput { document, report: &report, placements: &[], revision: revision() });
    let senseless = |utilization: f64| !(utilization.is_finite() && utilization >= 0.0);
    let wrong: Vec<String> = report.checks.iter().filter(|check| senseless(check.utilization) || check.stations.iter().any(|station| senseless(station.utilization))).map(|check| format!("{} = {}", check.id, check.utilization)).collect();
    assert!(wrong.is_empty(), "{what}: a negative or undefined utilisation counts as met: {}", wrong.join(", "));
    let vertices = vertices_of(&scene);
    assert!(vertices <= MOST_VERTICES, "{what}: {vertices} vertices");
    diagrams(document, &report, None);
    let selection: Vec<EntityRef> = entities_of(document).into_iter().chain(scene.entities.iter().map(|e| e.entity.clone())).collect();
    for handle in handles(document, &[], &selection) {
        let limits = handle.limits.as_ref().unwrap_or_else(|| panic!("{what}: {} has no limits", handle.id));
        assert!(limits.min <= limits.max, "{what}: {} has the range {}..{}", handle.id, limits.min, limits.max);
        for s in [-1.0e9, 0.0, 1.0e9] {
            assert!(!handle.writes_at(s).is_empty(), "{what}: {} writes nothing", handle.id);
        }
    }
    scene
}

#[test]
fn every_length_can_be_zero_negative_or_very_large_without_a_crash() {
    for (field, edit) in EDITS {
        for value in LENGTHS {
            let mut document = En1999Snapshot::full_showcase();
            edit(&mut document, value);
            rendered(&format!("{field} = {value}"), &document);
        }
    }
}

#[test]
fn nothing_stands_on_a_member_or_sheet_without_a_length() {
    let mut document = En1999Snapshot::full_showcase();
    let (member, sheet) = (document.members[0].id.clone(), document.cold_formed[0].id.clone());
    let mut on_sheet = document.patch_loads[0].clone();
    document.fatigue_categories[0].member_id = member.clone();
    document.weld_runs[0].member_id = member.clone();
    document.patch_loads[0].subject_id = member.clone();
    (on_sheet.id, on_sheet.subject_id) = ("patch-on-sheet".into(), sheet.clone());
    document.patch_loads.push(on_sheet);
    let (site, run, patch) = (document.fatigue_categories[0].id.clone(), document.weld_runs[0].id.clone(), document.patch_loads[0].id.clone());
    for value in [0.0, -2.0] {
        let mut refused = document.clone();
        refused.members[0].length = value;
        refused.cold_formed[0].span = value;
        let scene = rendered(&format!("length and span = {value}"), &refused);
        assert_eq!(scene.validate(), Ok(()), "length and span = {value}");
        for id in [&member, &sheet, &site, &run, &patch, &"patch-on-sheet".to_owned()] {
            assert!(!scene.entities.iter().any(|e| e.entity.id == *id), "{id} is drawn with a host length of {value}");
        }
        let layout = Layout::of(&refused, &[]);
        assert_eq!(layout.member(&member).map(|pose| pose.length), Some(0.0));
        assert!(layout.host(&member).is_none());
    }
}

#[test]
fn a_weld_run_behind_the_member_end_offers_no_reversed_length_grip() {
    let mut document = En1999Snapshot::full_showcase();
    let run = document.weld_runs.iter().position(|r| r.direction != model::WeldDirection::Transverse).expect("a longitudinal run");
    let id = document.weld_runs[run].id.clone();
    let length = document.members.iter().find(|m| m.id == document.weld_runs[run].member_id).expect("the member of the run").length;
    document.weld_runs[run].start = length + 1.0;
    rendered("weld run behind the member end", &document);
    let grips = handles::ids(&document, &Layout::of(&document, &[]), &id);
    assert!(!grips.contains(&format!("{id}:length")), "{grips:?}");
}

#[test]
fn a_dense_row_of_restraints_or_ribs_is_not_drawn_one_by_one() {
    let mut document = En1999Snapshot::full_showcase();
    document.members.iter_mut().for_each(|m| (m.restrained_ltb, m.ltb_length) = (false, 1.0e-5));
    document.cold_formed.iter_mut().for_each(|s| s.width = 1.0e6);
    let scene = rendered("dense rows", &document);
    for id in [&document.members.iter().find(|m| !m.restrained_ltb).expect("a member").id, &document.sheet_profiles[0].sheet_id] {
        let text = label(&scene, &format!("{id}:label"));
        assert!(text.en.contains("outside the range of our model") && text.de.contains("außerhalb des Bereichs unseres Modells"), "{id}: {}", text.en);
    }
}

#[test]
fn a_member_with_more_restraints_than_drawn_says_how_many_it_has() {
    let mut document = En1999Snapshot::compliant_roof_purlin();
    let id = document.members[0].id.clone();
    for (fields, drawn, note) in [(13.0, 12, None), (14.0, 12, Some(13)), (40.0, 12, Some(39))] {
        let member = &mut document.members[0];
        (member.restrained_ltb, member.length, member.ltb_length) = (false, 0.5 * fields, 0.5);
        let scene = rendered(&format!("{fields} fields between restraints"), &document);
        assert_eq!(scene.entities.iter().filter(|e| e.entity.id.starts_with(&format!("{id}:restraint-"))).count(), drawn);
        let text = label(&scene, &format!("{id}:label"));
        match note {
            Some(count) => assert!(text.en.contains(&format!("shows 12 of {count} lateral restraints")) && text.de.contains(&format!("zeigt 12 von {count} seitlichen Halterungen")), "{}", text.en),
            None => assert!(!text.en.contains("lateral restraints") && !text.de.contains("Halterungen"), "{}", text.en),
        }
    }
}

#[test]
fn a_plate_with_more_half_waves_than_drawn_says_how_many_it_has() {
    let mut document = En1999Snapshot::noncompliant_multi_fail();
    let plate = document.sections[0].elements[0].width;
    for (count, noted) in [(12, false), (13, true), (1000, true)] {
        document.members[0].length = f64::from(count) * plate;
        let scene = rendered(&format!("{count} half waves"), &document);
        assert!(scene.entities.iter().any(|e| e.entity.id == "beam-fail:effective" && e.appearance.deformation.is_some()), "{count} half waves: no buckling shape");
        let texts: Vec<&LocalizedCopy> = scene.annotations.iter().filter_map(|a| match a { Annotation::Leader { id, text, .. } if id.starts_with("beam-fail:rho-") => Some(text), _ => None }).collect();
        let (en, de) = (format!("buckling shape shows 12 of {count} half waves"), format!("Beulform zeigt 12 von {count} Halbwellen"));
        assert_eq!(texts.iter().filter(|t| t.en.ends_with(&en) && t.de.ends_with(&de)).count(), usize::from(noted), "{count} half waves: {texts:?}");
        assert_eq!(texts.iter().filter(|t| t.en.contains("half waves") || t.de.contains("Halbwellen")).count(), usize::from(noted), "{count} half waves: {texts:?}");
    }
}

#[test]
fn a_section_with_more_vertices_than_grips_says_how_many_it_has() {
    for (count, gripped) in [(24, 24), (25, 24), (1000, 24)] {
        let mut document = En1999Snapshot::compliant_roof_purlin();
        let (member, section) = (document.members[0].id.clone(), document.members[0].section_id.clone());
        document.outline_vertices = (0..count)
            .map(|k| (k, std::f64::consts::TAU * f64::from(k) / f64::from(count)))
            .map(|(k, angle)| model::SectionVertex { id: format!("v{k}"), section_id: section.clone(), ring: model::OutlineRing::Outer, element_id: String::new(), y: 0.05 * angle.cos(), z: 0.05 * angle.sin() })
            .collect();
        let scene = rendered(&format!("{count} outline vertices"), &document);
        let grips = handles::ids(&document, &Layout::of(&document, &[]), &member).iter().filter(|id| id.contains(":vertex-")).count();
        assert_eq!(grips, 2 * gripped, "{count} outline vertices");
        let text = label(&scene, &format!("{member}:label"));
        let (en, de) = (format!("grips on 24 of {count} outline vertices"), format!("Griffe an 24 von {count} Umrissknoten"));
        assert_eq!((text.en.contains(&en), text.de.contains(&de)), (count > 24, count > 24), "{}", text.en);
        assert_eq!((text.en.contains("grips"), text.de.contains("Griffe")), (count > 24, count > 24), "{}", text.en);
    }
}

fn label(scene: &StructuralScene, id: &str) -> LocalizedCopy {
    scene.annotations.iter().find_map(|a| match a { Annotation::Label { id: found, text, .. } if found == id => Some(text.clone()), _ => None }).unwrap_or_else(|| panic!("label {id}"))
}

#[test]
fn every_count_and_duration_is_evaluated_and_drawn_within_the_time_budget() {
    let budget = std::time::Duration::from_secs(60);
    for method in [model::FastenerForceMethod::Elastic, model::FastenerForceMethod::InstantaneousCentre] {
        for count in [0, 1, checks::joints::MAX_FASTENER_LINES, checks::joints::MAX_FASTENER_LINES + 1, 1_000_000_000, u32::MAX] {
            let mut document = En1999Snapshot::full_showcase();
            document.connections.iter_mut().for_each(|c| (c.force_method, c.load_eccentricity, c.bolts.rows, c.bolts.bolts_per_row) = (method, 0.05, count, count));
            let started = std::time::Instant::now();
            let scene = rendered(&format!("{count} rows and bolts per row"), &document);
            assert!(started.elapsed() < budget, "{count} rows and bolts per row take {:?}", started.elapsed());
            let conn = document.connections.iter().find(|c| c.kind != model::ConnectionKind::Welded).expect("a connection with fasteners");
            if count > checks::joints::MAX_FASTENER_LINES {
                let text = label(&scene, &format!("{}:not-drawn", conn.id));
                assert!(text.en.contains("outside the range of our model") && text.de.contains("außerhalb des Bereichs unseres Modells"));
            }
        }
    }
    for duration in [0.0, 1.0, checks::part_1_2::MAX_FIRE_DURATION_S, 1.0e9, f64::MAX] {
        let mut document = En1999Snapshot::full_showcase();
        document.fire_scenarios.iter_mut().for_each(|f| f.duration_s = duration);
        let started = std::time::Instant::now();
        let scene = rendered(&format!("fire duration = {duration}"), &document);
        assert!(started.elapsed() < budget, "a fire duration of {duration} s takes {:?}", started.elapsed());
        if duration > checks::part_1_2::MAX_FIRE_DURATION_S {
            let text = label(&scene, &format!("{}:not-drawn", document.fire_scenarios[0].id));
            assert!(text.en.contains("outside the range of our model") && text.de.contains("außerhalb des Bereichs unseres Modells"));
        }
    }
}

#[test]
fn no_shipped_document_and_no_bolt_group_needs_more_vertices_than_allowed() {
    for (name, document) in super::unit::shipped() {
        let vertices = vertices_of(&live_scene_of(&document, &filed(&document)));
        assert!(vertices <= MOST_VERTICES, "{name}: {vertices} vertices");
    }
    let bolted = |count: u32| {
        let mut document = En1999Snapshot::full_showcase();
        document.connections.iter_mut().for_each(|c| (c.bolts.rows, c.bolts.bolts_per_row) = (count, count));
        document.connections.iter_mut().for_each(|c| c.load_eccentricity = 0.05);
        let scene = rendered(&format!("{count} × {count} bolts"), &document);
        for conn in &document.connections {
            let arrows = scene.entities.iter().filter(|e| e.entity.id.starts_with(&format!("{}:fastener-force:", conn.id))).count();
            let bolts = (count * count) as usize;
            if arrows == 0 { continue; }
            assert_eq!(arrows, bolts.min(connections::MAX_FORCE_ARROWS), "{}", conn.id);
            let note = scene.annotations.iter().find_map(|a| match a { Annotation::Label { id, text, .. } if *id == format!("{}:forces-drawn", conn.id) => Some(text), _ => None });
            assert_eq!(note.is_some_and(|text| text.en.ends_with(&format!("32 most loaded of {bolts} fasteners")) && text.de.ends_with(&format!("32 höchstbelasteten von {bolts} Verbindungsmitteln"))), bolts > connections::MAX_FORCE_ARROWS, "{}", conn.id);
        }
        (vertices_of(&scene), scene.entities.iter().filter(|e| e.entity.id.contains(":fastener-force:")).count())
    };
    let most = bolted(checks::joints::MAX_FASTENER_LINES);
    let few = bolted(2);
    assert!(few.0 < most.0 && few.1 > 0 && most == bolted(12), "{few:?} for 4 and {most:?} for 900 bolts per connection");
}
