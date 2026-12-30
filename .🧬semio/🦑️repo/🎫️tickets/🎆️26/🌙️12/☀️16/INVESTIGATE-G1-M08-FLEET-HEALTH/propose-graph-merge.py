from pathlib import Path
import difflib,hashlib,json,subprocess
root=Path.cwd()
ticket=Path(__file__).parent
rows=[json.loads(line) for line in (root/".cache/f/conflicts/events.jsonl").read_text().splitlines() if line.strip()]
row=next(row for row in reversed(rows) if row.get("event")=="conflict-detected" and row.get("held") and "native-producer/⌨️command/🦀️.rs" in row.get("path",""))
path=root/row["path"]
local=path.read_text()
incoming=(root/".cache/f/preserved-held"/row["sha256"]/"payload").read_text()
if hashlib.sha256(incoming.encode()).hexdigest()!=row["sha256"]:raise ValueError("incoming digest mismatch")
if hashlib.sha256(local.encode()).hexdigest()!="07d1895b03dfbfb644e10766b9456f12415e14047b9ec1e71805c0364cc57c37":raise ValueError("local moved")
expected=local.replace("use semio_framework_repo_cli_launcher_context as version;","use semio_framework_repo_cli_launcher_context::{observe_cancellation, self as version};").replace("version::observe_cancellation()?","observe_cancellation()?")
remote_equivalent=expected.replace("use semio_framework_repo_cache_custody::{write_existing_repository_graph, GraphGenerationWriter, GraphLeaseHold, ServingCopy};","use semio_framework_repo_cache_custody::{write_existing_repository_graph, GraphGenerationWriter, GraphLeaseHold, GraphReservationError, ServingCopy};").replace("use semio_framework_repo_graph_producer::custody::Hold;","use semio_framework_repo_graph_producer::custody::{Hold, Store};").replace("pub use semio_framework_repo_cache_custody::GraphReservationError;\n","").replace("pub use semio_framework_repo_graph_producer::custody::Store;\n","")
if remote_equivalent!=incoming:raise ValueError("unexpected peer change; manual reconciliation required")
patch="".join(difflib.unified_diff(local.splitlines(True),expected.splitlines(True),fromfile=row["path"],tofile=row["path"]))
(ticket/"🗑️generated"/"graph-producer-merge.patch").write_text(patch)
(ticket/"graph-producer-reconciliation.md").write_text("# Graph Producer Reconciliation\n\nRead-only unapplied candidate based on the held local and incoming versions. It retains the local public GraphReservationError and Store re-exports and the incoming cancellation import. Replacing those two public re-exports with equivalent private imports produces exactly the held incoming bytes. The candidate has not been syntax-checked or compiled, and no live server check was performed. A syntax-check attempt timed out waiting for capacity; the toolchain-stable attempt also lacked rustfmt.\n\nLocal SHA `"+hashlib.sha256(local.encode()).hexdigest()+"`; incoming SHA `"+row["sha256"]+"`.\n")
print("Candidate generated, not applied or validated.")
