from pathlib import Path
import difflib
import re
import sys

ticket=Path(__file__).parent.resolve()
command=sys.argv[1]
if command!="stage":
    raise ValueError(f"Unknown action {command}")
scope={"Path":Path,"re":re,"staged":{}}
helper=(ticket/"check-staged-draw-graph.py").read_text()
exec(helper[helper.index("def changed_files(patch):"):helper.index("for patch in patches:")],scope)
scope["changed_files"]((ticket/"archive-candidate-roster.DRAFT.patch").read_text())
root=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin").resolve()
document=root/"🗃️document"
source=document/"🗄️document-archive-load/🦀️.rs"
owner=root/"🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs"
entry=document/"🦀️.rs"

def require(text,old,new,path):
    if text.count(old)!=1:
        raise ValueError(f"{path}: missing or duplicate anchor {old[:120]}")
    return text.replace(old,new,1)

changes=scope["staged"]
base=dict(changes)
value=changes[entry]
for name,target,module in (
    ("archive-plan-wire.rs","🗺️archive-plan.rs","archive_plan"),
    ("archive-plan-preparation.rs","🪙️archive-plan-preparation.rs","archive_plan_preparation"),
    ("archive-plan-request.rs","📮️archive-plan-request.rs","archive_plan_request"),
    ("archive-plan-emitter.rs","🗺️archive-plan-emitter.rs","archive_plan_emitter"),
):
    path=document/target
    if path.exists(): raise ValueError(f"Unexpected live plan source {path}")
    changes[path]=(ticket/name).read_text()
    anchor="pub mod archive_root_visit;"
    value=require(value,anchor,anchor+f'\n#[path = "{target}"]\npub mod {module};',entry)
changes[entry]=value
value=changes[source]
anchor="    pub blob_waiting: Option<([u8;32],u64,u32)>,"
value=require(value,anchor,anchor+'''
    pub blob_emitter: Option<super::archive_plan_emitter::ArchivePlanEmitter>,
    pub blob_plan_accepted: bool,
    pub next_blob_rank: usize,''',source)
anchor="            blob_waiting: None,"
value=require(value,anchor,anchor+'''
            blob_emitter: None,
            blob_plan_accepted: false,
            next_blob_rank: 0,''',source)
value=require(value,"&& self.roster_terminal() && self.replacement.is_none()","&& self.roster_terminal() && self.blob_emitter.is_none() && self.replacement.is_none()",source)
anchor="                    && self.blob_roots_close.is_empty()"
value=require(value,anchor,anchor+"\n                    && self.blob_emitter.is_none()",source)
changes[source]=value

value=changes[owner]
anchor="        if !active.roster_terminal() && (active.terminal_target.is_some() || closing) {"
value=require(value,anchor,'''        if active.blob_emitter.is_some() && (active.terminal_target.is_some() || closing) {
            return Ok(item);
        }
'''+anchor,owner)
anchor="        if !active.roster_terminal() {"
value=require(value,anchor,'''        if let Some(emitter) = active.blob_emitter.as_mut() {
            let instance = instance.ok_or_else(|| document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "archive plan host instance is absent"))?;
            let host = semio_plugin_reactor_tasks::tasks_extension_continuation::host_for_instance(instance);
            let before = cx.retained_progress();
            let closed = cx.with_original_retirement(|cx| emitter.close(&host, cx))?;
            if closed {
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of_val(&active.blob_emitter), ..Default::default() };
                if !cx.retirement_should_yield() && cx.fuel_remaining() != 0 && grant.maximum_depth != 0 && progress.fits(cx.retained_grant()) {
                    active.blob_emitter.take();
                    cx.consume_work(1);
                    cx.consume_retained(progress)?;
                }
            }
            return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?));
        }
'''+anchor,owner)
value=require(value,"pub(crate) fn drive_document_archive_terminal(&mut self, active: &mut ActiveDocumentArchiveLoad<A::Snapshot, A::Mutation>, grant:",
                    "pub(crate) fn drive_document_archive_terminal(&mut self, active: &mut ActiveDocumentArchiveLoad<A::Snapshot, A::Mutation>, instance: Option<u32>, grant:",owner)
calls=value.count("self.drive_document_archive_terminal(active, grant,cx)")
if calls==0:
    calls=value.count("self.drive_document_archive_terminal(active, grant, cx)")
if calls==0:
    raise ValueError("Missing drive terminal caller")
value=value.replace("self.drive_document_archive_terminal(active, grant,cx)","self.drive_document_archive_terminal(active, instance, grant,cx)").replace("self.drive_document_archive_terminal(active, grant, cx)","self.drive_document_archive_terminal(active, instance, grant, cx)")
value=require(value,"_instance: Option<u32>, grant:","instance: Option<u32>, grant:",owner)
anchor="                let roster = active.blob_roster.as_mut().expect(\"checked original closure roster\");\n                if roster.sealed_roots(frontier)?.is_some() { return Ok(idle()); }"
value=require(value,anchor,'''                if active.blob_waiting.is_some() { return Ok(idle()); }
                let roster = active.blob_roster.as_ref().expect("checked original closure roster");
                if let Some(roots) = roster.sealed_roots(frontier)? {
                    if !roots.is_empty() && !active.blob_plan_accepted {
                        let instance = instance.ok_or_else(|| missing("archive blob plan host instance is absent"))?;
                        let host = semio_plugin_reactor_tasks::tasks_extension_continuation::host_for_instance(instance);
                        let before = cx.retained_progress();
                        if let Some(emitter) = active.blob_emitter.as_mut() {
                            if !emitter.step(roots, &host, cx)? {
                                return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?));
                            }
                            let progress = RetainedCloneProgress { copied_items: 1,
                                copied_bytes: size_of_val(&active.blob_emitter)+size_of::<bool>(), ..Default::default() };
                            if !cx.should_yield() && cx.fuel_remaining()!=0 && grant.maximum_depth!=0 && progress.fits(cx.retained_grant()) {
                                active.blob_emitter.take();
                                active.blob_plan_accepted = true;
                                cx.consume_work(1);
                                cx.consume_retained(progress)?;
                            }
                        } else {
                            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of_val(&active.blob_emitter), ..Default::default() };
                            if !cx.should_yield() && cx.fuel_remaining()!=0 && grant.maximum_depth!=0 && progress.fits(cx.retained_grant()) {
                                active.blob_emitter = Some(semio_plugin_document_media::archive_plan_emitter::ArchivePlanEmitter::new(instance, active.operation, cx)?);
                                cx.consume_work(1);
                                cx.consume_retained(progress)?;
                            }
                        }
                        return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?));
                    }
                    if active.next_blob_rank < roots.len() {
                        let extra = size_of_val(&active.blob_waiting)+size_of::<usize>();
                        if grant.maximum_copy_bytes < extra { return Ok(idle()); }
                        let loan = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes-extra, ..grant };
                        let rank = active.next_blob_rank;
                        let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| roots.read(rank, effect))? else { return Ok(idle()) };
                        cx.consume_work(work);
                        let Some((root, mut progress)) = result? else { return Ok(idle()) };
                        active.blob_waiting = Some((root.digest, root.size, root.pages));
                        active.next_blob_rank+=1;
                        progress.copied_bytes+=extra;
                        cx.consume_retained(progress)?;
                        return Ok(PluginLifecycleStep::Progress(progress));
                    }
                    return Ok(PluginLifecycleStep::Progress(cx.with_original_retirement(|cx|active.retire_roster(cx))?));
                }
                let roster = active.blob_roster.as_mut().expect("checked original closure roster");
''',owner)
anchor="                if active.blob_roster.is_none() {"
value=require(value,anchor,'''                if active.blob_roster.is_none() && !active.roster_terminal() {
                    return Ok(PluginLifecycleStep::Progress(cx.with_original_retirement(|cx|active.retire_roster(cx))?));
                }
                if active.blob_roster.is_none() && active.blob_plan_accepted {
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<ActiveDocumentArchiveLoadPhase>(), ..Default::default() };
                    if !cx.should_yield() && cx.fuel_remaining()!=0 && grant.maximum_depth!=0 && progress.fits(cx.retained_grant()) {
                        active.phase=ActiveDocumentArchiveLoadPhase::InstallParent;
                        cx.consume_work(1);
                        cx.consume_retained(progress)?;
                        return Ok(PluginLifecycleStep::Progress(progress));
                    }
                    return Ok(idle());
                }
'''+anchor,owner)
anchor="                    return Ok(PluginLifecycleStep::Progress(cx.with_original_retirement(|cx|active.retire_roster(cx))?));\n                }\n                let roster"
value=require(value,anchor,'''                    if roots.is_empty() && !active.blob_plan_accepted {
                        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<bool>(), ..Default::default() };
                        if !cx.should_yield() && cx.fuel_remaining()!=0 && grant.maximum_depth!=0 && progress.fits(cx.retained_grant()) {
                            active.blob_plan_accepted = true;
                            cx.consume_work(1);
                            cx.consume_retained(progress)?;
                            return Ok(PluginLifecycleStep::Progress(progress));
                        }
                        return Ok(idle());
                    }
                    return Ok(PluginLifecycleStep::Progress(cx.with_original_retirement(|cx|active.retire_roster(cx))?));
                }
                let roster''',owner)
changes[owner]=value
prefix=Path.cwd()
out=ticket/"archive-candidate-plan.DRAFT.patch"
out.write_text("".join("".join(difflib.unified_diff(
    base.get(path,path.read_text() if path.exists() else "").splitlines(keepends=True),
    value.splitlines(keepends=True),fromfile=f"a/{path.relative_to(prefix)}",tofile=f"b/{path.relative_to(prefix)}"))
    for path,value in changes.items() if value!=base.get(path)))
print(out)
