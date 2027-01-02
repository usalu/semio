//! 🧪️ Actual retained Name controller against the mounted inspector and neutral seed vectors.
use super::*;
use semio_plugin::{AppRenderOperationContext,ChildContentView,action_staging::{StagedFormRequest,StagedFormToken}};
use semio_ui_contract::{Component,ContainerRole,OriginalBuiltTreeRetirement};

#[test]
fn guided_name_seed_and_draft_use_the_owned_inspector_and_quote(){
 let _arena=semio_plugin::artifact_app_laws::FixtureUiArena::admit();crate::editor::tree_probe::warm_ui();
 let history=semio_plugin::HistoryView::empty();
 let mut raw_view=semio_plugin::ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native);
 raw_view.window_instances.push(serde_json::from_value(serde_json::json!({"id":"ifc-inspector-1","windowKindId":inspector::BODY_KEY})).unwrap());
 let view=raw_view.for_window_instance("ifc-inspector-1").unwrap();
 let mut state=protocol::InteractionState::default();state.selection.insert(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics::DOMAIN.into(),protocol::DomainSelection{ids:vec!["ifc-16".into()],..Default::default()});
 let hover=Default::default();let peers=Default::default();let drafts=Default::default();let interaction=InteractionView::new(&state,&hover,&peers,&drafts);
 for(unset,draft,ready)in [(false,None,false),(false,Some("Selected Wall"),true),(true,None,false),(true,Some("Restored"),true)]{
  let mut source=crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap();
  if unset{source.entities.iter_mut().find(|entity|entity.id==16).unwrap().args[2]=semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue::Unset;}
  let snapshot=std::sync::Arc::new(source);
  let args=match draft{Some(name)=>serde_json::json!({"entityId":"16","name":name}),None=>serde_json::json!({"entityId":"16"})};
  let parsed=semio_framework_pack_json::parse(&args.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
  let mut donor=Some(StagedFormRequest{token:StagedFormToken{action:name_cas::ACTION.into(),window:"ifc-inspector-1".into(),generation:"1".into(),revision:"ab".repeat(32)},args:semio_framework_pack_json::to_dsl_value(&parsed),locale:semio_ui_locale::Locale::En,page:None});
  let operation=AppRenderOperationContext{app_instance_id:7,base_revision:semio_framework_job::RevisionId(0),generation:semio_framework_job::Generation(1),canonical_base_revision:[0xab;32],mounted_policy:semio_plugin::artifact_app_laws::fixture_mounted_policy()};
  let doc=semio_framework_async::poll::resolve_ready(ArtifactView::with_render_context(snapshot.as_ref(),&history,ChildContentView::EMPTY,operation,"actual-source",None));
  let mut caller=OriginalWorkFixture::new();let mut work=caller.work_turn(staged_grant(),1000,|cx|Ifc4x3AnyEditor::begin_render_work(semio_plugin::action_staging::STAGED_FORM_BODY_KEY,cx)).unwrap().unwrap();
  for _ in 0..100{if caller.work_turn(staged_grant(),1000,|cx|Ifc4x3AnyEditor::receive_render_work_request(&mut work,&mut donor,&view,cx)).unwrap().is_some(){break}}
  assert!(donor.is_none());let mut output=None;let mut denied=false;
  for _ in 0..100000{
   if !denied{if let Some((quote,fuel))=work.admitted_turn_demand().unwrap(){
    let stock=staged_grant();let grant=RetainedCloneGrant{maximum_items:quote.items-1,..stock};
    let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.work_turn(grant,fuel,|cx|Ok(work.render_in_context(semio_plugin::action_staging::STAGED_FORM_BODY_KEY,&snapshot,&doc,&view,&interaction,cx))).unwrap());
    assert!(matches!(result,Ok(None)));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));denied=true;
   }}
   match caller.work_turn(staged_grant(),1000,|cx|Ok(work.render_in_context(semio_plugin::action_staging::STAGED_FORM_BODY_KEY,&snapshot,&doc,&view,&interaction,cx))).unwrap(){
    Ok(Some(tree))=>{output=Some(tree);break},Ok(None)=>{},Err(error)=>panic!("Name form refused: {error:?}")
   }
  }
  assert!(denied);let tree=output.expect("Name form");let Component::Container(form)=&tree.root.component else{panic!("form")};assert_eq!(form.role,ContainerRole::Form);
  let Component::Extension(status)=&tree.root.children.get(0).unwrap().component else{panic!("status")};let status=serde_json::to_value(&status.props).unwrap();assert_eq!(status["ready"].as_bool(),Some(ready));
  let mut close=OriginalBuiltTreeRetirement::new(tree.root);for _ in 0..100000{if close.terminal_is_empty(){break}caller.turn(staged_grant(),|cx|cx.with_original_retirement(|cx|{let demand=close.next_demand(32768)?;semio_framework_job::close_original_retained_effect_step(cx,demand,|effect|close.step(effect.grant()))?;Ok(())})).unwrap();}assert!(close.terminal_is_empty());
  caller.cancel().cancel_now();retire_staged(&mut caller,&mut Some(work));caller.finish();
 }
}
