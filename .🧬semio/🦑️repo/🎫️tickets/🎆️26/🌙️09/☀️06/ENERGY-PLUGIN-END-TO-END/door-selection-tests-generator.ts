import { readFileSync,writeFileSync } from "node:fs";
import { createTwoFilesPatch } from "diff";
const ticket=new URL("./",import.meta.url),prefix="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/";let output="";
function make(relative:string, edit:(s:string)=>string){const path=prefix+relative,old=readFileSync(path,"utf8"),changed=edit(old);output+=createTwoFilesPatch(`a/${path}`,`b/${path}`,old,changed,"","");}
function rep(s:string,a:string,b:string){const parts=s.split(a);if(parts.length!==2)throw Error(`${parts.length-1}: ${a}`);return parts[0]+b+parts[1]}
make("🧵️gestures/🧪️tests/🔬️unit/🦀️.rs",s=>{
 s=rep(s,'use super::geometry::{self, P2};','use super::geometry::{self, P2};\nuse super::doors::{ApertureKind, OpeningKey, SelectionKey};');
 s=s.replaceAll('plan::move_corner(&building, wall,','plan::move_corner(&building, SelectionKey::Entity(wall),');
 s=rep(s,'windows: vec![window]','windows: vec![OpeningKey::Window(window)]');
 s=rep(s,'    let mut state = state.clone();\n    let mut commit = None;','    let selection: Vec<_> = selection.iter().copied().map(SelectionKey::Entity).collect();\n    let mut state = state.clone();\n    let mut commit = None;');
 s=rep(s,'session::advance(&state, building, tool, selection,','session::advance(&state, building, tool, &selection,');
 s=rep(s,'session::engagement(&State::default(), &building, Tool::DrawWindow, &[wall])','session::engagement(&State::default(), &building, Tool::DrawWindow, &[SelectionKey::Entity(wall)])');
 s+=`\n#[test]
fn equal_numeric_ids_in_different_opening_families_stay_distinct() {
    use super::building::Aperture;
    let make = |kind| Aperture { kind, id: 7, surface: 1, name: String::new(), ring: Vec::new(), area: 1.0, height: 1.0, sill: 0.0, authored: false };
    let building = Building { apertures: vec![make(ApertureKind::Window), make(ApertureKind::Door)], ..Default::default() };
    let selected = Targets::of(&building, [SelectionKey::Opening(OpeningKey::Door(7))]);
    assert_eq!(selected.windows, vec![OpeningKey::Door(7)]);
    assert_eq!(building.aperture_key(selected.windows[0]).unwrap().kind, ApertureKind::Door);
}\n`;
 return s;
});
make("🧵️gestures/🚪️doors/🧪️tests/🔬️unit/🦀️.rs",s=>{
 s=s.replaceAll('tool, &[wall], Phase::','tool, &[super::SelectionKey::Entity(wall)], Phase::');
 return s;
});
make("👁️visibility/🧪️tests/🔬️unit/🦀️.rs",s=>{
 s=rep(s,'    fn shading_surfaces(&self) -> impl Iterator<Item = EnergySceneShading<\'_>> {','    fn doors(&self) -> impl Iterator<Item = EnergySceneDoor<\'_>> { std::iter::empty() }\n    fn shading_surfaces(&self) -> impl Iterator<Item = EnergySceneShading<\'_>> {');
 s=rep(s,'        let selected = selected_zones(&model, &ids(&case["selection"]));','        let keys = |value: &Value| -> Vec<SelectionKey> { ids(value).into_iter().map(|id| if model.windows.iter().any(|row| row.0 == id) { SelectionKey::Opening(OpeningKey::Window(id)) } else { SelectionKey::Entity(id) }).collect() };\n        let selected = selected_zones(&model, &keys(&case["selection"]));');
 s=rep(s,'row["id"].as_str().expect("id").parse().expect("number")','row["id"].as_str().expect("id").rsplit_once(\':\').map_or(row["id"].as_str().unwrap(), |(_, raw)| raw).parse().expect("number")');
 s=rep(s,'visible.selection(&ids(&case["selection"])), ids(&case["expect"]["grabbable"])','visible.selection(&keys(&case["selection"])), keys(&case["expect"]["grabbable"])');
 return s;
});
writeFileSync(new URL("door-selection-tests-draft.patch",ticket),output);
