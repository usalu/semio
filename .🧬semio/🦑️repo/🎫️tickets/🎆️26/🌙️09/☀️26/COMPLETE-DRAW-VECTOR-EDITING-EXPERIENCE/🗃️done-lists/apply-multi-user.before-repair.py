#!/usr/bin/env python3
"""🧩️ Prepared edits of the multi-user work (`🩹️step-b-store-repairs.md`). `check` verifies every anchor and writes nothing,
`apply` writes all files of the chosen sets or nothing.

Run: python3 -I -B apply-multi-user.py check|apply [store] [gestures] [groups] [catchup] [limits] [wide]; no set named means all but `wide` (the 8 MiB batch), which is applied only when named."""
import os, sys

ROOT = os.path.abspath(__file__).split("/.🧬semio/")[0]
EDITS = {
    "store": [
        ('E1', '🧰️framework/🔨️modules/📡️replication/🔗️causal/🦀️.rs',
         '        assert!(self.original_seed_stage.is_none(),"original causal seed reservation must settle before cold cloning");\n        Self { original_seed_stage:None,original_seed_epoch:self.original_seed_epoch,envelopes: self.envelopes.clone(), applied: self.applied.clone(),',
         '        let mut applied = MutationDagFixedSlots::new();\n        for identity in self.visible_applied() { applied.push_reserved(identity.clone()); }\n        Self { original_seed_stage:None,original_seed_epoch:self.original_seed_epoch,envelopes: self.envelopes.clone(), applied,'),
        ('E2', '🧰️framework/🔨️modules/📡️replication/🔗️causal/🌱️original-seeds/🦀️.rs',
         '    pub fn original_seed_abort_demands(&self,owner:&OriginalMutationDagSeeds)->Result<RetirementDemand,ValueError>{self.check_original_seeds(owner)?;Ok(',
         '    /// 🪂️ Whether the DAG that issued this reservation dropped or replaced it.\n    pub fn original_seeds_preempted(&self,owner:&OriginalMutationDagSeeds)->bool{self.check_original_seeds(owner).is_err()}\n    /// \U0001faf3️ Gives the reservation up before this DAG retires; its suffix retires with the DAG.\n    pub fn abandon_original_seeds(&mut self){self.original_seed_stage=None;}\n    pub fn original_seed_abort_demands(&self,owner:&OriginalMutationDagSeeds)->Result<RetirementDemand,ValueError>{if self.original_seeds_preempted(owner){return Ok(Self::original_seed_commit_demands())}Ok('),
        ('E3', '🧰️framework/🔨️modules/📡️replication/🔗️causal/🌱️original-seeds/🦀️.rs',
         'let d=self.original_seed_abort_demands(original)?;if !retained_clone_grant_admits(grant,d){return Ok(None)}if self.applied.len()>original.base{',
         'let d=self.original_seed_abort_demands(original)?;if !retained_clone_grant_admits(grant,d){return Ok(None)}if !self.original_seeds_preempted(original)&&self.applied.len()>original.base{'),
        ('E4', '🧰️framework/🔨️modules/📡️replication/🔗️causal/🌱️original-seeds/🦀️.rs',
         'return Ok(Some((Some(identity),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))}self.original_seed_stage=None;',
         'return Ok(Some((Some(identity),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))}if !self.original_seeds_preempted(original){self.original_seed_stage=None;}'),
        ('E5', '🧰️framework/🔨️modules/📡️replication/🔗️causal/🌱️original-seeds/🦀️.rs',
         '#[path="🧪️.rs"]\nmod tests;',
         '#[path="🧪️.rs"]\nmod tests;\n#[cfg(test)]\n#[path="🧪️reserved-clone.rs"]\nmod reserved_clone;'),
        ('E6', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/🏗️store-owners-retained-reads-and-retirements/🦀️.rs',
         '        let previous = std::mem::replace(&mut *store_log.dag, next);',
         '        let mut previous = std::mem::replace(&mut *store_log.dag, next);\n        previous.abandon_original_seeds();'),
        ('E7', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/📤️message/🦀️.rs',
         ' let receipt=if stage.seed_owner.is_none(){',
         ' if stage.seed_owner.as_ref().is_some_and(|owner|store.log.dag.original_seeds_preempted(owner)){return Err(VcsError::ValidationFailed("batched publication became stale before commit".into()))}\n let receipt=if stage.seed_owner.is_none(){'),
        ('E8', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs',
         '            let refusal=|error:ValueError|VcsError::ValidationFailed(error.into_message());\n            let staged=publication.stage.as_mut().ok_or_else(||VcsError::ValidationFailed("diagnostic publication lost its original batch stage".into()))?;',
         '            store.owners.displaced_retirements.reserve(COMMIT_DISPLACED_HEADROOM)?;\n            let refusal=|error:ValueError|VcsError::ValidationFailed(error.into_message());\n            let staged=publication.stage.as_mut().ok_or_else(||VcsError::ValidationFailed("diagnostic publication lost its original batch stage".into()))?;'),
        ('E9', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs',
         'fn advance_apply_batch_inner<P, Mutation>(',
         '/// 🧮️ The displaced-owner headroom one commit may draw: its own owners and every stale prefix snapshot it evicts. Checked\n/// before the first write of the commit step, so no later replacement of that step can be refused.\npub(super) const COMMIT_DISPLACED_HEADROOM: usize = 32;\n\nfn advance_apply_batch_inner<P, Mutation>('),
        ('E10', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/📬️commit/🦀️.rs',
         ' let before=store.cursor.generation;',
         ' store.owners.displaced_retirements.reserve(COMMIT_DISPLACED_HEADROOM)?;\n if !store.log.dag.can_commit_original_seeds(stage.seed_owner.as_ref().ok_or_else(||fail("original commit lost its causal reservation"))?,grant.retained_grant()).map_err(VcsError::InverseRefused)?{return Ok(ArtifactStoreOneItemAdvance::Blocked)}\n let before=store.cursor.generation;'),
        ('E11', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️tool-transaction/🦀️.rs',
         'use batch::{announced_operations, publish_batch};',
         'use batch::{announced_operations, publish_batch};\n\n#[path = "🧯️commit-fault/🦀️.rs"]\nmod commit_fault;'),
        ('E12', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🎞️live/📥️lifted/🏪️store/🛰️history-lane-commands-and-outbound/🦀️.rs',
         '        store_live.prune_prefix_ring(store_owners)?;\n        store_owners.relieve_displaced_pressure().map(|_| ())',
         '        store_live.prune_prefix_ring(store_owners)?;\n        let _carried_over = store_owners.relieve_displaced_pressure();\n        Ok(())'),
        ('E13', '🧰️framework/🔨️modules/📡️replication/🔗️causal/🌱️original-seeds/🦀️.rs',
         '    /// 🪂️ Whether the DAG that issued this reservation dropped or replaced it.',
         '    /// 🚥️ Whether a publication holds the causal seed reservation.\n    pub fn original_seeds_reserved(&self)->bool{self.original_seed_stage.is_some()}\n    /// ↩️ Takes the reservation and its suffix back so that a local write goes first; the publication reports itself stale.\n    pub fn withdraw_original_seeds(&mut self){let Some(stage)=self.original_seed_stage.take()else{return};while self.applied.len()>stage.base{drop(self.applied.pop());}}\n    /// 🪂️ Whether the DAG that issued this reservation dropped or replaced it.'),
        ('E14', '🧰️framework/🔨️modules/📡️replication/🔗️causal/🦀️.rs',
         '        if let Err(error)=self.validate_seed(&mutation_id.0){',
         '        self.withdraw_original_seeds();\n        if let Err(error)=self.validate_seed(&mutation_id.0){'),
        ('E15', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/📤️message/🦀️.rs',
         ' if stage.seed_owner.as_ref().is_some_and(|owner|store.log.dag.original_seeds_preempted(owner)){return Err(VcsError::ValidationFailed("batched publication became stale before commit".into()))}\n let receipt=if stage.seed_owner.is_none(){',
         ' if stage.seed_owner.is_none()&&store.log.dag.original_seeds_reserved(){return Ok(Some(ArtifactStoreOneItemAdvance::Blocked))}\n if stage.seed_owner.as_ref().is_some_and(|owner|store.log.dag.original_seeds_preempted(owner)){return Err(VcsError::ValidationFailed("batched publication became stale before commit".into()))}\n let receipt=if stage.seed_owner.is_none(){'),
        ('E16', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️published-reload/🦀️.rs',
         'type Wire = ArtifactOperationWire<DemoMutation>;',
         '#[path = "🧨️reserved-seeds/🦀️.rs"]\nmod reserved_seeds;\n\ntype Wire = ArtifactOperationWire<DemoMutation>;'),
        ('E18', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️published-reload/🦀️.rs',
         '#[path = "🧨️reserved-seeds/🦀️.rs"]\nmod reserved_seeds;\n\ntype Wire = ArtifactOperationWire<DemoMutation>;',
         '#[path = "🔁️remote-history/🦀️.rs"]\nmod remote_history;\n\n#[path = "🧨️reserved-seeds/🦀️.rs"]\nmod reserved_seeds;\n\ntype Wire = ArtifactOperationWire<DemoMutation>;'),
    ],
    "gestures": [
        ("D1'", '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs',
         '    shared_at: u64,\n',
         '    shared_at: u64,\n    /// 🔁️ The last commit that published mutations, until the next press: what a rerun after a stale publication repeats.\n    retained: Option<DrawingRetainedCommit>,\n'),
        ("D2'", '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs',
         'shared_at: 0, ',
         'shared_at: 0, retained: None, '),
        ("D3'a", '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs',
         'pub struct DrawingInstanceOperationOwner {',
         "/// 📦️ One committed gesture as it was handed to publication, with the document it was computed against.\nstruct DrawingRetainedCommit {\n    command: &'static str,\n    release: Option<canvas_pointer_up::CanvasPointerUp>,\n    base: std::sync::Arc<DrawingSnapshot>,\n    mutations: Vec<DrawingMutation>,\n    effects: Vec<semio_plugin::Effect>,\n    transaction: Option<protocol::TransactionRef>,\n}\n\n/// 🧲️ Whether layer `id` differs, itself or in its place in the world, between `base` and `current`.\nfn layer_changed(base: &DrawingSnapshot, current: &DrawingSnapshot, id: &str) -> bool {\n    use semio_s_artifact_draw_drawing_model::find_drawing_layer;\n    find_drawing_layer(base, id) != find_drawing_layer(current, id) || semio_s_artifact_draw_drawing_editor_tool::layer_world_matrix(base, id) != semio_s_artifact_draw_drawing_editor_tool::layer_world_matrix(current, id)\n}\n\npub struct DrawingInstanceOperationOwner {"),
        ("D3'b", '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs',
         '        let mut dispatched = self.dispatch_gesture(payload, context)?;',
         '        let original = payload.original.as_ref();\n        if matches!(original.map(|original| original.command.as_ref()), Some(DrawingCommand::CanvasPointerDown(_) | DrawingCommand::CanvasEscape(_))) { self.retained = None; }\n        if self.active.is_none() {\n            if let Some(replayed) = self.repeat(payload, context)? { return Ok(Some(replayed)); }\n        }\n        let mut dispatched = self.dispatch_gesture(payload, context)?;\n        if let (Some(original), Some((emit, _))) = (original, dispatched.as_ref()) {\n            let release = match original.command.as_ref() {\n                DrawingCommand::CanvasPointerUp(up) if !up.cancelled => Some(Some(up.clone())),\n                DrawingCommand::CanvasCommitDraft(_) | DrawingCommand::CanvasDoubleClick(_) => Some(None),\n                _ => None,\n            };\n            if let Some(release) = release.filter(|_| !emit.artifact_mutations.is_empty()) {\n                self.retained = Some(DrawingRetainedCommit { command: original.command.command_id(), release, base: original.snapshot.clone(), mutations: emit.artifact_mutations.clone(), effects: emit.effects.clone(), transaction: emit.transaction.clone() });\n            }\n        }'),
        ("D3'c", '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs',
         '    fn dispatch_gesture(&mut self',
         '    /// 🔁️ The shell\'s rerun of a commit whose publication went stale: nothing when it already landed; otherwise every\n    /// mutation again under the same transaction, except a shear, node drag or gradient on a layer that itself changed, which\n    /// is refused, and a path edit on a changed path, which becomes a path of its own.\n    fn repeat(&mut self, payload: &DrawingGestureOperationPayload, context: &mut StepContext<\'_>) -> Result<Option<(Emit<DrawingMutation, NoConfigMutation, NoDraftMutation>, DrawingCanvasWindowTransient)>, Fault> {\n        let Some(original) = payload.original.as_ref() else { return Ok(None) };\n        let release = match original.command.as_ref() {\n            DrawingCommand::CanvasPointerUp(up) if !up.cancelled => Some(up.clone()),\n            DrawingCommand::CanvasCommitDraft(_) | DrawingCommand::CanvasDoubleClick(_) => None,\n            _ => return Ok(None),\n        };\n        let Some(kept) = self.retained.as_ref().filter(|kept| kept.command == original.command.command_id() && kept.release == release && kept.base.id == original.snapshot.id) else { return Ok(None) };\n        let current = original.snapshot.as_ref();\n        let find = |id: &str| semio_s_artifact_draw_drawing_model::find_drawing_layer(current, id);\n        let landed = kept.mutations.iter().all(|mutation| match mutation {\n            DrawingMutation::CreateLayer(create) => find(&semio_s_artifact_draw_drawing_model::layer_base(&create.layer).id.to_string_owner()).is_some(),\n            DrawingMutation::UpdatePathGeometry(update) => matches!(find(&update.layer_id.to_string_owner()), Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Path(path)) if path.segments == update.segments),\n            _ => false,\n        });\n        let window_transient = canvas_window::transient::from_snapshot(original.context.window_transient.as_ref());\n        if landed { self.retained = None; return Ok(Some((Emit::default(), window_transient))); }\n        let changed = |id: &str| layer_changed(&kept.base, current, id);\n        let (mut mutations, mut recovered) = (Vec::new(), false);\n        for mutation in &kept.mutations {\n            let overtaken = match mutation {\n                DrawingMutation::UpdateLayerTransform(update) => changed(&update.layer_id.to_string_owner()),\n                DrawingMutation::ReplaceLayerFill(replace) => changed(&replace.layer_id.to_string_owner()),\n                DrawingMutation::DragPathPoints(drag) => drag.targets.iter().any(|target| changed(&target.layer_id.to_string_owner())),\n                _ => false,\n            };\n            if overtaken {\n                self.retained = None;\n                return Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture-overtaken"), "drawing.gesture-overtaken"));\n            }\n            match mutation {\n                DrawingMutation::UpdatePathGeometry(update) if changed(&update.layer_id.to_string_owner()) => {\n                    let id = update.layer_id.to_string_owner();\n                    let operation = semio_plugin::AppOperationContext { app_instance_id: original.app_instance_id, parent_document_id: original.parent_document_id.clone(), operation_id: original.operation.operation.0, generation: original.operation.generation.0, canonical_base_revision: original.canonical_base_revision, retained: original.retained, authoring_seed: original.authoring_seed.clone() };\n                    let mut session = DrawingSession::new("pen", &operation.authoring_seed);\n                    session.identity_cancel = Some(context.cancel_token());\n                    let identity = session.with_identity_control(|control| canvas_pointer_down::prepare_identity(current, "path", &operation, control))?;\n                    let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_path_layer(identity, "Path", update.segments.clone());\n                    if let Some(source) = semio_s_artifact_draw_drawing_model::find_drawing_layer(&kept.base, &id) {\n                        let attributes = semio_s_artifact_draw_drawing_model::layer_base(source).attributes.clone();\n                        let base = semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer);\n                        base.attributes = attributes;\n                        base.transform = semio_s_artifact_draw_drawing_model::affine::drawing_matrix_to_transform(semio_s_artifact_draw_drawing_editor_tool::layer_world_matrix(&kept.base, &id));\n                    }\n                    mutations.push(semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(None, None, layer));\n                    recovered = true;\n                }\n                other => mutations.push(other.clone()),\n            }\n        }\n        let mut emit = Emit::mutations(mutations);\n        emit.effects = if recovered { Vec::new() } else { kept.effects.clone() };\n        if recovered {\n            let labels = original.context.view_state.as_deref().map(semio_plugin::resolve_labels::<semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels>);\n            emit.effects.extend(labels.map(|labels| semio_plugin::Effect::Notify { message: labels.path_continuation_unavailable.as_str().to_owned() }));\n        }\n        emit.transaction = kept.transaction.clone();\n        Ok(Some((emit, window_transient)))\n    }\n\n    fn dispatch_gesture(&mut self'),
        ('D4', '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs',
         '#[path = "👯️two-editor-laws/🦀️.rs"]\nmod two_editor_laws;',
         '#[path = "👯️two-editor-laws/🦀️.rs"]\nmod two_editor_laws;\n#[path = "🔁️rerun-laws/🦀️.rs"]\nmod rerun_laws;'),
        ('D6', '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📢️fault-notices/🦀️.rs',
         '            ("drawing.gesture.command",',
         '            ("drawing.gesture-overtaken", LocalizedLabel::native("Another change to this layer arrived first; your gesture was not applied. Repeat it.", "Eine andere Änderung an dieser Ebene kam zuerst; deine Geste wurde nicht übernommen. Führe sie erneut aus.")),\n            ("drawing.gesture.command",'),
        ('E17', '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️canvas-tool/🦀️.rs',
         '#[path="../🔬️snapping/🦀️.rs"]',
         '#[path="🔤️remote-text/🦀️.rs"]\nmod remote_text;\n#[path="../🔬️snapping/🦀️.rs"]'),
        ('D5', '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs',
         '            if let Some(original) = payload.original.as_ref() {\n                let selection',
         '            if !emit.artifact_mutations.is_empty() && emit.artifact_mutations.iter().all(|mutation| matches!(mutation, DrawingMutation::CreateLayer(_) | DrawingMutation::DragLayers(_) | DrawingMutation::RotateLayers(_) | DrawingMutation::ScaleLayers(_))) {\n                emit.depends = semio_plugin::PublicationDependency::Nothing;\n            }\n            if let Some(original) = payload.original.as_ref() {\n                let selection'),
    ],
    "groups": [
        ('G2a', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs',
         'envelope: semio_os_spr::MutationEnvelope) -> Result<semio_os_spr::MergeReport, VcsError>\nwhere\n    P: semio_os_spr::StoreState,\n    Mutation: semio_os_spr::StoreMutationFor<P>,\n{\n    ensure_durable_group_idle(store)?;',
         'unit: Vec<semio_os_spr::MutationEnvelope>) -> Result<semio_os_spr::MergeReport, VcsError>\nwhere\n    P: semio_os_spr::StoreState,\n    Mutation: semio_os_spr::StoreMutationFor<P>,\n{\n    ensure_durable_group_idle(store)?;'),
        ('G2b', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs',
         '    store.owners.displaced_retirements.reserve(2)?;\n    let mut candidate_dag = (*store.log.dag).clone();\n    let insertion = match candidate_dag.insert(envelope.clone()) {\n        Ok(insertion) => insertion,\n        Err(rejected) => {\n            store.owners.displaced_retirements.push_reserved(Box::new(ArtifactStoreConflictRetirement::causal_envelope(rejected.envelope)));\n            store.owners.displaced_retirements.push_reserved(Box::new(ArtifactStoreMutationDagRetirement::new(candidate_dag)));\n            return Err(VcsError::Backbone(rejected.error.to_string()));\n        }\n    };\n    if let semio_os_spr::InsertResult::AlreadyApplied(rejected) = insertion {\n        let equivalent = assert_equivalent_remote_mutation(store, &envelope);\n        store.owners.displaced_retirements.push_reserved(Box::new(ArtifactStoreConflictRetirement::causal_envelope(rejected)));\n        store.owners.displaced_retirements.push_reserved(Box::new(ArtifactStoreMutationDagRetirement::new(candidate_dag)));\n        equivalent?;\n        return Ok(no_op_report(store.log.merge_policy, store.log.applied_edit_ids.len()));\n    }\n',
         '    store.owners.displaced_retirements.reserve(unit.len() + 1)?;\n    let mut candidate_dag = (*store.log.dag).clone();\n    let mut arrived = false;\n    for envelope in unit {\n        let refused = match candidate_dag.insert(envelope.clone()) {\n            Ok(semio_os_spr::InsertResult::AlreadyApplied(rejected)) => {\n                let equivalent = assert_equivalent_remote_mutation(store, &envelope);\n                store.owners.displaced_retirements.push_reserved(Box::new(ArtifactStoreConflictRetirement::causal_envelope(rejected)));\n                equivalent.err()\n            }\n            Ok(_) => {\n                arrived = true;\n                None\n            }\n            Err(rejected) => {\n                store.owners.displaced_retirements.push_reserved(Box::new(ArtifactStoreConflictRetirement::causal_envelope(rejected.envelope)));\n                Some(VcsError::Backbone(rejected.error.to_string()))\n            }\n        };\n        if let Some(error) = refused {\n            store.owners.displaced_retirements.push_reserved(Box::new(ArtifactStoreMutationDagRetirement::new(candidate_dag)));\n            return Err(error);\n        }\n    }\n    if !arrived {\n        store.owners.displaced_retirements.push_reserved(Box::new(ArtifactStoreMutationDagRetirement::new(candidate_dag)));\n        return Ok(no_op_report(store.log.merge_policy, store.log.applied_edit_ids.len()));\n    }\n'),
        ('G2c', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs',
         '        store.log.clock.merge(&ready_envelope.timestamp);\n        batch.push(edit);\n    }\n',
         '        store.log.clock.merge(&ready_envelope.timestamp);\n        batch.push(edit);\n    }\n    join_edit_groups::<P, Mutation>(&mut batch, &store.log.envelope.schema);\n'),
        ('G2d', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs',
         '#[path = "🧩️atomic-ingest.rs"]\nmod atomic_ingest;',
         '/// 🧺️ Joins the operations of one commit into the one edit their sender holds, in authoring (identity) order.\nfn join_edit_groups<P, Mutation>(batch: &mut Vec<Edit<Mutation>>, schema: &str)\nwhere P: semio_os_spr::StoreState, Mutation: semio_os_spr::StoreMutationFor<P> {\n    let group = |edit: &Edit<Mutation>| edit.mutation_meta.first().and_then(|meta| meta.transaction.as_ref()).filter(|transaction| transaction.tool == protocol::TransactionRef::EDIT_GROUP_TOOL).map(|transaction| transaction.id.clone());\n    let at = |edit: &Edit<Mutation>| edit.mutation_meta.first().map(|meta| meta.timestamp.cmp_key());\n    batch.sort_by(|left, right| at(left).cmp(&at(right)).then_with(|| left.id.cmp(&right.id)));\n    let mut joined: Vec<Edit<Mutation>> = Vec::with_capacity(batch.len());\n    for mut edit in std::mem::take(batch) {\n        match joined.last_mut().filter(|head| group(head).is_some() && group(head) == group(&edit) && head.actor == edit.actor && head.line == edit.line) {\n            Some(head) => {\n                head.forwards.append(&mut edit.forwards);\n                head.mutation_meta.append(&mut edit.mutation_meta);\n                head.inverse.extend(std::mem::take(&mut *edit.inverse));\n                retire_scratch_edits::<P, Mutation>([edit]);\n            }\n            None => joined.push(edit),\n        }\n    }\n    for edit in &mut joined {\n        stamp_edit_semantics::<P, Mutation>(edit, schema);\n    }\n    *batch = joined;\n}\n\n#[path = "🧩️atomic-ingest.rs"]\nmod atomic_ingest;'),
        ('G2e', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs',
         '        for dependency in edit.mutation_meta.first().map(|meta| meta.dependencies.clone()).unwrap_or_default() {',
         '        for dependency in edit.mutation_meta.iter().flat_map(|meta| meta.dependencies.iter()) {'),
        ('G2f', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs',
         '    pub async fn ingest_remote(&mut self, envelope: semio_os_spr::MutationEnvelope) -> Result<semio_os_spr::MergeReport, VcsError> where P: Clone, Mutation: ColdMutation<P> {\n        let Some((open, edit)) = self.lift_open_transaction().await? else {\n            return self.ingest_remote_merge(envelope).await;\n        };\n        let report = self.ingest_remote_merge(envelope).await;',
         '    pub async fn ingest_remote(&mut self, envelope: semio_os_spr::MutationEnvelope) -> Result<semio_os_spr::MergeReport, VcsError> where P: Clone, Mutation: ColdMutation<P> {\n        self.ingest_remote_unit(vec![envelope]).await\n    }\n\n    /// 🧺️ Folds the envelopes of one commit as one edit.\n    async fn ingest_remote_unit(&mut self, unit: Vec<semio_os_spr::MutationEnvelope>) -> Result<semio_os_spr::MergeReport, VcsError> where P: Clone, Mutation: ColdMutation<P> {\n        let Some((open, edit)) = self.lift_open_transaction().await? else {\n            return self.ingest_remote_merge(unit).await;\n        };\n        let report = self.ingest_remote_merge(unit).await;'),
        ('G2g', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs',
         '    async fn ingest_remote_merge(&mut self, envelope: semio_os_spr::MutationEnvelope) -> Result<semio_os_spr::MergeReport, VcsError> where P: Clone, Mutation: ColdMutation<P> {\n        semio_os_store_engine_bundle::ingest_remote_merge(&mut self.parts(), envelope).await',
         '    async fn ingest_remote_merge(&mut self, unit: Vec<semio_os_spr::MutationEnvelope>) -> Result<semio_os_spr::MergeReport, VcsError> where P: Clone, Mutation: ColdMutation<P> {\n        semio_os_store_engine_bundle::ingest_remote_merge(&mut self.parts(), unit).await'),
        ('G2h', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs',
         '        for envelope in envelopes {\n            reports.push(self.ingest_remote(envelope).await?);\n        }\n        Ok(reports)',
         '        for unit in envelopes.chunk_by(|left, right| left.transaction.is_some() && left.transaction == right.transaction) {\n            reports.push(self.ingest_remote_unit(unit.to_vec()).await?);\n        }\n        Ok(reports)'),
        ('G2i', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs',
         '                    for envelope in envelopes {\n                        while self.owners.relieve_displaced_pressure()? {}\n                        reports.push(self.ingest_remote(envelope).await?);\n                    }',
         '                    for unit in envelopes.chunk_by(|left, right| left.transaction.is_some() && left.transaction == right.transaction) {\n                        while self.owners.relieve_displaced_pressure()? {}\n                        reports.push(self.ingest_remote_unit(unit.to_vec()).await?);\n                    }'),
        ('G2j', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/🦀️.rs',
         'include!("🧺️whole-edit-laws/🦀️.rs");',
         'include!("🧺️whole-edit-laws/🦀️.rs");\ninclude!("🧺️received-whole-edit/🦀️.rs");'),
    ],
    "catchup": [
        ('H1a', '🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🎞️hello-replay-tail-and-execution/🦀️.rs',
         "/// 🚰️ Walks the document's WAL once",
         "/// ⚖️ What `rows` weigh in one document batch: encoded bytes, envelopes, dependencies and target segments.\nfn database_sync_hello_tail_weight(rows: &[protocol::MutationEnvelope]) -> [usize; 4] {\n    rows.iter().fold([0; 4], |[bytes, envelopes, dependencies, segments], row| {\n        let mut encoded = Vec::new();\n        protocol::encode_envelope(row, &mut encoded);\n        [bytes + encoded.len() + 8, envelopes + 1, dependencies + row.dependencies.len(), segments + row.target.len()]\n    })\n}\n\n/// 📏️ Whether one frame may carry `page` and the next commit: a receiver takes at most one document batch at a time.\nfn database_sync_hello_tail_admits(page: [usize; 4], commit: [usize; 4]) -> bool {\n    let limits = [protocol::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES - 16, protocol::DOCUMENT_BACKBONE_BATCH_MAXIMUM_ENVELOPES, protocol::DOCUMENT_BACKBONE_BATCH_MAXIMUM_DEPENDENCIES, protocol::DOCUMENT_BACKBONE_BATCH_MAXIMUM_TARGET_SEGMENTS];\n    page.iter().zip(commit).zip(limits).all(|((held, next), limit)| held + next <= limit)\n}\n\n/// 🚰️ Walks the document's WAL once"),
        ('H1b', '🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🎞️hello-replay-tail-and-execution/🦀️.rs',
         '    let mut envelopes: Vec<protocol::MutationEnvelope> = Vec::new();\n    let mut head_seq = 0u64;',
         '    let mut envelopes: Vec<protocol::MutationEnvelope> = Vec::new();\n    let mut page_weight = [0usize; 4];\n    let mut head_seq = 0u64;'),
        ('H1c', '🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🎞️hello-replay-tail-and-execution/🦀️.rs',
         '                for (ordinal, row) in transaction_rows {\n                    if ordinal <= replica_head { continue; }\n                    if row',
         '                let rows: Vec<_> = transaction_rows.into_iter().filter(|(ordinal, _)| *ordinal > replica_head).map(|(_, row)| row).collect();\n                let weight = database_sync_hello_tail_weight(&rows);\n                if envelopes.is_empty() {\n                    page_weight = [0; 4];\n                } else if !database_sync_hello_tail_admits(page_weight, weight) {\n                    let prior = (transaction_start, std::mem::take(&mut head_edit_id), commit_seq - 1, prior_hash);\n                    DatabaseSyncHelloTailSlotFree(&handoff).await;\n                    database_sync_hello_control(&cancelled, &expired)?;\n                    handoff.lock().unwrap_or_else(std::sync::PoisonError::into_inner).page = Some((std::mem::take(&mut envelopes), prior));\n                    page_weight = [0; 4];\n                }\n                page_weight = std::array::from_fn(|at| page_weight[at] + weight[at]);\n                for row in rows {\n                    if row'),
        ('H1d', '🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️unit/🔁️wal-command-decoder-and-replay-laws/🦀️.rs',
         '/// ⚖️ A document of 50 000 single-command commits',
         '/// 📏️ Commits that together exceed one document batch leave in frames a receiver takes whole, never cutting a commit.\n#[semio_framework_async_macros::async_test]\nasync fn a_catch_up_frame_stays_within_one_document_batch() {\n    let dir = std::env::temp_dir().join(format!("db_sync_heavy_tail_{}", std::process::id()));\n    let _ = std::fs::remove_dir_all(&dir);\n    let fs = db_storage_fs::FsStorage::open(db_io_driver::db_io_test_pool(), &dir).await.unwrap();\n    let document: ArtifactId = "doc-heavy-tail".into();\n    let mut wal = db_actor::block_on(ArtifactWal::create(&fs, document.clone(), GroupCommitPolicy::default(), 0)).unwrap();\n    let fit = (protocol::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES / 401_024) as u64;\n    for commit in 0..=fit {\n        let mut records = db_wal_log::WalRecordBatch::new();\n        for part in 0..2u64 {\n            let mut envelope = sample_envelope(&format!("op-{commit}-{part}"), commit * 2 + part).await;\n            envelope.diff.payload = protocol::CausalPayload::try_from_slice(&vec![7; 200_000]).expect("payload");\n            assert!(records.push(command_record(&envelope).await).is_ok());\n        }\n        wal.submit(&fs, &[], &records, DurabilityClass::Os, commit).await.unwrap();\n        while records.close_step().unwrap() {}\n    }\n    wal.close().await.unwrap();\n    let (server, frames, _, _) = stream_hello_tail(std::sync::Arc::new(db_storage::DbBackend::Fs(fs)), document, None).await;\n    assert_eq!(frames.iter().map(|(envelopes, _)| envelopes.len()).collect::<Vec<_>>(), [2 * fit as usize, 2]);\n    assert!(frames.iter().all(|(envelopes, _)| protocol::encode_envelopes(envelopes).len() <= protocol::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES));\n    assert_eq!((frames[0].1.head_edit_ordinal, frames[0].1.last_commit_seq), (2 * fit, fit));\n    assert_eq!(frames[1].1, server);\n}\n\n/// ⚖️ A document of 50 000 single-command commits'),
    ],
    "limits": [
        ('L1a', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/🦀️.rs',
         '    /// 📚️ The admission of a gesture about to be recorded',
         '    /// 📏️ Charges one forward operation of `bytes` encoded bytes, and its envelope, against what one batch carries; derived\n    /// inverses never travel. Refused as [`VcsError::EditTooLarge`].\n    pub fn charge_shared(total: &mut usize, bytes: usize) -> Result<(), VcsError> {\n        if bytes > ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES {\n            return Err(VcsError::EditTooLarge { bytes, capacity: ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES });\n        }\n        *total = total.saturating_add(bytes + ARTIFACT_STORE_ENVELOPE_HEADER_BYTES);\n        if *total > ARTIFACT_STORE_EDIT_MAXIMUM_BYTES {\n            return Err(VcsError::EditTooLarge { bytes: *total, capacity: ARTIFACT_STORE_EDIT_MAXIMUM_BYTES });\n        }\n        Ok(())\n    }\n\n    /// 📚️ The admission of a gesture about to be recorded'),
        ('L1b', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/🦀️.rs',
         'pub const ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS: usize = 2;',
         'pub const ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS: usize = 2;\n\n#[cfg(test)]\n#[path = "🧪️tests/🧺️shared-edit-limit/🦀️.rs"]\nmod shared_edit_limit;'),
        ('L2', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️one-item-owners/📥️lifted/📬️publication/🦀️.rs',
         '    pub completed_bytes: u64,\n    pub mutation_retirement',
         '    pub completed_bytes: u64,\n    /// 📏️ Encoded bytes of the operations folded so far, for a publication that leaves this device.\n    pub encoded_bytes: usize,\n    pub mutation_retirement'),
        ('L3', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📬️store-owners-batch-fold-and-history/🦀️.rs',
         '            completed_bytes: 0,\n            mutation_retirement: None,',
         '            completed_bytes: 0,\n            encoded_bytes: 0,\n            mutation_retirement: None,'),
        ('L5', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📬️store-owners-batch-fold-and-history/🦀️.rs',
         'target.forwards.push(original.forwards.pop().expect("original one-item forward"));',
         'if publication.outbound&&!publication.transaction.as_ref().is_some_and(|transaction|semio_os_spr::atomic_group::is_atomic_backbone_tool(&transaction.tool)){ArtifactStoreOneItemFootprint::charge_shared(&mut stage.encoded_bytes,original.forwards.last().expect("original one-item forward").encode_op().map_err(|error|VcsError::Serialize(error.to_string()))?.len())?;}target.forwards.push(original.forwards.pop().expect("original one-item forward"));'),
        ('L6', '🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs',
         '"This change is too large to sync and was not applied.", "Diese Änderung ist zu gross für die Synchronisierung und wurde nicht übernommen."',
         '"A change is too large to share and was refused. Do it in smaller steps, with fewer or simpler items.", "Eine Änderung ist zu groß, um sie zu teilen, und wurde abgelehnt. In kleineren Schritten ausführen, mit weniger oder einfacheren Elementen."'),
        ('L7', '🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts',
         'en: "This change is too large to sync and was not applied.", de: "Diese Änderung ist zu gross für die Synchronisierung und wurde nicht übernommen."',
         'en: "A change is too large to share and was refused. Do it in smaller steps, with fewer or simpler items.", de: "Eine Änderung ist zu groß, um sie zu teilen, und wurde abgelehnt. In kleineren Schritten ausführen, mit weniger oder einfacheren Elementen."'),
        ('R1', '🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🦀️.rs',
         '/// 🕰️ One structural history step.',
         '/// 📦️ Id bytes one withdrawal or restoration carries at most, so that its payload stays within one operation.\npub const HISTORY_TRANSITION_PART_BYTES: usize = 196_608;\n\n#[cfg(test)]\n#[path = "🧪️tests/✂️parts/🦀️.rs"]\nmod part_laws;\n\nimpl HistoryTransition {\n    /// ✂️ A withdrawal or restoration too long for one operation, as several that fold to the same history: an edit named\n    /// by any of its operations is withdrawn or restored whole. Every other step is itself.\n    pub fn parts(self) -> Vec<Self> {\n        let (ids, revert) = match self {\n            Self::Revert { mutation_ids } => (mutation_ids, true),\n            Self::Reinstate { mutation_ids } => (mutation_ids, false),\n            other => return vec![other],\n        };\n        let mut parts = vec![Vec::new()];\n        let mut bytes = 0;\n        for id in ids {\n            let next = id.0.len() + 4;\n            if bytes + next > HISTORY_TRANSITION_PART_BYTES {\n                parts.push(Vec::new());\n                bytes = 0;\n            }\n            bytes += next;\n            parts.last_mut().expect("one part").push(id);\n        }\n        parts.into_iter().map(|mutation_ids| if revert { Self::Revert { mutation_ids } } else { Self::Reinstate { mutation_ids } }).collect()\n    }\n}\n\n/// 🕰️ One structural history step.'),
        ('R2', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🚦️cursor-admission-dispatch-and-apply-batch/🦀️.rs',
         '        timestamp.tick(now_ms());\n        let envelope = self.transition_envelope(&transition, dependencies, Vec::new(), timestamp);\n        self.install_transitions(vec![envelope], timestamp, None).await',
         '        let parts = transition.parts();\n        let split = parts.len() > 1;\n        let mut envelopes: Vec<semio_os_spr::MutationEnvelope> = Vec::with_capacity(parts.len());\n        for part in parts {\n            timestamp.tick(now_ms());\n            let own = match &part {\n                semio_os_spr::HistoryTransition::Revert { mutation_ids } | semio_os_spr::HistoryTransition::Reinstate { mutation_ids } if split => mutation_ids.clone(),\n                _ => dependencies.clone(),\n            };\n            let mut envelope = self.transition_envelope(&part, own, Vec::new(), timestamp);\n            if split {\n                envelope.transaction = Some(envelopes.first().and_then(|head| head.transaction.clone()).unwrap_or_else(|| protocol::TransactionRef::edit_group(envelope.mutation_id.0.clone())));\n            }\n            envelopes.push(envelope);\n        }\n        self.install_transitions(envelopes, timestamp, None).await'),
    ],
    "wide": [
        ('W1', '🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs',
         'pub const DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES: usize = 1_048_576;',
         'pub const DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES: usize = 8_388_608;'),
        ('W2', '🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts',
         '  maximumBytes: 1_048_576,',
         '  maximumBytes: 8_388_608,'),
        ('W3', '🧰️framework/🔨️modules/📡️replication/🟦️.ts',
         'export const DOCUMENT_BACKBONE_RETENTION_LIMITS = {\n  maximumBytes: 1_048_576,',
         'export const DOCUMENT_BACKBONE_RETENTION_LIMITS = {\n  maximumBytes: 8_388_608,'),
        ('W4', '🧰️framework/🔨️modules/📡️replication/🔗️causal/🦀️.rs',
         'pub const DOCUMENT_BACKBONE_PENDING_MAXIMUM_BYTES: usize = 1_048_576;',
         'pub const DOCUMENT_BACKBONE_PENDING_MAXIMUM_BYTES: usize = 8_388_608;'),
        ('W5', '🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts',
         'export const BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES = 1_048_576;',
         'export const BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES = 8_388_608;'),
        ('W6', '🧰️framework/🔨️modules/📡️replication/🔗️causal/🧪️tests/🧫️fixtures/🧮️document-backbone-batch-v1/🔣️.json',
         '"retention": { "maximumBytes": 1048576,',
         '"retention": { "maximumBytes": 8388608,'),
        ('W7', '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧪️reactor-contract-oracles/🟦️.ts',
         'pendingBytes: 1048576,',
         'pendingBytes: 8388608,'),
        ('W8', '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧪️reactor-contract-oracles/🟦️.ts',
         'batchFixture.retention, { maximumBytes: 1048576,',
         'batchFixture.retention, { maximumBytes: 8388608,'),
        ('W9', '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📡️backbone/🔗️binding/🧪️tests/🧫️fixtures/🔣️.json',
         '"pendingBytes": 1048576,',
         '"pendingBytes": 8388608,'),
        ('W10', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📬️store-owners-batch-fold-and-history/🦀️.rs',
         'if publication.outbound&&!publication.transaction.as_ref().is_some_and(|transaction|semio_os_spr::atomic_group::is_atomic_backbone_tool(&transaction.tool)){ArtifactStoreOneItemFootprint::charge_shared(',
         'if !publication.transaction.as_ref().is_some_and(|transaction|semio_os_spr::atomic_group::is_atomic_backbone_tool(&transaction.tool)){ArtifactStoreOneItemFootprint::charge_shared('),
        ('W11', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/🧪️tests/🧺️shared-edit-limit/🔣️.json',
         '"rows": [[0, 1920]], "refused": false },\n    { "name": "one operation more than the batch", "rows": [[0, 1921]]',
         '"rows": [[0, 16256]], "refused": false },\n    { "name": "one operation more than the batch", "rows": [[0, 16257]]'),
        ('W12', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/🗑️store-wire-scratch-owner-and-fold-history/🦀️.rs',
         '        for batch in document_backbone_batches(store_log.event_log()?) {\n            messages.push',
         '        for batch in document_backbone_batches(store_log.event_log()?) {\n            let bytes = semio_os_spr::encode_envelopes(&batch).len();\n            if bytes > semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES {\n                return Err(VcsError::EditTooLarge { bytes, capacity: semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES });\n            }\n            messages.push'),
        ('W13', '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs',
         '        self.pump().await?;\n        self.announce_history().await?;\n        self.bump()?;',
         '        self.pump().await?;\n        if let Err(error) = self.announce_history().await {\n            self.replace_backbone_retained(None)?;\n            self.log.envelope.backbone = None;\n            return Err(error);\n        }\n        self.bump()?;'),
        ('W14', '🌎️hub/🏗️bootstrap/🦀️.rs',
         'let fanout_capacity = 256;',
         'let fanout_capacity = 16;'),
        ('W15', '🌎️hub/🏗️bootstrap/🔌️document-socket/🧱️types/🦀️.rs',
         '/// 🪢 Preserves packet ordering',
         '/// 🧮️ What all sockets together may hold encoded for sending, in KiB.\npub const DOCUMENT_SOCKET_OUTBOUND_BUDGET_KIB: u32 = 512 * 1024;\n\nstatic DOCUMENT_SOCKET_OUTBOUND: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(DOCUMENT_SOCKET_OUTBOUND_BUDGET_KIB as usize);\n\n/// 🎟️ Waits for room to encode and send one relayed frame; dropping the permit frees it.\npub async fn document_socket_outbound_room(frame: &ServerFrame) -> tokio::sync::SemaphorePermit<\'static> {\n    let bytes = match frame {\n        ServerFrame::Commands { envelopes, .. } => envelopes.iter().map(|row| row.diff.payload.len() + 1_024).sum::<usize>(),\n        _ => 1_024,\n    };\n    let permits = u32::try_from(bytes.div_ceil(1_024)).unwrap_or(u32::MAX).min(DOCUMENT_SOCKET_OUTBOUND_BUDGET_KIB);\n    DOCUMENT_SOCKET_OUTBOUND.acquire_many(permits).await.expect("the outbound budget is never closed")\n}\n\n/// 🪢 Preserves packet ordering'),
        ('W16', '🌎️hub/🏗️bootstrap/🔌️document-socket/🦀️.rs',
         'use semio_hub_route_models::document_socket::{encode_document_fanout, submit_admitted_batch};',
         'use semio_hub_route_models::document_socket::{document_socket_outbound_room, encode_document_fanout, submit_admitted_batch};'),
        ('W17', '🌎️hub/🏗️bootstrap/🔌️document-socket/🦀️.rs',
         'let Ok(frames) = encode_document_fanout(&frame, &document_id).await else { break; };',
         'let _outbound = document_socket_outbound_room(&frame).await;\n                        let Ok(frames) = encode_document_fanout(&frame, &document_id).await else { break; };'),
        ('W18', '🌎️hub/🏗️bootstrap/🔌️document-socket/🦀️.rs',
         'ws.protocols([SESSION_PROTOCOL_V1])',
         'ws.max_message_size(protocol::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES + 65_536)\n        .protocols([SESSION_PROTOCOL_V1])'),
    ],
}
AFTER_STEP_A = {"D5": ("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/🦀️.rs", "enum PublicationDependency")}

files, changed, missing, skipped, placed, windows, mixed = {}, set(), [], [], [], set(), set()


def text(path):
    if path not in files:
        with open(os.path.join(ROOT, path), encoding="utf-8", newline="") as handle:
            files[path] = handle.read()
    return files[path]


def step_a_in_tree():
    path, mark = AFTER_STEP_A["D5"]
    return mark in text(path)


LATER = {"L5": "W10"}
REMOVED = {"wide": ["🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🧭️edit-lane/" + leaf for leaf in ("🦀️.rs", "🟦️.ts", "🧪️tests/🔣️.json", "🧪️tests/🟦️.ts")]}


def superseded(name, path):
    later = next((row for rows in EDITS.values() for row in rows if row[0] == LATER.get(name)), None)
    return later is not None and later[3] in text(path)


def replace(name, path, old, new):
    source = text(path)
    if "\r\n" in source:
        lines = source.count("\n")
        if lines != source.count("\r\n"):
            mixed.add(path)
        else:
            windows.add(path)
        old, new = old.replace("\n", "\r\n"), new.replace("\n", "\r\n")
    if new in source or superseded(name, path):
        placed.append(name)
    elif source.count(old) != 1:
        missing.append(f"{name}: {path}: {source.count(old)} matches of {old[:90]!r}")
    else:
        files[path] = source.replace(old, new)
        changed.add(path)


def main(argv):
    mode = argv[0] if argv else "check"
    chosen = argv[1:] or [name for name in EDITS if name != "wide"]
    if mode not in ("check", "apply") or any(name not in EDITS for name in chosen):
        sys.exit("usage: apply-multi-user.py check|apply [store] [gestures] [groups] [catchup] [limits] [wide]")
    if "wide" in chosen and "limits" not in chosen:
        chosen = ["limits"] + chosen
    total = 0
    for group in [name for name in EDITS if name in chosen]:
        for name, path, old, new in EDITS[group]:
            if name in AFTER_STEP_A and not step_a_in_tree():
                skipped.append(name)
                continue
            total += 1
            replace(name, path, old, new)
    for path in sorted(windows):
        print(f"Windows line ends (kept): {path}")
    for path in sorted(mixed):
        missing.append(f"mixed line ends: {path}")
    if missing:
        print("\n".join(missing))
        sys.exit(1)
    if mode == "apply":
        for path in sorted(changed):
            with open(os.path.join(ROOT, path), "w", encoding="utf-8", newline="") as handle:
                handle.write(files[path])
        for path in [path for group in chosen for path in REMOVED.get(group, [])]:
            try:
                os.remove(os.path.join(ROOT, path))
            except FileNotFoundError:
                pass
            except PermissionError:
                print(f"not removed in a read-only run: {path}")
    print(f"{mode} {' '.join(chosen)}: {total} edits fit, {len(placed)} already in place, {len(changed)} files {'written' if mode == 'apply' else 'would change'}" + (f"; skipped until step A: {' '.join(skipped)}" if skipped else ""))


main(sys.argv[1:])
