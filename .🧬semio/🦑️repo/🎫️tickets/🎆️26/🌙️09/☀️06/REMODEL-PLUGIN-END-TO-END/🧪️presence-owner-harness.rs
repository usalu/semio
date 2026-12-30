extern crate self as semio_framework_replication_command_ingress;
extern crate self as semio_framework_replication_error;
extern crate self as semio_framework_value;
extern crate derive_stub;
pub use derive_stub::RetireOwned;
pub const COMMAND_PAGE_MAXIMUM_BYTES:usize=4096;
#[derive(Debug)] pub struct FixedCommandPage(Vec<u8>);
impl FixedCommandPage { pub fn len(&self)->usize{self.0.len()} pub fn is_empty(&self)->bool{self.0.is_empty()} }
#[derive(Debug)] pub enum ProtocolError {Malformed{what:&'static str,offset:u64,detail:String}}
#[derive(Default)] pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub released_bytes:usize}
pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_depth:usize,pub maximum_copy_bytes:usize,pub maximum_release_bytes:usize}
pub enum RetainedCloneStep{Complete(RetainedCloneProgress),Progress(RetainedCloneProgress)}
#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/👥️presence-roster/🦀️.rs"] mod presence;
fn main(){
 let mut roster=presence::PresenceRosterWire::empty();for i in 0..64{roster.try_push(vec![i as u8]).unwrap();}let rejected=vec![0xa5;4096];let ptr=rejected.as_ptr();let error=roster.try_push(rejected).unwrap_err();assert_eq!(error.entry.as_ptr(),ptr);
 let mut cursor=presence::PresenceCommandCursor::admit_page(77,Some(4),2,FixedCommandPage(vec![1;17])).unwrap();assert_eq!(cursor.take_next().unwrap().unwrap().len(),17);cursor.push_page(1,FixedCommandPage(vec![2;4096])).unwrap();let refused=cursor.close_step(RetainedCloneGrant{maximum_items:1,maximum_depth:1,maximum_copy_bytes:usize::MAX,maximum_release_bytes:4095});assert!(matches!(refused,RetainedCloneStep::Progress(_)));let closed=cursor.close_step(RetainedCloneGrant{maximum_items:1,maximum_depth:1,maximum_copy_bytes:usize::MAX,maximum_release_bytes:4096});let RetainedCloneStep::Complete(progress)=closed else {panic!("close denied")};assert!(cursor.terminal_is_empty());
 println!("{{\"capacity\":{},\"rejectedLength\":{},\"sequence\":{},\"firstLength\":17,\"secondLength\":4096,\"releasedBytes\":{}}}",roster.len(),error.entry.len(),cursor.seq(),progress.released_bytes);
}
