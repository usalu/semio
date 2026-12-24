"""🩹️ Writes the edits of the frozen copy as four patches in crate order, against the newest published versions (the base). Reports per file whether the live tree already equals that base; where it does not, the live tree is still catching up and the patch waits. Writes only into the ticket and a temporary folder."""
import os, pathlib, shutil, subprocess, sys, tempfile

HOME, HERE = pathlib.Path.home(), pathlib.Path(__file__).resolve().parent
LIVE = next(p for p in HERE.parents if (p / ".git").exists())
BASE, COPY = HOME / ".frz-native/base", HOME / ".frz-native/tree"
READY = (HOME / ".frz-native/base-ready").stat().st_mtime
ENGINE = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
WORLD = "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite"
ROOTS = [ENGINE, WORLD, "🧰️framework/🔨️modules/🖱️ui", "🧰️framework/🔨️modules/🕹️interaction"]
PARTS = ["native-1-world", "native-2-canvas", "native-3-imports", "native-4-shell"]


def part(path):
    if path.startswith(WORLD):
        return 0
    if "🌉️ProgramBridge" in path or "🎞️media-transfer" in path:
        return 2
    if any(word in path for word in ("🖱️ui/", "🎞️Scenes/", "🎭️scene-state/", "🏛️host-base/", "🗣️Interpreter/", "📐️Canvas2dHost/", "⚙️EngineCanvas/")):
        return 1
    return 3


def edited():
    for root in ROOTS:
        for tree in (COPY, BASE):
            for folder, folders, files in os.walk(tree / root):
                folders[:] = [name for name in folders if name not in ("node_modules", "target", "🗑️generated") and not os.path.islink(os.path.join(folder, name))]
                for name in files:
                    file = pathlib.Path(folder, name)
                    path = file.relative_to(tree)
                    other = (BASE if tree is COPY else COPY) / path
                    if file.is_symlink() or name.endswith(".tmp"):
                        continue
                    if tree is BASE:
                        if not other.exists() and not other.is_symlink():
                            yield str(path)
                    elif max(file.stat().st_mtime, file.stat().st_ctime) > READY and (not other.is_file() or other.read_bytes() != file.read_bytes()):
                        yield str(path)


def stand_in(path):
    """A file that only lets this copy compile; it never leaves it."""
    file = COPY / path
    return file.is_file() and b"STAND-IN" in file.read_bytes()[:200]


failed = 0
paths = [path for path in sorted(set(edited())) if not stand_in(path)]
out = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else HERE
for index, name in enumerate(PARTS):
    work = pathlib.Path(tempfile.mkdtemp(prefix="native-patch-"))
    mine, behind = [path for path in paths if part(path) == index], []
    for path in mine:
        for side, source in (("a", BASE), ("b", COPY)):
            if (source / path).is_file():
                (work / side / path).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(source / path, work / side / path)
        old, live = BASE / path, LIVE / path
        if old.is_file() != live.is_file() or old.is_file() and old.read_bytes() != live.read_bytes():
            behind.append(path)
    for side in "ab":
        (work / side).mkdir(exist_ok=True)
    diff = subprocess.run(["git", "-c", "core.quotepath=off", "diff", "--no-index", "--no-color", "a", "b"], cwd=work, capture_output=True).stdout
    lines = [line.replace(b" a/a/", b" a/").replace(b" b/b/", b" b/") if line.startswith((b"diff --git ", b"--- ", b"+++ ")) else line for line in diff.split(b"\n")]
    patch = out / f"{name}.patch"
    patch.write_bytes(b"\n".join(lines))
    live = subprocess.run(["git", "apply", "--check", str(patch)], cwd=LIVE, capture_output=True, text=True)
    failed |= live.returncode
    print(f"{name}: {len(mine)} files, {len(lines)} lines, live tree: {'applies' if live.returncode == 0 else 'does not apply yet'}, {len(behind)} files differ from the published version")
    for path in behind:
        print("   live differs:", path.replace(ENGINE, "R"), "| MENU BAR" if b"menu_bar" in (BASE / path).read_bytes() else "") if (BASE / path).is_file() else print("   live has a new file of ours:", path)
    menu = [path for path in mine if (BASE / path).is_file() and b"menu_bar" in (BASE / path).read_bytes()]
    print("   menu bar files:", [path.replace(ENGINE, "R") for path in menu])
    shutil.rmtree(work)
sys.exit(1 if failed else 0)
