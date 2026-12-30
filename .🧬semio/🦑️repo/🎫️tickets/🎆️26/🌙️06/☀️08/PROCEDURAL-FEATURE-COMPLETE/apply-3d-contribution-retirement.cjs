const fs=require('node:fs');const base=process.argv[2];const files=new Map();function edit(p,before,after){let t=files.get(p)??fs.readFileSync(p,'utf8');if(t.split(before).length!==2)throw new Error('expected one match in '+p);files.set(p,t.replace(before,after));}
for(const [surface,mod,app,owner] of [['✏️editor','🤝️bounded-proofs-and-contributions-route','EditorApp<Generation3dPlayApp>','Generation3dInstanceOperationOwner'],['👁️viewer','🎨️contributions-and-example-routes','ViewerApp<Generation3dViewer>','Generation3dViewInstanceOperationOwner']]){
const route=base+'/'+surface+'/'+mod+'/🦀️.rs'; const command=base+'/'+surface+'/🎮️commands/🧩️set-contributions/🦀️.rs';
edit(command,`Result<Option<(bool, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
    session.invalidate_for_flow_extension_registry(semio_os_flow::flow_extension_registry_generation(), effect)`,`Result<(Option<bool>, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
    session.step_flow_extension_invalidation(semio_os_flow::flow_extension_registry_generation(), effect)`);
edit(route,`        command_work_step_demands::<${app}>()
    }

    fn terminal_frame_release_bytes`,`        let mut demand = command_work_step_demands::<${app}>()?;
        if self.registered {
            let generation = semio_os_flow::flow_extension_registry_generation();
            let invalidation = self.instance_owner.inspect_original::<${owner}, _>(|owner| {
                owner.eval_session.as_ref().map(|session| session.flow_extension_invalidation_demands(generation))
            })?;
            if let Some(Some(invalidation)) = invalidation {
                let mut invalidation = invalidation?;
                invalidation.copy_bytes = invalidation.copy_bytes.checked_add(demand.copy_bytes).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "contribution invalidation demand overflow"))?;
                invalidation.depth = invalidation.depth.max(demand.depth);
                demand = invalidation;
            }
        }
        Ok(demand)
    }

    fn terminal_frame_release_bytes`);
edit(route,`        register_contributions_once(&mut self.registered, payload)?;
        let mut emit`,`        if !self.registered {
            register_contributions_once(&mut self.registered, payload)?;
            return Ok(ArtifactCommandWorkStep::Pending { stage: "contributions-registration", preview: b"" });
        }
        let mut emit`);
edit(route,`            let Some((changed, progress)) = result? else { return Ok(false) };
            cx.consume_retained(progress)?;`,`            let (changed, progress) = result?;
            cx.consume_retained(progress)?;
            let Some(changed) = changed else { return Ok(false) };`);
}
for(const [p,t] of files)fs.writeFileSync(p,t);console.log('Updated '+files.size+' 3D contribution source files');