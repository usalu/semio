use super::*;
use semio_plugin::ArtifactEditor;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_framework_value::RetainedCloneGrant;
#[path="guided-name-tests.rs"]
mod name_guidance;
#[path="guided-type-tests.rs"]
mod type_guidance;
#[path="guided-type-multiple-tests.rs"]
mod type_multiple_guidance;
#[path="guided-type-scalar-tests.rs"]
mod type_scalar_guidance;
#[path="guided-type-enum-tests.rs"]
mod type_enum_guidance;
#[path="guided-type-number-binary-tests.rs"]
mod type_number_binary_guidance;
#[path="guided-type-list-tests.rs"]
mod type_list_guidance;
#[path="guided-type-select-tests.rs"]
mod type_select_guidance;
#[path="guided-type-reference-select-tests.rs"]
mod type_reference_select_guidance;
#[path="guided-type-mixed-select-tests.rs"]
mod type_mixed_select_guidance;
#[path="guided-type-set-select-tests.rs"]
mod type_set_select_guidance;
#[path="guided-type-measure-select-tests.rs"]
mod type_measure_select_guidance;

#[test]
fn contextual_details_body_uses_original_retained_work_only() {
    let _arena=semio_plugin::artifact_app_laws::FixtureUiArena::admit();crate::editor::tree_probe::warm_ui();
    assert!(Ifc4x3AnyEditor::uses_render_work(editing::SNAPSHOT_DETAILS_BODY_KEY));
    assert!(!Ifc4x3AnyEditor::uses_render_work(MeshWindowKit::KIND_ID));
    let mut caller = OriginalWorkFixture::new();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
    assert!(caller.turn(RetainedCloneGrant { maximum_items: 0, ..grant }, |cx| Ifc4x3AnyEditor::begin_render_work(editing::SNAPSHOT_DETAILS_BODY_KEY,cx)).unwrap().is_none());
    let work=caller.turn(grant, |cx| Ifc4x3AnyEditor::begin_render_work(editing::SNAPSHOT_DETAILS_BODY_KEY,cx)).unwrap().unwrap();
    caller.retire_owned(work, grant);
    caller.finish();
}

fn ifc4x3_header()->semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcHeader{use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{IfcHeader,IfcValue};IfcHeader{file_schema:vec![IfcValue::Aggregate(vec![IfcValue::String("IFC4X3_ADD2".into())])],..IfcHeader::default()}}
fn staged_grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256}}
fn retire_staged<T:semio_framework_value::retirement::RetireOwned>(caller:&mut OriginalWorkFixture,owner:&mut Option<T>){
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    use semio_framework_value::ErasedSnapshotRetirement;
    let Some(value)=owner.take()else{return};
    let mut owner=ControlledRetirement::retain(value);
    for _ in 0..2_000_000{
        if owner.terminal_is_empty(){break}
        semio_ui_contract::close_built_node_page_one();
        caller.turn(staged_grant(),|cx|{
            let demand=owner.selected_demand(cx.retained_grant().maximum_copy_bytes)?;
            let body=cx.retained_grant().maximum_copy_bytes;
            let birth=owner.requires_original_birth();
            if !birth&&!ErasedSnapshotRetirement::requires_original_control(&owner){
                crate::details::closed_in_source(cx,demand,|effect|crate::details::settled(owner.step(body,effect)))?;
                return Ok(());
            }
            if cx.retirement_should_yield()||!cx.retained_work_can_enter(demand){return Ok(())}
            let grant=cx.retained_grant();
            let Some((poll,_))=cx.with_original_source_effect(grant,|cx,effect|cx.with_native_retirement(|native|native.with_original_close(|original|Ok::<_,semio_framework_value::ValueError>(
                if birth{owner.step_original_birth(original,grant)}else{ErasedSnapshotRetirement::close_original_step(&mut owner,original,body,effect)}))))? else{return Ok(())};
            let turn=match poll?{
                semio_framework_value::RetainedWorkPoll::Pending{work}=>semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())),work},
                semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,
            };
            semio_framework_job::receive_original_retained_work(cx,turn)?;
            Ok(())
        }).expect("staged owner retirement under its original Source");
    }
    assert!(owner.terminal_is_empty(),"staged owner retires within its finite Source stock");
}
fn staged_view()->semio_plugin::ViewModel{let mut view=semio_plugin::ViewModel::new(semio_ui_locale::Locale::De,semio_ui_locale::Terminology::Native);view.window_id=Some("actual-details".into());view}
fn staged_request(application:&serde_json::Value)->semio_plugin::action_staging::StagedFormRequest{let parsed=semio_framework_pack_json::parse(&application.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();semio_plugin::action_staging::StagedFormRequest{token:semio_plugin::action_staging::StagedFormToken{action:APPLY_TEMPLATE_ACTION.into(),generation:"1".into(),revision:"0".repeat(64),window:"actual-details".into()},args:semio_framework_pack_json::to_dsl_value(&parsed),locale:semio_ui_locale::Locale::De,page:None}}
#[test]
fn guided_controller_actual_hook_keeps_denied_and_wrong_context_donors_stationary(){
    let _arena=semio_plugin::artifact_app_laws::FixtureUiArena::admit();crate::editor::tree_probe::warm_ui();
    let law:serde_json::Value=serde_json::from_str(include_str!("../🧬️schema/🏷️templates/✍️apply/native-cases.json")).unwrap();let mut caller=OriginalWorkFixture::new();let view=staged_view();let mut work=caller.work_turn(staged_grant(),1000,|cx|Ifc4x3AnyEditor::begin_render_work(semio_plugin::action_staging::STAGED_FORM_BODY_KEY,cx)).unwrap().unwrap();
    for key in ["window","locale","generation","action"]{let mut request=staged_request(&law["cases"][0]["application"]);match key{"window"=>request.token.window="other".into(),"locale"=>request.locale=semio_ui_locale::Locale::En,"action"=>request.token.action="caller-producer".into(),_=>request.token.generation="18446744073709551616".into()}let mut donor=Some(request);let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.work_turn(staged_grant(),1000,|cx|Ifc4x3AnyEditor::receive_render_work_request(&mut work,&mut donor,&view,cx)));assert!(result.is_err());assert!(donor.is_some());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
    let mut donor=Some(staged_request(&law["cases"][0]["application"]));for axis in 0..4{let stock=staged_grant();let grant=match axis{0=>RetainedCloneGrant{maximum_items:0,..stock},1=>RetainedCloneGrant{maximum_copy_bytes:0,..stock},2=>RetainedCloneGrant{maximum_capacity_bytes:0,..stock},_=>RetainedCloneGrant{maximum_depth:0,..stock}};let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.work_turn(grant,1000,|cx|Ifc4x3AnyEditor::receive_render_work_request(&mut work,&mut donor,&view,cx)));assert!(result.unwrap().is_none());assert!(donor.is_some());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
    retire_staged(&mut caller,&mut donor);retire_staged(&mut caller,&mut Some(work));caller.finish();
}
#[test]
fn guided_controller_builds_actual_owned_ready_and_incomplete_forms_without_publication(){
    let _arena=semio_plugin::artifact_app_laws::FixtureUiArena::admit();crate::editor::tree_probe::warm_ui();
    use semio_plugin::{AppRenderOperationContext,ChildContentView};use semio_ui_contract::{Component,ContainerRole,OriginalBuiltTreeRetirement};
    let law:serde_json::Value=serde_json::from_str(include_str!("../🧬️schema/🏷️templates/✍️apply/native-cases.json")).unwrap();let row=&law["cases"][0];let snapshot=std::sync::Arc::new(crate::io::parse_ifc4x3_step(row["source"].as_str().unwrap()).unwrap());let history=semio_plugin::HistoryView::empty();let view=staged_view();
    for mode in ["ready","empty","partial","wrong-revision"]{let mut application=row["application"].clone();if mode=="empty"{application["identities"]=serde_json::json!([]);}else if mode=="partial"{application["identities"][0]["id"]="-".into();}let operation=AppRenderOperationContext{app_instance_id:17,base_revision:semio_framework_job::RevisionId(0),generation:semio_framework_job::Generation(1),canonical_base_revision:if mode=="wrong-revision"{[1;32]}else{[0;32]},mounted_policy:semio_plugin::artifact_app_laws::fixture_mounted_policy()};let doc=semio_framework_async::poll::resolve_ready(ArtifactView::with_render_context(snapshot.as_ref(),&history,ChildContentView::EMPTY,operation,"actual-source",None));let mut caller=OriginalWorkFixture::new();let mut work=caller.work_turn(staged_grant(),1000,|cx|Ifc4x3AnyEditor::begin_render_work(semio_plugin::action_staging::STAGED_FORM_BODY_KEY,cx)).unwrap().unwrap();let mut donor=Some(staged_request(&application));let mut accepted=false;for _ in 0..16{if caller.work_turn(staged_grant(),1000,|cx|Ifc4x3AnyEditor::receive_render_work_request(&mut work,&mut donor,&view,cx)).unwrap().is_some(){accepted=true;break;}}assert!(accepted&&donor.is_none());let mut output=None;let mut refusal=None;
        let substitute=std::sync::Arc::new(IfcSnapshot::default());let count=std::sync::Arc::strong_count(&snapshot);
        let (mismatch,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.work_turn(staged_grant(),1000,|cx|Ok(work.render(semio_plugin::action_staging::STAGED_FORM_BODY_KEY,&substitute,&doc,&view,cx))).unwrap());
        assert!(mismatch.is_err());assert_eq!(std::sync::Arc::strong_count(&snapshot),count);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let mut mismatch=Some(mismatch.err().unwrap());retire_staged(&mut caller,&mut mismatch);
        for _ in 0..100000{match caller.work_turn(staged_grant(),1000,|cx|Ok(work.render(semio_plugin::action_staging::STAGED_FORM_BODY_KEY,&snapshot,&doc,&view,cx))).unwrap(){Ok(Some(tree))=>{output=Some(tree);break;},Ok(None)=>{},Err(failure)=>{refusal=Some(failure);break;}}}
        if mode=="wrong-revision"{assert!(output.is_none()&&refusal.is_some());retire_staged(&mut caller,&mut refusal);}else{let tree=output.take().unwrap_or_else(||panic!("private donated controller must build a body: {refusal:?} in {mode}"));let Component::Container(form)=&tree.root.component else{panic!("form missing")};assert_eq!(form.role,ContainerRole::Form);assert!(tree.root.children.len()<=19);let Component::Extension(status)=&tree.root.children.get(0).unwrap().component else{panic!("source status missing")};assert_eq!(status.extension.as_ref(),semio_plugin::action_staging::STAGED_FORM_STATUS_EXTENSION);let status=serde_json::to_value(&status.props).unwrap();assert_eq!(status["ready"].as_bool(),Some(mode=="ready"));assert_eq!(status["token"]["revision"],"0".repeat(64));let mut close=OriginalBuiltTreeRetirement::new(tree.root);for _ in 0..100000{if close.terminal_is_empty(){break;}caller.turn(staged_grant(),|cx|cx.with_original_retirement(|cx|{let demand=close.next_demand(32768)?;semio_framework_job::close_original_retained_effect_step(cx,demand,|effect|close.step(effect.grant()))?;Ok(())})).unwrap();}assert!(close.terminal_is_empty());}
        caller.cancel().cancel_now();retire_staged(&mut caller,&mut Some(work));caller.finish();
    }
    assert!(!crate::templates::application::work::staging_native::NATIVE_PREPARED_TEMPLATE_MOUNTED);assert!(!crate::templates::application::work::NATIVE_TEMPLATE_SEMANTIC_ADMISSION);
}

#[path="guided-type-value-select-tests.rs"]
mod type_value_select_guidance;

#[test]
fn mounted_mesh_preparation_rejects_foreign_authority_and_keeps_donor_on_denial(){
 use semio_plugin::{AppRenderOperationContext,ChildContentView};
 use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::geometry::preparation::{PreparationIdentity,PreparationLimits,PreparationRequest,PreparationScope};
 let cases:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/mesh-authority.json")).unwrap();
 let snapshot=std::sync::Arc::new(IfcSnapshot::default());let history=semio_plugin::HistoryView::empty();
 let operation=AppRenderOperationContext{app_instance_id:17,base_revision:semio_framework_job::RevisionId(0),generation:semio_framework_job::Generation(1),canonical_base_revision:[0;32],mounted_policy:semio_plugin::artifact_app_laws::fixture_mounted_policy()};
 let doc=semio_framework_async::poll::resolve_ready(ArtifactView::with_render_context(snapshot.as_ref(),&history,ChildContentView::EMPTY,operation,"original",None));
 let mut caller=OriginalWorkFixture::new();let grant=staged_grant();
 for row in cases.as_array().unwrap(){
  let document=row["document"].as_str().unwrap();let mut name=[0u8;1024];name[..document.len()].copy_from_slice(document.as_bytes());
  let request=PreparationRequest{identity:PreparationIdentity{standard:row["standard"].as_u64().unwrap() as u8,instance:row["instance"].as_u64().unwrap() as u32,operation:row["operation"].as_u64().unwrap(),generation:row["generation"].as_u64().unwrap(),revision:[row["revision"].as_u64().unwrap() as u8;32],source:name,source_len:document.len() as u16},scope:PreparationScope::Model,limits:PreparationLimits{work:1000,source_bytes:1000,scratch_bytes:1000,result_bytes:1000,vertices:100,triangles:100,depth:8}};
  let body=if row["body"]=="mesh"{MeshWindowKit::KIND_ID}else{"other"};let mut donor=Some(if row["sameSnapshot"].as_bool().unwrap(){snapshot.clone()}else{std::sync::Arc::new(IfcSnapshot::default())});let mut output=None;
  if row["accepted"].as_bool().unwrap(){let denied=RetainedCloneGrant{maximum_items:0,..grant};assert!(!caller.work_turn(denied,8192,|cx|render_work::admit_mounted_mesh_preparation(body,&mut donor,1,&request,&doc,&mut output,cx)).unwrap());assert!(donor.is_some()&&output.is_none());}
  let result=caller.work_turn(grant,8192,|cx|Ok(render_work::admit_mounted_mesh_preparation(body,&mut donor,1,&request,&doc,&mut output,cx))).unwrap();
  if row["accepted"].as_bool().unwrap(){assert!(result.unwrap());assert!(donor.is_none());for _ in 0..1000{if caller.work_turn(grant,8192,|cx|output.as_mut().unwrap().close(&mut donor,cx)).unwrap(){break}}assert!(output.as_ref().unwrap().terminal_is_empty());output.take();assert!(std::sync::Arc::ptr_eq(donor.as_ref().unwrap(),&snapshot));}
  else{assert!(result.is_err());assert!(donor.is_some()&&output.is_none());retire_staged(&mut caller,&mut result.err());}
 }
 caller.finish();
}

#[test]
fn mounted_mesh_alias_requires_original_source_and_paid_close_after_cancellation(){
 use semio_plugin::{AppRenderOperationContext,ChildContentView};
 let snapshot=std::sync::Arc::new(IfcSnapshot::default());let substitute=std::sync::Arc::new(IfcSnapshot::default());let history=semio_plugin::HistoryView::empty();
 let operation=AppRenderOperationContext{app_instance_id:17,base_revision:semio_framework_job::RevisionId(0),generation:semio_framework_job::Generation(1),canonical_base_revision:[0;32],mounted_policy:semio_plugin::artifact_app_laws::fixture_mounted_policy()};
 let doc=semio_framework_async::poll::resolve_ready(ArtifactView::with_render_context(snapshot.as_ref(),&history,ChildContentView::EMPTY,operation,"original",None));
 let wrong=semio_framework_async::poll::resolve_ready(ArtifactView::with_render_context(substitute.as_ref(),&history,ChildContentView::EMPTY,operation,"original",None));
 let mut caller=OriginalWorkFixture::new();let mut foreign=OriginalWorkFixture::new();let grant=staged_grant();let mut alias=None;
 let denied=RetainedCloneGrant{maximum_items:0,..grant};assert!(!caller.work_turn(denied,8192,|cx|render_work::Ifc4x3MountedMeshAlias::admit(&snapshot,&doc,&mut alias,cx)).unwrap());assert!(alias.is_none());assert_eq!(std::sync::Arc::strong_count(&snapshot),1);
 assert!(caller.work_turn(grant,8192,|cx|render_work::Ifc4x3MountedMeshAlias::admit(&snapshot,&doc,&mut alias,cx)).unwrap());assert_eq!(std::sync::Arc::strong_count(&snapshot),2);
 assert!(caller.work_turn(grant,8192,|cx|Ok(std::sync::Arc::ptr_eq(alias.as_mut().unwrap().source(&doc,cx)?,&snapshot))).unwrap());
 let rejected=caller.work_turn(grant,8192,|cx|alias.as_mut().unwrap().source(&wrong,cx).map(|_|()));assert!(rejected.is_err());retire_staged(&mut caller,&mut rejected.err());
 let rejected=foreign.work_turn(grant,8192,|cx|alias.as_mut().unwrap().close(cx));assert!(rejected.is_err());retire_staged(&mut foreign,&mut rejected.err());
 caller.cancel().cancel_now();
 for _ in 0..1000{if caller.work_turn(grant,8192,|cx|alias.as_mut().unwrap().close(cx)).unwrap(){break}}
 assert!(alias.as_ref().unwrap().terminal_is_empty());alias.take();assert_eq!(std::sync::Arc::strong_count(&snapshot),1);caller.finish();foreign.finish();
}

#[test]
fn mounted_mesh_alias_neutral_authority_cases(){
 use semio_plugin::{AppRenderOperationContext,ChildContentView};
 let cases:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/mesh-alias.json")).unwrap();
 for row in cases.as_array().unwrap(){
  let snapshot=std::sync::Arc::new(IfcSnapshot::default());let substitute=std::sync::Arc::new(IfcSnapshot::default());let history=semio_plugin::HistoryView::empty();
  let operation=AppRenderOperationContext{app_instance_id:17,base_revision:semio_framework_job::RevisionId(0),generation:semio_framework_job::Generation(1),canonical_base_revision:[0;32],mounted_policy:semio_plugin::artifact_app_laws::fixture_mounted_policy()};
  let doc=semio_framework_async::poll::resolve_ready(ArtifactView::with_render_context(snapshot.as_ref(),&history,ChildContentView::EMPTY,operation,"original",None));
  let source=if row["sameSnapshot"].as_bool().unwrap(){&snapshot}else{&substitute};let mut caller=OriginalWorkFixture::new();let mut foreign=OriginalWorkFixture::new();let grant=staged_grant();let selected=if row["funded"].as_bool().unwrap(){grant}else{RetainedCloneGrant{maximum_items:0,..grant}};let mut alias=None;
  let admitted=caller.work_turn(selected,8192,|cx|render_work::Ifc4x3MountedMeshAlias::admit(source,&doc,&mut alias,cx));
  let accepted=matches!(&admitted,Ok(true));assert_eq!(accepted,row["admit"].as_bool().unwrap());if let Err(error)=admitted{retire_staged(&mut caller,&mut Some(error));}
  if accepted{if row["cancelled"].as_bool().unwrap(){caller.cancel().cancel_now();}let selected=if row["sameSource"].as_bool().unwrap(){&mut caller}else{&mut foreign};let read=selected.work_turn(grant,8192,|cx|alias.as_mut().unwrap().source(&doc,cx).map(|_|()));assert_eq!(read.is_ok(),row["read"].as_bool().unwrap());if let Err(error)=read{retire_staged(selected,&mut Some(error));}
   if !row["sameSource"].as_bool().unwrap(){let refused=foreign.work_turn(grant,8192,|cx|alias.as_mut().unwrap().close(cx));assert!(refused.is_err());retire_staged(&mut foreign,&mut refused.err());}
   for _ in 0..1000{if caller.work_turn(grant,8192,|cx|alias.as_mut().unwrap().close(cx)).unwrap(){break}}assert!(alias.as_ref().unwrap().terminal_is_empty());alias.take();
  }
  assert_eq!(std::sync::Arc::strong_count(&snapshot),1);caller.finish();foreign.finish();
 }
}

#[test]
fn mounted_alias_prepares_real_parsed_graph_and_returns_original_after_cancel(){
 use semio_plugin::{AppRenderOperationContext,ChildContentView};
 use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::geometry::preparation::{GeometrySourceExtent,PreparationIdentity,PreparationLimits,PreparationPhase,PreparationRequest,PreparationScope};
 let snapshot=std::sync::Arc::new(IfcSnapshot::default());let history=semio_plugin::HistoryView::empty();
 let operation=AppRenderOperationContext{app_instance_id:17,base_revision:semio_framework_job::RevisionId(0),generation:semio_framework_job::Generation(1),canonical_base_revision:[0;32],mounted_policy:semio_plugin::artifact_app_laws::fixture_mounted_policy()};
 let doc=semio_framework_async::poll::resolve_ready(ArtifactView::with_render_context(snapshot.as_ref(),&history,ChildContentView::EMPTY,operation,"original",None));
 let mut name=[0u8;1024];name[..8].copy_from_slice(b"original");let request=PreparationRequest{identity:PreparationIdentity{standard:4,instance:17,operation:991,generation:17,revision:[0;32],source:name,source_len:8},scope:PreparationScope::Model,limits:PreparationLimits{work:100000,source_bytes:0,scratch_bytes:1<<20,result_bytes:1<<20,vertices:100,triangles:100,depth:8}};
 let mut caller=OriginalWorkFixture::new();let grant=staged_grant();let mut alias=None;assert!(caller.work_turn(grant,8192,|cx|render_work::Ifc4x3MountedMeshAlias::admit(&snapshot,&doc,&mut alias,cx)).unwrap());let mut prepared=None;
 let refused=caller.work_turn(grant,8192,|cx|alias.as_mut().unwrap().admit_graph_preparation(MeshWindowKit::KIND_ID,0,&request,&doc,&mut prepared,cx));assert!(refused.is_err());retire_staged(&mut caller,&mut refused.err());assert!(prepared.is_none());
 assert!(caller.work_turn(grant,8192,|cx|alias.as_mut().unwrap().admit_graph_preparation(MeshWindowKit::KIND_ID,1,&request,&doc,&mut prepared,cx)).unwrap());
 for _ in 0..1000{let phase=caller.work_turn(grant,8192,|cx|prepared.as_mut().unwrap().advance(cx)).unwrap().phase;if phase==PreparationPhase::Ready{break}assert_ne!(phase,PreparationPhase::Refused);}
 let progress=prepared.as_ref().unwrap().progress();assert_eq!(progress.phase,PreparationPhase::Ready);assert_eq!(progress.source,Some(GeometrySourceExtent::Graph{entities:0,maximum_entities:1}));
 let refused=caller.work_turn(grant,8192,|cx|alias.as_mut().unwrap().close(cx));assert!(refused.is_err());retire_staged(&mut caller,&mut refused.err());caller.cancel().cancel_now();
 for _ in 0..1000{if caller.work_turn(grant,8192,|cx|alias.as_mut().unwrap().close_preparation(prepared.as_mut().unwrap(),cx)).unwrap(){break}}assert!(prepared.as_ref().unwrap().terminal_is_empty());prepared.take();
 for _ in 0..1000{if caller.work_turn(grant,8192,|cx|alias.as_mut().unwrap().close(cx)).unwrap(){break}}assert!(alias.as_ref().unwrap().terminal_is_empty());alias.take();assert_eq!(std::sync::Arc::strong_count(&snapshot),1);caller.finish();
}

#[test]
fn mounted_driver_streams_actual_ifc_triangle_and_retires_nested_owners(){
 use semio_plugin::{AppRenderOperationContext,ChildContentView};
 use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::geometry::preparation::{PreparationIdentity,PreparationLimits,PreparationRequest,PreparationScope};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/🧪️tests/🔣️.json")).unwrap();let data=fixture["cases"][1]["data"].as_str().unwrap();
 let text=format!("ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC4'));ENDSEC;DATA;{}ENDSEC;END-ISO-10303-21;",data);
 let parsed=semio_s_artifact_stdio_contract::part21::parse_part21(&text).unwrap();let snapshot=std::sync::Arc::new(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::from_part21_document("stdio.ifc",&parsed));let history=semio_plugin::HistoryView::empty();
 let operation=AppRenderOperationContext{app_instance_id:17,base_revision:semio_framework_job::RevisionId(0),generation:semio_framework_job::Generation(1),canonical_base_revision:[0;32],mounted_policy:semio_plugin::artifact_app_laws::fixture_mounted_policy()};
 let doc=semio_framework_async::poll::resolve_ready(ArtifactView::with_render_context(snapshot.as_ref(),&history,ChildContentView::EMPTY,operation,"original",None));let mut name=[0u8;1024];name[..8].copy_from_slice(b"original");let request=PreparationRequest{identity:PreparationIdentity{standard:4,instance:17,operation:991,generation:17,revision:[0;32],source:name,source_len:8},scope:PreparationScope::Product(5),limits:PreparationLimits{work:100000,source_bytes:0,scratch_bytes:1<<20,result_bytes:1<<20,vertices:100,triangles:100,depth:8}};
 let mut caller=OriginalWorkFixture::new();let grant=staged_grant();let mut alias=None;assert!(caller.work_turn(grant,8192,|cx|render_work::Ifc4x3MountedMeshAlias::admit(&snapshot,&doc,&mut alias,cx)).unwrap());let mut driver=None;
 let denied=RetainedCloneGrant{maximum_items:0,..grant};assert!(!caller.work_turn(denied,8192,|cx|render_work::Ifc4x3MountedMeshDriver::admit(&mut alias,&request,100,1<<20,0,&doc,&mut driver,cx)).unwrap());assert!(alias.is_some()&&driver.is_none());
 assert!(caller.work_turn(grant,8192,|cx|render_work::Ifc4x3MountedMeshDriver::admit(&mut alias,&request,100,1<<20,0,&doc,&mut driver,cx)).unwrap());assert!(alias.is_none());
 let cases:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/mesh-driver.json")).unwrap();let mut seen=[false;5];let mut ready=false;for _ in 0..100000{let phase=driver.as_ref().unwrap().phase().name();for(index,row)in cases.as_array().unwrap().iter().enumerate(){if row["stage"].as_str()==Some(phase){seen[index]=true}}if caller.work_turn(grant,8192,|cx|driver.as_mut().unwrap().advance(&doc,cx)).unwrap(){seen[3]=true;ready=true;break}}assert!(ready&&seen[..4].iter().all(|value|*value));
 assert!(caller.work_turn(grant,8192,|cx|driver.as_mut().unwrap().advance_wire(&doc,cx)).unwrap());let info=driver.as_ref().unwrap().wire_info().unwrap();let mut seed=None;
 assert!(!caller.work_turn(denied,8192,|cx|render_work::Ifc4x3MountedPageSeed::admit(&mut driver,&doc,&mut seed,cx)).unwrap());assert!(driver.is_some()&&seed.is_none());
 let foreign=semio_framework_async::poll::resolve_ready(ArtifactView::with_render_context(snapshot.as_ref(),&history,ChildContentView::EMPTY,AppRenderOperationContext{app_instance_id:18,..operation},"original",None));let refused=caller.work_turn(grant,8192,|cx|render_work::Ifc4x3MountedPageSeed::admit(&mut driver,&foreign,&mut seed,cx));assert!(refused.is_err());retire_staged(&mut caller,&mut refused.err());assert!(driver.is_some()&&seed.is_none());
 assert!(caller.work_turn(grant,8192,|cx|render_work::Ifc4x3MountedPageSeed::admit(&mut driver,&doc,&mut seed,cx)).unwrap());assert!(driver.is_none());caller.work_turn(grant,8192,|cx|{assert_eq!(*seed.as_ref().unwrap().info(&doc,cx)?,info);Ok(())}).unwrap();
 assert!(!caller.work_turn(denied,8192,|cx|seed.as_mut().unwrap().return_driver(&mut driver,cx)).unwrap());assert!(driver.is_none());assert!(caller.work_turn(grant,8192,|cx|seed.as_mut().unwrap().return_driver(&mut driver,cx)).unwrap());assert!(seed.as_ref().unwrap().terminal_is_empty());seed.take();assert_eq!(driver.as_ref().unwrap().wire_info(),Some(info));
 let mut bytes=Vec::new();let mut chunk=None;for _ in 0..100000{if driver.as_ref().unwrap().wire_complete(){break}if driver.as_ref().unwrap().wire_ready(){caller.work_turn(grant,8192,|cx|driver.as_mut().unwrap().take_wire(&doc,&mut chunk,cx)).unwrap();let item=chunk.take().unwrap();assert_eq!(item.offset,bytes.len());bytes.extend_from_slice(&item.bytes);}else{caller.work_turn(grant,8192,|cx|driver.as_mut().unwrap().advance_wire(&doc,cx)).unwrap();}}
 assert!(driver.as_ref().unwrap().wire_complete());let info=driver.as_ref().unwrap().wire_info().unwrap();assert_eq!((info.vertices,info.indices,info.bytes),(3,3,84));
 let expected:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/📦️resource/📥️receiving/ifc-mesh-wire.json")).unwrap();let hex=expected["hex"].as_str().unwrap();let expected:Vec<u8>=hex.as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect();assert_eq!(bytes,expected);
 caller.cancel().cancel_now();for _ in 0..100000{if caller.work_turn(grant,8192,|cx|driver.as_mut().unwrap().close(cx)).unwrap(){break}}assert!(driver.as_ref().unwrap().terminal_is_empty());driver.take();assert_eq!(std::sync::Arc::strong_count(&snapshot),1);caller.finish();
}

#[test]
fn mounted_driver_transfers_real_wire_to_arena_and_recovers_exact_custody(){
 use semio_plugin::{AppRenderOperationContext,ChildContentView};
 use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::geometry::preparation::{PreparationIdentity,PreparationLimits,PreparationRequest,PreparationScope};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/🧪️tests/🔣️.json")).unwrap();let data=fixture["cases"][1]["data"].as_str().unwrap();let text=format!("ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC4'));ENDSEC;DATA;{}ENDSEC;END-ISO-10303-21;",data);
 let parsed=semio_s_artifact_stdio_contract::part21::parse_part21(&text).unwrap();let snapshot=std::sync::Arc::new(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::from_part21_document("stdio.ifc",&parsed));let history=semio_plugin::HistoryView::empty();
 let operation=AppRenderOperationContext{app_instance_id:17,base_revision:semio_framework_job::RevisionId(0),generation:semio_framework_job::Generation(1),canonical_base_revision:[0;32],mounted_policy:semio_plugin::artifact_app_laws::fixture_mounted_policy()};let doc=semio_framework_async::poll::resolve_ready(ArtifactView::with_render_context(snapshot.as_ref(),&history,ChildContentView::EMPTY,operation,"original",None));
 let mut name=[0u8;1024];name[..8].copy_from_slice(b"original");let request=PreparationRequest{identity:PreparationIdentity{standard:4,instance:17,operation:991,generation:17,revision:[0;32],source:name,source_len:8},scope:PreparationScope::Product(5),limits:PreparationLimits{work:100000,source_bytes:0,scratch_bytes:1<<20,result_bytes:1<<20,vertices:100,triangles:100,depth:8}};
 let mut caller=OriginalWorkFixture::new();let grant=staged_grant();let mut alias=None;assert!(caller.work_turn(grant,8192,|cx|render_work::Ifc4x3MountedMeshAlias::admit(&snapshot,&doc,&mut alias,cx)).unwrap());let mut driver=None;assert!(caller.work_turn(grant,8192,|cx|render_work::Ifc4x3MountedMeshDriver::admit(&mut alias,&request,100,1<<20,0,&doc,&mut driver,cx)).unwrap());
 let mut ready=false;for _ in 0..100000{if caller.work_turn(grant,8192,|cx|driver.as_mut().unwrap().advance(&doc,cx)).unwrap(){ready=true;break}}assert!(ready);
 assert!(caller.work_turn(grant,8192,|cx|driver.as_mut().unwrap().advance_wire(&doc,cx)).unwrap());let mut seed=None;assert!(caller.work_turn(grant,8192,|cx|render_work::Ifc4x3MountedPageSeed::admit(&mut driver,&doc,&mut seed,cx)).unwrap());assert!(driver.is_none());
 let mut admitted=false;for _ in 0..1000{if caller.work_turn(grant,8192,|cx|seed.as_mut().unwrap().admit_arena(&snapshot,&doc,cx)).unwrap(){admitted=true;break}}assert!(admitted);
 let mut claimed=false;for _ in 0..100000{if caller.work_turn(grant,8192,|cx|seed.as_mut().unwrap().advance_arena(&doc,cx)).unwrap(){claimed=true;break}}assert!(claimed);let mut resource=None;
 let denied=RetainedCloneGrant{maximum_items:0,..grant};assert!(!caller.work_turn(denied,8192,|cx|seed.as_mut().unwrap().take_arena_resource(&doc,&mut resource,cx)).unwrap());assert!(resource.is_none());assert!(caller.work_turn(grant,8192,|cx|seed.as_mut().unwrap().take_arena_resource(&doc,&mut resource,cx)).unwrap());assert_ne!(resource.as_ref().unwrap().identity().cache_epoch,0);
 let row_cases:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/mesh-row.json")).unwrap();assert_eq!(row_cases[0]["match"].as_bool(),Some(true));
 let props=semio_ui_contract::SurfaceProps{kind:semio_ui_contract::SurfaceKind::World3d,doc_schema:semio_ui_contract::UiText::try_from_str("world-3d@1").unwrap(),..Default::default()};let tree=semio_plugin::ComponentTree::new(semio_ui_contract::BuiltNode::try_new(MeshWindowKit::KIND_ID,semio_ui_contract::Component::Surface(props)).unwrap());
 let mut view=semio_plugin::ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native);view.window_id=Some("mounted-window".into());let mut surface=Some(semio_ui_contract::UiText::try_from_str("mounted-window").unwrap());let mut key=Some(semio_ui_contract::UiText::try_from_str("ifc-5").unwrap());let mut row=None;
 assert!(!caller.work_turn(denied,8192,|cx|seed.as_mut().unwrap().take_arena_row(&doc,&tree,&view,&mut resource,&mut surface,&mut key,&mut row,cx)).unwrap());assert!(resource.is_some()&&surface.is_some()&&key.is_some()&&row.is_none());
 assert!(caller.work_turn(grant,8192,|cx|seed.as_mut().unwrap().take_arena_row(&doc,&tree,&view,&mut resource,&mut surface,&mut key,&mut row,cx)).unwrap());assert!(resource.is_none()&&surface.is_none()&&key.is_none());
 let expected=row.as_ref().unwrap().owner.identity();let mut bundle=render_work::UiNativeRenderBundle::default();let mut wrong=expected;wrong.revision^=1;assert!(bundle.admit_row(&mut row,wrong,grant).is_err());assert!(row.is_some()&&bundle.len()==0&&bundle.identity().is_none());for _ in 0..10000{if row.is_none(){break}caller.work_turn(grant,8192,|cx|{let step=bundle.admit_row(&mut row,expected,cx.retained_grant()).expect("resource bundle admission");if step.progress!=semio_framework_value::RetainedCloneProgress::default(){cx.consume_retained(step.progress)?;cx.consume_fuel(1);}Ok(())}).unwrap();}assert!(row.is_none());assert_eq!(bundle.identity(),Some(expected));assert_eq!(bundle.row(0).unwrap().owner.identity(),expected);
 let mut tree_close=semio_ui_contract::OriginalBuiltTreeRetirement::new(tree.root);for _ in 0..10000{if tree_close.terminal_is_empty(){break}caller.turn(grant,|cx|cx.with_original_retirement(|cx|{let demand=tree_close.next_demand(32768)?;semio_framework_job::close_original_retained_effect_step(cx,demand,|effect|tree_close.step(effect.grant()))?;Ok(())})).unwrap();}assert!(tree_close.terminal_is_empty());
 caller.cancel().cancel_now();assert!(!caller.work_turn(denied,8192,|cx|seed.as_mut().unwrap().return_driver(&mut driver,cx)).unwrap());assert!(driver.is_none());assert!(caller.work_turn(grant,8192,|cx|seed.as_mut().unwrap().return_driver(&mut driver,cx)).unwrap());assert!(seed.as_ref().unwrap().terminal_is_empty());seed.take();for _ in 0..100000{if caller.work_turn(grant,8192,|cx|driver.as_mut().unwrap().close(cx)).unwrap(){break}}assert!(driver.as_ref().unwrap().terminal_is_empty());driver.take();assert_eq!(std::sync::Arc::strong_count(&snapshot),1);
 for _ in 0..100000{if bundle.terminal_is_empty(){break}caller.work_turn(grant,8192,|cx|cx.with_original_retirement(|cx|{let step=bundle.close_step(cx.retained_grant()).expect("resource bundle close");if step.progress!=semio_framework_value::RetainedCloneProgress::default(){cx.consume_retained(step.progress)?;cx.consume_fuel(1);}Ok(())})).unwrap();}assert!(bundle.terminal_is_empty());caller.finish();
}
