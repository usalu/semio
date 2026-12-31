//! 📦️ Pack scan and fold phases: the pack scan, decode, begin, fold, initialization catalog and genesis binding of the hydration step. See [`super`].

use super::*;

fn source_owner_matches(source: Option<&OwnerRef>, target: Option<&OwnerRef>, archived_parent: Option<&str>) -> bool {
    match (source, target, archived_parent) {
        (Some(source), Some(target), Some(parent)) => source.parent.artifact_id == parent && source.parent.dialect == target.parent.dialect && source.slot == target.slot && source.child_id == target.child_id && target.parent.artifact_id != parent,
        (source, target, None) => source == target,
        _ => false,
    }
}

impl<P, M> RetainedPersistedDocumentHydration<P, M>
where
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>+protocol::OpBinaryReceiving,
{
    /// 🔍 Scans the retained pack for the next record.
    pub(super) fn step_scan_pack(&mut self, cx: &mut StepContext<'_>) -> PersistedDocumentHydrationStep<P, M> {
        use semio_framework_value::ByteReadSource;
        let Some(pack) = self.pack.as_ref() else { return self.reject(MemberOpenDiagnostic::Decode); };
        let remaining = pack.byte_len().saturating_sub(self.pack_scanned);
        if remaining == 0 {
            self.phase = Phase::DecodePack;
            cx.consume_fuel(1);
            return PersistedDocumentHydrationStep::Pending(self.progress());
        }
        const PAGE_BYTES: usize = semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES;
        let grant = cx.retained_grant();
        let scanned = remaining.min(PAGE_BYTES).min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX));
        let scanned = if pack.contiguous().is_some() { scanned } else { scanned.min(grant.maximum_copy_bytes) };
        if scanned == 0 || (pack.contiguous().is_none() && (grant.maximum_items == 0 || grant.maximum_depth == 0)) {
            return PersistedDocumentHydrationStep::Pending(self.progress());
        }
        if let Some(bytes) = pack.contiguous() {
            self.pack_hasher.update(&bytes[self.pack_scanned..self.pack_scanned + scanned]);
        } else {
            let mut page = [0; PAGE_BYTES];
            if pack.read_bytes(self.pack_scanned, &mut page[..scanned]) != scanned {
                return self.reject(MemberOpenDiagnostic::Decode);
            }
            if cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: scanned, ..Default::default() }).is_err() {
                return self.reject(MemberOpenDiagnostic::Decode);
            }
            self.pack_hasher.update(&page[..scanned]);
        }
        self.pack_scanned += scanned;
        cx.consume_fuel(scanned as u64);
        PersistedDocumentHydrationStep::Pending(self.progress())
    }

    /// 🧬 Decodes the scanned pack record.
    pub(super) fn step_decode_pack(&mut self, cx: &mut StepContext<'_>) -> PersistedDocumentHydrationStep<P, M> {
        let Some(pack) = self.pack.as_ref() else { return self.reject(MemberOpenDiagnostic::Decode); };
        let decoded = match pack.contiguous() {
            Some(bytes) => P::decode_pack(bytes),
            None => P::decode_pack_from_source(pack, &Default::default()),
        };
        let initial = match decoded {
            Ok(initial) => initial,
            Err(_) => return self.reject(MemberOpenDiagnostic::Decode),
        };
        *self.initial = Some(initial);
        self.phase = Phase::Begin;
        cx.consume_fuel(1);
        PersistedDocumentHydrationStep::Pending(self.progress())
    }

    /// 🚦 Begins the hydration.
    pub(super) fn step_begin(&mut self, cx: &mut StepContext<'_>) -> PersistedDocumentHydrationStep<P, M> {
        use semio_framework_artifact_reference::io::text::artifact_reference::{ArtifactReferenceText as _};
        if self.target==PersistedDocumentHydrationTarget::Envelope{match self.bind_original_step(cx){Ok(true)=>{},Ok(false)=>return PersistedDocumentHydrationStep::Pending(self.progress()),Err(error)=>{*self.original_failure=Some(error);return self.reject(MemberOpenDiagnostic::Initialization)}}}
        if self.actor.0.trim().is_empty() { return self.reject(MemberOpenDiagnostic::Initialization); }
        let history = self.history.as_ref().expect("decoded history remains retained");
        let expected = self.expected.as_ref().expect("document identity remains retained");
        let schema = self.schema.as_ref().expect("document schema remains retained");
        let Some(composition) = history.composition.as_ref() else { return self.reject(MemberOpenDiagnostic::Identity) };
        let dialect=composition.dialect.as_ref().map(|(kind,standard,subset)|(kind.as_str(),standard.as_str(),subset.as_str()));
        if self.owner.is_none()&&composition.owner.is_some(){return self.reject(MemberOpenDiagnostic::Owner)}
        let history_owner = match composition.owner.as_ref() {
            Some((parent, slot, child_id)) => match ArtifactRef::parse_uri(parent) {
                Ok(parent) => Some(OwnerRef { parent, slot: slot.clone(), child_id: child_id.clone() }),
                Err(_) => return self.reject(MemberOpenDiagnostic::Owner),
            },
            None => None,
        };
        let owner_matches = source_owner_matches(history_owner.as_ref(), self.owner.as_ref(), self.archived_parent_id.as_deref());
        if !expected.matches(&history.doc_id,dialect) || history.schema != *schema || !owner_matches {
            return self.reject(MemberOpenDiagnostic::Identity);
        }
        if self.head.is_some() {
            if self.target!=PersistedDocumentHydrationTarget::Envelope&&semio_os_io::publish_native_snapshot::<P>().is_err() { return self.reject(MemberOpenDiagnostic::Initialization); }
            self.phase = if self.head_suffix.is_some_and(|(next, _)| next < history.edits.len()) { Phase::VerifyHeadSuffix } else { Phase::SeedHead };
            cx.consume_fuel(1);
            return PersistedDocumentHydrationStep::Pending(self.progress());
        }
        if self.target==PersistedDocumentHydrationTarget::Envelope{return self.begin_original_fold(cx)}
        if semio_os_io::publish_native_snapshot::<P>().is_err() { return self.reject(MemberOpenDiagnostic::Initialization); }
        *self.fold_job = Some(semio_os_spr::HistoryLog::fold_job(history.clone(), semio_os_spr::HistoryShape::Document));
        self.phase = Phase::Fold;
        cx.consume_fuel(1);
        PersistedDocumentHydrationStep::Pending(self.progress())
    }

    /// 🪄 Folds the decoded records into the history.
    pub(super) fn step_fold(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> PersistedDocumentHydrationStep<P, M> {
        if self.target==PersistedDocumentHydrationTarget::Envelope{return self.advance_original_fold(cx)}
        let mut fold_grant = match hydration_child_grant(grant, cx.fuel_remaining()) { Ok(child) => child, Err(diagnostic) => return self.reject(diagnostic) };
                        let body = fold_grant.maximum_copy_bytes;
    let job = self.fold_job.as_mut().expect("history fold job remains retained");
        let required_copy = match job.next_step_grant(1, fold_grant.maximum_copy_bytes) { Ok(required) => required.maximum_copy_bytes, Err(_) => return self.reject(MemberOpenDiagnostic::Replay) };
        fold_grant.maximum_copy_bytes = fold_grant.maximum_copy_bytes.max(required_copy.min(grant.maximum_copy_bytes));
        let result = job.step(fold_grant, body, &mut || cx.should_yield());
        self.fold_completed = job.completed();
        match result {
            Ok(semio_os_spr::HistoryFoldJobStep::Pending { progress, .. }) if progress.fits(fold_grant) => {
                if let Err(diagnostic) = semio_framework_os_store_member_open::record_member_step(cx, progress) { return self.reject(diagnostic); }
            }
            Ok(semio_os_spr::HistoryFoldJobStep::Ready { value: (fold, transitions, replay_order, conflicts), progress }) => {
                *self.replay_ids = Some(replay_order);
                *self.fold = Some(fold);
                *self.normalized_transitions = Some(transitions.into());
                *self.normalized_conflicts = Some(conflicts);
                if !progress.fits(fold_grant) || !self.fold_job.as_ref().is_some_and(ErasedSnapshotRetirement::terminal_is_empty) { return self.reject(MemberOpenDiagnostic::Replay); }
                if let Err(diagnostic) = semio_framework_os_store_member_open::record_member_step(cx, progress) { return self.reject(diagnostic); }
                self.fold_job.take();
                if self.target==PersistedDocumentHydrationTarget::Envelope{self.phase=Phase::BindGenesis}else{*self.initialization_catalog = Some(semio_os_store_initialization_runtime::lifted_store::ArtifactStoreInitializationOwnerCatalog::empty());self.phase=Phase::AdmitInitializationCatalog;}
            }
            _ => return self.reject(MemberOpenDiagnostic::Replay),
        }
        PersistedDocumentHydrationStep::Pending(self.progress())
    }

    /// 📇 Admits the initialization catalog.
    pub(super) fn step_admit_initialization_catalog(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> PersistedDocumentHydrationStep<P, M> {
        let child = match hydration_child_grant(grant, cx.fuel_remaining()) { Ok(child) => child, Err(diagnostic) => return self.reject(diagnostic) };
        let catalog = self.initialization_catalog.as_mut().expect("initialization retains its original page catalog");
        let progress = match catalog.admit_next(child) { Ok(progress) => progress, Err(_) => return self.reject(MemberOpenDiagnostic::Initialization) };
        if !progress.fits(child) { return self.reject(MemberOpenDiagnostic::Initialization); }
        let ready = catalog.admission_is_complete();
        if let Err(diagnostic) = semio_framework_os_store_member_open::record_member_step(cx, progress) { return self.reject(diagnostic); }
        if ready { self.phase = Phase::BindGenesis; }
        PersistedDocumentHydrationStep::Pending(self.progress())
    }

    /// 🌱 Binds the genesis snapshot.
    pub(super) fn step_bind_genesis(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> PersistedDocumentHydrationStep<P, M> {
        if let Some(rows)=self.normalized_transitions.as_mut(){if !rows.is_empty(){let Some(ledger)=self.transition_ledger.as_mut()else{return self.reject(MemberOpenDiagnostic::Initialization)};let p=match ledger.admit_deque_front(rows,grant){Ok(p)=>p,Err(_)=>return self.reject(MemberOpenDiagnostic::Initialization)};if let Err(d)=semio_framework_os_store_member_open::record_member_step(cx,p){return self.reject(d)}return PersistedDocumentHydrationStep::Pending(self.progress())}match owned_outcome(cx,grant,&mut self.normalized_transitions,&mut self.active).result {Ok(step)=>{if let Err(d)=semio_framework_os_store_member_open::record_member_step(cx,step.progress()){return self.reject(d)}},Err(_)=>return self.reject(MemberOpenDiagnostic::Initialization)}return PersistedDocumentHydrationStep::Pending(self.progress())}
        if self.target!=PersistedDocumentHydrationTarget::Envelope&&!self.initialization_catalog.as_ref().is_some_and(semio_os_store_initialization_runtime::lifted_store::ArtifactStoreInitializationOwnerCatalog::admission_is_complete) { return self.reject(MemberOpenDiagnostic::Initialization); }
        let mut child = match hydration_child_grant(grant, cx.fuel_remaining()) { Ok(child) => child, Err(diagnostic) => return self.reject(diagnostic) };
        let envelope_copy = 2 * std::mem::size_of::<ArtifactEnvelope<P, M>>();
        if self.envelope.is_some() {
            let need = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: envelope_copy, maximum_depth: 1, ..Default::default() };
            if let FoldQuoteVerdict::Unfundable(axis) = turn_quote_verdict(cx, need, envelope_copy as u64 + 1, 1, 1) {
                *self.original_failure = Some(axis.error().into());
                return self.reject(MemberOpenDiagnostic::Capacity);
            }
            if child.maximum_items == 0 || child.maximum_depth == 0 || grant.maximum_copy_bytes < envelope_copy || cx.fuel_remaining() <= envelope_copy as u64 {
                return PersistedDocumentHydrationStep::Pending(self.progress());
            }
            child.maximum_copy_bytes = envelope_copy;
        } else {
            let birth = match semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis::<P>::verified_pack_birth_demand() { Ok(birth) => birth, Err(_) => return self.reject(MemberOpenDiagnostic::Capacity) };
            if birth.admit(child).is_err() { return PersistedDocumentHydrationStep::Pending(self.progress()); }
        }
        let history = std::sync::Arc::get_mut(self.history.as_mut().expect("decoded history remains retained")).expect("fold aliases close before genesis binding");
        let fold = self.fold.as_mut().expect("derived history remains retained");
        let expected = self.expected.take().expect("document identity remains retained");
        let schema = self.schema.take().expect("document schema remains retained");
        let (mut envelope, initial_digest, progress) = if let Some(mut envelope) = self.envelope.take() {
            let digest = envelope.vcs.genesis.facts().digest();
            envelope.id = expected.id;
            envelope.schema = schema;
            (envelope, digest, RetainedCloneProgress { copied_items: 1, copied_bytes: envelope_copy, ..Default::default() })
        } else {
            let initial = self.initial.take().expect("typed initial snapshot remains retained");
            let digest = self.pack_digest.unwrap_or_else(|| *self.pack_hasher.finalize().as_bytes());
            let pack = self.pack.take().expect("stored genesis Pack remains retained");
            let (genesis, progress) = match semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis::admit_verified_physical_pack(initial, pack, digest, child) {
                Ok(admitted) => admitted,
                Err((_, initial, pack)) => { *self.initial = Some(initial); *self.pack = Some(pack); *self.expected = Some(expected); *self.schema = Some(schema); return self.reject(MemberOpenDiagnostic::Initialization); }
            };
            (crate::empty_document_envelope_from_genesis_owners::<P, M>(schema, expected.id, genesis, None), digest, progress)
        };
        envelope.dialect = expected.dialect;
        envelope.owner = self.owner.take();
        envelope.active_alternative_id = fold.alternative.take();
        envelope.viewer_checkpoint_id = history.viewer_checkpoint.take();
        envelope.cursor.as_mut().expect("new document retains its original cursor pages").checkpoint_id = fold.checkpoint.take();
        envelope.transitions = self.transition_ledger.take().expect("native transition ledger remains retained");
        envelope.conflicts = self.normalized_conflicts.take().expect("normalized conflict owners remain retained");
        if self.target!=PersistedDocumentHydrationTarget::Envelope{
            let supersessions=std::mem::take(&mut fold.supersessions);
            let current=envelope.vcs.genesis.facts().share_snapshot();
            let mut runtime=ArtifactStoreInitializationRuntime::new_with_owner_catalog(&envelope.id,&envelope.schema,current,initial_digest,semio_os_spr::ActorId(std::mem::take(&mut self.actor.0)),self.initialization_catalog.take().expect("fully admitted initialization catalog remains original"));
            let installed=runtime.set_supersessions(supersessions);*self.runtime=Some(runtime);*self.envelope=Some(envelope);
            if installed.is_err(){return self.reject(MemberOpenDiagnostic::Initialization)}
        }else{*self.envelope=Some(envelope)}
        self.phase = Phase::AdmitEnvelope;
        self.operation_index = 0;
        if !progress.fits(child) { return self.reject(MemberOpenDiagnostic::Initialization); }
        if let Err(diagnostic) = semio_framework_os_store_member_open::record_member_step(cx, progress) { return self.reject(diagnostic); }
        PersistedDocumentHydrationStep::Pending(self.progress())
    }
}

#[cfg(test)]
mod copy_owner_tests {
    use super::*;

    #[test]
    fn direct_rebind_checks_every_source_owner_component() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️copy-owner.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let dialect = |subset: &str| semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.test".into(), standard: "1".into(), subset: subset.into() };
            let source = OwnerRef { parent: ArtifactRef { artifact_id: row["sourceParent"].as_str().unwrap().into(), dialect: dialect(row["sourceSubset"].as_str().unwrap()) }, slot: row["sourceSlot"].as_str().unwrap().into(), child_id: row["sourceChild"].as_str().unwrap().into() };
            let target = OwnerRef { parent: ArtifactRef { artifact_id: row["destinationParent"].as_str().unwrap().into(), dialect: dialect("*") }, slot: "graph".into(), child_id: "child".into() };
            assert_eq!(source_owner_matches(Some(&source), Some(&target), row["archivedParent"].as_str()), row["accepted"].as_bool().unwrap(), "{row}");
        }
        assert!(!source_owner_matches(None, None, Some("old")));
    }
}
