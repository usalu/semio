from pathlib import Path
import re
ticket = Path(__file__).resolve().parent
solver = (ticket/"check-staged-draw-graph.py").read_text()
scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
scope["changed_files"]((ticket/"cold-archive-emitter.DRAFT.patch").read_text())
folder=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document").resolve()
out=ticket/"🗑️generated/cold-authority"
for name in ("🗺️archive-plan.rs","🪙️archive-plan-preparation.rs","📮️archive-plan-request.rs","🗺️archive-plan-emitter.rs"):
    path=folder/name
    (out/name).write_text(scope["staged"].get(path,path.read_text()))
print("Exact staged cold plan sources materialized under generated.")
