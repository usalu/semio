//! 🎯️ Bound selected-group contribution separately from locked leaf picking.
use super::{validate_scene_source_address,DocumentSceneError};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SceneSelectionRelation{pub pickable:bool,pub bounds_selection:Option<usize>}
/// 🧭️ Preserve the outermost unlocked selected prefix through ordinary groups.
pub fn scene_selection_relation(source_path:&[u16],locked_ancestors:u32,selected_paths:&[impl AsRef<[u16]>])->Result<SceneSelectionRelation,DocumentSceneError>{
 validate_scene_source_address(source_path,locked_ancestors)?;
 let mut bounds_selection=None;let mut depth=33;
 for(index,selected)in selected_paths.iter().enumerate(){let selected=selected.as_ref();
  validate_scene_source_address(selected,0)?;
  let mask=if selected.len()==32{u32::MAX}else{(1u32<<selected.len())-1};
  if selected.len()<depth&&source_path.starts_with(selected)&&locked_ancestors&mask==0{bounds_selection=Some(index);depth=selected.len();}
 }
 Ok(SceneSelectionRelation{pickable:locked_ancestors==0,bounds_selection})
}

/// 🗂️ The source addresses of a selection of any size, asked per node for the few that can contain it.
pub struct SelectedScenePaths<'a>(std::collections::BTreeSet<&'a [u16]>);
impl<'a> SelectedScenePaths<'a>{
 pub fn new(plan:&'a super::DocumentScenePlan,ids:&[String])->Self{
  let ids=ids.iter().map(String::as_str).collect::<std::collections::HashSet<_>>();
  Self(plan.nodes.iter().filter(|node|ids.contains(node.id.as_str())).map(|node|node.source_path.as_slice()).collect())
 }
 /// 🪜️ The selected addresses that are a prefix of `source_path`, outermost first.
 pub fn prefixes(&self,source_path:&[u16])->Vec<&'a [u16]>{(1..=source_path.len()).filter_map(|length|self.0.get(&source_path[..length]).copied()).collect()}
}
