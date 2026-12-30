import { readFileSync,writeFileSync } from "node:fs";
import { parsePatch,applyPatch,createTwoFilesPatch } from "diff";
const ticket=new URL("./",import.meta.url),prefix="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/";
const ui=parsePatch(readFileSync(new URL("door-ui-draft.patch",ticket),"utf8"));let output="";
function make(relative:string, edit:(s:string)=>string){const path=prefix+relative,old=readFileSync(path,"utf8"),patch=ui.find(p=>p.oldFileName===`a/${path}`),base=patch?applyPatch(old,patch):old;if(base===false)throw Error(path);const changed=edit(base);output+=createTwoFilesPatch(`a/${path}`,`b/${path}`,base,changed,"","");}
function rep(s:string,a:string,b:string){const parts=s.split(a);if(parts.length!==2)throw Error(`${parts.length-1}: ${a}`);return parts[0]+b+parts[1]}
make("🫧️transient/🦀️.rs",s=>{
 s=rep(s,'    pub target: u32,','    pub target: u32,\n    pub target_kind: String,');
 s=rep(s,'held, grab, target, corner,','held, grab, target, target_kind, corner,');
 return rep(s,'held: bool, grab: String, target: u32, corner: u32,','held: bool, grab: String, target: u32, target_kind: String, corner: u32,');
});
make("🧵️gestures/🖱️session/🦀️.rs",s=>{
 s=rep(s,'use super::doors;','use super::doors::{self, OpeningKey, SelectionKey};');
 s=s.replaceAll('selection: &[u32]','selection: &[SelectionKey]');
 s=rep(s,`    let faces = building.faces.iter().map(|face| (face.id, &face.ring)).chain(building.apertures.iter().map(|window| (window.id, &window.ring)));
    let words = zones.chain(faces.flat_map(|(id, ring)| std::iter::once(u64::from(id)).chain(ring.iter().flatten().map(|value| value.to_bits()))));`,`    let faces = building.faces.iter().map(|face| (face.id, 0_u64, &face.ring)).chain(building.apertures.iter().map(|opening| (opening.id, match opening.kind { doors::ApertureKind::Window => 1, doors::ApertureKind::Door => 2 }, &opening.ring)));
    let words = zones.chain(faces.flat_map(|(id, kind, ring)| [u64::from(id), kind].into_iter().chain(ring.iter().flatten().map(|value| value.to_bits()))));`);

 s=rep(s,"let hash = words.fold(","let metadata = building.apertures.iter().flat_map(|row| [u64::from(row.surface), row.area.to_bits(), row.height.to_bits(), row.sill.to_bits(), u64::from(row.authored)]);\n    let hash = words.chain(metadata).fold(");
 s=rep(s,`fn upright_selection(building: &Building, selection: &[SelectionKey]) -> Option<u32> {
    selection.iter().copied().find(|id| building.face(*id).is_some_and(|face| upright(&face.ring)))
}`,`fn upright_selection(building: &Building, selection: &[SelectionKey]) -> Option<u32> {
    selection.iter().find_map(|selected| match selected { SelectionKey::Entity(id) if building.face(*id).is_some_and(|face| upright(&face.ring)) => Some(*id), _ => None })
}

/// 👁️ Selects only visible zones, faces and family-specific openings.
pub fn visible_selection(building: &Building, selection: &[SelectionKey]) -> Vec<SelectionKey> {
    selection.iter().copied().filter(|selected| match selected {
        SelectionKey::Entity(id) => building.zones.iter().any(|zone| zone.id == *id && !building.concealed.contains(id)) || building.face(*id).is_some_and(|face| !building.concealed.contains(&face.zone)),
        SelectionKey::Opening(key) => building.aperture_key(*key).and_then(|row| building.face(row.surface)).is_some_and(|face| !building.concealed.contains(&face.zone)),
    }).collect()
}

fn held_target(state: &State) -> Option<SelectionKey> {
    match state.target_kind.as_str() { "entity" => Some(SelectionKey::Entity(state.target)), "window" => Some(SelectionKey::Opening(OpeningKey::Window(state.target))), "door" => Some(SelectionKey::Opening(OpeningKey::Door(state.target))), _ => None }
}
fn set_held_target(state: &mut State, target: SelectionKey) {
    let (kind,id) = match target { SelectionKey::Entity(id) => ("entity",id), SelectionKey::Opening(OpeningKey::Window(id)) => ("window",id), SelectionKey::Opening(OpeningKey::Door(id)) => ("door",id) };
    state.target_kind = kind.to_string(); state.target = id;
}`);
 s=rep(s,'let held = plan::corners(building, &targets).into_iter().find(|(element, corner, _)| *element == state.target && *corner == state.corner as usize)?.2;','let target = held_target(state)?;\n            let held = plan::corners(building, &targets).into_iter().find(|(element, corner, _)| *element == target && *corner == state.corner as usize)?.2;');
 s=rep(s,'} else if building.aperture(state.target).is_some() {\n                let host = building.aperture(state.target)?.surface;','} else if let SelectionKey::Opening(key) = target {\n                let host = building.aperture_key(key)?.surface;');
 s=rep(s,'Some(plan::move_corner(building, state.target, state.corner as usize, delta))','Some(plan::move_corner(building, target, state.corner as usize, delta))');
 s=rep(s,'Some((_, element, corner)) => (next.grab, next.target, next.corner) = ("corner".to_string(), element, corner as u32),','Some((_, element, corner)) => { next.grab = "corner".to_string(); set_held_target(&mut next, element); next.corner = corner as u32; },');
 s=rep(s,'targets.windows.first().and_then(|id| building.aperture(*id))','targets.windows.first().and_then(|id| building.aperture_key(*id))');
 s=rep(s,'before.aperture(window.id).is_none_or(|old| old.ring != window.ring)','before.aperture_key(OpeningKey::of(window)).is_none_or(|old| old.ring != window.ring)');
 return s;
});
writeFileSync(new URL("door-session-selection-draft.patch",ticket),output);
