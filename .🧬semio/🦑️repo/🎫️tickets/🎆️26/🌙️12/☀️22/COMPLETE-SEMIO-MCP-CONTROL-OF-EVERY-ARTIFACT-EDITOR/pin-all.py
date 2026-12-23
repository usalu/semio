# The rest of the checkout rule on top of pin-release.py: one door for every commit path, the laws of the publication
# paths, the checkout line choice and unsent announcements. pin-all.py [--check|--list] [<root>]; usable more than once.
import os,sys
args=[a for a in sys.argv[1:] if not a.startswith('--')]; listing='--list' in sys.argv; check=listing or '--check' in sys.argv
root=args[0] if args else '.'
S='🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store'; E=S+'/⚙️engine'
LANE=E+'/🎞️live/📥️lifted/🏪️store/🛰️history-lane-commands-and-outbound/🦀️.rs'
BUNDLE=E+'/🧳️bundle/🦀️.rs'; COMMIT=E+'/🧳️bundle/📬️commit/🦀️.rs'
GROUP=S+'/🧩️composition/📬️publication/🤝️group/🦀️.rs'
DISPATCH=E+'/📥️lifted/🏪️store/🚦️cursor-admission-dispatch-and-apply-batch/🦀️.rs'
QUEUED=S+'/🧪️tests/🧪️published-reload/🦀️.rs'
BATCH=S+'/🧪️tests/🌈️bin-03/🔬️unit/📚️batch-publication-and-stamped-clock-laws/🦀️.rs'
texts={}
def read(path): return texts.get(path) or open(os.path.join(root,path),encoding='utf8').read()
def sub(path,old,new,count=1):
    s=read(path)
    if new in s: texts[path]=s; return
    if s.count(old)!=count: sys.exit(f'anchor x{s.count(old)} in {path}: {old[:100]!r}')
    texts[path]=s.replace(old,new)
def append(path,marker,block):
    if not os.path.exists(os.path.join(root,path)): print('not under this root:',path,file=sys.stderr); return
    s=read(path); texts[path]=s if marker in s else s.rstrip('\n')+'\n\n'+block
if 'fn release_checkout' not in read(LANE): sys.exit('error: apply pin-release.py first')

sub(LANE,'''        store_live.reproject_now(store_log, store_owners, store_cursor)?;
        self.bump(store_log, store_owners, store_cursor, store_live)
    }
''','''        store_live.reproject_now(store_log, store_owners, store_cursor)?;
        Ok(())
    }

    /// 🚪️ The door of every publication into the edit log: leaves a checked-out checkpoint and refuses, before anything is
    /// recorded, an edit tagged to another line than the head is on.
    pub fn join_local_edit(&mut self, store_log: &mut StoreLog<P, Mutation>, store_owners: &mut StoreOwners<P, Mutation>, store_cursor: &mut StoreCursor<P, Mutation>, store_live: &mut StoreLive<P, Mutation>, edit_id: &str, line: &Option<String>) -> Result<(), VcsError> where P: Clone, Mutation: ColdMutation<P> {
        self.release_checkout(store_log, store_owners, store_cursor, store_live)?;
        if *line != store_log.envelope.active_alternative_id {
            return Err(VcsError::EditNotApplied { edit_id: edit_id.to_string() });
        }
        Ok(())
    }
''')
sub(LANE,'''    /// 👁 Looks at `checkpoint_id` on this replica only. The line stays the current one when that
    /// checkpoint is on it; otherwise it is the first registered alternative whose chain contains it.''','''    /// 👁 Looks at `checkpoint_id` on this replica only. The line stays the current one when that checkpoint is on it;
    /// otherwise it is the trunk when the trunk holds it, else the first registered alternative whose chain contains it.''')
s=read(LANE)
if 'trunk_checkpoint_ids' not in s:
    a=s.index('        let current = store_log.active_line_id();\n        let line = if'); b=s.index('        self.move_head(',a)
    texts[LANE]=s[:a]+'''        let (current, trunk) = (store_log.active_line_id(), store_log.trunk_alternative_id());
        let on_trunk = store_log.prospective_fold_at(&[], &semio_os_spr::ViewerHead { line_id: trunk.clone(), checkpoint_id: None })?.trunk_checkpoint_ids.iter().any(|id| *id == checkpoint_id);
        let holds = |alternative: &&semio_os_vcs::Alternative| alternative.checkpoint_ids.iter().any(|id| id == &checkpoint_id);
        let alternatives = &store_log.envelope.vcs.alternatives;
        let line = if (current == trunk && on_trunk) || alternatives.iter().filter(holds).any(|alternative| alternative.id == current) {
            current
        } else if on_trunk {
            trunk
        } else {
            alternatives.iter().find(holds).map(|alternative| alternative.id.clone()).unwrap_or(current)
        };
'''+s[b:]

sub(BUNDLE,'''            replace_pending_report_retained(store, PendingCommandReport::default())?;
            store.replay.release_checkout(store.log, store.owners, store.cursor, store.live)?;
            let staged = publication.stage.as_ref().and_then(|stage| stage.edit.as_ref());
            if let Some(edit) = staged.filter(|edit| edit.line != store.log.envelope.active_alternative_id) {
                return Err(VcsError::EditNotApplied { edit_id: edit.id.clone() });
            }
''','''            let unsent = store.replay.pending_report.take_outbound();
            replace_pending_report_retained(store, PendingCommandReport::default())?;
            store.replay.pending_report.author_outbound(unsent);
            if let Some(edit) = publication.stage.as_ref().and_then(|stage| stage.edit.as_ref()) {
                store.replay.join_local_edit(store.log, store.owners, store.cursor, store.live, &edit.id, &edit.line)?;
            }
''')
sub(COMMIT,''' let before=store.cursor.generation;
''',''' {let edit=stage.edit.as_ref().ok_or_else(||fail("original commit lost its prepared edit"))?;store.replay.join_local_edit(store.log,store.owners,store.cursor,store.live,&edit.id,&edit.line)?;}
 let before=store.cursor.generation;
''')
sub(COMMIT,''' stage.displaced_report=Some(semio_os_store_ledger::ArtifactStorePendingReportRetirement::new(std::mem::take(&mut *store.replay.pending_report)));
''',''' let unsent=store.replay.pending_report.take_outbound();
 stage.displaced_report=Some(semio_os_store_ledger::ArtifactStorePendingReportRetirement::new(std::mem::take(&mut *store.replay.pending_report)));
 store.replay.pending_report.author_outbound(unsent);
''')
sub(GROUP,'''        if publication.close_started || publication.cancel_requested { return Err("member group candidate was cancelled".into()); }
''','''        if publication.close_started || publication.cancel_requested { return Err("member group candidate was cancelled".into()); }
        if let Some(edit) = stage.edit.as_ref() { self.replay.join_local_edit(self.log, self.owners, self.cursor, self.live, &edit.id, &edit.line).map_err(|error| error.to_string())?; }
''')
s=read(DISPATCH)
if '        self.flush_outbound().await?;\n        self.replace_pending_report_retained' not in s:
    line='        self.replace_pending_report_retained(PendingCommandReport::default())?;\n'
    if s.count(line)!=3: sys.exit(f'anchor x{s.count(line)} in {DISPATCH}')
    texts[DISPATCH]=s.replace(line,'        self.flush_outbound().await?;\n'+line)

append(QUEUED,'fn a_queued_publication_after_a_checkout','''/// 🔓️ The publication that queues its own message keeps the checkout rule: an edit on an older checkpoint is shown, starts a
/// new line, and that line is announced with the next command.
#[semio_framework_async_macros::async_test]
async fn a_queued_publication_after_a_checkout_starts_a_new_line_and_is_shown() {
    let (_, declare) = wires().into_iter().next().expect("a wire");
    let mut store: DemoStore = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "demo", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    let mut owners = demo_closable_store_owners();
    owners.operation_wire = semio_os_store_operation_wire::original_edit::with_original_edit_message(declare(owners.operation_wire));
    store.install_document_store_owners_exact(owners);
    store.closes_on_drop();
    let (channel, remote) = ChannelBackbone::pair("checkout-publication").await;
    store.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
    let commit = || ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() };
    let mut next_value = 0;
    for operation in 1..=2 {
        publish_queued_gesture(&mut store, operation, 1, &mut next_value);
        test_support::dispatch_test_command(&mut store, commit()).await.expect("a checkpoint");
    }
    let first = store.envelope().vcs.checkpoints[0].id.clone();
    test_support::dispatch_test_command(&mut store, ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first }).await.expect("checkout");
    publish_queued_gesture(&mut store, 3, 1, &mut next_value);
    assert_eq!((store.snapshot_ref().n, store.envelope().viewer_checkpoint_id.clone(), store.applied_edit_ids().len()), (Some(3), None, 2));
    assert!(store.envelope().active_alternative_id.is_some() && store.envelope().vcs.alternatives.len() == 1, "the edit is on a new line");
    drain_announced(&remote);
    test_support::dispatch_test_command(&mut store, commit()).await.expect("a checkpoint of the new line");
    assert_eq!(drain_announced(&remote).1.len(), 2, "the new line and its checkpoint are announced");
}
''')
append(BATCH,'fn a_batched_edit_after_a_checkout','''/// 🔓️ The batched publication keeps the checkout rule: an edit on an older checkpoint is shown on a new line.
#[semio_framework_async_macros::async_test]
async fn a_batched_edit_after_a_checkout_starts_a_new_line_and_is_shown() {
    let mut store = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "checkout-batch", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    store.install_document_store_owners_exact(demo_closable_store_owners()).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
    let commit = || ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() };
    for (operation, value) in [(61, 1), (62, 2), (63, 3)] {
        if operation == 63 {
            let first = store.envelope().vcs.checkpoints[0].id.clone();
            test_support::dispatch_test_command(&mut store, ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first }).await.expect("checkout");
        }
        let (mut publication, receipt) = publish_demo_batch(&mut store, operation, vec![DemoMutation::SetN(SetN { n: value })]).await;
        receipt.expect("published");
        assert!(publication.acknowledge());
        publication.begin_close();
        close_durable_publication(&mut publication);
        if operation < 63 {
            test_support::dispatch_test_command(&mut store, commit()).await.expect("a checkpoint");
        }
    }
    let shown = (store.snapshot_ref().n, store.envelope().viewer_checkpoint_id.clone(), store.applied_edit_ids().len(), store.envelope().active_alternative_id.is_some());
    close_demo_artifact_store(&mut store);
    assert_eq!(shown, (Some(3), None, 2, true));
}
''')
PUMP=E+'/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs'
STAGE=E+'/🗄️stage/📥️lifted/🗄️durable-group/🦀️.rs'
V='🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs/🚨️vcs-errors/🦀️.rs'
CONF='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🏛️reserved/⚠️configuration/🦀️.rs'
FAIL=S+'/🕰️history/🏁️replay/⚠️failure/🦀️.rs'
NOTICE='🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs'
NOTICE_TS='🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts'
NOTICES='🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/🧫️history-notices/🔣️.json'
VIEWER=S+'/🧪️tests/🧪️viewer-head/🦀️.rs'
UNIT=S+'/🧩️composition/🗄️durable-group/🧪️tests/🔬️unit'
FIXTURES=UNIT+'/🧰️group-outcome-and-store-fixtures/🦀️.rs'
RECOVERY=UNIT+'/🔁️recovery-over-history-laws/🦀️.rs'
MEMBER=S+'/🧪️tests/🏙️bin-01/🔬️unit/🏷️catalog-staging-command-refusal-and-direct-fixture-laws/🦀️.rs'

sub(PUMP,'''        self.commit_transition(semio_os_spr::HistoryTransition::Reinstate { mutation_ids: mutation_ids.clone() }, mutation_ids).await''','''        let reinstate = semio_os_spr::HistoryTransition::Reinstate { mutation_ids: mutation_ids.clone() };
        if self.log.envelope.viewer_checkpoint_id.is_some() {
            if self.log.checkout_release()?.is_some_and(|release| release.branch.is_none()) {
                self.replay.release_checkout(&mut self.log, &mut self.owners, &mut self.cursor, &mut self.live)?;
            } else {
                let mut clock = self.log.clock;
                clock.tick(now_ms());
                let candidate = self.log.transition_envelope(&reinstate, mutation_ids.clone(), Vec::new(), clock);
                if !self.log.prospective_fold(std::slice::from_ref(&candidate))?.applied.iter().any(|id| *id == edit_id) {
                    return Err(VcsError::RedoNotShown { edit_id });
                }
            }
        }
        self.commit_transition(reinstate, mutation_ids).await''')
sub(STAGE,'''    let group_id = outcome.prepared.authority().group_id().unwrap_or_default();
    if !valid_hash(group_id)''','''    if store.replay.join_local_edit(store.log, store.owners, store.cursor, store.live, &outcome.prepared.edit().id, &outcome.prepared.edit().line).is_err() {
        return reject(DurableOwnedGroupDecisionError::InvalidFrontier, outcome);
    }
    let group_id = outcome.prepared.authority().group_id().unwrap_or_default();
    if !valid_hash(group_id)''')

sub(V,'''    EditNotApplied { edit_id: String },''','''    EditNotApplied { edit_id: String },
    /// 🙅️ The checked-out checkpoint does not hold the undone edit, so redoing it would not be shown.
    RedoNotShown { edit_id: String },''')
sub(V,'''            Self::EditNotApplied { edit_id } => write!''','''            Self::RedoNotShown { edit_id } => write!(formatter, "the checked-out checkpoint does not show edit {edit_id}; switch to its line to redo it"),
            Self::EditNotApplied { edit_id } => write!''')
sub(V,'''            Self::EditNotApplied { .. } => "history.edit-not-applied",''','''            Self::EditNotApplied { .. } => "history.edit-not-applied",
            Self::RedoNotShown { .. } => "history.redo-not-shown",''')
sub(CONF,'''VcsError::EditNotApplied{..}=>"editNotApplied"}}''','''VcsError::EditNotApplied{..}=>"editNotApplied",VcsError::RedoNotShown{..}=>"redoNotShown"}}''')
sub(CONF,'''VcsError::EditNotApplied{edit_id}=>edit_id,''','''VcsError::EditNotApplied{edit_id}|VcsError::RedoNotShown{edit_id}=>edit_id,''')
sub(CONF,'''VcsError::EditNotApplied{edit_id}=>match path''','''VcsError::EditNotApplied{edit_id}|VcsError::RedoNotShown{edit_id}=>match path''')
sub(FAIL,'VcsError::EditNotApplied{..}=>"editNotApplied",','VcsError::EditNotApplied{..}=>"editNotApplied",VcsError::RedoNotShown{..}=>"redoNotShown",')
sub(FAIL,'VcsError::EditNotApplied{edit_id}=>Some(edit_id),','VcsError::EditNotApplied{edit_id}|VcsError::RedoNotShown{edit_id}=>Some(edit_id),')
sub(FAIL,'VcsError::EditNotApplied{..}=>&["editId"],','VcsError::EditNotApplied{..}|VcsError::RedoNotShown{..}=>&["editId"],')
sub(FAIL,'(VcsError::EditNotApplied{edit_id},0)=>','(VcsError::EditNotApplied{edit_id}|VcsError::RedoNotShown{edit_id},0)=>')
EN='This change is not part of the checked-out checkpoint. Switch to its line to redo it.'
DE='Diese Änderung gehört nicht zum ausgecheckten Prüfpunkt. Zum Wiederholen zur zugehörigen Linie wechseln.'
sub(NOTICE,'    ("history.replaying",',f'    ("history.redo-not-shown", "{EN}", "{DE}"),\n    ("history.replaying",')
sub(NOTICE_TS,'  { code: "history.replaying",',f'  {{ code: "history.redo-not-shown", en: "{EN}", de: "{DE}" }},\n  {{ code: "history.replaying",')
sub(NOTICES,'    {\n      "code": "history.replaying",',f'    {{\n      "code": "history.redo-not-shown",\n      "en": "{EN}",\n      "de": "{DE}"\n    }},\n    {{\n      "code": "history.replaying",')

append(VIEWER,'fn a_redo_under_a_checkout_is_shown_or_refused','''/// ⏩️ A redo under a checked-out checkpoint is shown or refused: with nothing else after the checkpoint the line continues,
/// with later work an edit the checkpoint does not hold is refused and nothing is recorded.
#[semio_framework_async_macros::async_test]
async fn a_redo_under_a_checkout_is_shown_or_refused() {
    let commit = || ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() };
    for (later, expected) in [(false, Some(11)), (true, None)] {
        let mut store = fresh("redo-after-checkout", Some(0)).await;
        test_support::dispatch_test_command(&mut store, ArtifactCommand::Apply { mutations: vec![DemoMutation::AddN(AddN { delta: 1 })], transaction: None }).await.expect("first edit");
        test_support::dispatch_test_command(&mut store, commit()).await.expect("a checkpoint");
        for delta in if later { vec![10, 100] } else { vec![10] } {
            test_support::dispatch_test_command(&mut store, ArtifactCommand::Apply { mutations: vec![DemoMutation::AddN(AddN { delta })], transaction: None }).await.expect("a later edit");
        }
        test_support::dispatch_test_command(&mut store, ArtifactCommand::Undo).await.expect("undo");
        let first = store.envelope().vcs.checkpoints[0].id.clone();
        test_support::dispatch_test_command(&mut store, ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first }).await.expect("checkout");
        let transitions = store.envelope().transitions.len();
        let redone = test_support::dispatch_test_command(&mut store, ArtifactCommand::Redo).await;
        match expected {
            Some(n) => assert_eq!((redone.is_ok(), store.snapshot_ref().n, store.envelope().viewer_checkpoint_id.clone()), (true, Some(n), None)),
            None => {
                assert!(matches!(redone, Err(VcsError::RedoNotShown { .. })), "a redo the head would not show is refused");
                assert_eq!((store.snapshot_ref().n, store.envelope().transitions.len()), (Some(1), transitions));
            }
        }
    }
}
''')

sub(FIXTURES,'''    let authority = Arc::new(ArtifactStoreOneItemLiveAuthority::mint(
        semio_framework_job::OperationId(200 + ordinal),''','''    let line = store.log.authoring_line().expect("the store names the line of its next edit");
    let authority = Arc::new(ArtifactStoreOneItemLiveAuthority::mint(
        semio_framework_job::OperationId(200 + ordinal),''')
f=read(FIXTURES); a=f.index('let line = store.log.authoring_line()'); b=f.index('authority.prepare_one_item(edit',a); body=f[a:b]
if 'line: line.clone(),' not in body and '        line.clone(),\n' not in body:
    body=body.replace('        actor.clone(),\n        None,\n','        actor.clone(),\n        line.clone(),\n',1)
    body=body.replace('        line: None,\n        id: edit_id.clone(),','        line,\n        id: edit_id.clone(),',1)
    if '        line.clone(),\n' not in body or '        line,\n        id' not in body: sys.exit('anchor in group fixtures: line arguments')
    texts[FIXTURES]=f[:a]+body+f[b:]

append(RECOVERY,'fn a_group_decided_on_checked_out_members','''/// 🔓️ A crash between the decision and its publication after a checkout: recovery registers the new line from the
/// checked-out head it meets, and every member shows the group's edit.
#[semio_framework_async_macros::async_test]
async fn a_group_decided_on_checked_out_members_is_shown_by_all_after_recovery() {
    let (mut parent, mut drawing, mut value) = owned_three_stores().await;
    for store in [&mut parent, &mut drawing, &mut value] {
        let mut observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
        let mut identity = semio_os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::<semio_os_vcs::io::binary::entity_identity::control::Observer<'_>>::new(usize::MAX / 2, &mut observer).expect("declared identity authority").with_work_lender(Box::new(semio_os_vcs::io::binary::entity_identity::testing::FixtureIdentityWork::new()));
        for n in [1, 2] {
            store.dispatch(semio_os_store_space_schema::ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n })], transaction: None }, &mut identity).await.expect("an edit");
            store.dispatch(semio_os_store_space_schema::ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() }, &mut identity).await.expect("a checkpoint");
        }
        let first = store.envelope().vcs.checkpoints[0].id.clone();
        store.dispatch(semio_os_store_space_schema::ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first }, &mut identity).await.expect("checkout");
    }
    let decision = bound_three(&parent, &drawing, &value).decision().clone();
    let owners = replayed((parent, drawing, value), &decision, 1);
    for (store, n) in [(&owners.parent, 7), (&owners.drawing, 11), (&owners.value, 13)] {
        assert_eq!((store.snapshot_ref().n, store.envelope().viewer_checkpoint_id.clone(), store.envelope().active_alternative_id.is_some(), store.envelope().vcs.alternatives.len()), (Some(n), None, true, 1));
    }
    close_three(owners);
}
''')
append(MEMBER,'fn a_member_group_edit_after_a_checkout','''/// 🔓️ The member lane of a composed document keeps the checkout rule: an edit on an older checkpoint stages and adopts under
/// its group decision and is shown on a new line.
#[semio_framework_async_macros::async_test]
async fn a_member_group_edit_after_a_checkout_starts_a_new_line_and_is_shown() {
    let mut store = ArtifactStore::new(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "checkout-member", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), &semio_os_store_testing_doubles::DemoMemberStoreProducer::<DemoMutation>::new()).await;
    for n in [1, 2] {
        test_support::dispatch_test_command(&mut store, ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n })], transaction: None }).await.expect("an edit");
        test_support::dispatch_test_command(&mut store, ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() }).await.expect("a checkpoint");
    }
    let first = store.envelope().vcs.checkpoints[0].id.clone();
    test_support::dispatch_test_command(&mut store, ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first }).await.expect("checkout");
    let mut publication = store.begin_member_apply_batch(semio_framework_job::OperationId(920), store.generation(), store.content_revision_now(), store.local_actor_id().0.clone(), vec![DemoMutation::SetN(SetN { n: 3 })]).unwrap_or_else(|rejected| panic!("member admission: {}", rejected.reason));
    let grant = batch_turn_grant();
    let mut receiving = FixtureStoreReceiving::new(physical_test_close_grant());
    for _ in 0..1_048_576 {
        if publication.phase() == ArtifactStoreOneItemPublicationPhase::Publishing {
            break;
        }
        receiving.receive_with_work(|receiving| store.advance_apply_batch(&mut publication, 4096, grant, receiving)).expect("member preparation");
    }
    let mut publisher = semio_os_vcs::ArtifactGroupVisibilityOwner::new();
    let visibility = publisher.view();
    publication.group_preparation = Some(semio_framework_os_store_one_item_batch::lifted_member_group::MemberGroupPreparation::new(&visibility, None, None));
    assert!((0..1_048_576).any(|_| matches!(store.parts().stage_apply_batch_group(&mut publication, &visibility, grant).expect("member stage"), ArtifactStoreOneItemPreparationStep::Prepared(..))));
    assert!(publisher.commit());
    assert!((0..1_048_576).any(|_| matches!(store.parts().adopt_apply_batch_group(&mut publication, &visibility, grant).expect("member adoption"), ArtifactStoreOneItemPreparationStep::Prepared(..))));
    let shown = (store.snapshot_ref().n, store.envelope().viewer_checkpoint_id.clone(), store.applied_edit_ids().len(), store.envelope().active_alternative_id.is_some());
    assert!(publication.acknowledge());
    close_durable_publication(&mut publication);
    close_demo_artifact_store(&mut store);
    assert_eq!(shown, (Some(3), None, 2, true));
}
''')
# the kernel notice list carries its length in its type
import re
catalog=read(NOTICE); at=catalog.index('pub const HISTORY_NOTICE_LABELS:'); end=catalog.index('\n];',at)
entries=len(re.findall(r'^    \("',catalog[at:end],re.M))
texts[NOTICE]=catalog[:at]+re.sub(r'(\[\(&str, &str, &str\); )\d+(\])',lambda match: f'{match[1]}{entries}{match[2]}',catalog[at:end],count=1)+catalog[end:]
# the two refusals keep their codes on the publication paths, so the shells show their notices
ROOT_FAULT='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/🧵️instance-root/🦀️.rs'
FULL='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs'
sub(ROOT_FAULT,'vcs::VcsError::TooLarge { .. } => error.into_fault(),','vcs::VcsError::TooLarge { .. } | vcs::VcsError::EditNotApplied { .. } | vcs::VcsError::RedoNotShown { .. } => error.into_fault(),')
sub(ROOT_FAULT,'/// (`history.full`, `toolTransaction.open`,','/// (`history.full`, `history.edit-not-applied`, `history.redo-not-shown`, `toolTransaction.open`,')
sub(FULL,'store::VcsError::TooLarge{..}=>"mutation.too-large",_=>"member.publication"','store::VcsError::TooLarge{..}=>"mutation.too-large",store::VcsError::EditNotApplied{..}=>"history.edit-not-applied",store::VcsError::RedoNotShown{..}=>"history.redo-not-shown",_=>"member.publication"')
sub(FULL,'for (source,code) in [(store::VcsError::TransactionOpen{','for (source,code) in [(store::VcsError::EditNotApplied{edit_id:"e".into()},"history.edit-not-applied"),(store::VcsError::RedoNotShown{edit_id:"e".into()},"history.redo-not-shown"),(store::VcsError::TransactionOpen{')
# found by reading: the live engine imports the store log item by item, and the observer closure needs its event type
LIVE=E+'/🎞️live/📥️lifted/🏪️store/🦀️.rs'
LOG=E+'/🧱️store-components/📥️lifted/🏪️store/📒️store-log-operations/🦀️.rs'
sub(LIVE,'''use semio_os_store_engine_core::lifted_store::StoreLog;
''','''use semio_os_store_engine_core::lifted_store::StoreLog;
use semio_os_store_engine_core::lifted_store::CheckoutRelease;
''')
sub(LOG,'let mut allow = |_| true;','let mut allow = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;')
# the durable stage passes the same door, so it asks the bound the door's impl has (DurableStoreMutation already holds it)
sub(STAGE,'''semio_os_spr::OpBinary + semio_os_spr::OpText,
{
    let reject = |reason, outcome| Err((reason, outcome));''','''semio_os_spr::OpBinary + semio_os_spr::OpText + semio_os_spr::StoreMutationFor<P>,
{
    let reject = |reason, outcome| Err((reason, outcome));''')
# the member publication failure projects every variant by name (the last exhaustive match outside vcs, job and replay)
MEMBER_FAILURE='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/⚠️failure/🦀️.rs'
sub(MEMBER_FAILURE,'E::UnitSpansDocuments{..}=>"unitSpansDocuments"}}','E::UnitSpansDocuments{..}=>"unitSpansDocuments",E::EditNotApplied{..}=>"editNotApplied",E::RedoNotShown{..}=>"redoNotShown"}}')
sub(MEMBER_FAILURE,'E::TransactionOpen{transaction_id}=>Node::Text(transaction_id),','E::TransactionOpen{transaction_id}=>Node::Text(transaction_id),E::EditNotApplied{edit_id}|E::RedoNotShown{edit_id}=>Node::Text(edit_id),')
if listing: print('\n'.join(texts))
elif check: print('anchors ok')
else:
    for path,s in texts.items():
        p=os.path.join(root,path)
        if open(p,encoding='utf8').read()!=s: open(p,'w',encoding='utf8').write(s); print('wrote',path)
