"""🩹️ Writes the underlay patches from ~/.frz/underlay against ~/.frz/underlay-base and checks each against the live tree: make-patches.py"""
import difflib, filecmp, os, pathlib, subprocess

HERE = pathlib.Path(__file__).resolve().parent
LIVE = next(p for p in HERE.parents if (p / ".git").exists())
OLD, NEW = pathlib.Path.home() / ".frz/underlay-base", pathlib.Path.home() / ".frz/underlay"
BIM, STDIO = "✏️s/🔌️plugins/🏙️bim", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts"
SKIP = {"target", "node_modules", ".cache", "🗑️generated", "__pycache__"}

def files(root):
    found = {}
    for base in (OLD, NEW):
        for folder, folders, names in os.walk(base / root):
            folders[:] = [name for name in folders if name not in SKIP]
            for name in names:
                path = pathlib.Path(folder, name)
                if not path.is_symlink():
                    found[str(path.relative_to(base))] = None
    return sorted(found)

def piece(path):
    a, b = OLD / path, NEW / path
    if a.exists() and b.exists() and filecmp.cmp(a, b, False):
        return b""
    left, right = a if a.exists() else "/dev/null", b if b.exists() else "/dev/null"
    out = subprocess.run(["git", "-c", "core.quotepath=off", "diff", "--no-index", "--binary", "--no-color", str(left), str(right)], capture_output=True, cwd="/").stdout
    head, _, body = out.partition(b"\n@@") if b"\n@@" in out else out.partition(b"\nGIT binary patch")
    mark = b"\n@@" if b"\n@@" in out else b"\nGIT binary patch"
    lines = [f"diff --git a/{path} b/{path}"]
    for line in head.decode().split("\n")[1:]:
        if line.startswith("--- "): line = f"--- a/{path}" if a.exists() else "--- /dev/null"
        elif line.startswith("+++ "): line = f"+++ b/{path}" if b.exists() else "+++ /dev/null"
        lines.append(line)
    return "\n".join(lines).encode() + (mark + body if body else b"\n")

everything = files(BIM) + files(f"{STDIO}/🖋️dxf") + files(f"{STDIO}/📖️pdf")
locks = [str(p.relative_to(NEW)) for p in (NEW / "🌎️hub/Cargo.lock", NEW / "✏️s/Cargo.lock", NEW / STDIO / "🏗️ifc/Cargo.lock", NEW / STDIO / "🧿️semio/Cargo.lock", NEW / STDIO / "📜️docx/Cargo.lock")] + [p for p in everything if p.endswith("Cargo.lock")]
groups = {
    "1-drawing-parsers-1223.patch": [p for p in everything if p.startswith(STDIO) and p not in locks],
    "2-underlays-1223.patch": [p for p in everything if p.startswith(BIM) and p not in locks],
    "3-locks-1223.patch": locks,
}
for name, paths in groups.items():
    pieces = [q for q in map(piece, paths) if q]
    (HERE / name).write_bytes(b"".join(pieces))
    done = subprocess.run(["git", "apply", "--check", str(HERE / name)], cwd=LIVE, capture_output=True, text=True)
    print(f"{name}: {len(pieces)} files, {(HERE / name).stat().st_size:,} bytes, applies to live: {'yes' if done.returncode == 0 else done.stderr[:900]}")
