//! 📤️ Saves one captured document archive and its exact folder closure atomically.
use super::*;
use semio_renderer_wgpu_program_bridge::{NativeDownloadSink,decode_native_portable_archive_roster,native_portable_archive_extent,write_native_portable_archive};
use std::path::PathBuf;

#[path = "🧵️archive-io.rs"]
mod archive_io;
use archive_io::archive_io;

impl OpeningState {
 /// 📤️ Starts Export Document under the captured app, document, revision and folder.
 pub fn start_document_archive_save(&mut self,program:ProgramBridgeEntry,app:String,owner:protocol::AppDocumentIdentity,folder:Option<PathBuf>)->bool {
  if self.native_media_save.is_some(){return false}
  let id=self.import_transfer_next;self.import_transfer_next=id.wrapping_add(1).max(1);
  let file="document.semio-archive".to_owned();let instance=owner.app_instance_id;
  let (plugin_id,package,component)=(program.plugin_id.clone(),program.package_id.clone(),program.component_sha256.clone());
  let cancel=CancelToken::root_now();let progress=Arc::new(AtomicU64::new(0));let worker_cancel=cancel.clone();let worker_progress=Arc::clone(&progress);let filename=file.clone();
  let answer=ShellDetached::spawn(async move {
   let current=||!worker_cancel.is_cancelled_now();
   if !current(){return Ok(NativeSaveOutcome::Cancelled)}
   if program.read_app_document_identity(instance).await.map_err(|e|e.to_string())?!=owner||!current(){return Ok(NativeSaveOutcome::Cancelled)}
   let request=ui_host::NativeFileDialogRequest::save(&filename,["semio-archive"]);
   let Some(path)=ui_host::select_native_paths(request).await.into_iter().next() else{return Ok(NativeSaveOutcome::Cancelled)};
   if !current()||program.read_app_document_identity(instance).await.map_err(|e|e.to_string())?!=owner||!current(){return Ok(NativeSaveOutcome::Cancelled)}
   let pair=program.read_app_document_archive_pair(instance).await.map_err(|e|e.to_string())?;
   if !current()||program.read_app_document_identity(instance).await.map_err(|e|e.to_string())?!=owner||!current(){return Ok(NativeSaveOutcome::Cancelled)}
   let canonical=protocol::encode_document_archive_bytes(&pair.archive).map_err(|e|e.to_string())?;
   let roots=if pair.roster.is_empty(){Vec::new()}else{decode_native_portable_archive_roster(&pair.roster).map_err(|e|e.to_string())?};
   let extent=if roots.is_empty(){canonical.len() as u64}else{native_portable_archive_extent(canonical.len(),&roots).map_err(|e|e.to_string())?};
   let io_cancel=worker_cancel.clone();let io_progress=Arc::clone(&worker_progress);
   let ready=archive_io(&worker_cancel,move || -> Result<_,String>{
    let current=||!io_cancel.is_cancelled_now();if !current(){return Ok(None)}
    let mut sink=NativeDownloadSink::create(&path,extent).map_err(|e|e.to_string())?;
    if roots.is_empty(){let mut written=0;for page in canonical.chunks(65_536){if !current(){return Ok(None)}sink.write_page(page).map_err(|e|e.to_string())?;written+=page.len()as u64;io_progress.store(written,Ordering::Release);}}
    else{let folder=folder.ok_or("document-archive.folder-unavailable")?;let storage=store_sync::sync::FolderEventLogStorage::new(folder);let result=write_native_portable_archive(&canonical,&roots,&storage,&mut sink,&||!current(),&mut |done,_|io_progress.store(done,Ordering::Release));if let Err(error)=result{if error.kind()==std::io::ErrorKind::Interrupted||!current(){return Ok(None)}return Err(error.to_string())}}
    if !current(){return Ok(None)}
    Ok(Some(sink.prepare().map_err(|e|e.to_string())?))
   }).await;
   let ready=match ready {Ok(value)=>value?,Err(_) if !current()=>return Ok(NativeSaveOutcome::Cancelled),Err(error)=>return Err(error)};
   let Some(ready)=ready else{return Ok(NativeSaveOutcome::Cancelled)};
   if !current()||program.read_app_document_identity(instance).await.map_err(|e|e.to_string())?!=owner||!current(){return Ok(NativeSaveOutcome::Cancelled)}
   ready.commit().map_err(|e|e.to_string())?;Ok(NativeSaveOutcome::Delivered)
  });
  self.native_media_save=Some(NativeMediaSaveTask{id,file,plugin_id,app,instance,package,component,natural_save:false,cancel,progress,observed:0,answer});true
 }
}
