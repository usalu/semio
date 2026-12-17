/// 🪵️ Resolves the selected upper panel, explicit lower revision and authored support before press admission.
pub fn glue_press_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,measure:&ProcessMeasure,pointer:[f64;3])->Result<crate::glue_press_lamination::Plan,BrepError>{
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;
  let ProcessMeasure::GluePressLamination{lower_input,..}=measure else{return Err(BrepError::InvalidInput("expected glue press".into()))};
  let upper=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("upper panel is not live".into()))?;let lower=tree.leaves().find(|p|p.id==*lower_input).ok_or_else(||BrepError::InvalidInput("lower panel is not live".into()))?;
  let a=upper.member_id().ok_or_else(||BrepError::InvalidInput("upper identity missing".into()))?;let b=lower.member_id().ok_or_else(||BrepError::InvalidInput("lower identity missing".into()))?;
  if a==b||joined_member(a,&tree.spot_joints,&tree.rivet_joints,&tree.glue_joints)||joined_member(b,&tree.spot_joints,&tree.rivet_joints,&tree.glue_joints){return Err(BrepError::InvalidInput("panels must be distinct and unjoined".into()))}
  let [lo,hi]=upper.bounds;let tol=(8.0*f32::EPSILON as f64*hi[2].abs().max(1.0)).min((hi[2]-lo[2])*0.001);if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-hi[2]).abs()>tol||pointer[0]<lo[0]||pointer[0]>hi[0]||pointer[1]<lo[1]||pointer[1]>hi[1]{return Err(BrepError::InvalidInput("choose upper panel top".into()))}
  let mut u=record_of(preview.replay.kernel(),upper.handle.clone(),upper.material)?;u.certified_stock=upper.certified_stock.map(|(m,_)|m);let mut l=record_of(preview.replay.kernel(),lower.handle.clone(),lower.material)?;l.certified_stock=lower.certified_stock.map(|(m,_)|m);
  let occupied=tree.leaves().filter(|p|p.id!=input&&p.id!=*lower_input).map(|p|p.bounds);certified_glue_press(&u,&l,a,b,measure,occupied).map_err(|why|BrepError::InvalidInput(why.into()))
 });preview.replay.retire_unreferenced();result})
}
/// 🔑️ Binds both exact live revisions and the insertion cursor to an armed setup.
pub fn glue_press_revision_at(snapshot:&semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot,cursor:Option<usize>,upper:&str,lower:&str)->Option<([u64;2],usize)>{
 let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);let producer=|input:&str|semio_s_artifact_process_process3d_model::snapshot::piece_producer(input).and_then(|(id,_)|scene.steps.iter().position(|s|s.id==id)).map_or(0,|i|i+1);let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len());if cursor<producer(upper)||cursor<producer(lower){return None}
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,&scene,Some(cursor)).ok().and_then(|tree|{tree.require_no_failure().ok()?;let a=tree.leaves().find(|p|p.id==upper)?;let b=tree.leaves().find(|p|p.id==lower)?;if a.member_id()?==b.member_id()?{return None}Some(([a.signature,b.signature],cursor))});preview.replay.retire_unreferenced();result})
}
