export const placement = `
/// 🎯️ Snaps a top-face pick to live certified steel and plans the witnessed cycle.
pub fn stud_welder_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::stud_welder_axial::Plan),BrepError>{
 ProcessPreviewReplay::shared(|preview|{
  let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
   tree.require_no_failure()?;
   let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("stud welder requires a live steel member".into()))?;
   let Some((StockMaterial::MildSteel,[lo,hi]))=piece.certified_stock else{return Err(BrepError::InvalidInput("stud welding requires certified mild steel".into()))};
   let tolerance=(8.0*f32::EPSILON as f64*hi[2].abs().max(1.0)).min((hi[2]-lo[2])*0.001);
   if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-hi[2]).abs()>tolerance||pointer[0]<lo[0]||pointer[0]>hi[0]||pointer[1]<lo[1]||pointer[1]>hi[1]{return Err(BrepError::InvalidInput("choose the certified steel top face".into()))}
   let ProcessMeasure::StudWelderAxial{datum,..}=&mut measure else{return Err(BrepError::InvalidInput("expected axial stud weld".into()))};
   *datum=[pointer[0],pointer[1],hi[2]];
   let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);
   let plan=certified_stud_welder(piece.certified_stock,&measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))?;
   Ok((measure,plan))
  });preview.replay.retire_unreferenced();result
 })
}
`;
