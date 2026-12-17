from pathlib import Path
import difflib,re,sys

ticket=Path(__file__).parent.resolve()
plugin=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
document=plugin/"🗃️document"
reactor=plugin/"⚛️reactor"
exchange=reactor/"🏃️runtime/🔄️exchange/🔀️plugin-exchange"
scope={"Path":Path,"re":re,"staged":{}}
helper=(ticket/"check-staged-draw-graph.py").read_text()
exec(helper[helper.index("def changed_files(patch):"):helper.index("for patch in patches:")],scope)
for patch in sys.argv[1:]:
    scope["changed_files"](Path(patch).read_text())
base=scope["staged"]
changes={}

def edit(path, old, new):
    disk=base[path.resolve()] if path.resolve() in base else path.read_text()
    original,text=changes.get(path,(disk,disk))
    if text.count(old)!=1:
        raise ValueError(f"{path}: missing or duplicate anchor {old[:120]}")
    changes[path]=(original,text.replace(old,new,1))

for name,target,module in (
    ("archive-export-roster-native.rs","📤️archive-export-roster.rs","archive_export_roster"),
    ("archive-export-owner.rs","📤️archive-export-owner.rs","archive_export_owner"),
):
    path=document/target
    if path.exists(): raise ValueError(f"Unexpected live archive export source {path}")
    changes[path]=("",(ticket/name).read_text())
    anchor="pub mod archive_root_visit;"
    edit(document/"🦀️.rs",anchor,anchor+f'\n#[path = "{target}"]\npub mod {module};')
p=document/"🗺️archive-root-visit.rs"
current=p.read_text()
updated=(ticket/"archive-root-visit.rs").read_text()
assert updated.startswith(current)
changes[p]=(current,updated)

p=reactor/"🔌️app/🦀️.rs"
anchor="    async fn document_archive(&self) -> Result<protocol::DocumentArchivePack, Fault> {"
edit(p,anchor,'''    /// 🧭️ Captures the parent and member generations when an app contributes typed blob roots.
    fn archive_export_frontier(&self, _operation: u64) -> Option<semio_plugin_document_media::archive_root_visit::ArchiveRootFrontier> {
        None
    }

    /// 🗺️ Lends one exact typed archive observation while the mounted instance is guarded.
    fn observe_archive_blob(&self, _positions: &mut [usize; 5]) -> Result<semio_plugin_document_media::archive_root_visit::ArchiveRootObservation, semio_framework_value::ValueError> {
        Ok(semio_plugin_document_media::archive_root_visit::ArchiveRootObservation::Unsupported)
    }

'''+anchor)
p=plugin/"🧵️instance/🔌️plugin-app-impl/🦀️.rs"
anchor="    async fn document_archive(&self) -> Result<protocol::DocumentArchivePack, Fault> {"
edit(p,anchor,'''    fn archive_export_frontier(&self, operation: u64) -> Option<semio_plugin_document_media::archive_root_visit::ArchiveRootFrontier> {
        A::archive_blob_required().then(|| semio_plugin_document_media::archive_root_visit::ArchiveRootFrontier {
            operation,
            parent_generation: self.stores.store.generation_now(),
            child_generation: self.child_composition.child_content_generation,
        })
    }

    fn observe_archive_blob(&self, positions: &mut [usize; 5]) -> Result<semio_plugin_document_media::archive_root_visit::ArchiveRootObservation, semio_framework_value::ValueError> {
        use semio_plugin_decl_app::ArchiveBlobVisit;
        use semio_plugin_document_media::{archive_root_index::Root, archive_root_visit::ArchiveRootObservation};
        Ok(match A::archive_blob_visit(self.stores.store.envelope(), positions)? {
            ArchiveBlobVisit::Pending => ArchiveRootObservation::Pending,
            ArchiveBlobVisit::Root { digest, size, pages } => ArchiveRootObservation::Root(Root { digest, size, pages }),
            ArchiveBlobVisit::Complete => ArchiveRootObservation::Complete,
            ArchiveBlobVisit::Unsupported => ArchiveRootObservation::Unsupported,
        })
    }

'''+anchor)
p=reactor/"🏃️runtime/🧰️ops/📥️ingress/🦀️.rs"
edit(p,'#[derive(semio_framework_value::RetireOwned)]\n#[value(crate="::semio_framework_value")]\npub struct OriginalCommandExchangeState{',
    'pub use semio_plugin_document_media::archive_export_owner::ArchiveExportOwner;\npub const DOCUMENT_ARCHIVE_BLOB_ROSTER_PORT: &str = "semio.document-archive.blob-roster";\n\n#[derive(semio_framework_value::RetireOwned)]\n#[value(crate="::semio_framework_value")]\npub struct OriginalCommandExchangeState{')
anchor=" pub archive_admission:semio_plugin_document_media::OriginalDocumentArchiveAdmission,"
edit(p,anchor,anchor+"\n pub archive_export:semio_plugin_document_media::archive_export_owner::ArchiveExportOwner,")
anchor="archive_admission:semio_plugin_document_media::OriginalDocumentArchiveAdmission::empty(),"
edit(p,anchor,anchor+"archive_export:semio_plugin_document_media::archive_export_owner::ArchiveExportOwner::empty(),")
p=exchange/"🦀️.rs"
edit(p,"            protocol::AppCommand::ReadDocumentArchive { .. } => arm_read_document_archive(runtime, instance_id, &mut frames, command).await?,",
    """            protocol::AppCommand::ReadDocumentArchive { .. } => {
                if !arm_read_document_archive(runtime,instance_id,&mut frames,command,&mut state.archive_export,cx).await? {
                    cx.note_silent_gate("exchange#archive-export-pending",None);
                    return Ok(PluginExchangeOutput::default());
                }
            },""")
p=exchange/"📦️document-archive-commands/🦀️.rs"
s=p.read_text()
lo=s.index("pub(super) async fn arm_read_document_archive")
current=s[lo:]
assert current.endswith("    Ok(())\n}\n")
updated='''pub(super) async fn arm_read_document_archive<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
    export: &mut semio_plugin_runtime_ops::ops_ingress::ArchiveExportOwner,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<bool, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    use semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure;
    let protocol::AppCommand::ReadDocumentArchive { seq } = command else { unreachable!("archive reader requires its own command") };
    let seq = *seq;
    let result = with_instances_mut(runtime, |list| {
        let instance = find_instance(list, instance_id)?;
        Ok((|| -> Result<Option<(protocol::AppFrame, protocol::AppFrame)>, PluginLifecycleFailure> {
            let frontier=instance.app.archive_export_frontier(seq);
            if let Some(frontier)=frontier {
                if !export.advance(frontier,cx,|positions|instance.app.observe_archive_blob(positions))? { return Ok(None); }
            }
            let archive=::semio_framework_async::poll::resolve_ready(instance.app.document_archive())?;
            if instance.app.archive_export_frontier(seq)!=frontier {
                return Err(semio_plugin_decl_app::document_load_fault(
                    semio_plugin_decl_app::DOCUMENT_LOAD_CHANGED_CODE, "document archive export generation changed").into());
            }
            let blob_roster=match frontier {
                Some(frontier) => {
                    if !archive.members.is_empty() {
                        return Err(semio_plugin_decl_app::document_load_fault(
                            semio_plugin_decl_app::DOCUMENT_LOAD_FAILED_CODE, "archive member blob authority is not declared").into());
                    }
                    export.take(frontier)?
                }
                None=>Vec::new(),
            };
            let roster = protocol::AppFrame::Media {
                in_reply_to: seq,
                port: semio_plugin_runtime_ops::ops_ingress::DOCUMENT_ARCHIVE_BLOB_ROSTER_PORT.into(),
                descriptor: Vec::new(),
                data: blob_roster,
            };
            Ok(Some((protocol::AppFrame::DocumentArchive { in_reply_to: seq, archive }, roster)))
        })())
    }).await;
    match result {
        Ok(Ok(Some((archive, roster)))) => frames.extend([archive, roster]),
        Ok(Ok(None)) => return Ok(false),
        Ok(Err(failure)) => return Err(failure),
        Err(fault) => push_app_fault(frames,Some(seq),fault).await,
    }
    Ok(true)
}
'''
edit(p,current,updated)
out=ticket/("archive-export-media-composed.DRAFT.patch" if len(sys.argv)>1 else "archive-export-media.DRAFT.patch")
out.write_text("".join("".join(difflib.unified_diff(
    old.splitlines(keepends=True), new.splitlines(keepends=True), fromfile=f"a/{path}", tofile=f"b/{path}"))
    for path, (old, new) in changes.items()))
print(out)
