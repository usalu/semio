//! 🪢️ Holds an archive and its exact same-exchange roster together.
use protocol::{AppFrame,DocumentArchivePack};
pub const ARCHIVE_ROSTER_PORT:&str="semio.document-archive.blob-roster";
const MAX_ROSTER:usize=6+1024*38;
/// 🗃️ One archive with the paired, unmodified roster supplied by its guest.
#[derive(Debug)]
pub struct NativeArchivePair{pub archive:DocumentArchivePack,pub roster:Vec<u8>}
/// 🧾️ Requires exactly one correctly sequenced pair while allowing unrelated ephemeral frames.
pub fn exact_pair(frames:Vec<AppFrame>,seq:u64)->Result<NativeArchivePair,String>{
 let(mut archive,mut roster)=(None,None);
 for frame in frames{match frame{
  AppFrame::DocumentArchive{in_reply_to,archive:answer}=>{if in_reply_to!=seq||archive.is_some()||roster.is_some(){return Err("archive response has foreign or repeated ownership".into())}archive=Some(answer);},
  AppFrame::Media{in_reply_to,port,descriptor,data} if port==ARCHIVE_ROSTER_PORT=>{if in_reply_to!=seq||archive.is_none()||roster.is_some()||!descriptor.is_empty()||data.len()>MAX_ROSTER{return Err("archive roster has foreign or repeated ownership".into())}roster=Some(data);},
  AppFrame::Error{in_reply_to:Some(reply),..} if reply==seq=>return Err("archive export was refused".into()),
  _=>{}
 }}
 match(archive,roster){(Some(archive),Some(roster))=>Ok(NativeArchivePair{archive,roster}),_=>Err("archive response lacks its paired roster".into())}
}
