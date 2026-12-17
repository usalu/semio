import difflib
from pathlib import Path
import sys

ticket = Path(__file__).parent.resolve()
command, *patches = sys.argv[1:]
if command not in ("check", "apply"):
    raise ValueError(f"Unknown action {command}")
scope = {}
solver = (ticket / "check-staged-draw-graph.py").read_text()
start = solver.index("def changed_files(patch):")
end = solver.index("for patch in patches:", start)
scope.update({"Path": Path, "re": __import__("re"), "staged": {}})
exec(solver[start:end], scope)
for patch in patches:
    scope["changed_files"](Path(patch).read_text())

root = Path.cwd().resolve()
originals = {}
for path, candidate in scope["staged"].items():
    if not path.is_relative_to(root) or ".git" in path.parts or path.name == "AGENTS.md" or len(str(path)) > 256:
        raise ValueError(f"Unmanaged patch path: {path}")
    original = path.read_bytes() if path.exists() else None
    originals[path] = original
    if original == candidate.encode():
        raise ValueError(f"Patch entry made no change: {path}")
    print(path.relative_to(root))

if command == "apply":
    for path, earlier in originals.items():
        current = path.read_bytes() if path.exists() else None
        if earlier != current:
            raise ValueError(f"Shared source changed before apply: {path}")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(scope["staged"][path])
    for path, candidate in scope["staged"].items():
        if path.read_text() != candidate:
            raise ValueError(f"Shared source changed after apply: {path}")
print(f"{command}: {len(originals)} source entries")
