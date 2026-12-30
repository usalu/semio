"""🧷️ Keeps the half-arrived IO rework of other machines (23 Dec, 21:46 on) out of the frozen norm folders.
usage: norm-foreign-overlay.py save <norm> (before the sync) | restore <norm> (after it) | list <norm>
A live file that carries a marker the frozen version lacks is foreign; the frozen tree then keeps our last version: the one the replica set aside, else the frozen one, else no file."""
import glob, json, os, re, shutil, subprocess, sys
LIVE = "/Users/ueli/Documents/semio/"
FROZEN = os.path.join(os.path.expanduser(os.environ.get("NORM_FROZEN", "~/norm-frozen")), "")
KEPT = os.path.expanduser("~/build-pause/foreign-overlay/")
THEIRS = os.path.expanduser("~/build-pause/foreign-theirs/")  # the foreign version as it arrived: with it only the foreign lines are taken out and later edits of ours come along
ARTIFACTS = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/"
SINCE = 1798058000
MARK = re.compile(rb"io_entries|IoEntry|io_mechanism|plugin_norm_io|plugin-norm-io|INPUT_SCHEMA|norm_exchange|norm-exchange|HubEdges|MeshHub|_IMPORT_STDIO_KINDS|decode_native_snapshot|World3dMarker \{[^{}]*\bcolor:")
read = lambda path: open(path, "rb").read()

def names(norm):
    folder = next(f for f in os.listdir(LIVE + ARTIFACTS) if f.endswith(norm))
    for base, dirs, files in os.walk(LIVE + ARTIFACTS + folder):
        dirs[:] = [d for d in dirs if d not in ("node_modules", "target", ".cache")]
        for file in files:
            if file.endswith(".rs") or file == "Cargo.toml":
                yield os.path.join(base, file)[len(LIVE):]

def ours(name):
    found = []
    for folder in glob.glob(LIVE + ".cache/f/lost/*"):
        try: meta = json.load(open(folder + "/.lost.json"))
        except (OSError, ValueError): continue
        at = int(meta["hlc"].split("-")[0]) / 1000
        if meta["path"] == name and meta["origin"] != "g1-m08" and at > SINCE: found.append((at, os.path.join(folder, meta["name"])))
    return min(found)[1] if found else None

def foreign(norm):
    for name in names(norm):
        kept = KEPT + name
        if os.path.exists(kept): yield name; continue
        if not MARK.search(read(LIVE + name)): continue
        old = FROZEN + name
        if os.path.exists(old) and MARK.search(read(old)): continue
        yield name

mode, norm = sys.argv[1:]
found = list(foreign(norm))
for name in found:
    lost, kept = ours(name), KEPT + name
    if mode == "save" and not os.path.exists(kept):
        source = lost or (FROZEN + name if os.path.exists(FROZEN + name) else None)
        if source:
            os.makedirs(os.path.dirname(kept), exist_ok=True); shutil.copy2(source, kept)
            os.makedirs(os.path.dirname(THEIRS + name), exist_ok=True); shutil.copy2(LIVE + name, THEIRS + name)
    if mode == "restore":
        if os.path.exists(kept):
            text = read(kept)
            if os.path.exists(THEIRS + name):
                merged = subprocess.run(["git", "merge-file", "-p", LIVE + name, THEIRS + name, kept], capture_output=True)
                if merged.returncode == 0: text = merged.stdout
                else: print("CONFLICT, our set aside copy is used without later edits:", name.split("artifacts/")[1])
            if text != read(FROZEN + name): open(FROZEN + name, "wb").write(text)
        elif os.path.isfile(FROZEN + name): os.remove(FROZEN + name)
    print("foreign", "set aside copy" if lost else "frozen copy" if os.path.exists(kept) or os.path.exists(FROZEN + name) else "new file", name.split("artifacts/")[1])
