/// 🎯️ Snaps a top-face pick to the certified timber height and validates authored virtual fixtures.
pub fn hollow_chisel_mortise_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::hollow_chisel_mortiser::MortisePlan),BrepError>{
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
  tree.require_no_failure()?;let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("mortiser needs a live timber member".into()))?;let (_,bounds)=piece.certified_stock.ok_or_else(||BrepError::InvalidInput("mortiser needs certified timber".into()))?;let [lo,hi]=bounds;let tol=(8.0*f32::EPSILON as f64*hi[2].abs().max(1.0)).min((hi[2]-lo[2])*0.001);
  if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-hi[2]).abs()>tol{return Err(BrepError::InvalidInput("choose the timber top face".into()))}let ProcessMeasure::HollowChiselMortise{datum,..}=&mut measure else{return Err(BrepError::InvalidInput("expected mortise".into()))};*datum=[pointer[0],pointer[1],hi[2]];
  let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);let plan=certified_hollow_chisel_mortise(piece.certified_stock,&measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))?;Ok((measure,plan))
 });preview.replay.retire_unreferenced();result})
}
