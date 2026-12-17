    if matches!(measure,ProcessMeasure::HollowChiselMortise { .. }) {
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_hollow_chisel_mortise(stock,measure,std::iter::empty()).map_err(|e|BrepError::InvalidInput(e.into()))?;
        let origin=input.bounds.min;let [lo,hi]=plan.cut;let mut temporary=Vec::new();
        let result=(||{let local=kernel.translate_sync(&input.handle,origin.map(|x|-x))?;temporary.push(local.clone());let before=kernel.precise_volume_sync(&local)?;
            let extra=Brep::annular_drill_tolerance()*4.0;let tool=kernel.box_prim_sync(hi[0]-lo[0],hi[1]-lo[1],hi[2]-lo[2]+extra)?;temporary.push(tool.clone());
            let cutter=kernel.translate_sync(&tool,std::array::from_fn(|i|lo[i]-origin[i]))?;temporary.push(cutter.clone());
            let cut=kernel.compound_cut_sync(&local,&[cutter])?;temporary.push(cut.clone());kernel.validate_gate_sync(&cut).map_err(|_|BrepError::Operation("mortiser produced an invalid boundary".into()))?;
            let after=kernel.precise_volume_sync(&cut)?;let removed=before-after;if !removed.is_finite()||(removed-plan.removed_volume).abs()>1e-12_f64.max(plan.removed_volume*1e-5){return Err(BrepError::Operation("mortiser removed an unexpected volume".into()))}Ok((kernel.translate_sync(&cut,origin)?,after))})();
        for object in temporary{kernel.dispose_sync(&object);}let (handle,volume)=result?;let mut output=record_of(kernel,handle,input.material)?;output.volume=volume;return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
