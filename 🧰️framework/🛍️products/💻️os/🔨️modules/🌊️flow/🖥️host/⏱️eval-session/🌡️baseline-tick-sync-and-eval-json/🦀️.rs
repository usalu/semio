//! 🌡️ Baseline, tick, sync and eval JSON of the evaluation session: the tick host, baseline capture, tick evaluation and display steps, repaint, the eval JSON lease and publication and the pending flag. See [`super`].

use super::*;
use neural_engine::ColdRetire;

/// 🌐️ A level row with its engine failure in the canvas language; an operator's own words stay.
fn worded_level_row(mut row:semio_framework_pack_json::Value,locale:&str)->semio_framework_pack_json::Value{
    if let semio_framework_pack_json::Value::Object(fields)=&mut row{
        let fault=fields.remove("fault").and_then(|fault|semio_framework_pack_json::from_json_str::<Dictionary>(&semio_framework_pack_json::to_string(&fault),semio_framework_pack_json::JsonMemberPolicy::Reject).ok());
        if let Some(fault)=fault{
            if let Some(text)=flow_error_text(&fault,locale){fields.insert("error",semio_framework_pack_json::Value::String(text));}
            fault.retire_cold();
        }
    }
    row
}

impl FlowEvalSession {
    /// 📥️ Retains the same admitted original Host across evaluation and publication turns.
    pub fn retain_tick_host(&mut self,host:FlowHost,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,(ValueError,FlowHost)>{
        if self.closing||self.state.host.is_some(){return Err((ValueError::literal(ValueRefusalKind::WorkLimit,"original tick Host custody is occupied"),host))}
        if grant.maximum_items==0{return Err((ValueError::literal(ValueRefusalKind::WorkLimit,"original tick Host intake requires an admitted item"),host))}
        if grant.maximum_depth==0{return Err((ValueError::literal(ValueRefusalKind::DepthLimit,"original tick Host intake requires source depth"),host))}
        self.state.host=Some(SessionHostOwner::Evaluating(host));self.state.pending_host_cancelled=false;Ok(RetainedCloneProgress{copied_items:1,..Default::default()})
    }

    /// 🔎️ Borrows the exact original Host retained by the current tick.
    pub fn tick_host(&self)->Option<&FlowHost>{self.state.host.as_ref().and_then(SessionHostOwner::evaluating)}

    pub fn install_baseline_into(&self,host:&mut FlowHost,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{
        match host.install_eval_baseline(self.previous_snapshot.clone(),self.previous_channels.clone(),self.state.flow_extension_generation,grant){
            Ok(progress)=>Ok(progress),Err((error,snapshot,channels))=>{drop(snapshot);drop(channels);Err(error)},
        }
    }

    /// 🧵️ Takes over a host's eval baseline, INCLUDING which registry replacement it was computed
    /// against.
    ///
    /// The generation carry-back is monotonic and gated on the host actually holding a snapshot: a
    /// host that has evaluated against a newer registry owns results that are current, and leaving
    /// the session pinned to the older generation would make every ephemeral host it seeds refuse
    /// the incremental fast path forever. It can never walk BACKWARDS, so it cannot cancel a
    /// pending [`FlowEvalSession::invalidate_for_flow_extension_registry`]
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    pub fn capture_baseline_from(&mut self,host:&FlowHost,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
        self.state.scene_eval_paired=false;
        let grant=effect.grant();
        if !host.baseline_publication_terminal_is_empty(){return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original host baseline publication must complete before capture"))}
        if self.state.baseline_geometry_pending{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original geometry membership must finish before another baseline capture"))}
        if grant.maximum_items==0{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original baseline capture requires an admitted item"))}
        if grant.maximum_depth==0{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original baseline capture requires source depth"))}
        let displaced=self.state.previous_snapshot.is_some()||self.state.previous_channels.is_some();
        if displaced{self.state.retirement.preflight(grant)?;}
        let (snapshot,channels)=host.eval_baseline();
        let evaluated_generation = host.eval_baseline_registry_generation();
        let progress=if displaced{
            let mut original=Some(SessionCollectionOwner::Baseline(FlowBaselineLeases{snapshot:self.state.previous_snapshot.take(),channels:self.state.previous_channels.take(),current:None}));
            let turn=self.state.retirement.admit(&mut original,effect);
            match turn.result{
                Ok(Some(progress))=>progress,
                result=>{let Some(SessionCollectionOwner::Baseline(original))=original else{unreachable!("original session baseline admission kind")};self.state.previous_snapshot=original.snapshot;self.state.previous_channels=original.channels;return result.map(|_|None)},
            }
        }else{RetainedCloneProgress{copied_items:1,..Default::default()}};
        if snapshot.is_some()&&evaluated_generation>self.state.flow_extension_generation{self.state.flow_extension_generation=evaluated_generation;}
        self.state.previous_snapshot=snapshot;self.state.previous_channels=channels;
        self.state.baseline_geometry_pending=self.state.previous_channels.is_some();
        Ok(Some(progress))
    }

    /// 🌐️ Geometry claims remain pending until their original admitted roster operation finishes.
    pub fn baseline_capture_terminal_is_empty(&self)->bool{!self.state.baseline_geometry_pending}

    /// 🧵️ Drives the genuine Work owned by the same retained tick Host with the full incoming wallet.
    pub fn tick_evaluation_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<FlowEvaluationStep,neural::OperatorWorkFailure>{
        self.state.tick_display_progress=Default::default();if cx.is_cancelled()||cx.should_yield(){return Ok(FlowEvaluationStep::Working)}let grant=cx.retained_grant();let demand=self.next_tick_evaluation_demands(grant.maximum_copy_bytes)?;if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return Ok(FlowEvaluationStep::Working)}
        if self.state.tick_evaluation_ready!=0{let Some((result,performed))=cx.with_original_effect(grant,|_,effect|self.tick_display_step(effect))?else{return Ok(FlowEvaluationStep::Working)};let progress=self.state.tick_display_progress;cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));return match result{Ok(step)=>{cx.consume_retained(progress).map_err(semio_framework_job::OriginalTurnFailure::from)?;Ok(step)},Err(error)=>Err(semio_framework_job::OriginalTurnFailure::debit_original(error.with_retained_progress(progress),cx).into())}}
        let host=self.state.host.as_mut().and_then(SessionHostOwner::evaluating_mut).ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"original evaluation tick Host was not admitted"))?;
        let step=host.evaluate_step(cx);self.state.tick_display_progress=host.evaluation_step_progress();if matches!(step,Ok(FlowEvaluationStep::Complete)){self.state.tick_evaluation_ready=1;return Ok(FlowEvaluationStep::Working)}step
    }
    pub fn tick_evaluation_step_progress(&self)->RetainedCloneProgress{self.state.tick_display_progress}
    pub fn next_tick_evaluation_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{
        let host=self.state.host.as_ref().and_then(SessionHostOwner::evaluating).ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"original evaluation tick Host was not admitted"))?;
        if self.state.tick_evaluation_ready==0{return host.next_evaluation_demands(copy)}
        if !self.state.retirement.terminal_is_empty(){return self.state.retirement.demands(copy)}
        self.state.pending_tick_display.as_ref().map_or(Ok(RetirementDemand{depth:1,..Default::default()}),|owner|owner.demands(&host.last_eval_json,copy))
    }
    fn tick_display_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<FlowEvaluationStep,ValueError>{
        let grant=effect.grant();
        if !self.state.retirement.terminal_is_empty(){let poll=self.state.retirement.step(grant.maximum_copy_bytes,effect);self.state.tick_display_progress=self.state.retirement.step_progress();if let semio_framework_value::RetainedWorkPoll::Complete(turn)=poll{turn.result.map_err(semio_framework_value::OriginalRetirementFailure::into_value_error)?;}return Ok(FlowEvaluationStep::Working)}
        if self.state.tick_evaluation_ready==2{self.state.tick_evaluation_ready=0;self.state.tick_display_progress=RetainedCloneProgress{copied_items:1,..Default::default()};return Ok(FlowEvaluationStep::Complete)}
        if self.state.pending_tick_display.as_ref().is_some_and(SessionLivePublication::published){if grant.maximum_depth==0{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original session cursor handoff requires depth"))}let original=self.state.pending_tick_display.take().unwrap();self.state.retirement.root=Some(ControlledRetirement::new(SessionCollectionOwner::LivePublication(original)).unwrap_or_else(|_|unreachable!("original session publication declares full retirement")));self.state.tick_display_progress=RetainedCloneProgress{copied_items:1,..Default::default()};self.state.tick_evaluation_ready=2;return Ok(FlowEvaluationStep::Working)}
        if self.state.pending_tick_display.is_none(){if grant.maximum_depth==0{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original session display intake requires depth"))}let text=&self.state.host.as_ref().and_then(SessionHostOwner::evaluating).unwrap().last_eval_json;self.state.pending_tick_display=Some(SessionLivePublication::new(text));self.state.tick_display_progress=RetainedCloneProgress{copied_items:1,..Default::default()};return Ok(FlowEvaluationStep::Working)}
        if !self.state.pending_tick_display.as_ref().unwrap().ready(){let state=&mut *self.state;let host=state.host.as_ref().and_then(SessionHostOwner::evaluating).unwrap();let result=state.pending_tick_display.as_mut().unwrap().step(&host.last_eval_json,effect);match result{Ok(progress)=>state.tick_display_progress=progress,Err(error)=>{state.tick_display_progress=error.retained_progress();return Err(error)}}return Ok(FlowEvaluationStep::Working)}
        self.state.retirement.preflight(grant)?;
        let mut shared=self.state.pending_tick_display.as_mut().unwrap().take_shared();
        match self.publish_eval_json(&mut shared,effect){Ok(Some(progress))=>self.state.tick_display_progress=progress,other=>{if let Some(shared)=shared{self.state.pending_tick_display.as_mut().unwrap().restore_shared(shared);}other?;return Ok(FlowEvaluationStep::Working)}}
        self.state.pending_tick_display.as_mut().unwrap().mark_published();Ok(FlowEvaluationStep::Working)
    }

    pub fn sync(&mut self, host: &FlowHost) -> bool {
        let remaining = host.pending_eval_widget_ids();
        self.status_json = build_flow_status_json(host, &remaining);
        if remaining.is_empty() {
            return false;
        }
        if self.tick_scheduled {
            return false;
        }
        self.tick_scheduled = true;
        true
    }

    /// 🔁️ Checks the existing partial-response ledger before sending a compact extension resume.
    pub fn has_evaluation_progress(&self,node_hash:u64)->bool {self.eval_progress_by_hash.contains_key(&node_hash)}

    /// ⏱️ One budgeted dag walk. `turn_started_us` is when the guest turn this walk belongs to began
    /// — `None` for a walk that opens its own turn, `Some` for one running inline inside a fold's
    /// turn, which then shares that turn's single deadline (see [`flow_eval_tick_budget`]).
    pub fn tick_cold(&mut self, host: &mut FlowHost, turn_started_us: Option<u64>) -> bool {
        self.tick_cold_with_seeds(host, turn_started_us, |_| {})
    }

    /// 🌱️ Ticks with generation seeds in the same snapshot comparison and cached evaluation.
    pub fn tick_cold_with_seeds(
        &mut self,
        host: &mut FlowHost,
        turn_started_us: Option<u64>,
        project: impl FnOnce(&mut std::collections::HashMap<String, neural_engine::Dictionary>),
    ) -> bool {
        self.tick_cold_preview_with_seeds(host, turn_started_us, true, project).0
    }

    /// 🧬️ Evaluates a window's current inputs without updating the shared edit-preview convergence.
    pub fn tick_cold_current_with_seeds(
        &mut self,
        host: &mut FlowHost,
        turn_started_us: Option<u64>,
        project: impl FnOnce(&mut std::collections::HashMap<String, neural_engine::Dictionary>),
    ) -> bool {
        self.tick_cold_preview_with_seeds(host, turn_started_us, false, project).0
    }

    /// 🎨️ Ticks the preview and reports whether its painted text changed.
    pub fn tick_cold_with_paint_change(
        &mut self,
        host: &mut FlowHost,
        turn_started_us: Option<u64>,
        project: impl FnOnce(&mut std::collections::HashMap<String, neural_engine::Dictionary>),
    ) -> (bool, bool) {
        self.state.scene_eval_paired=false;
        self.tick_cold_preview_with_seeds(host, turn_started_us, true, project)
    }

    fn tick_cold_preview_with_seeds(
        &mut self,
        host: &mut FlowHost,
        turn_started_us: Option<u64>,
        keep_convergence: bool,
        project: impl FnOnce(&mut std::collections::HashMap<String, neural_engine::Dictionary>),
    ) -> (bool, bool) {
        let levels = self.level_recorder(true).map(std::sync::Mutex::new);
        let remaining = host.evaluate_cold_step_observing(flow_eval_tick_budget(turn_started_us), &|hash| !self.has_evaluation_progress(hash), project, levels.as_ref()).expect("cold evaluation diagnostics require completed publication");
        self.install_levels(levels.and_then(|levels| levels.into_inner().ok()), remaining.is_empty()).into_iter().for_each(neural_engine::LevelRecord::retire_cold);
        while !host.baseline_publication_terminal_is_empty(){let demand=host.next_baseline_publication_demands(4096).expect("cold baseline demand");let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096.max(demand.copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};crate::cold_effect(grant,|effect|host.baseline_publication_step(effect)).expect("cold baseline publication turn").expect("cold baseline publication quote").expect("cold baseline publication");}
        let state = &mut *self.state;
        let previous = state.eval_json.replace(SharedOwner::from_cold(host.last_eval_json.clone()));
        self.status_json = build_flow_status_json(host, &remaining);
        if remaining.is_empty() {
            while !self.state.retirement.terminal_is_empty(){let d=self.state.retirement.demands(4096).expect("cold session retirement demand");let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096.max(d.copy_bytes),maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let retirement=&mut self.state.retirement;crate::cold_effect(grant,|effect|retirement.step(grant.maximum_copy_bytes,effect)).expect("cold session retirement turn");}
            let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};crate::cold_effect(grant,|effect|self.capture_baseline_from(host,effect)).expect("cold session baseline turn").expect("cold session baseline quote").expect("cold session baseline admission");
            if !self.baseline_capture_terminal_is_empty(){
                self.begin_retain_preview_meshes(Vec::new()).unwrap_or_else(|_|unreachable!("cold session membership starts after its admitted capture"));
                while !self.preview_retention_terminal_is_empty(){let d=self.next_preview_retention_demands(4096).expect("cold session membership demand");let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096.max(d.copy_bytes),maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};crate::cold_effect(grant,|effect|self.retain_preview_meshes_step(effect)).expect("cold session membership turn").expect("cold session membership quote").expect("cold session membership step");}
            }
        }
        let previous_fallback = previous.as_ref().map_or("", |text| text.as_str());
        let changed = self.repaint(host, remaining.is_empty(), keep_convergence, Some(previous_fallback));
        self.state.scene_eval_paired=remaining.is_empty()&&keep_convergence&&self.state.previous_snapshot.is_some()&&self.state.previous_channels.is_some();
        if let Some(previous) = previous { retire_session_collection_cold(SessionCollectionOwner::SourceLease(previous)); }
        self.tick_scheduled = !remaining.is_empty();
        (self.tick_scheduled, changed)
    }

    /// 🎞️ Prepares one preview wave before its separately funded publication turns.
    pub fn prepare_preview_tick(
        &self,
        host: &mut FlowHost,
        turn_started_us: Option<u64>,
        project: impl FnOnce(&mut std::collections::HashMap<String, neural_engine::Dictionary>),
    ) -> Result<(), ValueError> {
        host.prepare_preview_evaluation(flow_eval_tick_budget(turn_started_us), &|hash| !self.has_evaluation_progress(hash), project)
    }

    /// 📏️ Quotes the next actual session retirement or baseline handoff after the host publishes.
    pub fn preview_tick_finish_demands(&self, host: &FlowHost, copy: usize) -> Result<RetirementDemand, ValueError> {
        let state = &*self.state;
        if !host.pending_evaluation_ids().is_empty() {
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        if !state.retirement.terminal_is_empty() {
            return state.retirement.demands(copy);
        }
        if state.previous_snapshot.is_some() || state.previous_channels.is_some() {
            return state.retirement.admission_demands();
        }
        Ok(RetirementDemand { depth: 1, ..Default::default() })
    }

    /// 🎨️ Advances one session turn and reports the wave only after the baseline is captured.
    pub fn finish_preview_tick(
        &mut self,
        host: &FlowHost,
        keep_convergence: bool,
        effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<(Option<bool>, RetainedCloneProgress), ValueError> {
        let remaining = host.pending_evaluation_ids();
        let converged = remaining.is_empty();
        let grant = effect.grant();
        let demand = self.preview_tick_finish_demands(host, grant.maximum_copy_bytes)?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
            return Ok((None, Default::default()));
        }
        if converged && !self.state.retirement.terminal_is_empty() {
            let retirement = &mut self.state.retirement;
            let poll = retirement.step(grant.maximum_copy_bytes, effect);
            let progress = match poll {
                semio_framework_value::RetainedWorkPoll::Complete(turn) => turn.result.map_err(semio_framework_value::OriginalRetirementFailure::into_value_error)?.progress(),
                semio_framework_value::RetainedWorkPoll::Pending { .. } => Default::default(),
            };
            return Ok((None, progress));
        }
        let progress = if converged {
            let Some(progress) = self.capture_baseline_from(host, effect)? else { return Ok((None, Default::default())) };
            progress
        } else {
            RetainedCloneProgress { copied_items: 1, ..Default::default() }
        };
        let state = &mut *self.state;
        if let Some(previous) = state.eval_json.replace(SharedOwner::from_cold(host.last_eval_json.clone())) {
            retire_session_collection_cold(SessionCollectionOwner::SourceLease(previous));
        }
        self.status_json = build_flow_status_json(host, remaining);
        self.repaint(host, converged, keep_convergence, None);
        self.state.scene_eval_paired=converged&&keep_convergence&&self.state.previous_snapshot.is_some()&&self.state.previous_channels.is_some();
        self.tick_scheduled = !converged;
        Ok((Some(!converged), progress))
    }

    /// 🖼️ Advances what a preview PAINTS, and — on a converged walk only — what a later unconverged
    /// one may fall back on.
    ///
    /// 🪟️ The fallback is filtered through the host's CURRENT widget roster, so switching example
    /// replaces the graph instead of painting the previous example's leftovers over the new one: a
    /// node id the document no longer carries is not a node whose answer is merely late.
    fn repaint(&mut self, host: &FlowHost, converged: bool, keep_convergence: bool, previous_fallback: Option<&str>) -> bool {
        let painted = if converged || !keep_convergence { self.eval_json().to_owned() } else { merge_unanswered_eval_entries(self.eval_json(), &self.converged_eval_json, &host.host_snapshot) };
        let state = &mut *self.state;
        let current_eval = state.eval_json.as_ref().map_or("", |text| text.as_str());
        let before = if state.painted_eval_json.is_empty() { previous_fallback.unwrap_or(current_eval) } else { &state.painted_eval_json };
        let after = if painted.is_empty() { current_eval } else { &painted };
        let changed = before != after;
        std::mem::replace(&mut state.painted_eval_json, painted).retire_cold();
        if converged && keep_convergence {
            let converged_text = state.eval_json.as_ref().map_or_else(String::new, |text| text.as_str().to_owned());
            self.install_converged_eval(converged_text).retire_cold();
        }
        changed
    }

    /// 🔁️ Transfers one displaced converged backing to history and returns the former history to the caller's retirement owner.
    pub(crate) fn install_converged_eval(&mut self, text: String) -> String {
        let state = &mut *self.state;
        let previous = std::mem::replace(&mut state.converged_eval_json, text);
        std::mem::replace(&mut state.previous_converged_eval_json, previous)
    }

    pub fn eval_json(&self) -> &str {
        self.eval_json.as_ref().map_or("", |text| text.as_str())
    }

    /// 🪞️ Emits display-only channels paired with the exact current evaluation source.
    /// @see ../../📤️publication/🖼️display/🧬️scene-evaluation/🔣️.json
    pub fn scene_eval_json_for_snapshot(&self, source:&dyn FlowSnapshotSource, infos:&HistoryFoldIndex<String,OperatorInfo>)->Option<String>{self.scene_eval_json_for_level(source,infos,&[],1,"")}

    /// 🪆️ The same channels with the rows inside the cluster level `picks` leads to, one `(cluster, item, round)` per step down, as far as the level walk has published them for `count` instances.
    pub fn scene_eval_json_for_level(&self, source:&dyn FlowSnapshotSource, infos:&HistoryFoldIndex<String,OperatorInfo>, picks:&[(String,usize,usize)], count:usize, locale:&str)->Option<String>{
        if self.closing{return None}
        let generation=flow_extension_registry_generation();
        let mut tree=FlowHost::project_tree(source,infos);let seeds=FlowHost::project_seeds(source);
        let projected=FlowHost::scene_evaluation_source_from(&tree,&seeds);
        semio_os_flow_operators::artifact_nodes::ephemeral::overlay(self.preview_cache_identity,&mut tree);
        let matches=self.state.scene_eval_paired&&self.state.flow_extension_generation==generation&&self.state.previous_snapshot.as_deref().is_some_and(|baseline|baseline.tree_source()==&tree&&baseline.seed_source().len()==seeds.len()&&seeds.iter().all(|(key,value)|baseline.seed_source().get(key)==Some(value)));
        let inner=if matches{self.cluster_level_eval_entries(infos,picks,count)}else{Vec::new()};
        let provisional=!inner.is_empty()&&self.level_is_provisional(source,picks);
        tree.retire_cold();seeds.retire_cold();
        let mut channels=if matches{semio_framework_pack_json::parse(self.eval_json(),semio_framework_pack_json::JsonMemberPolicy::Reject).ok().filter(|value|value.as_object().is_some()).unwrap_or(semio_framework_pack_json::Value::Null)}else{semio_framework_pack_json::Value::Null};
        if let semio_framework_pack_json::Value::Object(rows)=&mut channels{for(key,row)in inner{let mut row=worded_level_row(row,locale);if provisional{if let semio_framework_pack_json::Value::Object(fields)=&mut row{fields.insert("provisional",semio_framework_pack_json::Value::Bool(true));}}rows.insert(key,row);}}
        for(node,operator)in self.running_nodes(){
            if!matches!(channels,semio_framework_pack_json::Value::Object(_)){channels=semio_framework_pack_json::object([]);}
            let semio_framework_pack_json::Value::Object(rows)=&mut channels else{continue};
            let mut row=rows.get(node).and_then(semio_framework_pack_json::Value::as_object).cloned().unwrap_or_default();
            let mut out=row.get("out").and_then(semio_framework_pack_json::Value::as_object).cloned().unwrap_or_default();
            out.insert(neural::NOTICES_KEY,running_notices(operator));
            row.insert("out",semio_framework_pack_json::Value::Object(out));
            rows.insert(node,semio_framework_pack_json::Value::Object(row));
        }
        if generation!=flow_extension_registry_generation(){return None}
        Some(semio_framework_pack_json::to_string(&semio_framework_pack_json::object([
            ("version".into(),semio_framework_pack_json::Value::Number(1.into())),
            ("channels".into(),channels),
            ("source".into(),projected),
            ("generation".into(),semio_framework_pack_json::Value::String(generation.to_string())),
        ])))
    }

    /// 📏️ Quotes the shared typed channels from an installed converged baseline.
    pub fn eval_channels_lease_demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        if self.closing || self.previous_snapshot.is_none() || self.previous_channels.is_none() { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "converged evaluation channels are unavailable")); }
        Ok(SharedOwner::<EvalChannels>::duplicate_demand())
    }

    /// ⛽️ Quotes the Work for retaining the actual typed baseline channels.
    pub fn eval_channels_lease_work_demand(&self) -> Result<u64, ValueError> {
        if self.closing || self.previous_snapshot.is_none() { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "converged evaluation baseline is unavailable")); }
        self.previous_channels.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "converged evaluation channels are unavailable"))?.duplicate_work_demand()
    }

    /// 🔐️ Retains the exact installed typed baseline channels under the caller’s original effect.
    pub fn retain_eval_channels_original(&self, output: &mut Option<SharedOwner<EvalChannels>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        if output.is_some() { return semio_framework_value::RetainedWorkOutcome { result: Err(ValueError::invariant("evaluation channels lease recipient is occupied")), work: 0 }; }
        let demand = match self.eval_channels_lease_demand() { Ok(demand) => demand, Err(error) => return semio_framework_value::RetainedWorkOutcome { result: Err(error), work: 0 } };
        let work = match self.eval_channels_lease_work_demand() { Ok(work) => work, Err(error) => return semio_framework_value::RetainedWorkOutcome { result: Err(error), work: 0 } };
        let remaining = match effect.remaining_work_units() { Ok(remaining) => remaining, Err(error) => return semio_framework_value::RetainedWorkOutcome { result: Err(error), work: 0 } };
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || remaining < work { return semio_framework_value::RetainedWorkOutcome { result: Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())), work: 0 }; }
        self.previous_channels.as_ref().expect("funded baseline channels remain borrowed").duplicate_into(output, effect)
    }

    /// 🔍️ Checks that the held channels are still this session’s paired converged baseline.
    pub fn owns_eval_channels(&self, source: &SharedOwner<EvalChannels>) -> bool {
        !self.closing && self.previous_snapshot.is_some() && self.previous_channels.as_ref().is_some_and(|current| current.same_original(source))
    }

    /// 🔗️ Leases this primary immutable evaluation allocation without copying its text.
    pub fn lease_eval_json(&self)->Option<SharedOwner<String>> {self.eval_json.as_ref().map(SharedOwner::alias)}

    /// 🔍️ Admits publication only while the current primary owner is the held source lease.
    pub fn owns_eval_json(&self,source:&SharedOwner<String>)->bool {self.eval_json.as_ref().is_some_and(|current|current.identity()==source.identity())}

    /// 🖼️ The evaluation a preview paints — see [`FlowEvalSessionState::painted_eval_json`]. This is
    /// what every publication carries; `eval_json` stays the live walk's own answer, because that is
    /// what the next walk, the pending-handle probe and every law about convergence read.
    pub fn painted_eval_json(&self) -> &str {
        if self.painted_eval_json.is_empty() {
            return self.eval_json();
        }
        &self.painted_eval_json
    }

    /// 🏁️ The last evaluation that fully converged — what a preview may fall back to while a node's
    /// new brep handle is still crossing and its tessellation has not landed yet.
    pub fn converged_eval_json(&self) -> &str {
        &self.converged_eval_json
    }

    /// 🪟️ Borrows the preceding convergence so a channel can retain its own geometry during tessellation.
    pub fn previous_converged_eval_json(&self) -> &str {
        &self.previous_converged_eval_json
    }

    /// 📤️ What this session owes ONE surface whose retained preview publication currently holds
    /// `retained`. See [`flow_eval_publication_for`] — the decision is per PUBLICATION TARGET, never
    /// per session: two preview windows on one instance each own their own retained bytes.
    pub fn eval_publication_for(&self, retained: Option<&str>) -> FlowEvalPublication {
        flow_eval_publication_for(self, retained)
    }

    pub fn status_json(&self) -> &str {
        if self.status_json.is_empty(){"{}"}else{&self.status_json}
    }

    /// 🧮️ The widgets an evaluation of `snapshot` still has to compute, read without constructing host custody.
    fn pending_for_snapshot(&self,snapshot:&dyn FlowSnapshotSource)->(HistoryFoldIndex<String,OperatorInfo>,Vec<String>){
        let infos=HistoryFoldIndex::new();let registry=self.operator_registry.clone().unwrap_or_else(semio_os_flow_operators::registry::flow_operator_registry);
        let generation=if self.operator_registry.is_some(){0}else{flow_extension_registry_generation()};let current=self.flow_extension_generation==generation;
        let previous=self.previous_channels.as_deref().filter(|_|current);
        let remaining=FlowHost::project_pending_widget_ids(snapshot,&infos,self.previous_snapshot.as_deref().filter(|_|current),previous,self.previous_channels.as_deref(),registry.as_ref(),self.neural_cache.as_ref().unwrap());
        (infos,remaining)
    }

    /// ⏳️ How many of the widgets an evaluation computes are done, and how many there are.
    pub fn evaluation_progress_for_snapshot(&self,snapshot:&dyn FlowSnapshotSource)->(usize,usize){
        let (_,remaining)=self.pending_for_snapshot(snapshot);
        let computed:Vec<&str>=snapshot.widgets().iter().filter(|widget|matches!(widget,Widget::Neuron{..}|Widget::Cluster{..}|Widget::Variable{..})).map(widget_id_for).collect();
        let remaining:BTreeSet<&str>=remaining.iter().map(String::as_str).collect();
        let pending=computed.iter().filter(|id|remaining.contains(*id)).count();
        (computed.len()-pending,computed.len())
    }

    /// 🪞️ Reproduces the detached status host read without constructing mutable host custody.
    pub fn status_json_for_snapshot(&self,snapshot:&dyn FlowSnapshotSource)->String{
        let (infos,remaining)=self.pending_for_snapshot(snapshot);
        let idle=if self.evaluation_halted(){BTreeSet::from([""])}else{BTreeSet::new()};
        let mut blocked=FlowHost::project_blocked_ports(snapshot,&infos,self.previous_channels.as_deref());
        let text=project_flow_status_json(snapshot,&remaining,"",&idle,|id|blocked.of(id));
        text
    }

    pub fn status_json_for_host(&self, host: &FlowHost) -> String {
        let remaining = host.pending_eval_widget_ids();
        build_flow_status_json(host, &remaining)
    }

    /// 📤️ Advances the original live evaluation lease while preserving progress and preview owners.
    pub fn publish_eval_json(&mut self,eval_json:&mut Option<SharedOwner<String>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
        self.state.scene_eval_paired=false;
        let incoming=eval_json.as_ref().ok_or_else(||ValueError::invariant("original live evaluation lease is absent"))?;
        if self.state.eval_json.as_ref().is_some_and(|current|current.identity()==incoming.identity()){let alias=eval_json.take().expect("checked live evaluation lease");return match alias.retire_shared_alias(){Ok(())=>Ok(Some(Default::default())),Err(alias)=>{*eval_json=Some(alias);Err(ValueError::invariant("original unchanged evaluation lease is not a counted alias"))}}}
        self.state.retirement.preflight(effect.grant())?;
        let Some(original)=self.state.eval_json.take()else{self.state.eval_json=eval_json.take();return Ok(Some(RetainedCloneProgress{copied_items:1,..Default::default()}))};
        let mut displaced=Some(SessionCollectionOwner::SourceLease(original));
        let turn=self.state.retirement.admit(&mut displaced,effect);
        match turn.result{
            Ok(Some(progress))=>{self.state.eval_json=eval_json.take();Ok(Some(progress))},
            result=>{let Some(SessionCollectionOwner::SourceLease(original))=displaced else{unreachable!("original live evaluation lease returned a different source family")};self.state.eval_json=Some(original);result.map(|_|None)},
        }
    }

    /// 🪙️ Borrows the pending Host publication demand without creating an evaluation owner.
    pub fn next_tick_publication_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{
        self.state.host.as_ref().and_then(SessionHostOwner::evaluating).map_or(Ok(Default::default()),|host|host.next_baseline_publication_demands(copy))
    }

    pub fn next_tick_publication_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.next_tick_publication_demands(0)?.copy_bytes)}
    pub fn next_tick_publication_capacity_byte_demand(&self,copy:usize)->Result<usize,ValueError>{Ok(self.next_tick_publication_demands(copy)?.capacity_bytes)}
    pub fn next_tick_publication_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.next_tick_publication_demands(0)?.release_bytes)}
    pub fn next_tick_publication_depth_demand(&self)->Result<usize,ValueError>{Ok(self.next_tick_publication_demands(0)?.depth)}

    /// 🎟️ Advances only the exact pending original Host publication under the incoming grant.
    pub fn tick_publication_step_progress(&self)->RetainedCloneProgress{self.state.host.as_ref().and_then(SessionHostOwner::evaluating).map_or(Default::default(),FlowHost::baseline_publication_step_progress)}

    pub fn tick_publication_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        let grant=effect.grant();
        let Some(host)=self.state.host.as_mut().and_then(SessionHostOwner::evaluating_mut)else{return Ok(RetainedCloneStep::Complete(Default::default()))};
        let step=host.baseline_publication_step(effect)?;
        semio_framework_value::retained_clone::admit_retained_clone_close(grant,step,host.baseline_publication_terminal_is_empty(),"Flow original retained tick publication")
    }

    /// 🔗️ Captures the original retained tick's completed shared baseline, preserving refusal custody.
    pub fn capture_tick_baseline_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
        if self.tick_host().is_none(){return Ok(Some(Default::default()))}
        let Some(SessionHostOwner::Evaluating(host))=self.state.host.take()else{unreachable!()};
        let result=self.capture_baseline_from(&host,effect);self.state.host=Some(SessionHostOwner::Evaluating(host));result
    }

    /// 🎟️ Publishes one preborn immutable evaluation after admitting the original reset owners.
    pub fn set_eval_json(&mut self,eval_json:&mut Option<SharedOwner<String>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{self.set_eval_json_original(eval_json,effect).result}

    /// 📤️ Keeps the original reset admission's actual work; the input stays with the caller until admitted.
    pub fn set_eval_json_original(&mut self,eval_json:&mut Option<SharedOwner<String>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
        use semio_framework_value::RetainedWorkOutcome;
        if let Err(error)=self.state.retirement.preflight(effect.grant()){return RetainedWorkOutcome{result:Err(error),work:0}}
        let mut original=Some(SessionCollectionOwner::Reset(SessionResetSources::take(&mut self.state,false)));
        let turn=self.state.retirement.admit(&mut original,effect);
        let result=match turn.result{
            Ok(Some(progress))=>{self.state.eval_json=eval_json.take();self.state.tick_scheduled=false;self.state.published_preview_mesh_digest=0;self.state.pending_host_cancelled=self.tick_host().is_some();Ok(Some(progress))},
            result=>{let Some(SessionCollectionOwner::Reset(original))=original else{unreachable!("original session reset returned a different source family")};original.restore(&mut self.state);result.map(|_|None)},
        };RetainedWorkOutcome{result,work:turn.work}
    }

    pub fn pending(&self) -> bool {
        self.tick_scheduled
    }
}

impl FlowEvalSession{
 /// 🧹️ Quotes one actual progress-arena slot and the original extracted Copy row.
 pub fn reply_progress_clear_demands(&self,slot:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:std::mem::size_of::<usize>()+std::mem::size_of::<u64>()+2*std::mem::size_of::<Option<(u64,PreviewEvalProgress)>>(),depth:if slot<self.state.eval_progress_by_hash.slot_count(){self.state.eval_progress_by_hash.next_slot_depth_demand(slot)?.max(self.state.eval_progress_by_hash.next_extract_slot_depth_demand(slot)?).max(1)}else{1},..Default::default()})}
 /// 📤️ Moves only the matching original progress row into the caller's retained close slot.
 pub fn clear_reply_progress_original(&mut self,hash:u64,slot:&mut usize,displaced:&mut Option<(u64,PreviewEvalProgress)>,g:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<(bool,RetainedCloneProgress)>{
  let mut work=0;let result=(||{if self.closing||displaced.is_some(){return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original reply progress close slot is occupied"))}let d=self.reply_progress_clear_demands(*slot)?;if g.maximum_items==0||g.maximum_copy_bytes<d.copy_bytes||g.maximum_depth<d.depth{return Ok((false,Default::default()))}work=1;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};if *slot>=self.state.eval_progress_by_hash.slot_count(){return Ok((true,progress))}let matched=self.state.eval_progress_by_hash.slot_entry(*slot).is_some_and(|(key,_)|*key==hash);if matched{*displaced=self.state.eval_progress_by_hash.extract_slot_if(*slot,|_,_|false);}*slot+=1;Ok((matched||*slot==self.state.eval_progress_by_hash.slot_count(),progress))})();semio_framework_value::RetainedWorkOutcome{result,work}
 }
}

#[cfg(test)]
mod preview_convergence_tests {
    use super::*;

    #[test]
    fn current_only_paint_keeps_edit_convergence() {
        let host = FlowHost::from_host_snapshot(FlowHostSnapshot::default());
        let mut session = FlowEvalSession::new();
        session.state.converged_eval_json = r#"{"edit":{"out":{}}}"#.into();
        session.state.previous_converged_eval_json = r#"{"older-edit":{"out":{}}}"#.into();
        let current = r#"{"generated":{"out":{}}}"#;
        session.state.eval_json = Some(SharedOwner::from_cold(current.into()));
        session.repaint(&host, false, false, None);
        assert_eq!(session.painted_eval_json(), current);
        session.repaint(&host, true, false, None);
        assert_eq!(session.painted_eval_json(), current);
        assert_eq!(session.converged_eval_json(), r#"{"edit":{"out":{}}}"#);
        assert_eq!(session.previous_converged_eval_json(), r#"{"older-edit":{"out":{}}}"#);
        host.retire_cold();
        session.retire_cold();
    }
}
