from pathlib import Path
import difflib,re
root=Path.cwd().resolve();ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-authority-owner.DRAFT.patch","cold-authority-registry.DRAFT.patch","cold-archive-active.DRAFT.patch","cold-archive-hook.DRAFT.patch","cold-fault-carrier.DRAFT.patch","cold-turn-owned.DRAFT.patch"):
 scope["changed_files"]((ticket/name).read_text())
base=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
paths=[base/"🌐host/🦀️.rs",base/"🌐host/🔐️registry-seal.rs",base/"📜️declaration/🧩️app/🦀️.rs",base/"🗃️document/🗄️document-archive-load/🦀️.rs",base/"🧵️instance/🪢️members/📥️staging/🗃️document-load/🦀️.rs"]
original={p:scope["staged"].get(p,p.read_text() if p.exists() else "") for p in paths}; modified=dict(original)
def edit(p,a,b):
 assert modified[p].count(a)==1,(str(p),a[:100],modified[p].count(a))
 modified[p]=modified[p].replace(a,b)
host,seal,decl,active,members=paths
edit(host,'#[path = "📮️requests/🦀️.rs"]\npub mod requests;','#[path = "📮️requests/🦀️.rs"]\npub mod requests;\n#[path = "🔐️registry-seal.rs"]\npub mod registry_seal;')
modified[seal]=(ticket/"cold-registry-funded.rs").read_text()
modified[seal]=modified[seal].replace("pub(crate) struct ","pub struct ").replace("pub(crate) const fn ","pub const fn ").replace("pub(crate) fn ","pub fn ")
a="pub use semio_plugin_actor_host::{cold_attachment::ColdArchiveAttachment,cold_authority::ColdPairLoadingLease};"
edit(decl,a,a+"\npub use semio_plugin_actor_host::registry_seal::{InstalledSeal,RegistrySeal,ScopedTransfer};")
a="    pub cold_attachment: semio_plugin_decl_app::ColdArchiveAttachment,"
edit(active,a,a+"\n    pub cold_admission_seal: Option<semio_plugin_decl_app::InstalledSeal>,")
a="            cold_attachment: semio_plugin_decl_app::ColdArchiveAttachment::empty(),"
edit(active,a,a+"\n            cold_admission_seal: None,")
a="    pub fn status(&self) -> protocol::DocumentArchiveLoadStatus {"
method="""    /// 🧷️ Returns the admission identity on its original Source before acknowledgement.
    pub fn release_cold_admission_seal(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(seal) = self.cold_admission_seal.as_mut() else { return Ok(true); };
        if !seal.close(cx)? { return Ok(false); }
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<semio_plugin_decl_app::InstalledSeal>>(), ..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?; cx.consume_fuel(1); self.cold_admission_seal = None; Ok(true)
    }

"""
edit(active,a,method+a)
a='&& self.fault.capacity() == 0),'
edit(active,a,'&& self.fault.capacity() == 0 && self.cold_admission_seal.is_none()),')
a='    pub fn begin_document_archive_load(&mut self,operation:u64,archive:&mut protocol::DocumentArchivePack,admission:&mut semio_plugin_document_media::OriginalDocumentArchiveAdmission,merge:bool,cx:&mut semio_framework_job::StepContext<\'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{'
b="""    pub fn begin_document_archive_load(&mut self,operation:u64,archive:&mut protocol::DocumentArchivePack,admission:&mut semio_plugin_document_media::OriginalDocumentArchiveAdmission,merge:bool,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        self.begin_document_archive_load_with_seal(operation,archive,admission,merge,&mut None,cx)
    }
    pub fn begin_document_archive_load_with_seal(&mut self,operation:u64,archive:&mut protocol::DocumentArchivePack,admission:&mut semio_plugin_document_media::OriginalDocumentArchiveAdmission,merge:bool,seal:&mut Option<semio_plugin_decl_app::InstalledSeal>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{"""
edit(members,a,b)
a='        if !admission.validate_step(operation,archive,cx)?{return Ok(false)}'
b=a+"""
        if let Some(seal)=seal.as_ref(){
            let resident=self.tools.mounted_activation_lease.as_ref().ok_or_else(||plugin_sdk_fault("cold admission requires the resident activation"))?;
            if !seal.admission_matches(operation,resident,cx){return Err(plugin_sdk_fault("cold admission identity does not match the resident Source").into())}
        }"""
edit(members,a,b)
a="let bytes=std::mem::size_of::<ActiveDocumentArchiveLoad<A::Snapshot,A::Mutation>>()+capacity+std::mem::size_of::<u64>();"
b="let bytes=std::mem::size_of::<ActiveDocumentArchiveLoad<A::Snapshot,A::Mutation>>()+capacity+std::mem::size_of::<u64>()+std::mem::size_of::<Option<semio_plugin_decl_app::InstalledSeal>>();"
edit(members,a,b)
a="active.merge=merge;active.mounted_activation=self.tools.mounted_activation_lease.clone();"
edit(members,a,a+"active.cold_admission_seal=seal.take();")
patch="".join("".join(difflib.unified_diff(original[p].splitlines(keepends=True),modified[p].splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root)))) for p in paths)
(ticket/"cold-registry-pin.INCOMPLETE.patch").write_text(patch)
print("Staged atomic Active pin; registry, dispatch and acknowledgement route still required.")
