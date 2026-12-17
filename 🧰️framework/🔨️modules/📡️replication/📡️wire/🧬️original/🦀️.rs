//! 📦️ Bounded JSON document-original socket messages.
use semio_framework_pack_json::{self as json, Value, Object, JsonMemberPolicy};

pub const MAX_SAFE: u64 = 9_007_199_254_740_991;
pub const PAGE_BYTES: usize = 16_384;
const TEXT_BYTES: usize = 128 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frontier { pub document_id: String, pub head_edit_ordinal: u64, pub head_edit_id: String, pub last_commit_seq: u64, pub chain_hash: [u8; 32] }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Client { Open { request_id: u64, link_id: String, frontier: Frontier }, Read { request_id: u64, offset: u64, length: u32 }, Cancel { request_id: u64 } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorCode { InvalidRequest, StaleFrontier, Unavailable, Corrupt, Canceled }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Server { Opened { request_id: u64, length: u64, hash: [u8; 32] }, Page { request_id: u64, offset: u64, bytes: Vec<u8> }, Closed { request_id: u64 }, Missing { request_id: u64, link_known: bool }, Progress { request_id: u64, verified_bytes: u64, total_bytes: u64 }, Error { request_id: u64, code: ErrorCode } }

fn object<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a Object> { let o=v.as_object()?; (o.len()==keys.len() && keys.iter().all(|k|o.contains_key(k))).then_some(o) }
fn uint(o:&Object,k:&str)->Option<u64>{o.get(k)?.as_u64().filter(|v|*v<=MAX_SAFE)}
fn string(o:&Object,k:&str)->Option<String>{Some(o.get(k)?.as_str()?.to_owned())}
fn bytes(v:&Value,min:usize,max:usize)->Option<Vec<u8>> { let a=v.as_array()?; if !(min..=max).contains(&a.len()){return None} a.iter().map(|x|u8::try_from(x.as_u64()?).ok()).collect() }
fn root(text:&str)->Option<Value>{if text.len()>TEXT_BYTES{return None} json::parse(text,JsonMemberPolicy::Reject).ok()}
fn variant(v:&Value)->Option<(&str,&Value)>{let o=v.as_object()?;if o.len()!=1{return None} o.member_at(0)}
/// 📥️ Decodes a closed client message and validates all field bounds.
pub fn decode_client(text:&str)->Option<Client>{let v=root(text)?;let (tag,v)=variant(&v)?;Some(match tag {
"OriginalOpen"=>{let o=object(v,&["request_id","link_id","frontier"])?;let link_id=string(o,"link_id")?;if link_id.is_empty()||link_id.len()>256{return None} let f=object(o.get("frontier")?,&["document_id","head_edit_ordinal","head_edit_id","last_commit_seq","chain_hash"])?;Client::Open{request_id:uint(o,"request_id")?,link_id,frontier:Frontier{document_id:string(f,"document_id")?,head_edit_ordinal:uint(f,"head_edit_ordinal")?,head_edit_id:string(f,"head_edit_id")?,last_commit_seq:uint(f,"last_commit_seq")?,chain_hash:bytes(f.get("chain_hash")?,32,32)?.try_into().ok()?}}},
"OriginalRead"=>{let o=object(v,&["request_id","offset","length"])?;let length=uint(o,"length")?;if length==0||length>PAGE_BYTES as u64{return None} Client::Read{request_id:uint(o,"request_id")?,offset:uint(o,"offset")?,length:length as u32}},
"OriginalCancel"=>{let o=object(v,&["request_id"])?;Client::Cancel{request_id:uint(o,"request_id")?}},_=>return None})}
/// 📥️ Decodes a closed server message and validates all field bounds.
pub fn decode_server(text:&str)->Option<Server>{let v=root(text)?;let (tag,v)=variant(&v)?;Some(match tag {
"OriginalOpened"=>{let o=object(v,&["request_id","length","hash"])?;Server::Opened{request_id:uint(o,"request_id")?,length:uint(o,"length")?,hash:bytes(o.get("hash")?,32,32)?.try_into().ok()?}},
"OriginalPage"=>{let o=object(v,&["request_id","offset","bytes"])?;Server::Page{request_id:uint(o,"request_id")?,offset:uint(o,"offset")?,bytes:bytes(o.get("bytes")?,1,PAGE_BYTES)?}},
"OriginalClosed"=>{let o=object(v,&["request_id"])?;Server::Closed{request_id:uint(o,"request_id")?}},
"OriginalMissing"=>{let o=object(v,&["request_id","link_known"])?;Server::Missing{request_id:uint(o,"request_id")?,link_known:o.get("link_known")?.as_bool()?}},
"OriginalProgress"=>{let o=object(v,&["request_id","verified_bytes","total_bytes"])?;let verified_bytes=uint(o,"verified_bytes")?;let total_bytes=uint(o,"total_bytes")?;if verified_bytes>total_bytes{return None} Server::Progress{request_id:uint(o,"request_id")?,verified_bytes,total_bytes}},
"OriginalError"=>{let o=object(v,&["request_id","code"])?;let code=match o.get("code")?.as_str()?{"InvalidRequest"=>ErrorCode::InvalidRequest,"StaleFrontier"=>ErrorCode::StaleFrontier,"Unavailable"=>ErrorCode::Unavailable,"Corrupt"=>ErrorCode::Corrupt,"Canceled"=>ErrorCode::Canceled,_=>return None};Server::Error{request_id:uint(o,"request_id")?,code}},_=>return None})}
/// 📤️ Encodes a valid client message, refusing out-of-range values.
pub fn encode_client(message:&Client)->Option<String>{let v=match message{
Client::Open{request_id,link_id,frontier:f}=>json::json!({"OriginalOpen":{"request_id":request_id,"link_id":link_id,"frontier":{"document_id":f.document_id,"head_edit_ordinal":f.head_edit_ordinal,"head_edit_id":f.head_edit_id,"last_commit_seq":f.last_commit_seq,"chain_hash":f.chain_hash.to_vec()}}}),
Client::Read{request_id,offset,length}=>json::json!({"OriginalRead":{"request_id":request_id,"offset":offset,"length":length}}),Client::Cancel{request_id}=>json::json!({"OriginalCancel":{"request_id":request_id}})};let text=json::to_string(&v);(decode_client(&text).as_ref()==Some(message)).then_some(text)}
/// 📤️ Encodes a valid server message, refusing out-of-range values.
pub fn encode_server(message:&Server)->Option<String>{let v=match message{
Server::Opened{request_id,length,hash}=>json::json!({"OriginalOpened":{"request_id":request_id,"length":length,"hash":hash.to_vec()}}),Server::Page{request_id,offset,bytes}=>json::json!({"OriginalPage":{"request_id":request_id,"offset":offset,"bytes":bytes}}),Server::Closed{request_id}=>json::json!({"OriginalClosed":{"request_id":request_id}}),Server::Missing{request_id,link_known}=>json::json!({"OriginalMissing":{"request_id":request_id,"link_known":link_known}}),Server::Progress{request_id,verified_bytes,total_bytes}=>json::json!({"OriginalProgress":{"request_id":request_id,"verified_bytes":verified_bytes,"total_bytes":total_bytes}}),Server::Error{request_id,code}=>{let code=match code{ErrorCode::InvalidRequest=>"InvalidRequest",ErrorCode::StaleFrontier=>"StaleFrontier",ErrorCode::Unavailable=>"Unavailable",ErrorCode::Corrupt=>"Corrupt",ErrorCode::Canceled=>"Canceled"};json::json!({"OriginalError":{"request_id":request_id,"code":code}})}};let text=json::to_string(&v);(decode_server(&text).as_ref()==Some(message)).then_some(text)}
#[cfg(test)]
mod tests {use super::*;
#[test] fn fixture_roundtrip(){let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/📦️original-wire/🔣️.json")).unwrap();for case in fixture["client"].as_array().unwrap(){let text=case["frame"].to_string();let message=decode_client(&text).unwrap();assert_eq!(decode_client(&encode_client(&message).unwrap()),Some(message));}for case in fixture["server"].as_array().unwrap(){let text=case["frame"].to_string();let message=decode_server(&text).unwrap();assert_eq!(decode_server(&encode_server(&message).unwrap()),Some(message));}}
#[test] fn rejects_invalid(){assert!(decode_client(r#"{"OriginalRead":{"request_id":9007199254740992,"offset":0,"length":1}}"#).is_none());assert!(decode_client(r#"{"OriginalRead":{"request_id":1,"offset":0,"length":0}}"#).is_none());assert!(decode_server(r#"{"OriginalProgress":{"request_id":1,"verified_bytes":2,"total_bytes":1}}"#).is_none());assert!(decode_client(r#"{"OriginalCancel":{"request_id":1,"request_id":2}}"#).is_none());}}

pub const UPLOAD_BYTES: u64 = 1_048_576;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UploadClient { Open { request_id:u64, frontier:Frontier, length:u64, media_type:String }, Page { request_id:u64, offset:u64, bytes:Vec<u8> }, Commit { request_id:u64 }, Cancel { request_id:u64 } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UploadServer { Opened {request_id:u64}, Accepted {request_id:u64,next_offset:u64}, Committed {request_id:u64,length:u64,hash:[u8;32]}, Closed {request_id:u64}, Error {request_id:u64,code:ErrorCode} }
fn frontier(v:&Value)->Option<Frontier>{let f=object(v,&["document_id","head_edit_ordinal","head_edit_id","last_commit_seq","chain_hash"])?;Some(Frontier{document_id:string(f,"document_id")?,head_edit_ordinal:uint(f,"head_edit_ordinal")?,head_edit_id:string(f,"head_edit_id")?,last_commit_seq:uint(f,"last_commit_seq")?,chain_hash:bytes(f.get("chain_hash")?,32,32)?.try_into().ok()?})}
fn media(s:&str)->bool {fn token(s:&str)->bool{!s.is_empty()&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b"!#$&^_.+-".contains(&b))} s.len()<=127&&s.split_once('/').is_some_and(|(a,b)|token(a)&&token(b))}
fn error_code(s:&str)->Option<ErrorCode>{Some(match s{"InvalidRequest"=>ErrorCode::InvalidRequest,"StaleFrontier"=>ErrorCode::StaleFrontier,"Unavailable"=>ErrorCode::Unavailable,"Corrupt"=>ErrorCode::Corrupt,"Canceled"=>ErrorCode::Canceled,_=>return None})}
fn code_name(c:&ErrorCode)->&'static str {match c{ErrorCode::InvalidRequest=>"InvalidRequest",ErrorCode::StaleFrontier=>"StaleFrontier",ErrorCode::Unavailable=>"Unavailable",ErrorCode::Corrupt=>"Corrupt",ErrorCode::Canceled=>"Canceled"}}
/// 📥️ Decodes bounded upload controls for an authenticated document socket.
pub fn decode_upload_client(text:&str)->Option<UploadClient>{let v=root(text)?;let (tag,v)=variant(&v)?;Some(match tag{
"OriginalUploadOpen"=>{let o=object(v,&["request_id","frontier","length","media_type"])?;let length=uint(o,"length")?;let media_type=string(o,"media_type")?;if !(1..=UPLOAD_BYTES).contains(&length)||!media(&media_type){return None}UploadClient::Open{request_id:uint(o,"request_id")?,frontier:frontier(o.get("frontier")?)?,length,media_type}},
"OriginalUploadPage"=>{let o=object(v,&["request_id","offset","bytes"])?;UploadClient::Page{request_id:uint(o,"request_id")?,offset:uint(o,"offset")?,bytes:bytes(o.get("bytes")?,1,PAGE_BYTES)?}},
"OriginalUploadCommit"=>{let o=object(v,&["request_id"])?;UploadClient::Commit{request_id:uint(o,"request_id")?}},"OriginalUploadCancel"=>{let o=object(v,&["request_id"])?;UploadClient::Cancel{request_id:uint(o,"request_id")?}},_=>return None})}
/// 📥️ Decodes a bounded upload response.
pub fn decode_upload_server(text:&str)->Option<UploadServer>{let v=root(text)?;let (tag,v)=variant(&v)?;Some(match tag{
"OriginalUploadOpened"=>{let o=object(v,&["request_id"])?;UploadServer::Opened{request_id:uint(o,"request_id")?}},"OriginalUploadClosed"=>{let o=object(v,&["request_id"])?;UploadServer::Closed{request_id:uint(o,"request_id")?}},"OriginalUploadAccepted"=>{let o=object(v,&["request_id","next_offset"])?;UploadServer::Accepted{request_id:uint(o,"request_id")?,next_offset:uint(o,"next_offset")?}},"OriginalUploadCommitted"=>{let o=object(v,&["request_id","length","hash"])?;let length=uint(o,"length")?;if !(1..=UPLOAD_BYTES).contains(&length){return None}UploadServer::Committed{request_id:uint(o,"request_id")?,length,hash:bytes(o.get("hash")?,32,32)?.try_into().ok()?}},"OriginalUploadError"=>{let o=object(v,&["request_id","code"])?;UploadServer::Error{request_id:uint(o,"request_id")?,code:error_code(o.get("code")?.as_str()?)?}},_=>return None})}
/// 📤️ Encodes a validated upload control.
pub fn encode_upload_client(m:&UploadClient)->Option<String>{let v=match m{UploadClient::Open{request_id,frontier:f,length,media_type}=>json::json!({"OriginalUploadOpen":{"request_id":request_id,"frontier":{"document_id":f.document_id,"head_edit_ordinal":f.head_edit_ordinal,"head_edit_id":f.head_edit_id,"last_commit_seq":f.last_commit_seq,"chain_hash":f.chain_hash.to_vec()},"length":length,"media_type":media_type}}),UploadClient::Page{request_id,offset,bytes}=>json::json!({"OriginalUploadPage":{"request_id":request_id,"offset":offset,"bytes":bytes}}),UploadClient::Commit{request_id}=>json::json!({"OriginalUploadCommit":{"request_id":request_id}}),UploadClient::Cancel{request_id}=>json::json!({"OriginalUploadCancel":{"request_id":request_id}})};let s=json::to_string(&v);(decode_upload_client(&s).as_ref()==Some(m)).then_some(s)}
/// 📤️ Encodes a validated upload response.
pub fn encode_upload_server(m:&UploadServer)->Option<String>{let v=match m{UploadServer::Opened{request_id}=>json::json!({"OriginalUploadOpened":{"request_id":request_id}}),UploadServer::Closed{request_id}=>json::json!({"OriginalUploadClosed":{"request_id":request_id}}),UploadServer::Accepted{request_id,next_offset}=>json::json!({"OriginalUploadAccepted":{"request_id":request_id,"next_offset":next_offset}}),UploadServer::Committed{request_id,length,hash}=>json::json!({"OriginalUploadCommitted":{"request_id":request_id,"length":length,"hash":hash.to_vec()}}),UploadServer::Error{request_id,code}=>json::json!({"OriginalUploadError":{"request_id":request_id,"code":code_name(code)}})};let s=json::to_string(&v);(decode_upload_server(&s).as_ref()==Some(m)).then_some(s)}
#[cfg(test)]
mod upload_tests{use super::*;#[test]fn fixture(){let f:serde_json::Value=serde_json::from_str(include_str!("📥️upload.json")).unwrap();for r in f["client"].as_array().unwrap(){let m=decode_upload_client(&r["frame"].to_string()).unwrap();assert_eq!(decode_upload_client(&encode_upload_client(&m).unwrap()),Some(m));}for r in f["server"].as_array().unwrap(){let m=decode_upload_server(&r["frame"].to_string()).unwrap();assert_eq!(decode_upload_server(&encode_upload_server(&m).unwrap()),Some(m));}assert!(decode_upload_client(r#"{"OriginalUploadOpen":{"request_id":1,"frontier":{},"length":0,"media_type":"text/plain"}}"#).is_none());}}
