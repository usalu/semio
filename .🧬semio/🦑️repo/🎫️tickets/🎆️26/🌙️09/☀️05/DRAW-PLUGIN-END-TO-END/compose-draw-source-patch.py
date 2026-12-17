from pathlib import Path
import difflib,re,sys

ticket=Path(__file__).parent.resolve()
helper=(ticket/"check-staged-draw-graph.py").read_text()
scope={"Path":Path,"re":re,"staged":{}}
exec(helper[helper.index("def changed_files(patch):"):helper.index("for patch in patches:")],scope)
for path in sys.argv[2:]:
    scope["changed_files"](Path(path).read_text())

root=Path.cwd().resolve()
parts=[]
for path,after in scope["staged"].items():
    relative=path.relative_to(root)
    if relative.name=="AGENTS.md" or ".git" in relative.parts or len(str(path).encode("utf-16-le"))//2>256:
        raise ValueError(f"Unmanaged patch path: {path}")
    before=path.read_text() if path.exists() else ""
    if before==after:
        continue
    parts.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile=f"a/{relative}",tofile=f"b/{relative}"))
output=Path(sys.argv[1])
output.write_text("".join(parts))
print(f"{len(scope['staged'])} managed entries")
