"""🧊️ Writes the underlay patches for the sealed build state (its framework patches 0a and later are applied there by the parent session) and the rebased tree-window patch, puts the whole 1223e set with its order into T/1223e and applies it in order to a fresh clone of ~/.frz/bim: make-frozen-patches.py"""
import filecmp, os, pathlib, re, shutil, subprocess

HERE, HOME = pathlib.Path(__file__).resolve().parent, pathlib.Path.home() / ".frz"
BIM_TICKET = HERE.parents[2] / "🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"
SEALED, OLD, NEW, TRIAL, OUT = HOME / "bim", HOME / "underlay2-base", HOME / "underlay2", HOME / "underlay2-trial", BIM_TICKET / "1223e"
BIM, STDIO = "✏️s/🔌️plugins/🏙️bim", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts"
OUTLINER = f"{BIM}/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🌳️outliner/🖼️views/🦀️.rs"
SKIP = {"target", "node_modules", ".cache", "🗑️generated", "__pycache__"}

def files(root, bases):
    found = set()
    for base in bases:
        for folder, folders, names in os.walk(base / root):
            folders[:] = [name for name in folders if name not in SKIP]
            found |= {str(pathlib.Path(folder, name).relative_to(base)) for name in names if not pathlib.Path(folder, name).is_symlink()}
    return found

def same(a, b):
    return filecmp.cmp(a, b, False) if a.exists() and b.exists() else a.exists() == b.exists()

def piece(path, a, b):
    if same(a, b):
        return b""
    left, right = a if a.exists() else "/dev/null", b if b.exists() else "/dev/null"
    out = subprocess.run(["git", "-c", "core.quotepath=off", "diff", "--no-index", "--binary", "--no-color", str(left), str(right)], capture_output=True, cwd="/").stdout
    mark = b"\n@@" if b"\n@@" in out else b"\nGIT binary patch"
    head, _, body = out.partition(mark)
    lines = [f"diff --git a/{path} b/{path}"]
    for line in head.decode().split("\n")[1:]:
        if line.startswith("--- "): line = f"--- a/{path}" if a.exists() else "--- /dev/null"
        elif line.startswith("+++ "): line = f"+++ b/{path}" if b.exists() else "+++ /dev/null"
        lines.append(line)
    return "\n".join(lines).encode() + (mark + body if body else b"\n")

everything = sorted(files(BIM, (OLD, NEW)) | files(f"{STDIO}/🖋️dxf", (OLD, NEW)) | files(f"{STDIO}/📖️pdf", (OLD, NEW)))
locks = ["🌎️hub/Cargo.lock", "✏️s/Cargo.lock"] + [f"{STDIO}/{name}/Cargo.lock" for name in ("🏗️ifc", "🧿️semio", "📜️docx")] + [p for p in everything if p.endswith("Cargo.lock")]
drift = [p for p in everything + locks if not same(SEALED / p, OLD / p)]
if drift: raise SystemExit(f"the sealed state changed, merge first: {drift[:20]}")

window = (BIM_TICKET / "tree-window-revealed-1223-bim.patch").read_bytes()
sections = re.split(rb"(?m)^(?=diff --git )", window)
mine = [s for s in sections if s.split(b"\n", 1)[0].endswith(OUTLINER.encode())]
assert len(mine) == 1
rebased = b"".join(piece(OUTLINER, NEW / OUTLINER, HERE / "tree-window/outliner-views.rs") if s is mine[0] else s for s in sections)

patches = {
    "1-drawing-parsers-frozen-1223.patch": b"".join(piece(p, OLD / p, NEW / p) for p in everything if p.startswith(STDIO) and p not in locks),
    "2-underlays-frozen-1223.patch": b"".join(piece(p, OLD / p, NEW / p) for p in everything if p.startswith(BIM) and p not in locks),
    "3-locks-frozen-1223.patch": b"".join(piece(p, OLD / p, NEW / p) for p in locks),
    "4-tree-window-revealed-after-underlays-1223e.patch": rebased,
    "5-host-input-shell-notes-1223e-frz.patch": (BIM_TICKET / "host-input-shell-notes-1223e-frz.patch").read_bytes(),
    "6-host-input-copy-boot-example-1223e-frz.patch": (BIM_TICKET / "host-input-copy-boot-example-1223e-frz.patch").read_bytes(),
}
OUT.mkdir(exist_ok=True)
for name, data in patches.items():
    (OUT / name).write_bytes(data)
    if "frozen" in name: (HERE / name).write_bytes(data)
    print(f"{name}: {data.count(chr(10).encode() + b'diff --git ') + 1} files, {len(data):,} bytes")

shutil.rmtree(TRIAL, ignore_errors=True)
subprocess.run(["cp", "-Rc", str(SEALED), str(TRIAL)], check=True)
for name in patches:
    for flags in (["--check"], []):
        done = subprocess.run(["git", "apply", *flags, str(OUT / name)], cwd=TRIAL, capture_output=True, text=True, env={**os.environ, "GIT_CEILING_DIRECTORIES": str(HOME)})
        if done.returncode: raise SystemExit(f"{name} does not apply: {done.stderr[:1500]}")
    print(name, "applies")
    if name.startswith("3-"):
        wrong = [p for p in everything + locks if not same(TRIAL / p, NEW / p)]
        print("after 3, differs from the reviewed copy:", wrong or "nothing")
