from pathlib import Path
import difflib
p=Path(__file__).parent;base=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements");bridge=base/"🌉️ProgramBridge/🎯️targets/🧊️wgpu";exchange=bridge/"🧳️wasm-program-exchange/🦀️.rs";entry=bridge/"🌉️program-bridge-entry/🦀️.rs";save=bridge/"🧳️wasm-program-exchange/💾️save/🦀️.rs";sink=bridge/"🧳️wasm-program-exchange/💾️save/📤️sink.rs";root=bridge/"🦀️.rs";patch=""
def change(path,anchor,replacement):
 global patch
 old=path.read_text();assert old.count(anchor)==1,(str(path),anchor);new=old.replace(anchor,replacement);patch+="".join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),fromfile="a/"+str(path),tofile="b/"+str(path)))
anchor='    pub async fn read_app_document_archive(client: &KernelClient, instance_id: u32) -> Result<protocol::DocumentArchivePack, ProgramFault> {';change(exchange,anchor,'    /// 🪢️ Reads one archive and its correlated roster from the same command exchange.\n    pub async fn read_app_document_archive_pair(client: &KernelClient, instance_id: u32) -> Result<semio_renderer_wgpu_kernel_pool::NativeArchivePair, ProgramFault> {\n        let seq = next_seq();\n        let outcome = exchange(client, instance_id, vec![AppCommand::ReadDocumentArchive { seq }]).await?;\n        semio_renderer_wgpu_kernel_pool::exact_native_archive_pair(outcome.frames, seq).map_err(ProgramFault::from)\n    }\n\n'+anchor)
anchor='    pub async fn read_app_document_archive(&self, instance_id: u32) -> Result<protocol::DocumentArchivePack, ProgramFault> {';change(entry,anchor,'    /// 🪢️ Preserves the archive and roster returned by one native command.\n    #[cfg(not(target_arch = "wasm32"))]\n    pub async fn read_app_document_archive_pair(&self, instance_id: u32) -> Result<NativeArchivePair, ProgramFault> {\n        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;\n        wasm_program_exchange::read_app_document_archive_pair(client, instance_id).await\n    }\n\n'+anchor)
anchor='pub use native_save::{NativeMediaDeclaration, NativeSaveOutcome};';change(root,anchor,'pub use native_save::{NativeDownloadSink, NativeMediaDeclaration, NativeSaveOutcome};\n#[cfg(not(target_arch = "wasm32"))]\npub use semio_renderer_wgpu_kernel_pool::NativeArchivePair;\n#[cfg(not(target_arch = "wasm32"))]\npub use semio_renderer_wgpu_kernel_pool::{decode_native_portable_archive_roster, native_portable_archive_extent, write_native_portable_archive};')
anchor='pub use driver::NativeSaveOutcome;';change(save,anchor,anchor+'\npub use sink::NativeDownloadSink;')
anchor='impl PreparedNativeDownload {';change(sink,anchor,'impl Write for NativeDownloadSink {\n    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> { self.write_page(bytes)?; Ok(bytes.len()) }\n    fn flush(&mut self) -> io::Result<()> { self.file.flush() }\n}\n\n'+anchor)
shell=base/"🐚️Shell/🎯️targets/🧊️wgpu/📥️staging"
save_shell=shell/"📂️doc-open/🎨️theme-file-import-and-accessibility/💾️save.rs"
action=shell/"🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs"
anchor="use super::*;";change(save_shell,anchor,anchor+'\n#[path = "📦️archive-save.rs"]\nmod archive_save;')
anchor='            #[cfg(not(target_arch = "wasm32"))]\n            if action.action == semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID {'
branch='''            #[cfg(not(target_arch = "wasm32"))]
            if action.action == semio_framework::EXPORT_ARTIFACT_DOCUMENT_ACTION_ID {
                let session=self.docs.action_session(&action,&self.plugins).cloned().ok_or("document-archive.document-owner")?;
                let program=self.plugins.plugins.iter().find(|entry|entry.plugin_id==session.plugin_id).cloned().ok_or("document-archive.program-unavailable")?;
                let owner=program.read_app_document_identity(session.instance_id).await.map_err(|error|error.to_string())?;
                let document=owner.parent_document_id.as_deref().ok_or("document-archive.requires-attached-document")?;
                self.history.ensure_local_folder_bindings();
                let mut bindings=self.history.local_folder_bindings.as_ref().into_iter().flat_map(|all|all.bindings.iter()).filter(|binding|binding.document_id==document);
                let binding=bindings.next();if bindings.next().is_some(){return Err("document-archive.ambiguous-folder".into())}
                let folder=if let Some(binding)=binding {
                    if binding.plugin_id!=program.plugin_id||binding.app_id!=session.app.id{return Err("document-archive.foreign-folder".into())}
                    Some(match &binding.folder {semio_os_config::opening_config::mutations::LocalFolderRef::Path{path}=>std::path::PathBuf::from(path)})
                }else{semio_renderer_wgpu_shell_doc_open::native_local_documents()};
                if !self.opening.start_document_archive_save(program,session.app.id.clone(),owner,folder){return Err("document-archive.transfer-busy".into())}
                return Ok(());
            }
'''
change(action,anchor,branch+anchor)
target=save_shell.parent/"📦️archive-save.rs";patch+="".join(difflib.unified_diff([],(p/"native-archive-save.rs").read_text().splitlines(True),fromfile="/dev/null",tofile="b/"+str(target)))
target=save_shell.parent/"🧵️archive-io.rs";patch+="".join(difflib.unified_diff([],(p/"native-archive-io.rs").read_text().splitlines(True),fromfile="/dev/null",tofile="b/"+str(target)))

(p/"native-archive-export.DRAFT.patch").write_text(patch)
