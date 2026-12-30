use super::*;
use crate::app_contract::ArtifactApp;
use crate::tool_contract::ArtifactInstanceOperationOwner;
use crate::tool_contract::ArtifactInstanceOperationOwnerHandle;
use crate::history_view::HistoryView;
use semio_framework::MediaError;
use crate::app_views::NoTransient;
use crate::window_transient::TransientView;
use crate::surface_contract::ViewerApp;

pub(super) struct MediaOwner {
    label: String,
    closed: bool,
}

impl ArtifactInstanceOperationOwner for MediaOwner {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn retirement_demands(&self, _body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { release_bytes: if self.closed { 0 } else { self.label.capacity() }, depth: usize::from(!self.closed), ..Default::default() })
    }
    fn maintenance_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,_grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin_ownership::bounded_ownership::PluginLifecycleStep, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Complete(Default::default()))
    }
    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin_ownership::bounded_ownership::PluginLifecycleStep, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        if !self.closed && (grant.maximum_items == 0 || grant.maximum_release_bytes < self.label.capacity()) {
            return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(Default::default()));
        }
        let released_bytes = self.label.capacity();
        self.label = String::new();
        self.closed = true;
        Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Complete(semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() }))
    }
    fn terminal_is_empty(&self) -> bool {
        self.closed && self.label.is_empty()
    }
}

macro_rules! export_until{($app:expr,$port:expr,$cx:expr)=>{{let mut result=None;for _ in 0..crate::app_testing::artifact_app_laws::OriginalFixtureCaller::maximum_turns(){match $app.export_media($port,$cx).await{Ok(Some(media))=>{result=Some(Ok(media));break},Ok(None)=>{},Err(failure)=>{result=Some(Err(failure));break}}}result.expect("original media export settles within its turn bound")}}}

pub(super) fn owner(label: &str) -> Box<dyn ArtifactInstanceOperationOwner> {
    Box::new(MediaOwner { label: label.into(), closed: false })
}

fn close_owner(owner: &ArtifactInstanceOperationOwnerHandle, items: usize, cx: &mut semio_framework_job::StepContext<'_>) -> semio_plugin_ownership::bounded_ownership::PluginLifecycleStep {
    let grant = semio_plugin_ownership::bounded_ownership::plugin_demand_grant(owner.retirement_demands(0).expect("owner close quote"));
    owner.close_step(cx, semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: items, ..grant }).expect("owner close turn")
}

/// 🧹️ Funds one-item close turns until the operation owner and then its inference registry have both retired, within the fixture's turn bound.
fn close_owner_completely(owner: &ArtifactInstanceOperationOwnerHandle, cx: &mut semio_framework_job::StepContext<'_>) -> bool {
    for _ in 0..crate::app_testing::artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
        if owner.close_terminal_is_empty().expect("owner close witness") { return true }
        close_owner(owner, 1, cx);
    }
    owner.close_terminal_is_empty().expect("owner close witness")
}

pub(super) fn export(owner: &ArtifactInstanceOperationOwnerHandle, port: &str, doc: &ArtifactView<'_, SurfaceSnapshot>) -> Result<Media, MediaError> {
    owner
        .with_mut::<MediaOwner, _>(|owner| {
            if owner.closed {
                return Err(Fault::new(FaultOrigin::Framework, semio_framework::FaultCode::new("media.owner-closed"), "media owner is closed"));
            }
            let json = serde_json::json!({"owner": owner.label, "count": doc.snapshot.count}).to_string();
            Ok(Media { media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value }, payload: MediaPayload::Structured { schema: "semio.test.media-owner-context/v1".into(), json } })
        })
        .map_err(|error| MediaError::Payload(port.into(), error.message))
}

fn payload(media: Media) -> serde_json::Value {
    let MediaPayload::Structured { schema, json } = media.payload else {
        panic!("structured fixture media");
    };
    assert_eq!(schema, "semio.test.media-owner-context/v1");
    serde_json::from_str(&json).unwrap()
}

/// 🎞️ Editor, viewer, and live VCS exports consume the supplied owner and preserve document defaults.
#[semio_framework_async_macros::async_test]
async fn media_export_request_context_preserves_exact_supplied_owner() {
        let mut scope=crate::app_testing::artifact_app_laws::OriginalFixtureScope::admit();let mut refusals=Vec::new();let result=async{let cx=scope.cx();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎞️media-owner-context.json")).unwrap();
    let validator = semio_framework_schema::OwnedJsonSchemaValidator::compile(include_str!("../../🧪️testing/🎞️media-owner-context/🧬️schema/🔣️.json")).unwrap();
    let history = HistoryView::empty();
    let snapshot = SurfaceSnapshot { count: 7 };
    let doc = ArtifactView::new(&snapshot, &history);
    let transient = NoTransient {};
    let transient = TransientView { snapshot: &transient, window: None };
    let context_port = fixture["contextPort"].as_str().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let supplied = ArtifactInstanceOperationOwnerHandle::new(owner(case["owner"].as_str().unwrap()));
        assert_eq!(close_owner(&supplied, 0, cx), semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(Default::default()), "an unfunded close turn yields without releasing the owner");
        assert!(!supplied.terminal_is_empty().unwrap());
        let editor = payload(<EditorApp<SurfaceEditorFixture> as ArtifactApp>::export_media_with_request_context(&supplied, context_port, &doc, &transient).await.unwrap());
        let viewer = payload(<ViewerApp<SurfaceViewerFixture> as ArtifactApp>::export_media_with_request_context(&supplied, context_port, &doc, &transient).await.unwrap());
        assert_eq!(editor, case["expected"]);
        assert_eq!(viewer, case["expected"]);
        validator.validate_json(&editor.to_string()).unwrap();
        validator.validate_json(&viewer.to_string()).unwrap();
        assert!(close_owner_completely(&supplied, cx), "the operation owner and then its inference registry close within the funded turn bound");
        assert!(supplied.terminal_is_empty().unwrap());
        assert!(supplied.close_terminal_is_empty().unwrap());
        assert!(<EditorApp<SurfaceEditorFixture> as ArtifactApp>::export_media_with_request_context(&supplied, context_port, &doc, &transient).await.unwrap_err().to_string().contains("closed"));
        assert!(<ViewerApp<SurfaceViewerFixture> as ArtifactApp>::export_media_with_request_context(&supplied, context_port, &doc, &transient).await.unwrap_err().to_string().contains("closed"));
    }
    for invalid in fixture["invalid"].as_array().unwrap() {
        assert!(validator.validate_json(&invalid.to_string()).is_err());
    }
    let foreign = ArtifactInstanceOperationOwnerHandle::new(Box::new(crate::tool_contract::EmptyArtifactInstanceOperationOwner));
    assert!(<EditorApp<SurfaceEditorFixture> as ArtifactApp>::export_media_with_request_context(&foreign, context_port, &doc, &transient).await.unwrap_err().to_string().contains("type"));
    assert!(<ViewerApp<SurfaceViewerFixture> as ArtifactApp>::export_media_with_request_context(&foreign, context_port, &doc, &transient).await.unwrap_err().to_string().contains("type"));
    assert!(close_owner_completely(&foreign, cx));
    let default_port = fixture["defaultPort"].as_str().unwrap();
    let supplied = ArtifactInstanceOperationOwnerHandle::new(owner("defaults"));
    let default_editor = <EditorApp<SurfaceEditorFixture> as ArtifactApp>::export_media_with_request_context(&supplied, default_port, &doc, &transient).await.unwrap();
    let default_viewer = <ViewerApp<SurfaceViewerFixture> as ArtifactApp>::export_media_with_request_context(&supplied, default_port, &doc, &transient).await.unwrap();
    let expected_pack = store::pack_rt::pack_value_to_base64(&pack::snapshot::ArtifactPack::encode_pack(&snapshot));
    for media in [default_editor, default_viewer] {
        assert_eq!(media.media_type, MediaType { class: MediaClass::Data, form: MediaForm::Value });
        let MediaPayload::Structured { schema, json } = media.payload else {
            panic!("default document pack");
        };
        assert_eq!(schema, "semio.testkit-surface/v1");
        assert_eq!(json, expected_pack);
    }
    assert!(matches!(<EditorApp<SurfaceEditorFixture> as ArtifactApp>::export_media_with_request_context(&supplied, "unknown:out", &doc, &transient).await, Err(MediaError::NotImplemented)));
    assert!(matches!(<ViewerApp<SurfaceViewerFixture> as ArtifactApp>::export_media_with_request_context(&supplied, "unknown:out", &doc, &transient).await, Err(MediaError::NotImplemented)));
    assert!(close_owner_completely(&supplied, cx));
    let mut editor = new_app::<EditorApp<SurfaceEditorFixture>>(protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), crate::app_testing::artifact_app_laws::fixture_mounted_policy(), &mut crate::app_testing::artifact_app_laws::fixture_identity()).await;
    let mut viewer = new_viewer::<SurfaceViewerFixture>(protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), crate::app_testing::artifact_app_laws::fixture_mounted_policy(), &mut crate::app_testing::artifact_app_laws::fixture_identity()).await;
    editor
        .tools.instance_operation_owner
        .with_mut::<MediaOwner, _>(|owner| {
            owner.label = "vcs-editor".into();
            Ok(())
        })
        .unwrap();
    viewer
        .tools.instance_operation_owner
        .with_mut::<MediaOwner, _>(|owner| {
            owner.label = "vcs-viewer".into();
            Ok(())
        })
        .unwrap();
    assert_eq!(payload(export_until!(editor,context_port,cx).unwrap()), serde_json::json!({"owner":"vcs-editor","count":0}));
    assert_eq!(payload(export_until!(viewer,context_port,cx).unwrap()), serde_json::json!({"owner":"vcs-viewer","count":0}));
    assert_eq!(editor.snapshot().unwrap().count, 0);
    assert_eq!(viewer.snapshot().unwrap().count, 0);
    assert!(export_until!(editor,default_port,cx).is_ok());
    assert!(export_until!(viewer,default_port,cx).is_ok());
    match export_until!(editor,"unknown:out",cx) { Err(failure) => { assert!(failure.primary.message().contains(&MediaError::NotImplemented.to_string())); refusals.push(failure); } Ok(_) => panic!("an undeclared media port must be refused") }
    match export_until!(viewer,"unknown:out",cx) { Err(failure) => { assert!(failure.primary.message().contains(&MediaError::NotImplemented.to_string())); refusals.push(failure); } Ok(_) => panic!("an undeclared media port must be refused") }
    close_registered_fixture_app(&mut editor, crate::app_testing::artifact_app_laws::fixture_mounted_policy(),cx).expect("original fixture terminal close");
    close_registered_fixture_app(&mut viewer, crate::app_testing::artifact_app_laws::fixture_mounted_policy(),cx).expect("original fixture terminal close");

        }.await;for failure in refusals{scope.retire_failure(failure);}scope.retire();result
    }

/// 🪟️ The real editor adapter forwards the exact owner and scope; viewers remain inert.
#[semio_framework_async_macros::async_test]
async fn mounted_panel_refresh_forwards_owner_and_acknowledges_only_exact_scope() {
    let mut scope = crate::app_testing::artifact_app_laws::OriginalFixtureScope::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧬️mutation-fixtures-surface/🧫️mounted-refresh.json")).unwrap();
    let instance = fixture["instance"].as_u64().unwrap() as u32;
    let other = fixture["otherInstance"].as_u64().unwrap() as u32;
    let supplied = ArtifactInstanceOperationOwnerHandle::new(owner("panel"));
    let pointer = &supplied as *const _ as usize;
    type Editor = EditorApp<SurfaceEditorFixture>;
    type Viewer = ViewerApp<SurfaceViewerFixture>;
    const PANEL: &str = "raster.play.layers";
    SURFACE_MOUNTED_PANEL.with(|pending| pending.set(Some(PANEL)));
    assert_eq!(<Editor as ArtifactApp>::mounted_ui_refresh_panel(&supplied, other), None);
    assert_eq!(<Editor as ArtifactApp>::mounted_ui_refresh_panel(&supplied, instance), Some(PANEL));
    assert_eq!(SURFACE_MOUNTED_PANEL_OWNER.with(|witness| witness.get()), pointer);
    assert!(!<Editor as ArtifactApp>::take_mounted_ui_refresh_panel(&supplied, other, PANEL));
    assert!(!<Editor as ArtifactApp>::take_mounted_ui_refresh_panel(&supplied, instance, "other"));
    assert_eq!(<Viewer as ArtifactApp>::mounted_ui_refresh_panel(&supplied, instance), None);
    assert!(!<Viewer as ArtifactApp>::take_mounted_ui_refresh_panel(&supplied, instance, PANEL));
    assert_eq!(<Editor as ArtifactApp>::mounted_ui_refresh_panel(&supplied, instance), Some(PANEL));
    assert!(<Editor as ArtifactApp>::take_mounted_ui_refresh_panel(&supplied, instance, PANEL));
    assert!(!<Editor as ArtifactApp>::take_mounted_ui_refresh_panel(&supplied, instance, PANEL));
    assert_eq!(<Editor as ArtifactApp>::mounted_ui_refresh_panel(&supplied, instance), None);
    assert_eq!(SURFACE_MOUNTED_PANEL_OWNER.with(|witness| witness.get()), pointer);
    assert!(close_owner_completely(&supplied, scope.cx()));
    scope.retire();
}
