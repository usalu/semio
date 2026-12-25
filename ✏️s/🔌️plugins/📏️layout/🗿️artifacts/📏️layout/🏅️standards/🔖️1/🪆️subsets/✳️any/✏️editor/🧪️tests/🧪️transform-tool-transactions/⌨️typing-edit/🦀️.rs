//! ⌨️ The real mounted Layout typing edit retains its original source while its run replaces its own leaves and publishes once.
use super::*;

#[semio_framework_async_macros::async_test]
async fn mounted_typing_edits_replace_the_open_run_and_publish_it_once(){
 let fixture:Value=serde_json::from_str(include_str!("../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🛠️tool-machine/⌨️typing/✍️edit/🧪️fixtures/🔣️.json")).unwrap();let action=fixture["action"].as_str().unwrap();let buffer=fixture["buffer"].as_str().unwrap();let first=fixture["deliveries"][0]["name"].as_str().unwrap();let second=fixture["deliveries"][1]["name"].as_str().unwrap();
 let mut app=layout_app_with_registry().await;let baseline=app.0.snapshot().unwrap().name.clone();let source=app.1.cx().original_recipient_identity();let decoder=app.1.cx().native_receiving_identity();let operation=app.1.cx().operation();let generation=app.1.cx().generation();
 let delivered=verb(&mut app,action,Some(DslValue::from(&serde_json::json!({"field":"name","value":first,"typing":buffer})))).await;let first_result=settle(&mut app,delivered).await;assert!(edit_rows(&first_result).is_empty());assert_eq!(app.0.snapshot().unwrap().name,baseline);assert_eq!(app.0.rendered_snapshot().name,first);
 let delivered=verb(&mut app,action,Some(DslValue::from(&serde_json::json!({"field":"name","value":second,"typing":buffer})))).await;let second_result=settle(&mut app,delivered).await;assert!(edit_rows(&second_result).is_empty());assert_eq!(app.0.snapshot().unwrap().name,baseline);assert_eq!(app.0.rendered_snapshot().name,second);
 let committed=commit_intent(&mut app,action,serde_json::json!({"typing":buffer,"typingCommit":"enter"}),"s.layout.layout").await;assert_eq!(edit_rows(&committed).len(),1);assert_eq!(app.0.snapshot().unwrap().name,second);assert_eq!(app.0.rendered_snapshot().name,second);
 assert_eq!(app.1.cx().original_recipient_identity(),source);assert_eq!(app.1.cx().native_receiving_identity(),decoder);assert_eq!(app.1.cx().operation(),operation);assert_eq!(app.1.cx().generation(),generation);assert!(app.0.maintenance_source_terminal_is_empty(app.1.cx()));
 println!("mounted-typing-edit={}",serde_json::json!({"firstPreview":first,"priorCommitted":baseline,"lastPreview":second,"finalCommitted":second,"firstRows":edit_rows(&first_result).len(),"priorRows":edit_rows(&second_result).len(),"finalRows":edit_rows(&committed).len(),"sameSource":true,"closed":app.0.maintenance_source_terminal_is_empty(app.1.cx())}));app.close_fixture();
}

/// 🧺️ One-item original turns move the actual mutation backing into the run, whose replacing fold keeps the latest leaf only, and cancel only the unpublished replacement.
#[test]
fn original_typing_settlement_moves_actual_layout_leaves_and_keeps_cancelled_resident(){
 use semio_plugin_typing_edit::OriginalTypingSettlement;
 use semio_plugin_tool_machine::{TypingTag,ToolMachineRuntime};
 use semio_framework_tool_machine::{TypingLedger,TypingState};
 use semio_framework_value::{SharedUtf8,RetainedCloneGrant};
 use semio_framework_value::retirement::controlled::ControlledRetirement;
 use semio_framework_job::{close_original_retained_step,close_original_effect_step};
 type A=semio_plugin::EditorApp<LayoutPlayApp>;
 for cancel in [false,true]{
  let mut caller=artifact_app_laws::OriginalFixtureScope::admit();let mut ledger=TypingLedger::<LayoutMutation>::default();let mut clock_source=ToolMachineRuntime::<LayoutSnapshot,LayoutMutation,semio_s_artifact_layout_layout_editor_commands::config::LayoutConfig,semio_s_artifact_layout_layout_editor_commands::config::LayoutConfigMutation>::default();let metadata=window_meta(WINDOW);let base=[7;32];let unit=RetainedCloneGrant{maximum_items:1,..caller.cx().retained_grant()};let mut previous_pointer=std::ptr::null();let original_source=caller.cx().original_recipient_identity();let original_decoder=caller.cx().native_receiving_identity();
  for (index,name) in ["Typing First","Typing Second"].into_iter().enumerate(){
   let mut emit=semio_plugin::Emit::<LayoutMutation,semio_s_artifact_layout_layout_editor_commands::config::LayoutConfigMutation,semio_plugin::NoDraftMutation>::mutations(vec![LayoutMutation::RenameLayout(semio_s_artifact_layout_layout_mutations_content::rename_layout::RenameLayout{new_name:name.into()})]);
   let mut tag=Some(TypingTag{window:WINDOW.into(),tool:"s.layout.layout#patchDocument".into(),buffer:"layout-title".into()});let mut owner=None;let mut admission=semio_framework_job::OriginalConstructionAdmission::default();let pointer=match &emit.artifact_mutations[0]{LayoutMutation::RenameLayout(value)=>value.new_name.as_ptr(),_=>unreachable!()};let input=emit.artifact_mutations.as_ptr();let receipt=caller.cx().retained_progress();
   assert!(!caller.cx().with_retained_loan(Default::default(),|same|OriginalTypingSettlement::<A>::admit(index as u64+1,&base,&metadata.actor,&mut emit,0,||(tag.take().unwrap(),clock_source.clock()),same,&mut admission,&mut owner)).unwrap());assert!(tag.is_some());assert!(owner.is_none());assert_eq!(emit.artifact_mutations.as_ptr(),input);assert_eq!(caller.cx().retained_progress(),receipt);
   for _ in 0..2{assert!(!caller.cx().with_retained_loan(unit,|same|OriginalTypingSettlement::<A>::admit(index as u64+1,&base,&metadata.actor,&mut emit,0,||(tag.take().unwrap(),clock_source.clock()),same,&mut admission,&mut owner)).unwrap());assert!(tag.is_some());assert_eq!(emit.artifact_mutations.as_ptr(),input);}
   until!({let wide=caller.cx().retained_grant();let _=actor_admission_turn(caller.cx(),|cx|cx.with_retained_loan(wide,|same|OriginalTypingSettlement::<A>::admit(index as u64+1,&base,&metadata.actor,&mut emit,0,||(tag.take().unwrap(),clock_source.clock()),same,&mut admission,&mut owner)));owner.is_some()});assert!(owner.as_ref().is_some_and(|owner|!owner.captured()));
   {let warm=OriginalTypingSettlement::<A>::capture_demands(&metadata.actor,0).unwrap();let warm=RetainedCloneGrant{maximum_capacity_bytes:warm.capacity_bytes-1,..caller.cx().retained_grant()};assert!(!actor_admission_turn(caller.cx(),|cx|cx.with_retained_loan(warm,|same|OriginalTypingSettlement::<A>::admit(index as u64+1,&base,&metadata.actor,&mut emit,0,||(tag.take().unwrap(),clock_source.clock()),same,&mut admission,&mut owner))));assert!(tag.is_some());}
   let quote=OriginalTypingSettlement::<A>::capture_demands(&metadata.actor,0).unwrap();let frame=SharedUtf8::admission_demand().capacity_bytes;let before=caller.cx().retained_progress();let denied=RetainedCloneGrant{maximum_capacity_bytes:quote.capacity_bytes-1,..caller.cx().retained_grant()};
   assert!(!actor_admission_turn(caller.cx(),|cx|cx.with_retained_loan(denied,|same|OriginalTypingSettlement::<A>::admit(index as u64+1,&base,&metadata.actor,&mut emit,0,||(tag.take().unwrap(),clock_source.clock()),same,&mut admission,&mut owner))));assert!(tag.is_some());assert!(owner.as_ref().is_none_or(|owner|!owner.captured()));assert_eq!(emit.artifact_mutations.as_ptr(),input);assert_eq!(caller.cx().retained_progress(),before);
   let exact=RetainedCloneGrant{maximum_capacity_bytes:quote.capacity_bytes,..caller.cx().retained_grant()};let mut admitted=false;for _ in 0..4096{admitted=actor_admission_turn(caller.cx(),|cx|cx.with_retained_loan(exact,|same|OriginalTypingSettlement::<A>::admit(index as u64+1,&base,&metadata.actor,&mut emit,0,||(tag.take().unwrap(),clock_source.clock()),same,&mut admission,&mut owner)));if admitted{break}}assert!(admitted);let actual=caller.cx().retained_progress().retained_capacity_bytes-before.retained_capacity_bytes;assert_eq!(actual,quote.capacity_bytes);assert_eq!(quote.capacity_bytes,metadata.actor.len()+frame);
   println!("sdk-actor-admission={}",serde_json::json!({"name":"typing","cancelled":cancel,"index":index,"actor":metadata.actor,"baselineCapacity":0,"frameCapacity":frame,"quotedCapacity":quote.capacity_bytes,"actualCapacity":actual,"deniedUnchanged":true,"sharedFrameQuoted":true,"oneItem":true}));
   let mut born=None;for _ in 0..1_048_576{if owner.as_ref().is_some_and(|value|value.captured()){break}caller.cx().with_retained_loan(unit,|same|OriginalTypingSettlement::<A>::admit(index as u64+1,&base,&metadata.actor,&mut emit,0,||(tag.take().unwrap(),clock_source.clock()),same,&mut admission,&mut owner)).unwrap();if let Some(value)=owner.as_ref(){let pointer=&**value as*const _;if let Some(original)=born{assert_eq!(pointer,original)}else{born=Some(pointer)}}if !owner.as_ref().unwrap().captured(){assert!(tag.is_some());assert_eq!(emit.artifact_mutations.as_ptr(),input);}}assert!(owner.as_ref().unwrap().captured());assert!(tag.is_none());assert!(emit.artifact_mutations.is_empty());let address=&**owner.as_ref().unwrap()as*const _;let receipt=caller.cx().retained_progress();
   caller.cx().with_retained_loan(Default::default(),|same|owner.as_mut().unwrap().advance(&mut ledger,index as u64+1,&base,&metadata.actor,&mut emit,same)).unwrap();assert_eq!(caller.cx().retained_progress(),receipt);assert!(!owner.as_ref().unwrap().received());
   if index==1&&cancel{{let wide=caller.cx().retained_grant();caller.cx().with_retained_loan(wide,|same|owner.as_mut().unwrap().advance(&mut ledger,2,&base,&metadata.actor,&mut emit,same)).unwrap();}caller.cx().original_source_parent().unwrap().cancellation().unwrap().cancel_now();}
   else{for _ in 0..1_048_576{if owner.as_ref().unwrap().received(){break}{let wide=caller.cx().retained_grant();caller.cx().with_retained_loan(wide,|same|owner.as_mut().unwrap().advance(&mut ledger,index as u64+1,&base,&metadata.actor,&mut emit,same)).unwrap();}assert_eq!(&**owner.as_ref().unwrap()as*const _,address);}assert!(owner.as_ref().unwrap().received());}
   for _ in 0..1_048_576{if owner.as_ref().unwrap().terminal_is_empty(){break}caller.cx().with_original_retirement(|same|owner.as_mut().unwrap().close_step(&mut ledger,same)).unwrap();}assert!(owner.as_ref().unwrap().terminal_is_empty());
   if index==0{assert!(emit.artifact_mutations.is_empty());assert!(emit.transaction.is_none());previous_pointer=pointer;let LayoutMutation::RenameLayout(value)=&ledger.open(WINDOW).unwrap().net[0]else{unreachable!()};assert_eq!(value.new_name.as_ptr(),pointer);}
   else if cancel{assert!(!owner.as_ref().unwrap().received());let LayoutMutation::RenameLayout(value)=&ledger.open(WINDOW).unwrap().net[0]else{unreachable!()};assert_eq!(value.new_name,"Typing First");assert_eq!(value.new_name.as_ptr(),previous_pointer);assert!(emit.transaction.is_none());}
   else{assert!(emit.artifact_mutations.is_empty());assert!(emit.transaction.is_none());let net=&ledger.open(WINDOW).unwrap().net;assert_eq!(net.len(),1);let LayoutMutation::RenameLayout(value)=&net[0]else{unreachable!()};assert_eq!(value.new_name,"Typing Second");assert_eq!(value.new_name.as_ptr(),pointer);}
   let demand=owner.as_ref().unwrap().shell_close_demands();caller.cx().with_original_retirement(|same|close_original_retained_step(same,demand,|_|{owner.take();shell_done(demand)})).unwrap();
   close_admission(&mut caller,&mut admission);let mut emitted=ControlledRetirement::retain(emit);for _ in 0..1_048_576{if emitted.terminal_is_empty(){break}let demand=emitted.next_demand(caller.cx().retained_grant().maximum_copy_bytes).unwrap();caller.cx().with_original_retirement(|same|{let body=same.retained_grant().maximum_copy_bytes;close_original_effect_step(same,demand,|effect|emitted.step(body,effect))}).unwrap();}assert!(emitted.terminal_is_empty());
  }
  while !ledger.original_windows_terminal_is_empty(){let mut row:Option<TypingState<LayoutMutation>>=None;let mut key:Option<SharedUtf8>=None;let demand=ledger.original_close_window_demands().unwrap();caller.cx().with_original_retirement(|same|close_original_retained_step(same,demand,|g|{let o=ledger.close_original_window(&mut row,&mut key,g);semio_framework_value::RetainedWorkOutcome{result:o.result.map(semio_framework_value::RetainedCloneStep::Progress),work:o.work}})).unwrap();let mut fields=ControlledRetirement::retain((row,key));for _ in 0..1_048_576{if fields.terminal_is_empty(){break}let demand=fields.next_demand(caller.cx().retained_grant().maximum_copy_bytes).unwrap();caller.cx().with_original_retirement(|same|{let body=same.retained_grant().maximum_copy_bytes;close_original_effect_step(same,demand,|effect|fields.step(body,effect))}).unwrap();}assert!(fields.terminal_is_empty());}
  assert_eq!(caller.cx().original_recipient_identity(),original_source);assert_eq!(caller.cx().native_receiving_identity(),original_decoder);
  println!("original-typing-edit-custody={}",serde_json::json!({"cancelled":cancel,"oneItemTurns":true,"sameOwner":true,"originalLeafPointer":true,"priorRetainedOrPublished":true,"closed":ledger.original_windows_terminal_is_empty()}));caller.retire();
 }
}

/// 👁️ The text field the Blueprint window publishes over its canvas.
async fn canvas_field(app:&mut LayoutApp)->Value{
 let layers:Value=serde_json::from_str(&scene(app,LAYOUT_PLAY_BODY_BLUEPRINT).await.layers_json).expect("layer JSON");
 layers.as_array().expect("layers").iter().find_map(|layer|layer.get("textEdit").cloned()).expect("the canvas publishes its text field")
}

/// 🖌️ Publishes the admitted input turn by turn; at the first repaint the host is told of, the story already reads `typed`.
async fn publish_until_painted(app:&mut LayoutApp,story:&str,typed:&str){
 let policy=semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;let mut painted=false;
 for _ in 0..4096{
  while let Some(mut page)=artifact_app_laws::take_fixture_result_page(&mut app.0,INSTANCE,policy.preparation,app.1.cx()).unwrap(){let token=artifact_app_laws::close_fixture_result_page(&mut page,policy.close,app.1.cx()).expect("close result page");app.0.acknowledge_typed_operation_result(token).unwrap();}
  while app.0.take_typed_operation_effect().is_some(){}
  while app.0.take_typed_operation_event().is_some(){}
  let mut repaint=app.0.take_typed_operation_ui_scope().is_some();
  while app.0.take_typed_operation_ui_progress().is_some(){repaint=true;}
  if repaint&&!painted{painted=true;assert_eq!(app.0.rendered_snapshot().stories.iter().find(|row|row.id==story).expect("edited story").content,typed,"the first repaint already shows the keystroke");}
  while app.0.take_typed_operation_completion().await.unwrap().is_some(){}
  if !app.0.has_pending_typed_operations()&&app.0.take_history_command_receipt().is_none(){break}
  let ceiling=app.1.cx().original_turn_ceiling().0;
  artifact_app_laws::fixture_renew_turn(app.1.cx(),artifact_app_laws::OriginalFixtureCaller::turn_fuel(),ceiling).unwrap();
  app.0.maintenance_step(app.1.cx(),policy.close).unwrap();
  let _=app.0.advance_typed_operation_publication(&mut artifact_app_laws::fixture_identity(),app.1.cx()).await;
  artifact_app_laws::retain_original_ownership_receipts(&mut app.0,policy,&mut Vec::new()).expect("settle original ownership receipts");
 }
 assert!(painted,"the input owes its window a repaint");
}

/// 🎟️ One window action as the host drives it: every pending turn returns the ownership receipts before the next one.
async fn dispatch_as_host(app:&mut LayoutApp,action:&str,args:serde_json::Value){
 use semio_framework_value::retirement::controlled::ControlledRetirement;
 let policy=semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
 let(fuel,grant)=(artifact_app_laws::OriginalFixtureCaller::turn_fuel(),app.1.cx().original_turn_ceiling().0);
 let mut args=Some(DslValue::from(&args));let mut meta=Some(window_meta(WINDOW));let mut admitted=false;
 semio_framework_job::testkit::issue_initiating_event(app.1.cx(),artifact_app_laws::OriginalFixtureCaller::event_stock()).expect("the initiating event stock is issued");
 for _ in 0..65_536{
  artifact_app_laws::fixture_renew_turn(app.1.cx(),fuel,grant).unwrap();
  semio_framework_job::testkit::renew_payload_page_grant(app.1.cx());
  match Box::pin(app.0.handle_action(action,&mut args,&mut meta,&mut artifact_app_laws::fixture_identity(),app.1.cx())).await{
   Ok(Some(_))=>{admitted=true;break}
   Ok(None)=>{
    app.0.maintenance_step(app.1.cx(),policy.maintenance).unwrap_or_else(|fault|panic!("maintenance during {action} faulted: {fault:?}"));
    let _=app.0.take_history_command_receipt();
    while let Some(mut page)=artifact_app_laws::take_fixture_result_page(&mut app.0,INSTANCE,policy.preparation,app.1.cx()).unwrap(){let token=artifact_app_laws::close_fixture_result_page(&mut page,policy.close,app.1.cx()).expect("close result page");app.0.acknowledge_typed_operation_result(token).unwrap();}
    while app.0.take_typed_operation_effect().is_some(){}
    while app.0.take_typed_operation_event().is_some(){}
    while Box::pin(app.0.take_typed_operation_completion()).await.unwrap().is_some(){}
    while app.0.take_typed_operation_ui_progress().is_some(){}
    artifact_app_laws::retain_original_ownership_receipts(&mut app.0,policy,&mut Vec::new()).expect("settle original ownership receipts");
   }
   Err(fault)=>panic!("{action} faulted: {fault:?}"),
  }
 }
 assert!(admitted,"{action} is admitted: {}",app.0.typed_operation_diagnostic());
 let mut sources=ControlledRetirement::retain((args,meta));
 for _ in 0..1_048_576{
  if sources.terminal_is_empty(){break}
  let demand=sources.next_demand(app.1.cx().retained_grant().maximum_copy_bytes).unwrap();
  app.1.cx().with_original_retirement(|same|{let body=same.retained_grant().maximum_copy_bytes;semio_framework_job::close_original_effect_step(same,demand,|effect|sources.step(body,effect))}).unwrap();
 }
}

fn story_content(app:&LayoutApp,story:&str)->String{app.0.rendered_snapshot().stories.iter().find(|row|row.id==story).expect("edited story").content.clone()}

/// 🚪️ Opens the text field over the selected frame and answers its id.
async fn open_field(app:&mut LayoutApp)->String{
 let opened=verb(app,"editText",None).await;settle(app,opened).await;
 canvas_field(app).await["id"].as_str().expect("field id").to_owned()
}

/// ⌨️ One input of the field `id` after `pause` ms: painted at its first repaint, adopted by nobody.
async fn type_value(app:&mut LayoutApp,now:&mut u64,pause:u64,id:&str,story:&str,typed:&str){
 *now+=pause;app.0.set_tool_clock_ms(Some(*now));
 let caret=typed.encode_utf16().count();
 dispatch_as_host(app,"textEditInput",serde_json::json!({"id":id,"value":typed,"typing":id,"selection":[caret,caret]})).await;
 publish_until_painted(app,story,typed).await;
 quiesce(app).await;
 let field=canvas_field(app).await;
 assert_eq!(field["value"].as_str(),Some(typed),"after {pause} ms");
 assert_eq!(field["revision"].as_u64().unwrap_or(0),0,"the field keeps its own value after {pause} ms");
}

/// ⌨️ Keystrokes and input method updates with pauses on both sides of the idle window, a blur in the middle and undo
/// afterwards: every repaint shows the text as typed, one undo takes back one run, and the instance never stalls or faults.
#[semio_framework_async_macros::async_test]
async fn canvas_text_typed_across_idle_pauses_paints_every_input(){
 let mut app=layout_app_with_registry().await;let mut now=1_000_u64;app.0.set_tool_clock_ms(Some(now));
 let story=app.0.snapshot().unwrap().pages[0].frames.iter().find_map(|frame|match frame{Frame::Text{id,story_id,..} if id=="frame-text-1"=>Some(story_id.clone()),_=>None}).expect("the demo text frame");
 let base=story_content(&app,&story);
 select(&mut app,&["frame-text-1"]).await;
 let id=open_field(&mut app).await;
 for (pause,added) in [(0,"a"),(0,"ab"),(300,"abc"),(1_000,"abcd"),(3_000,"abcde"),(10_000,"abcdef"),(2_000,"abcdefに"),(100,"abcdefにほ"),(300,"abcdef日本")]{
  type_value(&mut app,&mut now,pause,&id,&story,&format!("{base}{added}")).await;
 }
 dispatch_as_host(&mut app,"textEditCommit",serde_json::json!({"id":id,"selection":[0,0]})).await;
 quiesce(&mut app).await;
 assert_eq!(app.0.snapshot().unwrap().stories.iter().find(|row|row.id==story).unwrap().content,format!("{base}abcdef日本"),"leaving the field keeps the text");
 let id=open_field(&mut app).await;
 type_value(&mut app,&mut now,3_000,&id,&story,&format!("{base}abcdef日本g")).await;
 dispatch_as_host(&mut app,"textEditCommit",serde_json::json!({"id":id,"selection":[0,0]})).await;
 quiesce(&mut app).await;
 reserved(&mut app,"undo",None).await;
 assert_eq!(story_content(&app,&story),format!("{base}abcdef日本"),"undo takes back the run typed after the blur");
 reserved(&mut app,"undo",None).await;
 assert_eq!(story_content(&app,&story),format!("{base}abcdef"),"undo takes back the composition run");
 let id=open_field(&mut app).await;
 type_value(&mut app,&mut now,3_000,&id,&story,&format!("{base} Ω Ж 日本 العربية \u{e000} A\u{20dd}")).await;
 for body in [LAYOUT_PLAY_BODY_BLUEPRINT,semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::LAYOUT_PLAY_BODY_PREVIEW]{
  assert!(scene(&mut app,body).await.layers_json.contains("frame-text-1.glyph."),"{body} paints text no font covers");
 }
 app.close_fixture();
}
