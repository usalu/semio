import assert from "node:assert/strict";import {plannedEdits as replay} from "./stage-forstner-press-replay.mjs";
const path="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🌳tree/🧮️evaluation/🦀️.rs",before=replay.find(e=>e[0]===path)?.[2];assert(before);const anchor='    if matches!(measure,ProcessMeasure::DiamondPowerCrosscut { .. }) {';assert.equal(before.split(anchor).length,2);
const branch=`    if matches!(measure,ProcessMeasure::ForstnerBore { .. }) {
        let stock=input.certified_stock.map(|m|(m,[input.bounds.min,input.bounds.max]));
        let plan=certified_forstner_bore(stock,measure,std::iter::empty()).map_err(|e|BrepError::InvalidInput(e.into()))?;
        let ProcessMeasure::ForstnerBore { radius,flat_depth,spur_radius,spur_depth,clearance,.. }=measure else{unreachable!()};
        let mut temporary=Vec::new();let result=(|| {
            let shift=[-plan.entry[0],-plan.entry[1],-plan.stock.min[2]];
            let local=kernel.translate_sync(&input.handle,vec3(shift))?;temporary.push(local.clone());let input_volume=kernel.volume_sync(&local)?;
            let overlap=(*spur_depth*0.05).min(*flat_depth*0.05).max(Brep::annular_drill_tolerance()*8.0);
            if overlap>=*spur_depth || overlap>=*flat_depth || *spur_radius*(1.0+overlap/ *spur_depth)>=*radius {return Err(BrepError::InvalidInput("Forstner cutter overlap cannot be certified".into()));}
            let cylinder=kernel.cylinder_prim_sync(*radius,*flat_depth+*clearance)?;temporary.push(cylinder.clone());
            let floor=plan.bore.bottom-plan.stock.min[2];let cylinder=kernel.translate_sync(&cylinder,vec3([0.0,0.0,floor]))?;temporary.push(cylinder.clone());
            let cone=kernel.cone_prim_sync(*spur_radius*(1.0+overlap/ *spur_depth),*spur_depth+overlap)?;temporary.push(cone.clone());
            let cone=kernel.rotate_sync(&cone,vec3([1.0,0.0,0.0]),std::f64::consts::PI)?;temporary.push(cone.clone());
            let cone=kernel.translate_sync(&cone,vec3([0.0,0.0,floor+overlap]))?;temporary.push(cone.clone());
            let cut=kernel.compound_cut_sync(&local,&[cylinder,cone])?;temporary.push(cut.clone());if kernel.validate_gate_sync(&cut).is_err(){return Err(BrepError::Operation("Forstner bore failed the closed-solid validation gate".into()));}
            let remaining=kernel.volume_sync(&cut)?;let removed=input_volume-remaining;
            if !removed.is_finite() || (removed-plan.volume).abs()>1e-12_f64.max(plan.volume*1e-5) {return Err(BrepError::Operation("Forstner kernel volume differs from the certified plan".into()));}
            let placed=kernel.translate_sync(&cut,vec3([-shift[0],-shift[1],-shift[2]]))?;Ok((placed,remaining))
        })();for handle in temporary {kernel.dispose_sync(&handle);}let (handle,remaining)=result?;let mut output=record_of(kernel,handle,input.material)?;output.volume=remaining;return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
`;let after=before.replace(anchor,branch+anchor),r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,r.stderr.toString());export const plannedEdits=[[path,before,after]];console.log("Forstner local-coordinate exact compound cut candidate staged; native Boolean/volume proof required");
