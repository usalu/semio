import { readFileSync,writeFileSync } from "node:fs";
import { parsePatch,applyPatch,createTwoFilesPatch } from "diff";
const ticket=new URL("./",import.meta.url),prefix="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/🧵️gestures/";
const changes=parsePatch(readFileSync(new URL("door-editor-identity-draft.patch",ticket),"utf8"));let output="";
function make(relative:string, edit:(s:string)=>string){const path=prefix+relative,old=readFileSync(path,"utf8"),patch=changes.find(p=>p.oldFileName===`a/${path}`),base=patch?applyPatch(old,patch):old;if(base===false)throw Error(path);const changed=edit(base);output+=createTwoFilesPatch(`a/${path}`,`b/${path}`,base,changed,"","");}
function rep(s:string,a:string,b:string){const parts=s.split(a);if(parts.length!==2)throw Error(`${parts.length-1}: ${a}`);return parts[0]+b+parts[1]}
make("🚪️doors/🦀️.rs",s=>rep(s,"/// 🕳️ What an opening is;",`/// 🎯️ One selected geometric entity; openings carry their family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SelectionKey { Entity(u32), Opening(OpeningKey) }
impl SelectionKey {
    /// 🔎️ Parses the shared scene and tree identity.
    pub fn parse(text: &str) -> Option<Self> {
        if text.contains(':') { OpeningKey::parse(text).map(Self::Opening) } else { text.parse().ok().map(Self::Entity) }
    }
}

/// 🕳️ What an opening is;`));
make("🛠️plan/🦀️.rs",s=>{
 s=rep(s,'use super::building::{upright, Aperture, Boundary, Building, Face, Refusal, Zone, NEW_ID};','use super::building::{upright, Aperture, Boundary, Building, Face, Refusal, Zone, NEW_ID};\nuse super::doors::{OpeningKey, SelectionKey};');
 s=rep(s,'    pub windows: Vec<u32>,','    pub windows: Vec<OpeningKey>,');
 s=rep(s,`    pub fn of(building: &Building, ids: impl IntoIterator<Item = u32>) -> Self {
        let mut targets = Self::default();
        for id in ids {
            if building.zones.iter().any(|zone| zone.id == id) { targets.zones.push(id); } else if building.face(id).is_some() { targets.faces.push(id); } else if building.aperture(id).is_some() { targets.windows.push(id); }
        }
        targets
    }`,`    pub fn of(building: &Building, ids: impl IntoIterator<Item = SelectionKey>) -> Self {
        let mut targets = Self::default();
        for id in ids {
            match id {
                SelectionKey::Entity(id) if building.zones.iter().any(|zone| zone.id == id) => targets.zones.push(id),
                SelectionKey::Entity(id) if building.face(id).is_some() => targets.faces.push(id),
                SelectionKey::Opening(key) if building.aperture_key(key).is_some() => targets.windows.push(key),
                _ => {}
            }
        }
        targets
    }`);
 s=rep(s,'let Some(window) = before.aperture(*id) else { continue };','let Some(window) = before.aperture_key(*id) else { continue };');
 s=rep(s,'after.apertures.iter_mut().find(|entry| entry.id == *id)','after.apertures.iter_mut().find(|entry| OpeningKey::of(entry) == *id)');
 s=rep(s,'pub fn move_corner(before: &Building, element: u32, corner: usize, delta: P3)', 'pub fn move_corner(before: &Building, element: SelectionKey, corner: usize, delta: P3)');
 s=rep(s,'    if let Some(window) = before.aperture(element) {','    if let SelectionKey::Opening(key) = element {\n        let window = before.aperture_key(key).ok_or(Refusal::NothingSelected)?;');
 s=rep(s,'after.apertures.iter_mut().find(|entry| entry.id == element)','after.apertures.iter_mut().find(|entry| OpeningKey::of(entry) == key)');
 s=rep(s,'    let face = before.face(element).ok_or(Refusal::NothingSelected)?;','    let SelectionKey::Entity(element) = element else { return Err(Refusal::NothingSelected) };\n    let face = before.face(element).ok_or(Refusal::NothingSelected)?;');
 s=rep(s,'pub fn corners(building: &Building, targets: &Targets) -> Vec<(u32, usize, P3)>','pub fn corners(building: &Building, targets: &Targets) -> Vec<(SelectionKey, usize, P3)>');
 s=rep(s,'targets.windows.iter().filter_map(|id| building.aperture(*id))','targets.windows.iter().filter_map(|id| building.aperture_key(*id))');
 s=rep(s,'(window.id, index, *point)','(SelectionKey::Opening(OpeningKey::of(window)), index, *point)');
 s=rep(s,'(face.id, index, *point)','(SelectionKey::Entity(face.id), index, *point)');
 s=rep(s,'    windows: Vec<(u32, usize)>,','    windows: Vec<(OpeningKey, usize)>,');
 s=rep(s,'windows.push((window.id, home));','windows.push((OpeningKey::of(window), home));');
 s=rep(s,'building.apertures.iter_mut().find(|entry| entry.id == window)','building.apertures.iter_mut().find(|entry| OpeningKey::of(entry) == window)');
 return s;
});
writeFileSync(new URL("door-planner-selection-draft.patch",ticket),output);
