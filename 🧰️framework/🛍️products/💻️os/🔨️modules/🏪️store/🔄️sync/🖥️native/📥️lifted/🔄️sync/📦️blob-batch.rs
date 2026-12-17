//! 📚️ One locked bounded append session for authenticated native blob pages.
use super::{FolderEventLogStorage,FOLDER_EVENT_MAGIC,BLOB_PUT_EVENT,extend_folder_checksum};
use std::io::{self,ErrorKind,Seek,SeekFrom,Write};
use std::fs::{File,OpenOptions};
const MEDIA:&[u8]=b"application/vnd.semio.blob-page";
/// 🔒️ Owns one checked tail and writer lock until all page records are synced.
pub struct NativeFolderBlobBatch<'a>{_guard:std::sync::MutexGuard<'a,()>,file:File,folder:&'a std::path::Path,created_dir:bool,created_file:bool,tail:u64}
impl FolderEventLogStorage{
 /// 🎟️ Finds and repairs the folder tail once before a bounded batch.
 pub fn begin_blob_batch(&self,cancelled:&impl Fn()->bool)->io::Result<NativeFolderBlobBatch<'_>>{
  if cancelled(){return Err(io::Error::new(ErrorKind::Interrupted,"blob batch cancelled"))}self.refuse_repository_root().map_err(|error|io::Error::other(error.to_string()))?;let guard=self.writer.try_lock().map_err(|_|io::Error::new(ErrorKind::WouldBlock,"folder event writer busy"))?;
  let directory=self.folder.join(".semio");let created_dir=!directory.exists();std::fs::create_dir_all(&directory)?;let path=self.event_path();let created_file=!path.exists();let mut file=OpenOptions::new().create(true).read(true).write(true).open(path)?;file.try_lock().map_err(|error|io::Error::new(ErrorKind::WouldBlock,error))?;
  let(tail,torn)=Self::scan_tail_with_cancel(&mut file,cancelled)?;if cancelled(){return Err(io::Error::new(ErrorKind::Interrupted,"blob batch cancelled"))}if torn!=0{file.set_len(tail)?}file.seek(SeekFrom::Start(tail))?;Ok(NativeFolderBlobBatch{_guard:guard,file,folder:&self.folder,created_dir,created_file,tail})
 }
}
impl NativeFolderBlobBatch<'_>{
 /// 📄️ Writes one authenticated page; any failed or cancelled record is truncated to the prior frontier.
 pub fn append_page(&mut self,hash:&str,page:&[u8],timestamp:u64,cancelled:&impl Fn()->bool)->io::Result<()>{
  if cancelled(){return Err(io::Error::new(ErrorKind::Interrupted,"blob batch cancelled"))}if page.len()>65536||hash.len()!=64||semio_framework_hash::hash_bytes(page)!=hash{return Err(io::Error::new(ErrorKind::InvalidInput,"blob page does not match its content address"))}
  let kind=[BLOB_PUT_EVENT];let time=timestamp.to_le_bytes();let key_len=64u32.to_le_bytes();let media_len=(MEDIA.len()as u32).to_le_bytes();let data_len=(page.len()as u64).to_le_bytes();let empty=0u64.to_le_bytes();let parts:[&[u8];8]=[&kind,&time,&key_len,hash.as_bytes(),&media_len,MEDIA,&data_len,page];
  let length=parts.iter().map(|p|p.len()as u64).sum::<u64>()+empty.len()as u64;let mut checksum=0xcbf29ce484222325;for part in parts{checksum=extend_folder_checksum(checksum,part)}checksum=extend_folder_checksum(checksum,&empty);let mut header=[0u8;24];header[..8].copy_from_slice(FOLDER_EVENT_MAGIC);header[8..16].copy_from_slice(&length.to_le_bytes());header[16..].copy_from_slice(&checksum.to_le_bytes());let origin=self.tail;
  let result=(||{self.file.write_all(&header)?;for part in parts{for chunk in part.chunks(4096){if cancelled(){return Err(io::Error::new(ErrorKind::Interrupted,"blob batch cancelled"))}self.file.write_all(chunk)?}}self.file.write_all(&empty)?;Ok::<(),io::Error>(())})();
  if let Err(error)=result{self.file.set_len(origin)?;self.file.seek(SeekFrom::Start(origin))?;return Err(error)}self.tail=origin.checked_add(24+length).ok_or_else(||io::Error::new(ErrorKind::InvalidData,"blob event extent overflow"))?;Ok(())
 }
 /// 💾️ Syncs page records and the newly created folder before the reference can be published.
 pub fn finish(self,cancelled:&impl Fn()->bool)->io::Result<()>{if cancelled(){return Err(io::Error::new(ErrorKind::Interrupted,"blob batch cancelled"))}self.file.sync_data()?;if self.created_file||self.created_dir{FolderEventLogStorage::sync_directory(&self.folder.join(".semio")).map_err(|error|io::Error::other(error.to_string()))?}if self.created_dir{FolderEventLogStorage::sync_directory(self.folder).map_err(|error|io::Error::other(error.to_string()))?}self.file.unlock()?;Ok(())}
}
