//! 📢️ An export run through the `exportDocument` command tells the person what it left out, in the view's language.
use super::*;
use semio_plugin::Effect;

/// 🧫️ The command cases both implementations share: a drawing with one hidden layer and one added text.
const CASES:&str=include_str!("../../../../../🚪️io/📉️losses/🧪️tests/🧫️fixtures/🔣️.json");

#[semio_framework_async_macros::async_test]
async fn an_export_says_what_it_left_out_once_in_the_views_language(){
 let fixture:serde_json::Value=serde_json::from_str(CASES).unwrap();
 let (mut app,english)=inline_selection_app().await;
 let hidden=first_layer_id(&app);
 let mut view=english.view_state.as_deref().unwrap().clone();
 view.locale=semio_ui_locale::Locale::De;
 let german=semio_plugin::ActionMeta{view_state:Some(view.into()),..english.clone()};
 settled(&mut app,DrawingCommand::PatchLayer(patch_layer::PatchLayer{layer_id:hidden,field:"visible".into(),value:"false".into()}),&english).await;
 settled(&mut app,DrawingCommand::AddLayer(add_layer::AddLayer{kind:"text".into()}),&english).await;
 for case in fixture["command"].as_array().unwrap(){
  let format=case["format"].as_str().unwrap();
  let clipboard=case["clipboard"].as_bool().unwrap();
  let meta=if case["locale"]=="de"{&german}else{&english};
  let payload=export_document::ExportDocument{format:format.into(),clipboard:clipboard.then_some(true),..Default::default()};
  let (result,receipt)=settled(&mut app,DrawingCommand::ExportDocument(payload),meta).await;
  assert!(result.mutations.is_empty(),"{format}: an export is not a document operation");
  assert_eq!(receipt.downloads.len(),usize::from(!clipboard),"{format}: one file, or none when copying");
  assert_eq!(receipt.effects.iter().filter(|effect|matches!(effect,Effect::ClipboardWrite{..})).count(),usize::from(clipboard),"{format}: one clipboard write when copying");
  let said:Vec<&str>=receipt.effects.iter().filter_map(|effect|match effect{Effect::Notify{message}=>Some(message.as_str()),_=>None}).collect();
  assert_eq!(said,case["message"].as_str().into_iter().collect::<Vec<_>>(),"{format} clipboard {clipboard}");
 }
 artifact_laws::close_registered_fixture_app(&mut app.0,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,app.1.cx()).expect("original caller paid app close");
}
