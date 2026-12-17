from pathlib import Path
from functools import cache
import re
ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text()
scope={"Path":Path,"re":re,"staged":{},"cache":cache}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
scope["changed_files"]((ticket/"draw-member-materialize-split.DRAFT.patch").read_text())
scope["modules"]=re.compile(r'#\[path\s*=\s*"([^"]+)"\]\s*((?:pub(?:\([^)]*\))?\s+)?mod\s+\w+);')
scope["includes"]=re.compile(r'(?P<macro>include|include_str|include_bytes)!\("(?P<name>[^"]+)"\)(?P<semi>;?)')
import json
scope["json"]=json
exec(solver[solver.index("@cache\ndef source(path):"):solver.index("fingerprints =")],scope)
out=ticket/"🗑️generated/draw-materialize-graph";out.mkdir(parents=True,exist_ok=True)
entry=Path("🧰️framework/🔨️modules/🎒️pack/🔤️json/🦀️.rs").resolve()
(out/"pack-json-overlay.rs").write_text(scope["rewritten"](entry))
print("Extracted exact staged framework overlay for targeted Wasm metadata.")
