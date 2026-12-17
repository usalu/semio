from pathlib import Path
import re
ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
scope["changed_files"]((ticket/"draw-member-materialize-split.DRAFT.patch").read_text())
draw=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/💾️store-preparation/🏭️member/📨️wire/📥️decode").resolve()
out=ticket/"🗑️generated/draw-materialize-graph";out.mkdir(parents=True,exist_ok=True)
for path,name in [(draw/"🧬️native/🦀️.rs","native.rs"),(draw/"🦀️.rs","decode.rs")]:
 (out/name).write_text(scope["staged"][path])
print("Extracted exact staged Draw wrappers for metadata only.")
