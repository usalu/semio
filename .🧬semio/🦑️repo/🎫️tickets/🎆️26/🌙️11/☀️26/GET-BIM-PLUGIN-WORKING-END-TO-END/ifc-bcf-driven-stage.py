from pathlib import Path
import runpy,difflib,hashlib,json
T=Path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END')
env=runpy.run_path(str(T/'ifc-bcf-controlled-stage.py'));changes=env['changes'];r=env['r'];t=env['t'];exact=env['exact']
base=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any')
session=base/'🧬️schema/💡️inferences/🕸️model-graph/📡️session/🦀️.rs'
exact(session,'''    pub(super) fn has_rendered_revision(&self, revision: [u8; 32]) -> bool {
        !self.stale && self.rendered_revision == Some(revision)
    }''','''    pub(super) fn has_rendered_revision(&self, revision: [u8; 32]) -> bool {
        !self.stale && self.rendered_revision == Some(revision)
    }

    pub(super) fn has_settled_revision(&self, revision: [u8; 32]) -> bool {
        !self.stale && self.settled == Some(SnapshotStamp(revision))
    }''')
instance=base/'🧬️schema/💡️inferences/🕸️model-graph/🧳️instance/🦀️.rs'
anchor='''    /// ✅️ Whether the session is settled at the snapshot.
    pub fn is_done'''
new='''    /// 📖️ Lends only the projection settled at the admitted document revision.
    pub fn read_settled<R>(
        instance: &ArtifactInstanceOperationOwnerHandle,
        access: &mut MountedAnalysisAccess,
        revision: [u8; 32],
        cx: &mut semio_framework_job::StepContext<'_>,
        read: impl FnOnce(&ModelInference, &mut semio_framework_job::StepContext<'_>) -> R,
    ) -> Result<Option<R>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        let unavailable = || ValueError::literal(ValueRefusalKind::UnsupportedOwner, "BIM inference has not settled at this document revision");
        instance.with_inference_session(DOCUMENT, access, cx, |_| Err(unavailable().into()), |session, cx| {
            if !session.has_settled_revision(revision) { return Err(unavailable().into()); }
            Ok(read(session.inference(), cx))
        })?.transpose()
    }

    /// 🛑️ Marks any in-flight run as cancelled before closing its owner.
    pub fn cancel_pending(&mut self) {
        if let Some(run) = self.run.as_mut() { run.cancel(); }
    }

    /// ✅️ Whether the session is settled at the snapshot.
    pub fn is_done'''
exact(instance,anchor,new)
e=base/'✏️editor/🎮️commands/📤️export-model/🦀️.rs'
exact(e,'    access: MountedAnalysisAccess,\n    original_storeys:', '    access: MountedAnalysisAccess,\n    analysis: Option<Analysis>,\n    original_storeys:')
exact(e,'Self { tool_id, owner, access: Default::default(), original_storeys:', 'Self { tool_id, owner, access: Default::default(), analysis: None, original_storeys:')
exact(e,'self.writer.is_none() && self.access.terminal_is_empty() && self.original_storeys.terminal_is_empty()', 'self.writer.is_none() && self.access.terminal_is_empty() && self.analysis.as_ref().is_none_or(Analysis::terminal_is_empty) && self.original_storeys.terminal_is_empty()')
exact(e,'''        if cx.is_cancelled() {
            return Err(Fault::from("bim.export.cancelled").into());
        }''','''        if cx.is_cancelled() {
            if let Some(analysis) = self.analysis.as_mut() { analysis.cancel(input.snapshot); }
            return Err(Fault::from("bim.export.cancelled").into());
        }''')
anchor='''        let schema = schema_of(format);
        let mut cold_refusal'''
new='''        let schema = schema_of(format);
        if format == "bcf" {
            let analysis = self.analysis.get_or_insert_with(|| Analysis::driving(&self.owner, input.operation.canonical_base_revision));
            if !analysis.is_done() {
                let before = cx.fuel_remaining();
                let progress = analysis.advance(snapshot, cx).map_err(original_failure)?;
                if !progress.done {
                    let stage = "bim-export-infer";
                    cx.set_stage(stage);
                    return Ok(if before == cx.fuel_remaining() { ArtifactCommandWorkStep::Pending { stage, preview: INFER_PREVIEW } } else { ArtifactCommandWorkStep::Progress { stage, preview: INFER_PREVIEW } });
                }
            }
        }
        let mut cold_refusal'''
exact(e,anchor,new)
exact(e,'''        let output = Analysis::read_rendered(&self.owner, &mut self.access, input.operation.canonical_base_revision, cx, |inferred, cx| {''','''        let read = |inferred: &ModelInference, cx: &mut StepContext<'_>| {''')
exact(e,'''        }).map_err(|mut failure| {
            if let (Some(message), OriginalTurnPrimary::Value(error))''','''        };
        let output = if format == "bcf" {
            Analysis::read_settled(&self.owner, &mut self.access, input.operation.canonical_base_revision, cx, read)
        } else {
            Analysis::read_rendered(&self.owner, &mut self.access, input.operation.canonical_base_revision, cx, read)
        }.map_err(|mut failure| {
            if let (Some(message), OriginalTurnPrimary::Value(error))''')
exact(e,'''    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn terminal_is_empty''','''    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn begin_close(&mut self) {
        if let Some(analysis) = self.analysis.as_mut() { analysis.cancel_pending(); }
    }

    fn terminal_is_empty''')
test=base/'✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs'
changes[test]+='''
#[semio_framework_async_macros::async_test]
async fn mounted_bcf_drives_an_unrendered_house_at_its_admitted_revision() {
    use semio_plugin::retained_command::ArtifactCommandSnapshotRead;
    use semio_plugin::{AppOperationContext, HistoryView};
    use semio_s_artifact_bim_model_bim::editor::bim::commands::export_model::ModelExportWork;
    let mut snapshot = semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::testkit::house();
    snapshot.issues.cold_insert("issue-1".into(), semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Issue {
        title: "Wall".into(), description: String::new(), status: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::IssueStatus::Open,
        priority: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::IssuePriority::Normal,
        assignee: String::new(), author: "author".into(), created: "2026-01-01".into(), labels: Vec::new(),
        elements: vec!["w-south".into()], clash: None, viewpoint: None,
    });
    let owner = empty_instance();
    assert!(owner.inference_is_empty());
    let history = HistoryView::empty();
    let grant = RetainedCloneGrant { maximum_items: 1 << 16, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 128 };
    let operation = AppOperationContext { app_instance_id: 1, parent_document_id: "bim-model".into(), operation_id: 7, generation: 1, canonical_base_revision: [7; 32], retained: grant, authoring_seed: String::new() };
    let command = BimCommand::ExportModel(ExportModel { format: "bcf".into(), pressed: None });
    let input = ArtifactCommandInputs::<EditorApp<BimModelApp>> {
        command: &command, snapshot: &snapshot, snapshot_owner: None,
        snapshot_read: ArtifactCommandSnapshotRead { original: None, operation: &operation, source: None },
        config: &NoConfig::default(), history: &history, interaction: &protocol::InteractionState::default(),
        hover: &Default::default(), context: None, operation: &operation,
    };
    let mut work = ModelExportWork::new("exportModel", owner.clone());
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(7), Generation(1), CLOSE_STOCK, || Some(1), 1000, 1 << 24);
    let mut effects = None;
    for _ in 0..10000 {
        match caller.turn(grant, |cx| work.step(&input, cx)).expect("funded BCF turn") {
            ArtifactCommandWorkStep::Pending { .. } | ArtifactCommandWorkStep::Progress { .. } => (),
            ArtifactCommandWorkStep::Complete(output) => { effects = Some(output.effects); break; },
            _ => panic!("unexpected BCF publication"),
        }
    }
    let effects = effects.expect("unrendered House BCF completes");
    let [Effect::DownloadMediaExport { data, .. }] = effects.as_slice() else { panic!("one BCF download") };
    let expected = encode("bcf", &snapshot, &fresh(&snapshot)).expect("reference BCF");
    assert_eq!(*data, expected.data);
    work.begin_close();
    for _ in 0..(1 << 18) {
        if work.terminal_is_empty() { break; }
        caller.retirement_turn(CLOSE_GRANT, |cx| work.close_step(cx)).expect("funded close");
    }
    assert!(work.terminal_is_empty());
    close_projection(&owner, &mut caller);
    caller.retire(CLOSE_STOCK);
}
'''
exact(instance,'''        self.access.terminal_is_empty() && self.run.as_ref().is_none_or(|run| run.instance_access.terminal_is_empty())''','''        self.access.terminal_is_empty() && self.run.is_none()''')
exact(e,'''        let done = self.original_storeys.close_step(cx).map_err(original_failure)?;
        let progress = cx.fresh_retained_progress_since(before, reserved_before)?;
        Ok(if done''','''        let done = self.original_storeys.close_step(cx).map_err(original_failure)?;
        let progress = cx.fresh_retained_progress_since(before, reserved_before)?;
        if done && self.analysis.as_ref().is_some_and(|analysis| !analysis.terminal_is_empty()) {
            return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "driven inference requires a funded cancellation and retirement port").into());
        }
        Ok(if done''')
marker='#[semio_framework_async_macros::async_test]\nasync fn mounted_bcf_drives_an_unrendered_house_at_its_admitted_revision()'
source=changes[test]; pos=source.rfind(marker)
if pos<0: raise ValueError('unrendered test anchor')
case=source[pos:]
case=case.replace('mounted_bcf_drives_an_unrendered_house_at_its_admitted_revision','mounted_bcf_cancels_and_retires_during_driven_inference',1)
case=case.replace('    let mut effects = None;','    let mut effects = None;\n    let mut inference_steps = 0;',1)
case=case.replace('''            ArtifactCommandWorkStep::Pending { .. } | ArtifactCommandWorkStep::Progress { .. } => (),''','''            ArtifactCommandWorkStep::Pending { .. } => (),
            ArtifactCommandWorkStep::Progress { stage, .. } => {
                if stage == "bim-export-infer" {
                    inference_steps += 1;
                    if inference_steps >= 3 {
                        caller.cancel().cancel().await;
                        assert!(caller.turn(grant, |cx| Ok(work.step(&input, cx))).expect("inspect cancellation").is_err());
                        break;
                    }
                }
            },''',1)
old='''    let effects = effects.expect("unrendered House BCF completes");
    let [Effect::DownloadMediaExport { data, .. }] = effects.as_slice() else { panic!("one BCF download") };
    let expected = encode("bcf", &snapshot, &fresh(&snapshot)).expect("reference BCF");
    assert_eq!(*data, expected.data);'''
new='''    assert!(inference_steps >= 3, "inference must have started");
    assert!(effects.is_none(), "cancelled export must not publish");'''
if case.count(old)!=1: raise ValueError('cancellation test anchor')
changes[test]+=case.replace(old,new,1)

patch=[];hashes={}
for p,text in changes.items():
 old=p.read_text();hashes[str(p)]={'pre':hashlib.sha256(old.encode()).hexdigest(),'post':hashlib.sha256(text.encode()).hexdigest()}
 patch.extend(difflib.unified_diff(old.splitlines(keepends=True),text.splitlines(keepends=True),fromfile='a/'+str(p),tofile='b/'+str(p)))
target=t/'ifc-bcf-driven-incomplete.patch'
target.write_text(''.join(patch))
ordinary=(t/'ifc-bcf-ordinary-release.patch').read_bytes()
start=ordinary.rfind(b'diff --git ')
if start<0 or b'GIT binary patch' not in ordinary[start:]: raise ValueError('ordinary fixture delta missing')
with target.open('ab') as out: out.write(ordinary[start:])
(t/'ifc-bcf-driven-hashes.json').write_text(json.dumps(hashes,indent=2,ensure_ascii=False)+'\n')
print('changed',len(changes),'incomplete drive/read patch')
