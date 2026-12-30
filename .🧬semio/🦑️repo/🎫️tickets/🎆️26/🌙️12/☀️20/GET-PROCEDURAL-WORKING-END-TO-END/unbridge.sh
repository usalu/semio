#!/bin/bash
# 🧹️ Takes this Mac's stopgaps for other machines' half-arrived changes out of the tree before publication: restores the received content, removes what was written for them, deletes the bridge manifests and puts the Cargo locks on the real tree.
# Usage: unbridge.sh [apply]   (without `apply` nothing is written)
set -u
ticket="$(cd "$(dirname "$0")" && pwd)"
cd "$ticket/../../../../../../.." || exit 1
exec python3 -I - "$PWD" "$ticket" "${1:-}" <<'PY'
import hashlib, json, os, re, subprocess, sys
root, ticket, mode = sys.argv[1], sys.argv[2], sys.argv[3]
apply = mode == "apply"
if mode not in ("", "apply"):
    sys.exit("usage: unbridge.sh [apply]")
store = "/Volumes/semio-store/v1/blobs"
checkpoint = open(os.path.join(root, ".cache/f/state.ckp"), "rb").read()
problems = []
M = "🧰️framework/🔨️modules/"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read(path):
    full = os.path.join(root, path)
    return open(full, "rb").read() if os.path.exists(full) else None


def heads(path):
    found = re.search(re.escape(('["' + path + '","').encode()) + rb'([0-9a-f]+)",\[([^\]]*)\]\]', checkpoint)
    return (found[1].decode(), [x.decode() for x in re.findall(rb"[0-9a-f]+", found[2])]) if found else (None, [])


def blob(digest):
    path = os.path.join(store, digest[:2], digest)
    data = open(path, "rb").read() if os.path.exists(path) else None
    return data if data is not None and sha(data) == digest else None


def say(action, path, note=""):
    print(f"{action:<8} {path}" + (f"\n         {note}" if note else ""))


def complete(short, known):
    hits = [digest for digest in known if digest and digest.startswith(short)]
    return hits[0] if hits else short


print("== stopgaps ==" + ("" if apply else " (dry run)"))
# (file, hash of our stopgap, hash of the content we had received and edited)
restores = (
    (M + "◻️2d/📝️text/🔤️font/🦀️.rs", "ff1c6439fc3c", "6c5031f59985"),
)
for path, ours, received in restores:
    head, previous = heads(path)
    current = sha(read(path) or b"")
    target = head if head and not head.startswith(ours) else complete(received, [head, *previous])
    if current == target:
        say("ok", path, "already the received content")
    elif not current.startswith(ours):
        say("keep", path, f"neither our stopgap nor the received content ({current[:12]}): the author's newer version")
    elif blob(target) is None:
        problems.append(f"no blob {target[:12]} for {path}")
        say("PROBLEM", path, problems[-1])
    else:
        say("restore", path, f"{current[:12]} -> {target[:12]}" + (" (head)" if target == head else " (the version before our edit)"))
        if apply:
            open(os.path.join(root, path), "wb").write(blob(target))
for path, ours in ():
    current = read(path)
    if current is None:
        say("ok", path, "absent")
    elif sha(current).startswith(ours):
        say("remove", path, "written here, the author's file has not arrived")
        if apply:
            os.unlink(os.path.join(root, path))
            if not os.listdir(os.path.dirname(os.path.join(root, path))):
                os.rmdir(os.path.dirname(os.path.join(root, path)))
    else:
        say("keep", path, f"the author's file arrived ({sha(current)[:12]})")

print("== made older for the snapshot ==")
rolled = os.path.join(ticket, "rolled-back.json")
for path, received, older in json.load(open(rolled, encoding="utf8")) if os.path.exists(rolled) else []:
    current = sha(read(path) or b"")
    if current == received:
        say("ok", path, "already the received content")
    elif current != older:
        say("keep", path, f"neither the older nor the received content ({current[:12]}): the author's newer version")
    elif blob(received) is None:
        problems.append("no blob for " + path)
        say("PROBLEM", path, problems[-1])
    else:
        say("restore", path, f"{older[:12]} -> {received[:12]} (an author change that was half here at snapshot time)")
        if apply:
            open(os.path.join(root, path), "wb").write(blob(received))
print("== arrived meanwhile, nothing to do ==")
for path, note in (
    (M + "🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🧠️gpu-context-and-meshes/🦀️.rs", "the author's version (22:51) replaced ours"),
    (M + "🖱️ui/🧬️contract/🚚️window-resource/🦀️.rs", "the author's version declares content_store itself"),
    (M + "🖱️ui/🧬️contract/🚚️window-resource/🧊️content-store/🦀️.rs", "the author's file replaced ours"),
    (M + "🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🧪️tests/🧊️canvas-content/🦀️.rs", "the author's file replaced ours"),
    ("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.toml", "the author's declaration of semio-framework-hash replaced ours"),
    ("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/👪️create-group/📦️packages/🦀️rust/Cargo.toml", "BIM 192 is the author's crate (22:59, with its sources)"),
):
    say("ok" if read(path) is not None else "PROBLEM", path, note)
    if read(path) is None:
        problems.append("missing " + path)

print("== bridge manifests ==")
record_path = os.path.join(ticket, "bridged-crates.json")
record = json.load(open(record_path, encoding="utf8")) if os.path.exists(record_path) else {}
names = set()
for path, block in record.get("inherited", []):
    if block in (read(path) or b"").decode():
        say("remove", path, "declaration " + block.strip().splitlines()[0])
for path, digest in record.items():
    if path == "inherited":
        continue
    current = read(path)
    if current is not None and sha(current) == digest:
        names.add(re.search(r'^name = "([^"]+)"', current.decode(), re.M)[1])
        say("remove", path)
    else:
        say("ok", path, "the author's manifest arrived" if current is not None else "already gone")
if apply and record:
    subprocess.run([sys.executable, "-I", os.path.join(ticket, "bridge-crates.py"), root, "remove"], check=True)

print("== Cargo locks ==")
for directory, folders, files in os.walk(root):
    folders[:] = [x for x in folders if x not in ("node_modules", "target", ".git", ".cache", ".🧬semio", "🗑️generated", "🌉️bridge")]
    if names and "Cargo.toml" in files:
        found = re.search(r'^name = "([^"]+)"', open(os.path.join(directory, "Cargo.toml"), encoding="utf8").read(), re.M)
        if found and found[1] in names:
            names.discard(found[1])
            say("ok", os.path.relpath(directory, root), "the author's crate has the bridge's name: a lock may name it")
locks = ["🌎️hub/Cargo.lock"]
for directory, folders, files in os.walk(root):
    folders[:] = [x for x in folders if x not in ("node_modules", "target", ".git", ".cache", ".🧬semio", "🗑️generated")]
    if "Cargo.lock" in files:
        path = os.path.relpath(os.path.join(directory, "Cargo.lock"), root)
        if path not in locks and any(f'name = "{name}"\n' in open(os.path.join(root, path), encoding="utf8").read() for name in names):
            locks.append(path)


def names_bridge(data):
    text = data.decode()
    return [name for name in names if f'name = "{name}"\n' in text]


for path in locks:
    say("resolve", path, f"names {len(names_bridge(read(path)))} bridge crates now")
    if apply:
        before = read(path)
        result = subprocess.run(["repo", "cargo", "--store=shared", "--configuration=prototype", "--", "update", "--workspace", "--manifest-path", os.path.join(root, path[:-len("Cargo.lock")] + "Cargo.toml")], env={**os.environ, "SEMIO_LANGUAGE": "en"}, capture_output=True, text=True, stdin=subprocess.DEVNULL)
        if result.returncode == 0 and not names_bridge(read(path)):
            say("ok", path, "resolved on the real tree")
        else:
            open(os.path.join(root, path), "wb").write(before)
            problems.append(f"lock left as it was, its refresh ended with exit {result.returncode}: {path}")

print(f"== {'applied' if apply else 'dry run'}: {len(problems)} problems ==")
for problem in problems:
    print("  " + problem)
if not os.path.exists(os.path.join(ticket, "🗑️generated", "snapshot-taken")):
    print("NOTE: no snapshot-taken yet: the running build still needs the bridges, apply later")
sys.exit(1 if problems else 0)
PY
