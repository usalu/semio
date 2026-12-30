const fs=require('node:fs');const [flow,base]=process.argv.slice(2);const files=new Map();function edit(p,before,after){let t=files.get(p)??fs.readFileSync(p,'utf8');if(t.split(before).length!==2)throw new Error('expected one match in '+p);files.set(p,t.replace(before,after));}
edit(flow,'    /// 🔄️ Invalidates results computed by an earlier registry generation.',`    fn needs_flow_extension_invalidation(&self, generation: u64) -> bool {
        self.operator_registry.is_none() && self.state.flow_extension_generation != generation
    }

    /// 📏️ Quotes the reservation or handoff for the next registry invalidation turn.
    pub fn flow_extension_invalidation_demands(&self, generation: u64) -> Result<RetirementDemand, ValueError> {
        if !self.needs_flow_extension_invalidation(generation) {
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        if self.retirement.slot_owed() {
            return self.retirement.slot_demands();
        }
        self.retirement.admission_demands()
    }

    /// 🎫️ Reserves a displaced root's queue slot before the registry invalidation handoff.
    pub fn step_flow_extension_invalidation(&mut self, generation: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(Option<bool>, RetainedCloneProgress), ValueError> {
        if self.needs_flow_extension_invalidation(generation) && self.retirement.slot_owed() {
            return self.retirement.reserve_slot(effect).map(|progress| (None, progress));
        }
        self.invalidate_for_flow_extension_registry(generation, effect)
            .map(|result| result.map_or((None, Default::default()), |(changed, progress)| (Some(changed), progress)))
    }

    /// 🔄️ Invalidates results computed by an earlier registry generation.`);
edit(flow,'if self.operator_registry.is_some()||self.state.flow_extension_generation==generation{return Ok(Some((false,Default::default())))}','if !self.needs_flow_extension_invalidation(generation){return Ok(Some((false,Default::default())))}');
const route=base+'/🎁️contributions-route/🦀️.rs'; const command=base+'/🎮️commands/🧩️set-contributions/🦀️.rs';
edit(route,`                if session.flow_extension_generation() == semio_os_flow::flow_extension_registry_generation() {
                    return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<ContributionInvalidation>() + std::mem::size_of::<Option<u64>>(), depth: 1, ..Default::default() });
                }
                let mut demand = session.next_retirement_admission_demands()?;`,`                let generation = semio_os_flow::flow_extension_registry_generation();
                let mut demand = session.flow_extension_invalidation_demands(generation)?;`);
edit(route,`                let Some((changed, progress)) = result? else { return Ok(None) };
                cx.consume_retained(progress)?;`,`                let (changed, progress) = result?;
                cx.consume_retained(progress)?;
                let Some(changed) = changed else { return Ok(None) };`);
edit(command,`Result<Option<(bool, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
    session.invalidate_for_flow_extension_registry(semio_os_flow::flow_extension_registry_generation(), effect)`,`Result<(Option<bool>, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
    session.step_flow_extension_invalidation(semio_os_flow::flow_extension_registry_generation(), effect)`);
for(const [p,t] of files)fs.writeFileSync(p,t);console.log('Updated '+files.size+' registry invalidation source files');