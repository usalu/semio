"""🧊️ Freezes the shared code once and syncs one norm's own folder into it.
usage: norm-frozen-sync.py freeze | sync <norm> | batch <pause run folder>…
NORM_FROZEN=<folder> works on another copy, for a rehearsal."""
import ctypes, filecmp, glob, json, os, shutil, subprocess, sys, time

LIVE = os.path.realpath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
FROZEN = os.path.expanduser(os.environ.get("NORM_FROZEN", "~/norm-frozen"))
ARTIFACTS = "✏️s/🔌️plugins/📕️norm/🗿️artifacts"
SOURCES = ("🧰️framework", "✏️s", "🌎️hub")
SKIPPED = (".🧬semio/🦑️repo/🎫️tickets/", ".cache/")


RECEIVING = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/🦀️.rs"
OPERATION, ENCODED = b"artifact_persisted_binary_operation!", b"artifact_persisted_encoded_binary_operation!"


def fitted(name):
    """🔢️ The live bytes of a file; while the frozen kernel still tells both receivings apart, the live macro name (encoded receiving since 22 Dec 22:16) becomes the frozen name of the same behaviour."""
    with open(os.path.join(LIVE, name), "rb") as source:
        content = source.read()
    if name.endswith(".rs") and OPERATION in content:
        with open(os.path.join(FROZEN, RECEIVING), "rb") as kernel:
            if ENCODED[:-1] in kernel.read():
                return content.replace(OPERATION, ENCODED)
    return content


def listed(*paths):
    """📋️ Tracked and untracked files of the live tree, and of the ignored ones the generated sources and every Rust file."""
    git = ["git", "-c", "core.fsmonitor=false", "-C", LIVE, "ls-files", "-z"]
    out = b"".join(subprocess.run(git + extra + ["--", *paths], capture_output=True, check=True).stdout for extra in ([], ["-o", "--exclude-standard"]))
    ignored = subprocess.run(git + ["-o", "-i", "--exclude-standard", "--", *(paths or SOURCES)], capture_output=True, check=True).stdout
    out += b"".join(name + b"\0" for name in ignored.split(b"\0") if ("/🤖️generated/".encode() in name or name.endswith(b".rs")) and b"node_modules" not in name and b"/target/" not in name)
    return [name for name in out.decode().split("\0") if name and not name.startswith(SKIPPED) and os.path.lexists(os.path.join(LIVE, name))]


def redated(fresh, names, now):
    """🕰️ Cargo trusts modification times: a file equal to the old frozen one keeps that one's time, every other file gets the time of this freeze, so no unit built from older content counts as fresh."""
    count = 0
    for name in names:
        old, new = os.path.join(FROZEN, name), os.path.join(fresh, name)
        if os.path.islink(new) or not os.path.isfile(new):
            continue
        same = os.path.isfile(old) and not os.path.islink(old) and filecmp.cmp(old, new, shallow=False)
        when = os.path.getmtime(old) if same else now
        os.utime(new, (when, when))
        count += not same
    return count


def freeze():
    """❄️ Clones the live tree (APFS) beside the old copy, reports files changed meanwhile, then swaps."""
    if subprocess.run(["pgrep", "-f", FROZEN + "/"], capture_output=True).returncode == 0:
        sys.exit("refused: a process still uses " + FROZEN)
    clonefile = ctypes.CDLL(None, use_errno=True).clonefile
    fresh, started, names = FROZEN + ".new", time.time(), listed()
    shutil.rmtree(fresh, ignore_errors=True)
    for name in names:
        source, target = os.path.join(LIVE, name), os.path.join(fresh, name)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        if os.path.islink(source) and os.path.isabs(os.readlink(source)):
            sys.exit("refused: absolute link " + name)
        if clonefile(source.encode(), target.encode(), 1) != 0 and os.path.lexists(source):
            sys.exit("refused: clone failed for %s (errno %d)" % (name, ctypes.get_errno()))
    dated = redated(fresh, names, started)
    moved = [name for name in names if name.endswith((".rs", "Cargo.toml", "Cargo.lock")) and not name.startswith(ARTIFACTS) and os.path.exists(os.path.join(LIVE, name)) and os.path.getmtime(os.path.join(LIVE, name)) >= started]
    with open(os.path.join(fresh, ".frozen-at"), "w") as stamp:
        stamp.write("%s files=%d redated=%d seconds=%d changed-during-copy=%d\n%s" % (time.strftime("%Y-%m-%dT%H:%M:%S", time.localtime(started)), len(names), dated, time.time() - started, len(moved), "".join(name + "\n" for name in moved)))
    shutil.rmtree(FROZEN, ignore_errors=True)
    os.rename(fresh, FROZEN)
    subprocess.run(["cp", "-cRp", os.path.join(LIVE, ".venv"), os.path.join(FROZEN, ".venv")], check=True)
    subprocess.run([sys.executable, "-I", "-B", os.path.join(os.path.dirname(os.path.abspath(__file__)), "norm-frozen-links.py")], check=True)
    print(open(os.path.join(FROZEN, ".frozen-at")).read()[:2000])


def sync(norm):
    """🔁️ Rewrites only the files of one norm whose content differs (new modification time, so cargo rebuilds them) and removes deleted ones."""
    folders = [name for name in os.listdir(os.path.join(LIVE, ARTIFACTS)) if norm and name.endswith(norm)]
    if len(folders) != 1:
        sys.exit("unknown norm %r, one of: %s" % (norm, " ".join(sorted(os.listdir(os.path.join(LIVE, ARTIFACTS))))))
    base = ARTIFACTS + "/" + folders[0]
    live = set(listed(base))
    changed = removed = 0
    for name in live:
        content, target = fitted(name), os.path.join(FROZEN, name)
        if os.path.isfile(target):
            with open(target, "rb") as old:
                if old.read() == content:
                    continue
        os.makedirs(os.path.dirname(target), exist_ok=True)
        with open(target, "wb") as new:
            new.write(content)
        changed += 1
    for directory, _, files in os.walk(os.path.join(FROZEN, base)):
        for file in files:
            name = os.path.relpath(os.path.join(directory, file), FROZEN)
            if name not in live and not os.path.exists(os.path.join(LIVE, name)):
                os.remove(os.path.join(FROZEN, name))
                removed += 1
    print("[norm-frozen] %s: %d files updated, %d removed; shared code frozen at %s" % (folders[0], changed, removed, open(os.path.join(FROZEN, ".frozen-at")).readline().strip()))


def journaled(runs):
    """📒️ Per file of the runs' journals: the content of its last step as a path, None when that step removed it."""
    entries = []
    for run in runs:
        for manifest in glob.glob(os.path.join(run, "undo", "*", "manifest.json")) + glob.glob(os.path.join(run, "generated", "*", "manifest.json")):
            with open(manifest) as source:
                entries.append((json.load(source), os.path.dirname(manifest)))
    files = {}
    for entry, folder in sorted(entries, key=lambda pair: pair[0]["order"]):
        for index, kept in enumerate(entry["kept"]):
            if kept["before"] != kept["after"] or kept["path"] not in files:
                files[kept["path"]] = None if kept["after"] is None else os.path.join(folder, "%d.after" % index if kept["before"] != kept["after"] else str(index))
    return files


def batch(runs):
    """📦️ Copies into the frozen tree what the runs wrote or removed and every norm file that differs from live; other shared code stays as frozen, and a file there that live has since changed again gets the runs' own result."""
    if subprocess.run(["pgrep", "-f", FROZEN + "/"], capture_output=True).returncode == 0:
        sys.exit("refused: a process still uses " + FROZEN)
    norm, written = os.path.dirname(ARTIFACTS), journaled(runs)
    if not written:
        sys.exit("refused: no journal in " + " ".join(runs))
    kept = lambda name: os.path.basename(name) in ("Cargo.lock", ".frozen-at") or "__pycache__" in name
    live = {name for name in listed(norm) if not kept(name)}
    there = {os.path.relpath(os.path.join(directory, file), FROZEN) for directory, _, files in os.walk(os.path.join(FROZEN, norm)) for file in files}
    wanted = {name: fitted(name) for name in live}
    removed = {name for name in there - live if not kept(name) and not os.path.lexists(os.path.join(LIVE, name))}
    held = []
    for name, after in written.items():
        if name.startswith(norm + "/"):
            continue
        if after is None:
            removed.add(name)
            continue
        with open(after, "rb") as source:
            content = source.read()
        wanted[name] = content
        current = os.path.join(LIVE, name)
        if os.path.isfile(current) and open(current, "rb").read() == content:
            wanted[name] = fitted(name)
        else:
            held.append(name)
    changed = 0
    for name, content in wanted.items():
        target = os.path.join(FROZEN, name)
        if os.path.isfile(target) and open(target, "rb").read() == content:
            continue
        os.makedirs(os.path.dirname(target), exist_ok=True)
        with open(target, "wb") as new:
            new.write(content)
        changed += 1
    gone = [name for name in removed if os.path.isfile(os.path.join(FROZEN, name))]
    for name in gone:
        os.remove(os.path.join(FROZEN, name))
    framework = sum(1 for name in listed("🧰️framework") if not (os.path.isfile(os.path.join(FROZEN, name)) and os.path.isfile(os.path.join(LIVE, name)) and filecmp.cmp(os.path.join(FROZEN, name), os.path.join(LIVE, name), shallow=False)))
    print("batch: %d files updated, %d removed (%d journaled, %d under the norm plugin); %d outside it took the run's result, not live; %d framework files differ from live and stay frozen" % (changed, len(gone), len(written), len(live), len(held), framework))
    for name in held:
        print("RUN'S OWN " + name)
    for name in sorted(gone)[:20]:
        print("REMOVED " + name)


if __name__ == "__main__":
    freeze() if sys.argv[1:] == ["freeze"] else batch(sys.argv[2:]) if sys.argv[1:2] == ["batch"] and len(sys.argv) > 2 else sync(sys.argv[2]) if sys.argv[1:2] == ["sync"] and len(sys.argv) == 3 else sys.exit(__doc__)
