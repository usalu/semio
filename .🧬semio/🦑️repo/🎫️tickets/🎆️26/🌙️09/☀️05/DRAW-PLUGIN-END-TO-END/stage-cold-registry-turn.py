from pathlib import Path
import difflib,re
root=Path.cwd().resolve();ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-authority-owner.DRAFT.patch","cold-authority-registry.DRAFT.patch","cold-archive-active.DRAFT.patch","cold-archive-hook.DRAFT.patch","cold-poll-sync.DRAFT.patch","cold-fault-route.DRAFT.patch","cold-fault-carrier.DRAFT.patch","cold-turn-owned.DRAFT.patch","cold-turn-drive.INCOMPLETE.patch","cold-registry-pin.INCOMPLETE.patch","cold-registry-real-slot.INCOMPLETE.patch","cold-registry-runtime.INCOMPLETE.patch"):
 scope["changed_files"]((ticket/name).read_text())
p=(root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🧊️cold-pair-loads-and-process-pool/🦀️.rs").resolve();old=scope["staged"][p];new=old
start=new.index("    if pending.cold_source.is_none() {",new.index("pub(super) async fn step_cold_pair_document_load"))
end=new.index("    attempt!(pending.validate_cold_turn(cx));",start)
replacement="""    if pending.cold_source.is_none() {
        if live.is_none() { return Ok(finish(pending.load,Err(b"cold-pair.not-live".to_vec()))); }
        if semio_framework_trace::guest_linear_memory_over_refusal_ceiling() {
            return Ok(refuse_cold_pair_document_load(runtime,lifetime.instance_id,pending,"plugin.cold-pair.guest-memory-ceiling","the guest's linear memory passed its refusal ceiling, so the document load is refused instead of allocated into an abort").await);
        }
        if pending.superseded && !pending.admitted { return Ok(finish(pending.load,Err(b"cold-pair.load-cancelled".to_vec()))); }
        if !attempt!(pending.begin_cold_turn(cx)) { suspend!(); }
    }
    attempt!(pending.validate_cold_turn(cx));
    if !pending.admitted {
        let admitted=attempt!(semio_plugin_runtime_ops::ops_document::plugin_with_cold_resident(runtime,lifetime,live,cx,|app,resident,loan| {
            COLD_PAIR_INGRESS.with(|slot| {
                let registry=slot.borrow();
                if !registry.issue_admission_seal(&mut pending,resident,live,loan)? { return Ok(false); }
                app.begin_cold_archive(pending.operation,&mut *pending.archive,&mut pending.admission,&mut pending.cold_admission_seal,loan)
            })
        }));
        let Some(admitted)=admitted else { suspend!(); };
        if !admitted { suspend!(); }
        pending.admitted=true;
    }
"""
new=new[:start]+replacement+new[end:]
patch="".join(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root))))
(ticket/"cold-registry-turn.INCOMPLETE.patch").write_text(patch)
print("Staged cold source/registry/Active normal admission; terminal, cancellation and full typecheck still required.")
