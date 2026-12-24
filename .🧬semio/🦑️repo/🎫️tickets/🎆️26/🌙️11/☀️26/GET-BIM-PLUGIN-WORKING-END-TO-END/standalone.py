"""🏝️ Builds a standalone checkout outside the live tree and the replica: APFS clones, nothing links back.
usage: python3 -I standalone.py create SNAPSHOT [DEST]   (DEST defaults to ~/.frz/w and must not exist)
       python3 -I standalone.py check [DEST]             (links into the live tree, changed-since state, stand-ins)
Sources come from the managed snapshot SNAPSHOT; what a capture does not hold comes from the live tree and is then set back to the
cut-off state by attempt70-plan.py and attempt70-deleted.py. Never writes to the live tree."""
import ctypes, hashlib, importlib.util, json, os, pathlib, shutil, stat, subprocess, sys, time

HERE = pathlib.Path(__file__).resolve().parent
LIVE = pathlib.Path("/Users/ueli/Documents/semio")
libc = ctypes.CDLL(None, use_errno=True)
CACHE = ["b", "boot-recovery", "cargo-manifest-gate", "command", "import-closure-gate"]
SEMIO_SKIPPED = {"🎫️tickets", "🎆️26"}
STAND_INS = {
    "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🟦️.ts": "route.ts",
    "🧰️framework/🔨️modules/🔲️pixels/🖊️pressure/🟦️.ts": "pressure.ts",
}


def clone(source, target):
    if libc.clonefile(os.fsencode(str(source)), os.fsencode(str(target)), 1) != 0:
        raise OSError(ctypes.get_errno(), f"clonefile {source} -> {target}")


def step(text):
    print(f"[standalone {time.strftime('%T')}] {text}", flush=True)


def relocate(dest, snapshot):
    """Rewrites every absolute link into the live tree or the snapshot, and makes files writable."""
    moved = dangling = 0
    roots = [str(LIVE), str(snapshot)] if snapshot else [str(LIVE)]
    stack = [str(dest)]
    while stack:
        with os.scandir(stack.pop()) as entries:
            for entry in entries:
                if entry.is_symlink():
                    target = os.readlink(entry.path)
                    for root in roots:
                        if target == root or target.startswith(root + "/"):
                            parent = os.path.dirname(entry.path)
                            mode = stat.S_IMODE(os.lstat(parent).st_mode)
                            os.chmod(parent, mode | stat.S_IWUSR)
                            os.unlink(entry.path)
                            os.symlink(str(dest) + target[len(root):], entry.path)
                            os.chmod(parent, mode)
                            moved += 1
                            dangling += not os.path.exists(entry.path)
                            break
                elif entry.is_dir(follow_symlinks=False):
                    stack.append(entry.path)
                elif snapshot:
                    mode = entry.stat(follow_symlinks=False).st_mode
                    if not mode & stat.S_IWUSR and "/.cache/" not in entry.path:
                        os.chmod(entry.path, stat.S_IMODE(mode) | stat.S_IWUSR)
    return moved, dangling


def apply(dest):
    out = dest.parent / ".standalone-plan.json"
    subprocess.run([sys.executable, "-I", str(HERE / "attempt70-plan.py"), str(out), str(dest)], check=True)
    plan = json.loads(out.read_text(encoding="utf-8"))
    subprocess.run([sys.executable, "-I", str(HERE / "attempt70-deleted.py"), str(dest), str(out)], check=True)
    wanted = {**plan["restore"], **json.loads(out.read_text(encoding="utf-8"))}
    out.unlink()
    for path, sha in wanted.items():
        blob = next(p for p in (pathlib.Path("/Volumes/semio-store/v1/blobs") / sha[:2] / sha, pathlib.Path("/Volumes/semio-store/v1/blobs") / sha) if p.is_file())
        data = blob.read_bytes()
        if hashlib.sha256(data).hexdigest() != sha:
            raise SystemExit("damaged blob " + sha)
        target = dest / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.unlink(missing_ok=True)
        target.write_bytes(data)
    step(f"set {len(wanted)} files to the cut-off state, unresolved {plan['unresolved']}")


def create(snapshot, dest):
    if dest.exists():
        raise SystemExit(f"{dest} exists; remove it (rm -rf does not follow links) first")
    dest.mkdir(parents=True)
    (dest / ".metadata_never_index").touch()
    step("sources from the snapshot")
    held = set()
    for entry in os.scandir(snapshot):
        if not entry.name.startswith(".snapshot") and entry.name != "node_modules":
            clone(entry.path, dest / entry.name)
            held.add(entry.name)
    step("entries outside the capture from the live tree")
    for entry in os.scandir(LIVE):
        if entry.name not in held | {".cache", ".git", ".🧬semio", "node_modules", ".nx", ".venv", ".attempts", ".metadata_never_index"}:
            clone(entry.path, dest / entry.name)
    step(".git")
    clone(LIVE / ".git", dest / ".git")
    shutil.rmtree(dest / ".git/worktrees", ignore_errors=True)
    step(".🧬semio without tickets (own sealed store)")
    (dest / ".🧬semio").mkdir()
    for entry in os.scandir(LIVE / ".🧬semio"):
        to = dest / ".🧬semio" / entry.name
        if entry.name == "🦑️repo":
            to.mkdir()
            for child in os.scandir(entry.path):
                if child.name not in SEMIO_SKIPPED:
                    clone(child.path, to / child.name)
        elif entry.name not in SEMIO_SKIPPED:
            clone(entry.path, to)
    step(".cache (dependencies, tools, leases)")
    (dest / ".cache").mkdir()
    for name in CACHE:
        if os.path.lexists(LIVE / ".cache" / name):
            clone(LIVE / ".cache" / name, dest / ".cache" / name)
    clone(LIVE / "node_modules", dest / "node_modules")
    for name in ("l", "o", "p"):
        shutil.rmtree(dest / ".cache/b" / name, ignore_errors=True)
    for fixed in (dest / ".cache/b").glob("*/fixed.dir"):
        adopt(fixed.parent)
    shutil.rmtree(dest / ".🧬semio/🦑️repo/⚡️cache/implementation", ignore_errors=True)
    (dest / ".🧬semio/🦑️repo/⚡️cache/implementation").mkdir(parents=True)
    step("relocating links")
    finish(snapshot, dest)


def finish(snapshot, dest):
    moved, dangling = relocate(dest, snapshot)
    step(f"rewrote {moved} links ({dangling} dangling)")
    apply(dest)
    for path, name in STAND_INS.items():
        if not (dest / path).exists():
            (dest / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(HERE / "media-route-1222" / name, dest / path)
            step("stand-in " + path)
    launcher(dest)
    prepare(dest)
    step("done")


def prepare(dest):
    """Seals the copy's own implementation and births its compiler images."""
    env = {**os.environ, "PATH": f"{dest}/.standalone/bin:{os.environ['PATH']}", "SEMIO_LANGUAGE": "en", "SEMIO_BUILD_MODE": "prototype"}
    for extra in ({"SEMIO_REPO_SEAL": "promote"}, {}):
        subprocess.run([str(dest / ".standalone/bin/repo"), "tools", "setup", "toolchains", "rust"], cwd=dest, env={**env, **extra}, check=True)


def adopt(partition):
    """A cloned directory partition still names the live inodes; name its own, or the tool moves it aside and starts empty."""
    fixed, image = partition / "fixed.dir", partition / "image.json"
    facts, record = json.loads(fixed.read_text()), json.loads(image.read_text())
    own = os.stat(partition / "v")
    facts["underlying"] = record["mountDirectory"] = {"dev": str(own.st_dev), "ino": str(own.st_ino), "mode": own.st_mode}
    fixed.write_text(json.dumps(facts, separators=(",", ":")) + "\n")
    record.update(dev=fixed.stat().st_dev, ino=fixed.stat().st_ino, size=fixed.stat().st_size)
    image.write_text(json.dumps(record, separators=(",", ":")) + "\n")


def launcher(dest):
    """The installed repo is bound to the live checkout: the copy gets its own seed in .standalone/bin."""
    for tool in (dest / ".cache/b/t/m/bun").iterdir():
        cached = pathlib.Path.home() / "Library/Caches/semio/runtimes/bun" / tool.name
        if not (tool / ".toolchain.json").exists() and (cached / "bun").read_bytes() == (tool / "bun").read_bytes():
            shutil.copy(cached / ".toolchain.json", tool)
    script = dest / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🟨️.mjs"
    subprocess.run(["node", str(script), str(dest / ".standalone/bin")], cwd=dest, check=True)
    launch = dest / ".claude/launch.json"
    launch.write_text(launch.read_text(encoding="utf-8").replace(str(LIVE), str(dest)), encoding="utf-8")


if __name__ == "__main__":
    if sys.argv[1] == "create":
        create(pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3] if len(sys.argv) > 3 else pathlib.Path.home() / ".frz/w"))
    elif sys.argv[1] == "finish":
        finish(pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]))
    else:
        dest = pathlib.Path(sys.argv[2] if len(sys.argv) > 2 else pathlib.Path.home() / ".frz/w")
        print("links into the live tree rewritten now: %d (dangling %d)" % relocate(dest, None))
