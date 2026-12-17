from pathlib import Path
import difflib,re
root=Path.cwd().resolve();ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-authority-registry.DRAFT.patch",):scope["changed_files"]((ticket/name).read_text())
base=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn")
paths={"drive":(root/base/"🧊️cold-pair-loads-and-process-pool/🦀️.rs").resolve(),"kernel":(root/base/"🌀️poll-kernel-turn/🦀️.rs").resolve()}
original={p:scope["staged"].get(p,p.read_text()) for p in paths.values()};updated=dict(original)
p=paths["drive"];s=updated[p];i=s.index("pub(super) async fn step_cold_pair_document_load<");j=s.index("/// 🛑️ Ends a cold pair's document load",i);s=s[:i]+(ticket/"cold-turn-drive-body.rs").read_text()+s[j:]
a="pub(super) async fn drive_cold_pair_ingress<PA: semio_plugin_reactor_app::PluginApp>";i=s.index(a);head=s[:i];tail=s[i:]
a=") -> semio_framework::kernel::ColdPairIngressStatus {";b=") -> Result<semio_framework::kernel::ColdPairIngressStatus, semio_framework_job::OriginalTurnFailure> {";assert tail.count(a)==1;tail=tail.replace(a,b)
a="step_cold_pair_document_load(runtime, pending, identity, cx).await;";assert tail.count(a)==1;tail=tail.replace(a,"step_cold_pair_document_load(runtime, pending, identity, cx).await?;")
a="step_cold_pair_document_load(runtime, next, identity, cx).await;";assert tail.count(a)==1;tail=tail.replace(a,"step_cold_pair_document_load(runtime, next, identity, cx).await?;")
a="    cold_pair_ingress\n}";assert tail.count(a)==1;tail=tail.replace(a,"    Ok(cold_pair_ingress)\n}");updated[p]=head+tail
p=paths["kernel"];s=updated[p];a="let cold_pair_ingress = drive_cold_pair_ingress(runtime, cold_pair_page, identity, cx).await;";assert s.count(a)==1;updated[p]=s.replace(a,"let cold_pair_ingress = drive_cold_pair_ingress(runtime, cold_pair_page, identity, cx).await?;")
patch="".join("".join(difflib.unified_diff(original[p].splitlines(keepends=True),updated[p].splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root)))) for p in paths.values())
(ticket/"cold-turn-drive.INCOMPLETE.patch").write_text(patch)
print("Incomplete cold reactor driver staged; do not apply before listed gates close.")
