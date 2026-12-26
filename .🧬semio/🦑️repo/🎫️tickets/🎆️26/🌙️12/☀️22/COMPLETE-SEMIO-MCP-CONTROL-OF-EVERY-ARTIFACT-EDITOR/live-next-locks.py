"""🔒️ Makes every Cargo.lock of a tree pass `--locked`: asks cargo itself (`update --workspace --offline --locked`: resolution only, no download),
refreshes the refused ones (without `--locked`) and keeps a refreshed lock only if no external package appears in a version the old lock did not hold.
No compiler runs. python3 live-next-locks.py [tree] [--write]   (tree defaults to .cache/native-mcp/live-next)"""
import concurrent.futures, os, pathlib, queue, re, shutil, subprocess, sys, tempfile

repository = pathlib.Path("/Users/ueli/Documents/semio")
arguments = [argument for argument in sys.argv[1:] if not argument.startswith("--")]
tree = pathlib.Path(arguments[0] if arguments else repository / ".cache/native-mcp/live-next").resolve()
write = "--write" in sys.argv
toolchain = pathlib.Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
environment = dict(os.environ, PATH=f"{toolchain}:{os.environ['PATH']}", RUSTC=str(toolchain / "rustc"), CARGO_BUILD_RUSTC=str(toolchain / "rustc"), RUSTC_WRAPPER="", CARGO_BUILD_RUSTC_WRAPPER="", CARGO_HOME=str(repository / ".cache/native-mcp/home"))
shared = repository / ".cache/native-mcp/home"
holder = pathlib.Path(tempfile.mkdtemp(prefix="lock-homes-"))
homes = queue.Queue()
for number in range(8):
    home = holder / str(number)
    home.mkdir()
    for entry in ("registry", "git"):
        if (shared / entry).is_dir():
            (home / entry).symlink_to(shared / entry, target_is_directory=True)
    homes.put(str(home))
skip = {"target", "node_modules", ".cache", ".git", ".🧬semio", "dist", "🗑️generated"}


def locks():
    for folder, folders, files in os.walk(tree):
        folders[:] = [name for name in folders if name not in skip]
        if "Cargo.lock" in files and "Cargo.toml" in files:
            yield pathlib.Path(folder) / "Cargo.lock"


def metadata(lock, *extra):
    command = [str(toolchain / "cargo"), "update", "--workspace", "--offline", *extra, "--manifest-path", str(lock.parent / "Cargo.toml")]
    home = homes.get()
    try:
        return subprocess.run(command, env=dict(environment, CARGO_HOME=home), cwd=lock.parent, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    finally:
        homes.put(home)


def external(text):
    found = set()
    for block in text.split("\n[[package]]\n")[1:]:
        source = re.search(r'^source = "([^"]+)"', block, re.M)
        if source:
            found.add((re.search(r'^name = "([^"]+)"', block, re.M)[1], re.search(r'^version = "([^"]+)"', block, re.M)[1], source[1]))
    return found


def reason(result):
    lines = [line for line in result.stderr.splitlines() if line.startswith(("error", "Caused by", "  "))]
    return " | ".join(line.strip() for line in lines[:6])[:600]


def examine(lock):
    name = str(lock.parent.relative_to(tree)) or "."
    first = metadata(lock, "--locked")
    if first.returncode == 0:
        return name, "passes", ""
    if "because --locked was passed" not in first.stderr:
        return name, "broken", reason(first)
    if not write:
        return name, "stale", ""
    old = lock.read_text()
    refreshed = metadata(lock)
    if refreshed.returncode != 0:
        lock.write_text(old)
        return name, "broken", reason(refreshed)
    added = external(lock.read_text()) - external(old)
    if added:
        lock.write_text(old)
        return name, "versions", ", ".join(sorted(f"{package} {version}" for package, version, _ in added))
    second = metadata(lock, "--locked")
    return (name, "refreshed", "") if second.returncode == 0 else (name, "broken", reason(second))


every = sorted(locks())
with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
    results = []
    for result in pool.map(examine, every):
        results.append(result)
        print(f"{len(results)}/{len(every)} {result[1]} {result[0]}", file=sys.stderr, flush=True)
shutil.rmtree(holder)
for name, state, note in results:
    if state != "passes":
        print(f"{state}\t{name}\t{note}")
counts = {state: sum(1 for _, found, _ in results if found == state) for state in ("passes", "stale", "refreshed", "versions", "broken")}
print(f"{len(every)} locks: {counts}")
sys.exit(1 if counts["stale"] or counts["versions"] or counts["broken"] else 0)
