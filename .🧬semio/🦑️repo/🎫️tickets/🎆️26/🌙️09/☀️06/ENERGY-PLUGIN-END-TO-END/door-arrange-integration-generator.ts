import { readFileSync, writeFileSync } from "node:fs";
import { createTwoFilesPatch } from "diff";
const ticket=new URL("./",import.meta.url),path="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️arrange-reduce/🦀️.rs";
const old=readFileSync(path,"utf8");let s=old;
function once(a:string,b:string){const parts=s.split(a);if(parts.length!==2)throw Error(`anchor count ${parts.length-1}: ${a.slice(0,100)}`);s=parts[0]+b+parts[1];}
function block(a:string,b:string,value:string){const x=s.indexOf(a),y=s.indexOf(b,x);if(x<0||y<0)throw Error(`block ${a}`);s=s.slice(0,x)+value+s.slice(y);}
once('use super::gesture_reduce::building;', 'use super::gesture_reduce::{building, bridge};\nuse super::model_window::gestures::doors::{ApertureKind, OpeningKey};\nuse super::model_window::gestures::building::NEW_ID;');
block('fn outside(boundary:', '/// 🧾️ The mutations of one arrangement', `fn outside(boundary: Boundary, known: impl Fn(u32) -> Result<EntityId, Fault>) -> Result<(OutsideBoundary, Option<EntityId>), Fault> {
    Ok(match boundary {
        Boundary::Outdoor => (OutsideBoundary::OutdoorAir, None),
        Boundary::Ground => (OutsideBoundary::Ground, None),
        Boundary::OtherSide => (OutsideBoundary::OtherSideTemperature, None),
        Boundary::Adiabatic => (OutsideBoundary::Adiabatic, None),
        Boundary::Interzone(other) => (OutsideBoundary::Interzone(known(other)?), Some(known(other)?)),
    })
}

fn check_allocated(id: u32, allocated: &mut HashSet<u32>, view: &EnergyModelView<'_>, rows: &crate::snapshot::state::EnergyRowsView<'_>) -> Result<EntityId, Fault> {
    let used = id == 0 || id >= NEW_ID || allocated.contains(&id) || rows.doors.iter().any(|row| row.id.0 == id) || catalogue::families().iter().filter(|family| family.id_space == "entity").any(|family| catalogue::ids(view, &family.family).any(|old| old == id));
    if used { return Err(refusal("app.command.invalid-payload", "No unique document identity is available.", "Keine eindeutige Dokumentidentität ist verfügbar.")); }
    allocated.insert(id);
    Ok(EntityId(id))
}

fn remember(id: u32, provisional: u32, ids: &mut HashMap<u32, EntityId>, allocated: &mut HashSet<u32>, view: &EnergyModelView<'_>, rows: &crate::snapshot::state::EnergyRowsView<'_>) -> Result<EntityId, Fault> {
    if provisional < NEW_ID || ids.contains_key(&provisional) { return Err(refusal("app.command.invalid-payload", "The planned identity is invalid.", "Die geplante Identität ist ungültig.")); }
    let id = check_allocated(id, allocated, view, rows)?;
    ids.insert(provisional, id);
    Ok(id)
}

`);
once("fn spell(view: &EnergyModelView<'_>, before: &Building, arranged: &Arranged)","fn spell(view: &EnergyModelView<'_>, rows: &crate::snapshot::state::EnergyRowsView<'_>, before: &Building, arranged: &Arranged)");
once('let mut ids: HashMap<u32, u32> = HashMap::new();','let mut ids: HashMap<u32, EntityId> = HashMap::new();\n    let mut created_faces = HashMap::new();\n    let mut allocated = HashSet::new();\n    let mut emitted_hosts = HashSet::new();');
once('let known = |id: u32, ids: &HashMap<u32, u32>| EntityId(ids.get(&id).copied().unwrap_or(id));','let known = |id: u32, ids: &HashMap<u32, EntityId>| bridge::resolve(id, ids);');
once('for edit in super::gesture_reduce::ordered_edits(before, after) {','for edit in super::gesture_reduce::ordered_edits(before, after)? {');
once('ids.insert(zone.id, id);','remember(id, zone.id, &mut ids, &mut allocated, view, rows)?;');
once('put(&mut source.values, "zoneId", uint(known(face.zone, &ids).0));','put(&mut source.values, "zoneId", uint(known(face.zone, &ids)?.0));');
once('outside(face.boundary, |id| known(id, &ids)).0.kind().to_value()','outside(face.boundary, |id| known(id, &ids))?.0.kind().to_value()');
once('ids.insert(face.id, id);','let id = remember(id, face.id, &mut ids, &mut allocated, view, rows)?;\n                created_faces.insert(face.id, id);');
block('            Edit::CreateWindow(window) => {','            Edit::Disconnect(a, b) =>', `            Edit::CreateWindow(opening) => {
                let key = OpeningKey::of(&opening);
                let source_key = arranged.openings.iter().find(|(copy, _)| *copy == key).map(|(_, source)| *source).ok_or_else(|| refusal("app.command.invalid-payload", "The copied opening has no source.", "Die kopierte Öffnung hat keine Quelle."))?;
                let (family, source_id) = match source_key { OpeningKey::Window(id) if opening.kind == ApertureKind::Window => ("fenestrations", id), OpeningKey::Door(id) if opening.kind == ApertureKind::Door => ("doors", id), _ => return Err(refusal("app.command.invalid-payload", "The copied opening family is inconsistent.", "Die Familie der kopierten Öffnung stimmt nicht überein.")) };
                if let OpeningKey::Door(id) = source_key {
                    let mut matches = rows.doors.iter().filter(|row| row.id.0 == id);
                    let source = matches.next().ok_or_else(|| refusal("app.command.invalid-payload", "The copied door does not exist.", "Die kopierte Tür existiert nicht."))?;
                    if matches.next().is_some() || !bridge::valid_assembly(source.construction_id, false, rows) { return Err(refusal("app.command.invalid-payload", "The copied door construction is invalid.", "Die Konstruktion der kopierten Tür ist ungültig.")); }
                }
                let mut source = stored_by_id(view, family, source_id)?;
                let host = bridge::resolve_host(opening.surface, after, &created_faces, rows)?;
                put(&mut source.values, "surfaceId", uint(host.id().0));
                put(&mut source.values, "verticesM", ring_value(if opening.authored { &opening.ring } else { &[] }));
                put(&mut source.values, "areaM2", DslValue::float(opening.area));
                put(&mut source.values, "heightM", DslValue::float(opening.height));
                put(&mut source.values, "sillHeightM", DslValue::float(opening.sill));
                let allocated = draft.add(family, &source.name, "", &source.values).map_err(invalid)?;
                let id = remember(allocated, opening.id, &mut ids, &mut allocated, view, rows)?;
                if opening.kind == ApertureKind::Window && opening.authored { draft.steps.push(crate::fenestration_geometry_mutations::replace_fenestration_vertices(id, opening.ring)); }
            }
            Edit::Vertices { face, .. } => {
                if emitted_hosts.insert(face) { bridge::flush_host(before, after, face, &mut early_removed, &mut compound_windows, &mut draft.steps)?; }
            },
            Edit::Window { id: key, .. } => {
                if !compound_windows.contains(&key) {
                    let old = bridge::opening(before, key)?.ok_or_else(|| refusal("app.command.invalid-payload", "The opening disappeared.", "Die Öffnung ist verschwunden."))?;
                    if emitted_hosts.insert(old.surface) { bridge::flush_host(before, after, old.surface, &mut early_removed, &mut compound_windows, &mut draft.steps)?; }
                }
            },
            Edit::RemoveWindow(key) => { if !early_removed.contains(&key) { draft.steps.push(bridge::delete(key)?); } },
            Edit::Rehost { window: key, surface } => { let host = bridge::resolve_host(surface, after, &created_faces, rows)?; draft.steps.push(bridge::rehost(key, host)?); },
`);
s=s.replaceAll('known(a, &ids), known(b, &ids)','known(a, &ids)?, known(b, &ids)?');
once('outside(boundary, |id| known(id, &ids));','outside(boundary, |id| known(id, &ids))?;');
once('change_surface_boundary_condition(known(face, &ids),','change_surface_boundary_condition(known(face, &ids)?,');
once('change_surface_class(known(face, &ids),','change_surface_class(known(face, &ids)?,');
once('let id = known(face, &ids);','let id = known(face, &ids)?;');
once('let zone = known(*provisional, &ids).0;','let zone = known(*provisional, &ids)?.0;');
once('                draft.add(family, &row.name, "", &row.values).map_err(invalid)?;', '                let id = draft.add(family, &row.name, "", &row.values).map_err(invalid)?;\n                check_allocated(id, &mut allocated, view, rows)?;');
once('let steps = spell(view, &before, &arranged)?;','let steps = spell(view, &rows, &before, &arranged)?;');
writeFileSync(new URL('door-arrange-integration-draft.patch',ticket),createTwoFilesPatch(`a/${path}`,`b/${path}`,old,s,'',''));
