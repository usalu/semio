//! 🎯️ One-use process-entry selection for an authenticated Native document.
use std::cell::RefCell;

#[derive(Clone,Debug,serde::Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct NativeDocumentSelection {pub version:u8,pub origin:String,pub user_id:String,pub session_binding_sha256:String,pub space_id:String,pub document_id:String,pub plugin_id:String,pub app_id:String}
fn token(value:&str,maximum:usize,extra:&[u8])->bool{!value.is_empty()&&value.len()<=maximum&&value.as_bytes()[0].is_ascii_alphanumeric()&&value.bytes().all(|b|b.is_ascii_alphanumeric()||extra.contains(&b))}
impl NativeDocumentSelection {
 pub fn valid(&self)->bool{self.version==1&&self.origin.strip_prefix("http://127.0.0.1:").and_then(|v|v.parse::<u16>().ok()).is_some_and(|p|p>0)&&token(&self.user_id,256,b"._:/-")&&self.session_binding_sha256.len()==64&&self.session_binding_sha256.bytes().any(|b|b!=b'0')&&self.session_binding_sha256.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))&&token(&self.space_id,128,b"._-")&&token(&self.document_id,128,b"._-")&&token(&self.plugin_id,64,b"-")&&self.plugin_id.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'-')&&token(&self.app_id,128,b"._:-@/*#")}
}
enum SelectionSlot{Empty,Pending(NativeDocumentSelection),Consumed}
thread_local!{static SELECTION:RefCell<SelectionSlot>=const{RefCell::new(SelectionSlot::Empty)};}
/// 📥️ Installs the one exact request before the Native shell starts.
pub fn install_native_document_selection_json(json:&str)->Result<(),&'static str>{if json.len()>2048{return Err("Native document selection exceeds bound")}let selection:NativeDocumentSelection=serde_json::from_str(json).map_err(|_|"Invalid Native document selection")?;if !selection.valid(){return Err("Invalid Native document selection")}SELECTION.with(|slot|{let mut slot=slot.borrow_mut();if !matches!(*slot,SelectionSlot::Empty){return Err("Native document selection already installed")}*slot=SelectionSlot::Pending(selection);Ok(())})}
/// 🔐️ Consumes the selection once under the verified session and exact mounted actor.
pub fn take_verified_native_document_selection(origin:&str,user_id:&str,session_binding_sha256:&str,actor:&str,shell_session_id:&str,plugin_id:&str,app_id:&str)->Result<Option<NativeDocumentSelection>,&'static str>{SELECTION.with(|slot|{let mut held=slot.borrow_mut();let selection=match std::mem::replace(&mut *held,SelectionSlot::Consumed){SelectionSlot::Pending(selection)=>selection,other=>{*held=other;return Ok(None)}};if selection.origin!=origin||selection.user_id!=user_id||selection.session_binding_sha256!=session_binding_sha256||selection.plugin_id!=plugin_id||selection.app_id!=app_id||actor!=format!("user:{}#{}",user_id,shell_session_id){return Err("Native document selection identity mismatch")}Ok(Some(selection))})}

#[cfg(test)]mod tests{use super::*;
 #[test]fn neutral_selection_is_bound_and_consumed(){let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let value=&law["selection"];let json=serde_json::to_string(value).unwrap();for row in law["cases"].as_array().unwrap(){SELECTION.with(|slot|*slot.borrow_mut()=SelectionSlot::Empty);install_native_document_selection_json(&json).unwrap();assert!(install_native_document_selection_json(&json).is_err());let mut actual=value.clone();if let(Some(field),Some(value))=(row["field"].as_str(),row.get("value")){actual[field]=value.clone();}let read=|name:&str|actual[name].as_str().unwrap();let actor=row.get("actor").and_then(|v|v.as_str()).map(str::to_string).unwrap_or_else(||format!("user:{}#shell",read("userId")));let result=take_verified_native_document_selection(read("origin"),read("userId"),read("sessionBindingSha256"),&actor,"shell",read("pluginId"),read("appId"));assert_eq!(result.is_ok(),row["accepted"].as_bool().unwrap());assert_eq!(take_verified_native_document_selection("","","","","","","").unwrap(),None);assert!(install_native_document_selection_json(&json).is_err());}}
}
