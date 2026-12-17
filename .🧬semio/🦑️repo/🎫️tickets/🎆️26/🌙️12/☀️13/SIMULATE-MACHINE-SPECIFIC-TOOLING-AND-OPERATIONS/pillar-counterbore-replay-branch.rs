    if let ProcessMeasure::PillarCounterbore {diameter,depth,station,..}=measure {
        let plan=certified_pillar_counterbore(input.material,input.bore.as_ref(),measure,std::iter::empty()).map_err(|e|BrepError::InvalidInput(e.into()))?;
        let origin=input.bore.as_ref().ok_or_else(||BrepError::InvalidInput("counterbore requires a certified pilot".into()))?.origin;
        let mut temporary=Vec::new();
        let result=(||{
            let local=kernel.translate_sync(&input.handle,origin.map(|x|-x))?;temporary.push(local.clone());
            let before=kernel.precise_volume_sync(&local)?;
            let extra=Brep::annular_drill_tolerance()*4.0;
            let cutter=kernel.cylinder_prim_sync(*diameter*0.5,*depth+extra)?;temporary.push(cutter.clone());
            let tool=kernel.translate_sync(&cutter,[station[0]-origin[0],station[1]-origin[1],plan.floor-origin[2]])?;temporary.push(tool.clone());
            let cut=kernel.compound_cut_sync(&local,&[tool])?;temporary.push(cut.clone());
            kernel.validate_gate_sync(&cut).map_err(|_|BrepError::Operation("counterbore produced an invalid boundary".into()))?;
            let after=kernel.precise_volume_sync(&cut)?;let removed=before-after;
            if !removed.is_finite()||(removed-plan.removed).abs()>1e-12_f64.max(plan.removed*1e-5){return Err(BrepError::Operation("counterbore did not conserve annular removal".into()));}
            let handle=kernel.translate_sync(&cut,origin)?;Ok((handle,after))
        })();
        for object in temporary{kernel.dispose_sync(&object);}
        let (handle,volume)=result?;let mut output=record_of(kernel,handle,input.material)?;output.volume=volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
