//! 🧮️ Evaluation steps and tree building of the flow host: the bounded evaluation steps, blocked ports, dirty widget ids, the status trees and the tree and cluster tree built from the DAG. See [`super`].

use super::*;

/// 🚧️ The blocked ports of any widget of one borrowed graph: the graph is indexed once and compiled at most once.
pub struct FlowBlockedPorts<'a>{
    host_snapshot:&'a dyn FlowSnapshotSource,
    kind_infos:&'a HistoryFoldIndex<String,OperatorInfo>,
    channels:Option<&'a EvalChannels>,
    graph:semio_framework_artifact_flow_flow::FlowGraphIndex<'a>,
    compiled:Option<(Tree,BTreeMap<String,Vec<usize>>)>,
}

impl FlowBlockedPorts<'_>{
    /// 🔎️ The required inputs of `widget_id` that are wired to a source without a value yet.
    pub fn of(&mut self,widget_id:&str)->Vec<String>{
        let Some(info)=self.graph.widget(widget_id).and_then(|widget|widget_operator_info(widget,self.kind_infos))else{return Vec::new()};
        let mut missing=Vec::new();
        if info.variadic_input.is_none(){
            let(host_snapshot,kind_infos)=(self.host_snapshot,self.kind_infos);
            let(tree,inbound)=self.compiled.get_or_insert_with(||{
                let tree=FlowHost::project_tree(host_snapshot,kind_infos);
                let mut inbound=BTreeMap::<String,Vec<usize>>::new();
                for(at,syn)in tree.synapses.iter().enumerate(){inbound.entry(syn.to.clone()).or_default().push(at);}
                (tree,inbound)
            });
            let wires=inbound.get(widget_id).map(Vec::as_slice).unwrap_or_default();
            for channel in &info.inputs{
                if channel.name=="*"||channel.cardinality!=neural::Cardinality::ExactlyOne||channel.default.is_some(){continue;}
                let mut wired=wires.iter().map(|&at|&tree.synapses[at]).filter(|syn|syn.to_port==channel.name).peekable();
                if wired.peek().is_none(){continue;}
                let ready=wired.all(|syn|self.channels.is_some_and(|channels|channels.outputs.contains_key(&syn.from))||matches!(self.graph.widget(&syn.from),Some(Widget::InputSlider{..}|Widget::InputNote{..}|Widget::InputImage{..})));
                if !ready{missing.push(channel.name.clone());}
            }
        }
        info.retire_cold();
        missing
    }
}

impl Drop for FlowBlockedPorts<'_>{
    fn drop(&mut self){
        if let Some((tree,_))=self.compiled.take(){tree.retire_cold();}
    }
}

impl FlowHost {
    pub fn evaluate_internal(&mut self) {
        self.evaluate_cold_step(EvalStepBudget::UNBOUNDED,&|_|true);
    }

    /// 🧵️ Advances one genuine source, evaluator, publication, or custody event with the caller's wallet.
    pub fn evaluate_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<FlowEvaluationStep,neural::OperatorWorkFailure>{
        self.evaluation_progress=Default::default();if cx.is_cancelled()||cx.should_yield(){return Ok(FlowEvaluationStep::Working)}let grant=cx.retained_grant();let demand=self.next_evaluation_demands(grant.maximum_copy_bytes)?;if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return Ok(FlowEvaluationStep::Working)}
        if !self.baseline_publication_terminal_is_empty(){let Some((result,performed))=cx.with_original_effect(grant,|_,effect|self.baseline_publication_step(effect))?else{return Ok(FlowEvaluationStep::Working)};self.evaluation_progress=self.baseline_publication_step_progress();cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));match result{Ok(_)=>cx.consume_retained(self.evaluation_progress).map_err(semio_framework_job::OriginalTurnFailure::from)?,Err(error)=>return Err(semio_framework_job::OriginalTurnFailure::debit_original(error.with_retained_progress(self.evaluation_progress),cx).into())}return Ok(FlowEvaluationStep::Working)}
        let generation=self.operator_registry_generation();
        if let Some(work)=self.pending_evaluation.as_mut(){
            if !work.source_matches(self.evaluation_revision,generation){work.begin_close()}
            if work.is_closing(){let completed=work.output_was_transferred()&&work.source_matches(self.evaluation_revision,generation);let result=semio_os_flow_host_source::close_with_poll(cx,demand,|body,effect|work.close_step(body,effect));self.evaluation_progress=work.step_progress();result?;if work.terminal_is_empty(){self.pending_evaluation=None;return Ok(if completed{FlowEvaluationStep::Complete}else{FlowEvaluationStep::Working})}return Ok(FlowEvaluationStep::Working)}
            let result=work.step(&self.host_snapshot,cx);self.evaluation_progress=work.step_progress();
            if let Some(output)=result?{match self.begin_work_publication(output){Ok(())=>self.pending_evaluation.as_mut().unwrap().begin_close(),Err((error,output))=>{self.pending_evaluation.as_mut().unwrap().restore_completion(output);return Err(error.into())}}}
            return Ok(FlowEvaluationStep::Working)
        }
        let registry=self.operator_registry.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original normal Host requires its preborn registry authority"))?.clone();
        self.pending_evaluation=Some(FlowEvaluationWork::new(self.kind_infos.clone(),registry,self.previous_channels.clone(),self.evaluation_revision,generation).with_baseline(self.current_baseline_snapshot()));self.evaluation_progress=RetainedCloneProgress{copied_items:1,..Default::default()};cx.consume_fuel(1);cx.consume_retained(self.evaluation_progress).map_err(semio_framework_job::OriginalTurnFailure::from)?;Ok(FlowEvaluationStep::Working)
    }
    pub fn evaluation_step_progress(&self)->RetainedCloneProgress{self.evaluation_progress}
    pub fn has_pending_evaluation(&self)->bool{self.pending_evaluation.is_some()||!self.baseline_publication_terminal_is_empty()}
    pub fn next_evaluation_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{
        if !self.baseline_publication_terminal_is_empty(){return self.next_baseline_publication_demands(copy)}
        self.pending_evaluation.as_ref().map_or(Ok(RetirementDemand{depth:1,..Default::default()}),|work|if work.is_closing()||!work.source_matches(self.evaluation_revision,self.operator_registry_generation())||work.fault().is_some(){work.next_close_demands(copy)}else{work.next_demands(&self.host_snapshot,copy)})
    }

    pub fn evaluate_cold_step(&mut self, budget: EvalStepBudget, source_required: &dyn Fn(u64) -> bool) -> Result<Vec<String>, ValueError> {
        self.evaluate_cold_step_with_seeds(budget, source_required, |_| {})
    }

    /// 📨️ Keeps the preview wave and its outstanding nodes with the same pending publication.
    pub fn prepare_preview_evaluation(
        &mut self,
        budget: EvalStepBudget,
        source_required: &dyn Fn(u64) -> bool,
        project: impl FnOnce(&mut HashMap<String, Dictionary>),
    ) -> Result<(), ValueError> {
        self.evaluate_cold_step_with_seeds(budget, source_required, project).map(drop)
    }

    /// 🌱️ Runs the cold diagnostic walk with caller-projected source values.
    pub fn evaluate_cold_step_with_seeds(
        &mut self,
        budget: EvalStepBudget,
        source_required: &dyn Fn(u64) -> bool,
        project: impl FnOnce(&mut HashMap<String, Dictionary>),
    ) -> Result<Vec<String>, ValueError> {
        self.evaluate_cold_step_observing(budget, source_required, project, None)
    }

    /// 📼️ The same walk, recording the values inside the open levels `levels` asks for.
    pub fn evaluate_cold_step_observing(
        &mut self,
        budget: EvalStepBudget,
        source_required: &dyn Fn(u64) -> bool,
        project: impl FnOnce(&mut HashMap<String, Dictionary>),
        levels: Option<&std::sync::Mutex<neural_engine::LevelRecorder>>,
    ) -> Result<Vec<String>, ValueError> {
        if !self.baseline_publication_terminal_is_empty(){return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original baseline publication must advance before another evaluation"))}
        self.drain_displaced();
        self.pending_extension_evals.clear();
        let tree = self.build_tree();
        let mut seeds = self.build_seeds();
        project(&mut seeds);
        let snapshot = TreeSnapshot::capture(&tree, &seeds);
        let dirty = compute_dirty_set(self.current_baseline_snapshot(), &snapshot);
        let unrecorded = levels.and_then(|levels| levels.lock().ok()).is_some_and(|recorder| !recorder.covered());
        if !unrecorded && self.baseline_answers_everything(&dirty) {
                        snapshot.retire_cold();
tree.retire_cold();
            seeds.retire_cold();
            self.publish_held_baseline();
            return Ok(Vec::new());
        }
        let evaluated_generation = self.operator_registry_generation();
        let registry = self.operator_registry();
        let evaluator = match levels { Some(levels) => Evaluator::new(registry.as_ref()).observing(levels), None => Evaluator::new(registry.as_ref()) };
        self.neural_cache.begin_epoch();
        let previous = self.current_baseline_channels();
        let mut dispatch = |kind: &str, input: &Dictionary| registry.as_ref().dispatch(kind, input);
        let budgeted = evaluator.evaluate_channels_budgeted(&tree, &seeds, &self.kind_infos, &mut dispatch, &self.neural_cache, &dirty, previous, budget,source_required);
        tree.retire_cold();
        seeds.retire_cold();
        match budgeted {
            Ok(BudgetedEval { channels, remaining, pending_extensions }) => {
                self.pending_extension_evals = pending_extensions;
                self.apply_preview_outputs(&channels.outputs);
                self.apply_export_outputs(&channels.outputs);
                self.last_eval_json = build_channel_eval_json(&self.host_snapshot, &channels, &self.kind_infos);
                if !remaining.is_empty(){
                    self.begin_eval_publication(snapshot,channels,evaluated_generation,false).unwrap_or_else(|_|unreachable!("original evaluation publication was checked before intake"));
                    if let Some(publication)=self.pending_baseline_publication.as_mut(){publication.pending=std::mem::take(&mut self.pending_extension_evals);publication.remaining=remaining.clone();}
                    return Ok(remaining);
                }
                self.neural_cache.sweep();
                self.begin_baseline_publication(snapshot,channels,evaluated_generation).unwrap_or_else(|_|unreachable!("original evaluation intake was checked before constructing owners"));
                if let Some(publication)=self.pending_baseline_publication.as_mut(){publication.pending=std::mem::take(&mut self.pending_extension_evals);}
                Ok(Vec::new())
            }
            Err(err) => {
                self.neural_cache.sweep();
                if self.last_eval_json.is_empty() || is_global_eval_error_json(&self.last_eval_json) {
                    self.last_eval_json = semio_framework_pack_json::to_string(&semio_framework_pack_json::object([("error".to_string(), semio_framework_pack_json::Value::String(err.to_string()))]));
                }
                Ok(Vec::new())
            }
        }
    }

    /// ♻️ Shows the held baseline in a host that received it without having published it itself.
    fn publish_held_baseline(&mut self) {
        if !self.last_eval_json.is_empty() {
            return;
        }
        let Some(channels) = self.previous_channels.clone() else { return };
        self.apply_preview_outputs(&channels.outputs);
        self.apply_export_outputs(&channels.outputs);
        self.last_eval_json = build_channel_eval_json(&self.host_snapshot, &channels, &self.kind_infos);
    }

    /// 🔌️ Consumes the wave of contributed-extension eval requests the last budgeted step parked.
    /// Empty when nothing is owed; otherwise every member may be invoked at once.
    pub fn take_pending_extension_evals(&mut self) -> Vec<neural::PendingExtensionEval> {
        std::mem::take(&mut self.pending_extension_evals)
    }

    /// 👀️ Probes which widget ids still need evaluation without computing anything (`budget = 0`) —
    /// used to decide whether a tick chain must be (re)armed and what to mark as computing/stale.
    pub fn eval_baseline_snapshot(&self) -> Option<&TreeSnapshot> {
        self.previous_snapshot.as_deref()
    }

    pub fn widget_blocked_ports(&self,widget_id:&str)->Vec<String>{Self::project_blocked_ports(&self.host_snapshot,&self.kind_infos,self.current_channels.as_deref().or(self.previous_channels.as_deref())).of(widget_id)}

    /// 🚧️ Resolves blocked ports from the same borrowed graph, seeded inputs and published channels.
    pub fn project_blocked_ports<'a>(host_snapshot:&'a dyn FlowSnapshotSource,kind_infos:&'a HistoryFoldIndex<String,OperatorInfo>,channels:Option<&'a EvalChannels>)->FlowBlockedPorts<'a>{
        FlowBlockedPorts{host_snapshot,kind_infos,channels,graph:semio_framework_artifact_flow_flow::FlowGraphIndex::new(host_snapshot.widgets(),host_snapshot.synapses()),compiled:None}
    }

    /// 🧭️ Which widgets an edit from `previous` to this document leaves DIRTY, in declaration order —
    /// the incremental contract as a number a law can read, without a contributed operator table and
    /// without running a single dispatch.
    ///
    /// ⚖️ This is exactly the set [`FlowHost::evaluate_step`] recomputes and its complement is exactly
    /// the set that free-rides on the previous channels: one `compute_dirty_set` over the same two
    /// [`TreeSnapshot`]s, so a law stating "moving `height` re-evaluates the extrude branch and
    /// nothing else" is stating what the evaluator does rather than a parallel rule that could drift
    /// from it (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    pub fn dirty_widget_ids_since(&self, previous: &FlowHost) -> Vec<String> {
        let (before_tree, before_seeds) = (previous.build_tree(), previous.build_seeds());
        let baseline = TreeSnapshot::capture(&before_tree, &before_seeds);
        before_tree.retire_cold();
        before_seeds.retire_cold();
        let tree = self.build_tree();
        let seeds = self.build_seeds();
        let current = TreeSnapshot::capture(&tree, &seeds);
        let dirty = compute_dirty_set(Some(&baseline), &current);
        current.retire_cold();
        baseline.retire_cold();
        tree.retire_cold();
        seeds.retire_cold();
        self.host_snapshot.widgets.iter().map(widget_id_for).filter(|id| dirty.contains(*id)).map(str::to_string).collect()
    }

    pub fn build_tree_for_status(&self) -> Tree {
        self.build_tree()
    }

    pub fn build_seeds_for_status(&self) -> HashMap<String, Dictionary> {
        self.build_seeds()
    }

    pub fn pending_eval_widget_ids(&self)->Vec<String>{Self::project_pending_widget_ids(&self.host_snapshot,&self.kind_infos,self.current_baseline_snapshot(),self.current_baseline_channels(),self.current_channels.as_deref().or(self.previous_channels.as_deref()),self.operator_registry().as_ref(),&self.neural_cache)}

    /// 👁️ Runs the same zero-dispatch probe against borrowed original evaluation authorities.
    pub fn project_pending_widget_ids(host_snapshot:&dyn FlowSnapshotSource,kind_infos:&HistoryFoldIndex<String,OperatorInfo>,previous_snapshot:Option<&TreeSnapshot>,previous_channels:Option<&EvalChannels>,active_channels:Option<&EvalChannels>,registry:&neural::Registry,cache:&NeuralCache)->Vec<String>{
        let tree=Self::project_tree(host_snapshot,kind_infos);let seeds=Self::project_seeds(host_snapshot);let snapshot=TreeSnapshot::capture(&tree,&seeds);let dirty=compute_dirty_set(previous_snapshot,&snapshot);snapshot.retire_cold();
        if dirty.is_empty()&&previous_channels.is_some()&&active_channels.is_some_and(|channels|channels.outputs.iter().next().is_some()){tree.retire_cold();seeds.retire_cold();return Vec::new();}
        let evaluator=Evaluator::new(registry);let mut probe=|kind:&str,_:&Dictionary|->Result<Dictionary,EvalError>{Err(EvalError::InvalidInput(format!("pending_eval_widget_ids probed a dispatch for {kind}")))};
        let pending=match evaluator.evaluate_channels_budgeted(&tree,&seeds,kind_infos,&mut probe,cache,&dirty,previous_channels,EvalStepBudget::PROBE,&|_|true){Ok(BudgetedEval{remaining,channels,..})=>{channels.retire_cold();remaining},Err(_)=>Vec::new()};tree.retire_cold();seeds.retire_cold();pending
    }

    // #region 🌳️TreeBuilding
    pub(in super::super) fn build_tree(&self) -> Tree {Self::project_tree(&self.host_snapshot,&self.kind_infos)}

    /// 🌳️ Compiles the same semantic tree directly from an immutable Flow document.
    pub fn project_tree(host_snapshot:&dyn FlowSnapshotSource,kind_infos:&HistoryFoldIndex<String,OperatorInfo>)->Tree{
        let fixture = Self::raw_dag_snapshot(host_snapshot,kind_infos);
        let (nodes, edges) = dag_host_snapshot_execution_rows(&fixture);
        let mut tree = Self::tree_from_dag(&nodes, &edges);
        neural::insert_conversions(&mut tree, &|kind| kind_infos.get(kind), &semio_os_flow_operators::flow_conversion_between);
        tree
    }

    // #region 🔗️DagTreeConversion
    pub fn tree_from_dag(nodes: &[WireNode], edges: &[WireEdge]) -> Tree {
        let neurons = nodes
            .iter()
            .map(|node| {
                let mut params = Self::dictionary_from_property_bag(&node.properties);
                if node.kind == CLUSTER_KIND {
                    if let Some(PropertyValue::String(name)) = node.properties.get("name") {
                        params = params.insert("name", NeuralValue::Atom(Atom::String(name.clone())));
                    }
                }
                let nested = if node.kind == CLUSTER_KIND { Self::cluster_tree_from_node(node).map(Box::new) } else { None };
                Neuron { id: node.id.clone(), kind: node.kind.clone(), params, tree: nested }
            })
            .collect();
        let synapses = edges.iter().enumerate().map(|(index, edge)| Synapse { id: format!("synapse-{index}"), from: edge.from.clone(), to: edge.to.clone(), from_port: edge.from_port.clone(), to_port: edge.to_port.clone() }).collect();
        Tree { neurons, synapses }
    }

    fn cluster_tree_from_node(node: &WireNode) -> Option<Tree> {
        cluster_tree_from_property(node.properties.get("clusterTree")?).ok()
    }

    fn dictionary_from_property_bag(bag: &PropertyBag) -> Dictionary {
        let mut dict = Dictionary::new();
        for (key, value) in bag {
            dict = dict.insert(key, Self::property_value_to_neural(value));
        }
        dict
    }

    fn property_scalar_text(value: &PropertyValue) -> String {
        match semio_framework_value::ToValue::to_value(value) {
            semio_framework_value::DslValue::String(text) => text,
            other => semio_framework_pack_json::to_json_string(&other),
        }
    }

    fn property_value_to_neural(value: &PropertyValue) -> NeuralValue {
        match value {
            PropertyValue::Integer(lexeme) => match lexeme.parse::<i64>() {
                Ok(integer) => NeuralValue::Atom(Atom::Integer(integer)),
                Err(_) => NeuralValue::Atom(Atom::String(Self::property_scalar_text(value))),
            },
            PropertyValue::String(_) | PropertyValue::Bytes(_) | PropertyValue::Ref(_) => {
                NeuralValue::Atom(Atom::String(Self::property_scalar_text(value)))
            }
            PropertyValue::Number(n) => NeuralValue::Atom(Atom::Decimal(*n)),
            PropertyValue::Bool(b) => NeuralValue::Atom(Atom::Boolean(*b)),
            PropertyValue::Null => NeuralValue::Atom(Atom::Null),
            PropertyValue::Array(items) => {
                let mut dict = Dictionary::new();
                for (index, row) in items.iter().enumerate() {
                    dict = dict.insert(index.to_string(), Self::property_value_to_neural(row));
                }
                NeuralValue::Dictionary(dict)
            }
            PropertyValue::Object(map) => {
                let mut dict = Dictionary::new();
                for (key, row) in map {
                    dict = dict.insert(key, Self::property_value_to_neural(row));
                }
                NeuralValue::Dictionary(dict)
            }
        }
    }
    // #endregion 🔗️DagTreeConversion
    // #endregion 🌳️TreeBuilding
}
