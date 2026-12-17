import assert from "node:assert/strict";
import {readFile as disk} from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
const read=async p=>globalThis.woodNailGunPrefix?.get(p)??disk(p,"utf8");
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
const edits=[];
const p=root+"🌳tree/🧮️evaluation/🦀️.rs";let before=await read(p);
const fn=`
/// 🔨️ Admits a nail datum only on two live, distinct, certified timber members.
pub fn nail_gun_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::wood_nail_gun_contact::Plan),BrepError> {
 ProcessPreviewReplay::shared(|preview| {
  let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
   tree.require_no_failure()?;
   let backing_id=match &measure {ProcessMeasure::NailGunContact {backing_input,..}=>backing_input.clone(),_=>return Err(BrepError::InvalidInput("expected nail gun".into()))};
   let board=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("board is not live".into()))?;
   let backing=tree.leaves().find(|p|p.id==backing_id).ok_or_else(||BrepError::InvalidInput("backing is not live".into()))?;
   let [min,max]=board.bounds;let tol=(8.0*f32::EPSILON as f64*max[2].abs().max(1.0)).min((max[2]-min[2])*0.001);
   if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-max[2]).abs()>tol||pointer[0]<min[0]||pointer[0]>max[0]||pointer[1]<min[1]||pointer[1]>max[1] {return Err(BrepError::InvalidInput("choose the board top face".into()));}
   let ProcessMeasure::NailGunContact {datum,..}=&mut measure else{unreachable!()};
   *datum=[pointer[0],pointer[1],max[2]];
   let timber=board.certified_stock.is_some_and(|(m,_)|m==StockMaterial::Timber)&&backing.certified_stock.is_some_and(|(m,_)|m==StockMaterial::Timber);
   let distinct=input!=backing_id && board.member_id().is_some() && backing.member_id().is_some() && board.member_id()!=backing.member_id();
   let occupied=tree.leaves().filter(|p|p.id!=input&&p.id!=backing_id).map(|p|p.bounds);
   let (plan,_)=certified_nail_gun_bounds(board.bounds,backing.bounds,timber,distinct,&measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))?;
   Ok((measure,plan))
  });preview.replay.retire_unreferenced();result
 })
}
`;
edits.push([p,before,once(before,"pub fn wood_screw_gun_placement_at(",fn+"\npub fn wood_screw_gun_placement_at(")]);
const q=root+"🦀️.rs";before=await read(q);edits.push([q,before,once(before,"pub use evaluation::{wood_screw_gun_placement_at,","pub use evaluation::{nail_gun_placement_at,wood_screw_gun_placement_at,")]);
export const plannedEdits=edits;
assert(!Bun.argv.includes("--apply"));
console.log("Nail board/backing placement admission staged.");
