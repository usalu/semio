fn certified_pillar_counterbore(
    material:Option<StockMaterial>, bore:Option<&semio_framework_3d_brep_engine::OpenBoreCertificate>,
    measure:&ProcessMeasure, occupied:impl IntoIterator<Item=[[f64;3];2]>,
)->Result<crate::pillar_counterbore::Plan,&'static str>{
    let bore=bore.ok_or("counterbore requires a certified open through-pilot")?;
    let ProcessMeasure::PillarCounterbore{diameter,depth,pilot_radius,pilot_length,usable_flute,stroke,approach,head_radius,head_height,head_bottom_offset,min_web,min_edge,station,table_min,table_max,clamp_min,clamp_max}=measure else{return Err("expected pillar counterbore")};
    let stock=[bore.origin,std::array::from_fn(|i|bore.origin[i]+bore.dimensions[i])];
    let pilot=crate::pillar_counterbore::Pilot{center:bore.center,radius:bore.radius,through:true};
    let tool=crate::pillar_counterbore::Tool{diameter:*diameter,depth:*depth,pilot_radius:*pilot_radius,pilot_length:*pilot_length,usable_flute:*usable_flute,stroke:*stroke,approach:*approach,head_radius:*head_radius,head_height:*head_height,head_bottom_offset:*head_bottom_offset,min_web:*min_web,min_edge:*min_edge,table:[*table_min,*table_max],clamp:[*clamp_min,*clamp_max]};
    let occupied:Vec<_>=occupied.into_iter().collect();
    crate::pillar_counterbore::plan(stock,pilot,*station,tool,material==Some(StockMaterial::MildSteel),true,&occupied,Brep::annular_drill_tolerance()).map_err(|_|"counterbore pilot, spindle, setup, web or clearance failed")
}

/// 🔩️ Plans against the selected live certified steel pilot and authored setup.
pub fn pillar_counterbore_plan_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,measure:&ProcessMeasure)->Result<crate::pillar_counterbore::Plan,BrepError>{
    ProcessPreviewReplay::shared(|preview|{
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("counterbore requires a live piloted member".into()))?;
            let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);
            certified_pillar_counterbore(piece.material,piece.bore.as_ref(),measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))
        });
        preview.replay.retire_unreferenced();result
    })
}

/// 🎯️ Snaps a nearby top-face pick to the certified pilot axis before checking the same setup.
pub fn pillar_counterbore_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::pillar_counterbore::Plan),BrepError>{
    ProcessPreviewReplay::shared(|preview|{
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("counterbore requires a live piloted member".into()))?;
            let bore=piece.bore.as_ref().ok_or_else(||BrepError::InvalidInput("counterbore requires a certified pilot".into()))?;
            let ProcessMeasure::PillarCounterbore{diameter,station,..}=&mut measure else{return Err(BrepError::InvalidInput("expected counterbore".into()))};
            let top=bore.origin[2]+bore.dimensions[2];let tol=(8.0*f32::EPSILON as f64*top.abs().max(1.0)).min(bore.dimensions[2]*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-top).abs()>tol||(pointer[0]-bore.center[0]).hypot(pointer[1]-bore.center[1])>*diameter*0.5{return Err(BrepError::InvalidInput("choose the certified pilot".into()))}
            *station=[bore.center[0],bore.center[1],top];
            let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);
            let plan=certified_pillar_counterbore(piece.material,Some(bore),&measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))?;Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();result
    })
}
