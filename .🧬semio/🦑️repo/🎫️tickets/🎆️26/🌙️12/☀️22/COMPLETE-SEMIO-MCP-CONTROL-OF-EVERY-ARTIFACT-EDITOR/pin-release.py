# Writes the checkout-release store rule into <root> (default: the live tree). --check only verifies anchors.
import sys,os
args=[a for a in sys.argv[1:] if a not in ('--check','--list')]; listing='--list' in sys.argv; check=listing or '--check' in sys.argv
root=args[0] if args else '.'
S='🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store'; E=S+'/⚙️engine'
LOG=E+'/🧱️store-components/📥️lifted/🏪️store/📒️store-log-operations/🦀️.rs'
CUR=E+'/🧱️store-components/📥️lifted/🏪️store/🖱️store-cursor-operations/🦀️.rs'
LANE=E+'/🎞️live/📥️lifted/🏪️store/🛰️history-lane-commands-and-outbound/🦀️.rs'
TX=E+'/🎞️live/📥️lifted/🏪️store/📣️replay-invalidation-announcements-and-transactions/🦀️.rs'
BUNDLE=E+'/🧳️bundle/🦀️.rs'
V='🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs/🚨️vcs-errors/🦀️.rs'
CONF='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🏛️reserved/⚠️configuration/🦀️.rs'
NOTICE='🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs'
NOTICE_TS='🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts'
texts={}
def sub(path,old,new,count=1,after=None,first=False):
    p=os.path.join(root,path)
    s=texts.get(path) or open(p,encoding='utf8').read()
    if new in s: texts[path]=s; return
    start=s.index(after) if after else 0
    head,tail=s[:start],s[start:]
    n=tail.count(old)
    if (count==1 and n!=1 and not first) or n<1: sys.exit(f'anchor x{n} in {path}: {old[:90]!r}')
    texts[path]=head+tail.replace(old,new,count)

sub(LOG,'''/// 🧭️ Searches one''','''/// 🔓️ Where an edit authored on a checked-out checkpoint goes: the line it is tagged to, and the name and checkpoint of
/// that line when the edit starts it.
pub struct CheckoutRelease {
    pub line: Option<String>,
    pub branch: Option<(String, String)>,
}

/// 🧭️ Searches one''')
sub(E+'/🧱️store-components/📥️lifted/🏪️store/🦀️.rs','''pub use store_log_operations::RetainedTransitionKeySearch;''','''pub use store_log_operations::{CheckoutRelease, RetainedTransitionKeySearch};''')
sub(LOG,'''    /// 📖️ The edits a replay from''','''    /// 🔓️ How an edit authored now leaves the checkpoint this replica checked out, or `None` while it looks at a line's tip.
    /// With nothing after that checkpoint on its line the same line continues; otherwise the edit starts a new line from
    /// the checkpoint and the old line stays as it is.
    pub fn checkout_release(&self) -> Result<Option<CheckoutRelease>, VcsError> {
        let Some(checkpoint_id) = self.envelope.viewer_checkpoint_id.clone() else {
            return Ok(None);
        };
        let tip = self.prospective_fold_at(&[], &semio_os_spr::ViewerHead { line_id: self.active_line_id(), checkpoint_id: None })?;
        if tip.applied == *self.applied_edit_ids {
            return Ok(Some(CheckoutRelease { line: self.envelope.active_alternative_id.clone(), branch: None }));
        }
        let mut allow = |_| true;
        let mut control = semio_framework_value::NativeEncodeControl::new(1 << 16, &mut allow);
        let mut ordinal = self.envelope.vcs.alternatives.len();
        loop {
            ordinal += 1;
            let name = format!("↳ {ordinal}");
            let alternative_id = mint_alternative_id(&name, std::slice::from_ref(&checkpoint_id), &mut control)?;
            if !self.envelope.vcs.alternatives.iter().any(|alternative| alternative.id == alternative_id) {
                return Ok(Some(CheckoutRelease { line: Some(alternative_id), branch: Some((name, checkpoint_id)) }));
            }
        }
    }

    /// 🏷️ The line an edit authored now is tagged to.
    pub fn authoring_line(&self) -> Result<Option<String>, VcsError> {
        Ok(match self.checkout_release()? {
            Some(release) => release.line,
            None => self.envelope.active_alternative_id.clone(),
        })
    }

    /// ✅️ Refuses to report `edit_id` as made while this replica's head does not show it.
    pub fn ensure_edit_shown(&self, edit_id: &str) -> Result<(), VcsError> {
        let shown = self.envelope.viewer_checkpoint_id.is_none()
            && self.applied_edit_ids.iter().any(|applied| applied == edit_id)
            && self.envelope.vcs.edits.iter().any(|edit| edit.id == edit_id && edit.line == self.envelope.active_alternative_id);
        if shown { Ok(()) } else { Err(VcsError::EditNotApplied { edit_id: edit_id.to_string() }) }
    }

    /// 📖️ The edits a replay from''')

sub(LANE,'''    /// 🛤️ Shared body of `Apply`/`ApplyInLane`''','''    /// 🔓️ Leaves a checked-out checkpoint before an edit is recorded ([`StoreLog::checkout_release`]). Every path that
    /// records a local edit passes here; the projection does not change, only the head and possibly a new line.
    pub fn release_checkout(&mut self, store_log: &mut StoreLog<P, Mutation>, store_owners: &mut StoreOwners<P, Mutation>, store_cursor: &mut StoreCursor<P, Mutation>, store_live: &mut StoreLive<P, Mutation>) -> Result<(), VcsError> where P: Clone, Mutation: ColdMutation<P> {
        let Some(CheckoutRelease { line, branch }) = store_log.checkout_release()? else {
            return Ok(());
        };
        if let (Some((name, checkpoint_id)), Some(alternative_id)) = (branch, line.clone()) {
            let mut clock = store_log.clock;
            clock.tick(now_ms());
            let dependencies = store_log.checkpoint_origin(&checkpoint_id).into_iter().collect();
            let envelope = store_log.transition_envelope(&semio_os_spr::HistoryTransition::Branch { alternative_id, name, checkpoint_id }, dependencies, Vec::new(), clock);
            store_log.admit_history_shape(std::slice::from_ref(&envelope))?;
            store_live.insert_transition(store_log, envelope.clone());
            store_log.dag.seed_applied(envelope.mutation_id.clone()).map_err(|error| VcsError::ValidationFailed(error.to_string()))?;
            store_log.clock = clock;
            self.pending_report.author_outbound(std::iter::once(envelope));
        }
        store_log.envelope.active_alternative_id = line;
        store_log.envelope.viewer_checkpoint_id = None;
        store_live.reproject_now(store_log, store_owners, store_cursor)?;
        self.bump(store_log, store_owners, store_cursor, store_live)
    }

    /// 🛤️ Shared body of `Apply`/`ApplyInLane`''')
sub(LANE,'''        store_log.edit_sequence += 1;''','''        self.release_checkout(store_log, store_owners, store_cursor, store_live)?;
        store_log.edit_sequence += 1;''',after='pub async fn apply_command(',first=True)
# end of apply_command: the applied check after the fold adopted the edit
sub(LANE,'''            None => drop(store_live.reproject(store_log, store_owners, store_cursor).await?),
        }
''','''            None => drop(store_live.reproject(store_log, store_owners, store_cursor).await?),
        }
        store_log.ensure_edit_shown(&shown_edit_id)?;
''',after='pub async fn apply_command(')
sub(LANE,'''        let edit_id = edit.id.clone();
        let operations''','''        let edit_id = edit.id.clone();
        let shown_edit_id = edit_id.clone();
        let operations''',after='pub async fn apply_command(')

sub(TX,'''        store_log.edit_sequence += 1;''','''        self.release_checkout(store_log, store_owners, store_cursor, store_live)?;
        store_log.edit_sequence += 1;''',after='async fn open_transaction_edit(',first=True)
sub(TX,'''        store_log.envelope.open_transaction = Some(OpenToolTransaction { transaction, edit_id });''','''        let shown_edit_id = edit_id.clone();
        store_log.envelope.open_transaction = Some(OpenToolTransaction { transaction, edit_id });''',after='async fn open_transaction_edit(')
sub(TX,'''            None => drop(store_live.reproject(store_log, store_owners, store_cursor).await?),
        }
''','''            None => drop(store_live.reproject(store_log, store_owners, store_cursor).await?),
        }
        store_log.ensure_edit_shown(&shown_edit_id)?;
''',after='async fn open_transaction_edit(')
sub(TX,'''        self.continue_pending_replay_across_append(store_cursor, before, &open.edit_id, appended);
        Ok(())''','''        self.continue_pending_replay_across_append(store_cursor, before, &open.edit_id, appended);
        store_log.ensure_edit_shown(&open.edit_id)''')

sub(CUR,'''let line=store_log.envelope.active_alternative_id.as_deref();''','''let authoring_line=store_log.authoring_line().map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"batched publication cannot name the line its edit continues"))?;let line=authoring_line.as_deref();''')
sub(CUR,'''        let authority = Arc::new(ArtifactStoreOneItemLiveAuthority::mint_for_store(''','''        let line = match store_log.authoring_line() {
            Ok(line) => line,
            Err(error) => return Err(reject(error.to_string(), source)),
        };
        let authority = Arc::new(ArtifactStoreOneItemLiveAuthority::mint_for_store(''')
sub(CUR,'''            store_log.envelope.active_alternative_id.clone(),
            group_id,
            stamped_edit_id,''','''            line,
            group_id,
            stamped_edit_id,''')

sub(BUNDLE,'''            let reservation = reserve_edit_history_slot(store)?;
            let stage = publication.take_stage()''','''            replace_pending_report_retained(store, PendingCommandReport::default())?;
            store.replay.release_checkout(store.log, store.owners, store.cursor, store.live)?;
            let staged = publication.stage.as_ref().and_then(|stage| stage.edit.as_ref());
            if let Some(edit) = staged.filter(|edit| edit.line != store.log.envelope.active_alternative_id) {
                return Err(VcsError::EditNotApplied { edit_id: edit.id.clone() });
            }
            let reservation = reserve_edit_history_slot(store)?;
            let stage = publication.take_stage()''')
sub(BUNDLE,'''            replace_pending_report_retained(store, PendingCommandReport::default())?;


            let diagnostic_receipt''','''            let diagnostic_receipt''')

sub(V,'''    UnitSpansDocuments { mutation_id: String, unit: String },
}''','''    UnitSpansDocuments { mutation_id: String, unit: String },
    /// 🙈️ The edit was recorded but this replica's head does not show it, so it is not reported as made.
    EditNotApplied { edit_id: String },
}''')
sub(V,'''which one document alone cannot supersede"),''','''which one document alone cannot supersede"),
            Self::EditNotApplied { edit_id } => write!(formatter, "edit {edit_id} was recorded but the document does not show it"),''')
sub(V,'''            Self::UnitSpansDocuments { .. } => "history.unit-spans-documents",''','''            Self::UnitSpansDocuments { .. } => "history.unit-spans-documents",
            Self::EditNotApplied { .. } => "history.edit-not-applied",''')
sub(CONF,'''VcsError::UnitSpansDocuments{..}=>"unitSpansDocuments"}}''','''VcsError::UnitSpansDocuments{..}=>"unitSpansDocuments",VcsError::EditNotApplied{..}=>"editNotApplied"}}''')
sub(CONF,'''VcsError::TransactionOpen{transaction_id}=>transaction_id,VcsError::UnitSpansDocuments''','''VcsError::TransactionOpen{transaction_id}=>transaction_id,VcsError::EditNotApplied{edit_id}=>edit_id,VcsError::UnitSpansDocuments''')
sub(CONF,'''VcsError::TransactionOpen{transaction_id}=>match path{[]=>V::IntrinsicText(transaction_id),_=>return Err(invalid())},''','''VcsError::TransactionOpen{transaction_id}=>match path{[]=>V::IntrinsicText(transaction_id),_=>return Err(invalid())},
 VcsError::EditNotApplied{edit_id}=>match path{[]=>V::IntrinsicText(edit_id),_=>return Err(invalid())},''')
sub(NOTICE,'''    ("history.replaying",''','''    ("history.edit-not-applied", "The edit was recorded, but the document does not show it.", "Die Änderung wurde gespeichert, aber das Dokument zeigt sie nicht."),
    ("history.replaying",''')
sub(NOTICE_TS,'''  { code: "history.replaying",''','''  { code: "history.edit-not-applied", en: "The edit was recorded, but the document does not show it.", de: "Die Änderung wurde gespeichert, aber das Dokument zeigt sie nicht." },
  { code: "history.replaying",''')
FAIL=S+'/🕰️history/🏁️replay/⚠️failure/🦀️.rs'
sub(FAIL,'VcsError::TransactionOpen{..}=>"transactionOpen",','VcsError::TransactionOpen{..}=>"transactionOpen",VcsError::EditNotApplied{..}=>"editNotApplied",')
sub(FAIL,'VcsError::TransactionOpen{transaction_id}=>Some(transaction_id),_=>None}}','VcsError::TransactionOpen{transaction_id}=>Some(transaction_id),VcsError::EditNotApplied{edit_id}=>Some(edit_id),_=>None}}')
sub(FAIL,'VcsError::TransactionOpen{..}=>&["transactionId"],','VcsError::TransactionOpen{..}=>&["transactionId"],VcsError::EditNotApplied{..}=>&["editId"],')
sub(FAIL,'(VcsError::TransactionOpen{transaction_id},0)=>Self::Text(transaction_id),','(VcsError::TransactionOpen{transaction_id},0)=>Self::Text(transaction_id),(VcsError::EditNotApplied{edit_id},0)=>Self::Text(edit_id),')
APP='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs'
sub(APP,r'''                format!("{{\"headEditId\":{},''', r'''                let line = self.stores.store.envelope().active_alternative_id.as_ref().map(|line| format!(",\"line\":{}", semio_framework_pack_json::to_json_string(line))).unwrap_or_default();
                format!("{{\"headEditId\":{},''')
sub(APP,r'''\"canRedo\":{can_redo}''', r'''\"canRedo\":{can_redo}{line}''')
if not check:
    for path,s in texts.items():
        p=os.path.join(root,path)
        if open(p,encoding='utf8').read()!=s: open(p,'w',encoding='utf8').write(s); print('wrote',path)
else: print('\n'.join(texts) if listing else 'anchors ok')
