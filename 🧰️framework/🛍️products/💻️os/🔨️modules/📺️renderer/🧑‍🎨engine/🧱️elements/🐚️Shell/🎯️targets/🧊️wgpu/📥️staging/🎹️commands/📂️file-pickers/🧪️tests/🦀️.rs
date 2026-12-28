//! 📎️ Input picker ownership across asynchronous file selection.
use super::*;

#[test]
fn picked_file_retains_exact_owner_and_window() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let text=|key:&str|fixture[key].as_str().unwrap();
 let pick=ActionDescriptor{controller_id:"framework".into(),action:"pickInputFile".into(),args:Some(DslValue::Object(vec![("controllerId".into(),DslValue::String(text("controller").into())),("action".into(),DslValue::String(text("action").into())),("windowId".into(),DslValue::String(text("window").into()))]))};
 let target=input_file_target(&pick).unwrap();
 assert_eq!(target.controller_id,text("controller"));assert_eq!(target.action,text("action"));assert_eq!(target.args.as_ref().unwrap().get("windowId").and_then(DslValue::as_str),Some(text("window")));
 let owner=(fixture["owner"][0].as_str().unwrap().to_string(),fixture["owner"][1].as_u64().unwrap() as u32);
 let answer=FileOpenAnswer{opened:vec![OpenedFile{name:text("name").into(),contents:format!("data:{};base64,{}",text("mediaType"),text("payload"))}],refusal:None};
 let result=input_file_import(&pick,answer,owner.clone()).unwrap();assert_eq!(result.owner,owner);assert_eq!(result.opened[0].contents,text("payload"));
 assert_eq!(result.args.as_ref().unwrap().get("size").and_then(DslValue::as_u64),fixture["size"].as_u64());
}

#[test]
fn picker_target_preserves_metadata_and_rejects_empty_address() {
 let make=|controller:&str,action:&str,scope:Option<&str>| {
  let mut args=vec![("controllerId".into(),DslValue::String(controller.into())),("action".into(),DslValue::String(action.into())),("args".into(),DslValue::Object(vec![("windowId".into(),DslValue::String("nested".into())),("metadata".into(),DslValue::String("kept".into()))]))];
  if let Some(window)=scope {args.push(("windowId".into(),DslValue::String(window.into())));}
  ActionDescriptor{controller_id:"framework".into(),action:"pickInputFile".into(),args:Some(DslValue::Object(args))}
 };
 assert!(input_file_target(&make("","changed",None)).is_none());
 assert!(input_file_target(&make("app","",None)).is_none());
 for (scope,expected) in [(None,"nested"),(Some("outer"),"outer")] {
  let target=input_file_target(&make("app","changed",scope)).unwrap();
  let args=target.args.as_ref().unwrap();
  assert_eq!(args.get("windowId").and_then(DslValue::as_str),Some(expected));
  assert_eq!(args.get("metadata").and_then(DslValue::as_str),Some("kept"));
 }
}
