from pathlib import Path
from difflib import unified_diff
import runpy

ticket=Path(__file__).parent
data=runpy.run_path(str(ticket/'stage-native-media-owner.py'))
updates={path:(old,new) for path,old,new in data['updates']}
bridge=data['bridge'];shell=data['shell']
def edit(path,old,new):
    original,current=updates.get(path,(path.read_text(),path.read_text()))
    if current.count(old)!=1: raise ValueError(f'{path}: ambiguous {old[:100]}')
    updates[path]=(original,current.replace(old,new,1))

picker=shell/'📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/🎞️original-picker.rs'
edit(picker,'use semio_framework::kernel::Effect;', '''use semio_framework::kernel::Effect;
#[path = "native-blob-page.rs"] mod native_blob_page;
#[path = "native-blob-worker.rs"] mod native_blob_worker;''')
edit(picker,'&mut self, program: ProgramBridgeEntry, controller: String, request: NativeOriginalMediaRequest,\n    ) {', '&mut self, program: ProgramBridgeEntry, controller: String, request: NativeOriginalMediaRequest, folder: Option<std::path::PathBuf>,\n    ) {')
edit(picker,'        let (sender, effects) = tokio::sync::mpsc::channel(1);', '''        let (sender, effects) = tokio::sync::mpsc::channel(1);
        let store=folder.map(|path|Arc::new(semio_os_kernel::sync::FolderEventLogStorage::new(path)));
        let publication=Arc::new(std::sync::Mutex::new(None));
        let effect_cancel=worker_cancel.clone();
        let effect_program=program.clone();''')
old='''            program.deliver_original_media(&worker_request, source, move |owner, effects| {
                let sender = sender.clone();
                async move { if effects.is_empty() { return Ok(None); } let (reply,receiver)=tokio::sync::oneshot::channel();sender.send((owner,effects,reply)).await.map_err(|_|"original-media.effect-owner-closed".to_owned())?;receiver.await.map_err(|_|"original-media.effect-reply-closed".to_owned())? }
            }, || !worker_cancel.is_cancelled_now(), |completed, total| {'''
new='''            program.deliver_original_media(&worker_request, source, move |owner, effects| {
                let sender=sender.clone();let store=store.clone();let publication=publication.clone();let cancel=effect_cancel.clone();let program=effect_program.clone();
                async move {
                    let mut blob=None;let mut remaining=Vec::new();
                    for effect in effects { if matches!(&effect,Effect::BlobWrite{..}) { if blob.replace(effect).is_some(){return Err("original-media.multiple-blob-effects".to_owned())} } else { remaining.push(effect) } }
                    if !remaining.is_empty(){let(reply,receiver)=tokio::sync::oneshot::channel();sender.send((owner.clone(),remaining,reply)).await.map_err(|_|"original-media.effect-owner-closed".to_owned())?;if receiver.await.map_err(|_|"original-media.effect-reply-closed".to_owned())??.is_some(){return Err("original-media.foreign-effect-reply".to_owned())}}
                    let Some(effect)=blob else{return Ok(None)};
                    let owner=owner.ok_or("original-media.blob-owner-missing")?;let store=store.ok_or("original-media.folder-not-bound")?;
                    let identity=program.read_app_document_identity(owner.loan().instance_id).await.map_err(|error|error.to_string())?;
                    if identity.app_instance_id!=owner.loan().instance_id || identity.parent_document_id.as_deref()!=Some(owner.loan().document_id.as_str()){return Err("original-media.stale-document".to_owned())}
                    let instance=identity.app_instance_id;
                    let reply=native_blob_worker::handle(semio_renderer_wgpu_host_base::renderer_worker_pool(),store,publication,owner,effect,cancel.clone()).await?;
                    if cancel.is_cancelled_now() || program.read_app_document_identity(instance).await.map_err(|error|error.to_string())?!=identity{return Err("original-media.stale-document".to_owned())}
                    Ok(Some(reply))
                }
            }, || !worker_cancel.is_cancelled_now(), |completed, total| {'''
edit(picker,old,new)
actions=shell/'📥️staging/🪝️window-actions/⚙️settings-and-dock-persistence/🎞️original-picker.rs'
edit(actions,'                Some((program, request))','                Some((program, request, session.app.id.clone()))')
edit(actions,'        let Some((program, request)) = found else {','        let Some((program, request, app_id)) = found else {')
edit(actions,'        self.opening.queue_original_media(program, controller.to_owned(), request);', '''        self.history.ensure_local_folder_bindings();
        let binding=self.history.local_folder_bindings.as_ref().and_then(|all|all.bindings.iter().find(|binding|
            request.matches_document(request.instance_id(),Some(binding.document_id.as_str()))));
        let folder=if let Some(binding)=binding {
            if binding.plugin_id!=program.plugin_id || binding.app_id!=app_id { self.chrome.show_transient_notice("original-media.foreign-folder",semio_framework::Severity::Error,Some("import-failed"));return true; }
            Some(match &binding.folder { semio_os_config::opening_config::mutations::LocalFolderRef::Path{path}=>std::path::PathBuf::from(path) })
        }else{semio_renderer_wgpu_shell_doc_open::native_local_documents()};
        self.opening.queue_original_media(program, controller.to_owned(), request, folder);''')
manifest=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/📦️packages/🦀️rust/Cargo.toml')
edit(manifest,'[target.\'cfg(not(target_arch = "wasm32"))\'.dependencies]\n','[target.\'cfg(not(target_arch = "wasm32"))\'.dependencies]\nsemio-framework-hash = { workspace = true }\n')
base=picker.parent
page=(ticket/'native-scoped-page.rs').read_text().replace('use semio_os_store_sync_native::FolderEventLogStorage;','use semio_os_kernel::sync::FolderEventLogStorage;')
page=page.replace('#[derive(Clone, Copy, Debug, Eq, PartialEq)]\npub struct OriginalPageScope { pub actor: u64, pub activation: u64, pub instance: u32, pub operation: u64, pub generation: u64 }\n\n','')
worker=(ticket/'native-original-folder-handler.rs').read_text().replace('use semio_os_store_sync_native::FolderEventLogStorage;','use semio_os_kernel::sync::FolderEventLogStorage;').replace('use crate::scope::{NativePagePublication,submit_page_write};','use super::native_blob_page::{NativePagePublication,submit_page_write};')
for path,source in [(base/'native-blob-page.rs',page),(base/'native-blob-worker.rs',worker)]:
    if path.exists(): raise ValueError(f'{path} already exists')
    updates[path]=('',source)
(ticket/'native-media-folder.DRAFT.patch').write_text(''.join(''.join(unified_diff(old.splitlines(True),new.splitlines(True),fromfile='a/'+str(path),tofile='b/'+str(path))) for path,(old,new) in updates.items()))
