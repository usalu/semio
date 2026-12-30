/// 🧪️ The original preview view remains stable across equal decoded callers and retires on refusal or cancellation.
#[test]
fn preview_reference_view_is_pinned_and_retired() {
 let grant=semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;
 for cancel in [false,true] {
  let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let mut source=Source::<App>::default();
  for index in 0..4096 {if action(&mut caller,&mut decoder,grant,|cx|source.admit(cx)){break}assert!(index<4095);}
  let mut view=semio_framework::ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native);
  view.window_id=Some("sheet".into());view.recent_window_ids=vec!["sheet".into(),"plan-b".into()];
  view.window_instances=vec![semio_framework::ViewWindowInstance{id:"sheet".into(),window_kind_id:"sheet".into()},semio_framework::ViewWindowInstance{id:"plan-b".into(),window_kind_id:"plan".into()}];
  let original=std::sync::Arc::new(view);let equal=std::sync::Arc::new((*original).clone());
  for index in 0..4096 {if action(&mut caller,&mut decoder,grant,|cx|source.prepare_preview_reference_view(Some(&original),cx)){break}assert!(index<4095);}
  let pinned=source.preview_reference_view.as_deref().unwrap() as *const semio_framework::ViewModel;
  action(&mut caller,&mut decoder,grant,|cx|{assert!(source.prepare_preview_reference_view(Some(&equal),cx)?);Ok(())});
  assert_eq!(source.preview_reference_view.as_deref().unwrap() as *const _,pinned);
  let mut changed=(*original).clone();changed.recent_window_ids.clear();let changed=std::sync::Arc::new(changed);
  action(&mut caller,&mut decoder,grant,|cx|{assert!(source.prepare_preview_reference_view(Some(&changed),cx).is_err());Ok(())});
  if cancel {caller.cancel().cancel_now();}
  for index in 0..262144 {if !source.pending(){break}action(&mut caller,&mut decoder,grant,|cx|cx.with_original_retirement(|cx|source.close_step(cx)));assert!(index<262143);}
  assert!(source.preview_reference_view.is_none());
  while !decoder.terminal_is_empty(){caller.turn(grant,|cx|cx.with_original_retirement(|cx|decoder.close_on_source(cx))).unwrap();}caller.retire(grant);
 }
}

/// 🪟️ An interrupted preview capture returns the original adapter before its pinned view.
#[test]
fn preview_reference_capture_cancellation_retires_original_adapter() {
 use semio_plugin_window_config::{WindowConfigOwner,WindowConfigOwnerRegistry};
 type O=fixture::Owner;
 let grant=semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;
 for cut in [0,1,3] {
  let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut source=Source::<App>::default();
  for index in 0..4096 {if action(&mut caller,&mut decoder,grant,|cx|source.admit(cx)){break}assert!(index<4095);}
  let mut view=semio_framework::ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native);
  let id="Ω".repeat(137);view.window_instances.push(semio_framework::ViewWindowInstance{id:id.clone(),window_kind_id:O::WINDOW_KIND_ID.into()});
  let view=std::sync::Arc::new(view);
  let mut registry=WindowConfigOwnerRegistry::new(semio_os_kernel::ActorId("preview-capture".into()));registry.register::<O>().unwrap();
  for index in 0..262144 {if action(&mut caller,&mut decoder,grant,|cx|registry.ensure_for_roster(Some(&view),cx)){break}assert!(index<262143);}
  for index in 0..4096 {if action(&mut caller,&mut decoder,grant,|cx|source.prepare_preview_reference_view(Some(&view),cx)){break}assert!(index<4095);}
  for index in 0..4096 {if action(&mut caller,&mut decoder,grant,|cx|semio_plugin_retained_command_operation::typed_operation::original_emission::admit_original_reference_window_capture(cx,&mut source.preview_reference_construction,&mut *source.preview_reference_capture)){break}assert!(index<4095);}
  while !source.preview_reference_construction.terminal_is_empty(){action(&mut caller,&mut decoder,grant,|cx|semio_plugin_job::original_steps::unbuilt(cx,&mut source.preview_reference_construction));}
  for _ in 0..cut {let ready=action(&mut caller,&mut decoder,grant,|cx|source.preview_reference_capture.as_mut().unwrap().advance(&mut registry,Some(&view),(id.as_str(),O::WINDOW_KIND_ID),cx));assert!(!ready,"cancellation must interrupt the capture");}
  assert!(source.preview_reference_authority.is_none());caller.cancel().cancel_now();
  for index in 0..262144 {if !source.pending(){break}action(&mut caller,&mut decoder,grant,|cx|cx.with_original_retirement(|cx|source.close_step(cx)));assert!(index<262143);}
  assert!(source.preview_reference_capture.is_none()&&source.preview_reference_view.is_none());
  for index in 0..262144 {if registry.terminal_is_empty(){break}action(&mut caller,&mut decoder,grant,|cx|cx.with_original_retirement(|cx|registry.close_step_context(grant,cx).map(|_|()).map_err(Into::into)));assert!(index<262143);}
  while !decoder.terminal_is_empty(){caller.turn(grant,|cx|cx.with_original_retirement(|cx|decoder.close_on_source(cx))).unwrap();}caller.retire(grant);
 }
}
