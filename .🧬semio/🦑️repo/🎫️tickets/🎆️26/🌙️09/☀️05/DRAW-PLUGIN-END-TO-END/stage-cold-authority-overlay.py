from pathlib import Path
import json
import re
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
overlay = json.loads((generated / "performance-dec10/draw-source-demand-carved.json").read_text())
solver = (ticket / "check-staged-draw-graph.py").read_text()
scope = {"Path": Path, "re": re, "staged": {}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")], scope)
for name in ("cold-authority-owner.DRAFT.patch", "cold-authority-registry.DRAFT.patch", "cold-archive-active.DRAFT.patch", "cold-archive-hook.DRAFT.patch", "cold-archive-emitter.DRAFT.patch"):
    scope["changed_files"]((ticket / name).read_text())
for path, candidate in scope["staged"].items():
    key = str(path)
    overlay[key] = candidate
(generated / "cold-authority-closure.json").write_text(json.dumps(overlay, ensure_ascii=False))
print("Cold authority and registry merged into carved source overlay.")
