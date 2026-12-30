import { readFileSync, writeFileSync } from "node:fs";
import { parsePatch, applyPatch, createTwoFilesPatch } from "diff";
const ticket=new URL("./",import.meta.url);
const path="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gesture-reduce/🦀️.rs";
const old=readFileSync(path,"utf8");
const ui=parsePatch(readFileSync(new URL("door-ui-draft.patch",ticket),"utf8")).find(p=>p.oldFileName===`a/${path}`);
if(!ui)throw Error("missing UI baseline");
const base=applyPatch(old,ui);if(base===false)throw Error("UI patch no longer applies");
let s=base;
function once(a:string,b:string){const parts=s.split(a);if(parts.length!==2)throw Error(`anchor count ${parts.length-1}: ${a.slice(0,100)}`);s=parts[0]+b+parts[1];}
function block(a:string,b:string,value:string){const x=s.indexOf(a),y=s.indexOf(b,x);if(x<0||y<0)throw Error(`block ${a}`);s=s.slice(0,x)+value+s.slice(y);}
once('use super::model_window::gestures::doors;', 'use super::model_window::gestures::doors::{self, OpeningKey};\n#[path = "🚪️bridge/🦀️.rs"]\npub(super) mod bridge;');
block('/// 🪟️ Selects authored aperture ring changes', 'impl Constructions {', `/// 🧩️ Places co-planar split rehosts after their new faces and before the original host event.
pub(super) fn ordered_edits(before: &Building, after: &Building) -> Result<Vec<Edit>, Fault> {
    let mut created = HashSet::new();
    let mut rehosted = HashSet::new();
    let mut ordered = Vec::new();
    for edit in after.edits(before) {
        if let Edit::CreateFace(face) = &edit { created.insert(face.id); }
        if let Edit::Vertices { face, .. } = &edit {
            let (Some(old_host), Some(new_host)) = (before.face(*face), after.face(*face)) else { return Err(invalid("The host disappeared.", "Die Wand ist verschwunden.")) };
            for previous in before.apertures.iter().filter(|row| row.surface == *face && row.authored && row.ring.len() >= 3) {
                let key = OpeningKey::of(previous);
                let Some(next) = bridge::opening(after, key)? else { continue };
                if next.surface == *face || next.ring != previous.ring || !next.authored { continue; }
                let Some(child) = after.face(next.surface) else { continue };
                if child.id >= NEW_ID && (child.like != Some(*face) || !created.contains(&child.id)) { continue; }
                let Some(frame) = super::model_window::gestures::geometry::Frame::of(&child.ring) else { continue };
                let same = old_host.ring.iter().chain(&new_host.ring).chain(&previous.ring).all(|point| { let distance = frame.height(*point); distance.is_finite() && distance.abs() <= crate::model::FENESTRATION_PLANE_TOLERANCE_M });
                if same && rehosted.insert(key) { ordered.push(Edit::Rehost { window: key, surface: child.id }); }
            }
        }
        if let Edit::Rehost { window, .. } = &edit { if rehosted.contains(window) { continue; } }
        ordered.push(edit);
    }
    Ok(ordered)
}

`);
once('fn mutations(before: &Building, after: &Building, view: &EnergyModelView<\'_>, rows: &crate::snapshot::state::EnergyRowsView<\'_>, locale: Locale) -> Vec<EnergyModelMutation> {','fn mutations(before: &Building, after: &Building, view: &EnergyModelView<\'_>, rows: &crate::snapshot::state::EnergyRowsView<\'_>, locale: Locale) -> Result<Vec<EnergyModelMutation>, Fault> {');
once('    let mut compound_windows = HashSet::new();\n    let mut early_removed = HashSet::new();','    let mut compound_windows = HashSet::new();\n    let mut emitted_hosts = HashSet::new();\n    let mut early_removed = HashSet::new();\n    let mut created_faces = HashMap::new();');
block('    let mint = |provisional:', '    for edit in ordered_edits', `    let mint = |provisional: u32, next: &mut u32, ids: &mut HashMap<u32, EntityId>| bridge::allocate(provisional, next, ids, view, rows);
    let known = |id: u32, ids: &HashMap<u32, EntityId>| bridge::resolve(id, ids);
`);
once('    for edit in ordered_edits(before, after) {','    for edit in ordered_edits(before, after)? {');
once('let id = mint(zone.id, &mut next, &mut ids);','let id = mint(zone.id, &mut next, &mut ids)?;');
once('let zone = known(face.zone, &ids);\n                let id = mint(face.id, &mut next, &mut ids);','let zone = known(face.zone, &ids)?;\n                let id = mint(face.id, &mut next, &mut ids)?;\n                created_faces.insert(face.id, id);');
block('            Edit::Vertices { face, ring } => {','            Edit::Disconnect(a, b) =>', `            Edit::Vertices { face, .. } => {
                if emitted_hosts.insert(face) { bridge::flush_host(before, after, face, &mut early_removed, &mut compound_windows, &mut steps)?; }
            },
            Edit::RemoveWindow(key) => { if !early_removed.contains(&key) { steps.push(bridge::delete(key)?); } },
            Edit::Rehost { window: key, surface } => {
                let host = bridge::resolve_host(surface, after, &created_faces, rows)?;
                steps.push(bridge::rehost(key, host)?);
            },
            Edit::Window { id: key, .. } => {
                if !compound_windows.contains(&key) {
                    let previous = bridge::opening(before, key)?.ok_or_else(|| invalid("The opening disappeared.", "Die Öffnung ist verschwunden."))?;
                    if emitted_hosts.insert(previous.surface) {
                        bridge::flush_host(before, after, previous.surface, &mut early_removed, &mut compound_windows, &mut steps)?;
                    }
                }
            }
            Edit::CreateWindow(opening) => {
                let host = bridge::resolve_host(opening.surface, after, &created_faces, rows)?;
                if opening.kind == doors::ApertureKind::Door {
                    steps.push(bridge::create_door(&opening, host, opening.id, &mut next, &mut ids, view, rows)?);
                } else {
                    let host = known(opening.surface, &ids)?;
                    let id = mint(opening.id, &mut next, &mut ids)?;
                    let (u_value, shgc, vlt, frame, divider, glazing) = glazed.as_ref().map_or((2.7, 0.7, 0.78, 0.0, 0.0, None), |window| (window.u_value_w_m2k, window.shgc, window.vlt, window.frame_conductance_w_k, window.divider_conductance_w_k, window.glazing_construction_id));
                    steps.push(crate::fenestration_mutations::create_fenestration(id, opening.name, host, u_value, shgc, vlt, opening.area, opening.height, opening.sill, frame, divider, 0.0, 0.0, 0.0, 0.0, glazing, None));
                    steps.push(crate::fenestration_geometry_mutations::replace_fenestration_vertices(id, opening.ring));
                }
            }
`);
for(const [a,b] of [['known(a, &ids)','known(a, &ids)?'],['known(b, &ids)','known(b, &ids)?'],['known(other, &ids)','known(other, &ids)?'],['known(face, &ids)','known(face, &ids)?']]){s=s.replaceAll(a,b)}
once('    steps\n}\n\nfn footprint','    Ok(steps)\n}\n\nfn footprint');
once('    let artifact_mutations = after.map_or_else(Vec::new, |after| mutations(&before, &after, &model, &rows, locale));','    let artifact_mutations = match after { Some(after) => mutations(&before, &after, &model, &rows, locale)?, None => Vec::new() };');
once('Aperture { id, surface: 1, name: String::new(),', 'Aperture { kind: doors::ApertureKind::Window, id, surface: 1, name: String::new(),');
once('let selected = compound_apertures(&before, &after, 1);','let selected = bridge::compound(&before, &after, 1).unwrap();');
once('assert_eq!(selected.len(), 1);','assert_eq!(selected.len(), 2);');
once('assert!(compound_apertures(&before, &after, 2).is_empty());','assert_eq!(selected[1].id.0, 5);\n        assert_eq!(selected[1].new_area_m2, Some(2.0));\n        assert!(bridge::compound(&before, &after, 2).unwrap().is_empty());');
s=s.replaceAll('ordered_edits(&before, &after);','ordered_edits(&before, &after).unwrap();').replaceAll('ordered_edits(&before, &matched.building);','ordered_edits(&before, &matched.building).unwrap();').replaceAll('window: 2,','window: OpeningKey::Window(2),').replace('matched.building.aperture(2).unwrap().surface','matched.building.aperture_key(OpeningKey::Window(2)).unwrap().surface');
writeFileSync(new URL('door-gesture-integration-draft.patch',ticket),createTwoFilesPatch(`a/${path}`,`b/${path}`,base,s,'',''));
