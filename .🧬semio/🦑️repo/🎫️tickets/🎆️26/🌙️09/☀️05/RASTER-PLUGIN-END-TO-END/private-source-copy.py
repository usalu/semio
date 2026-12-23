"""🪞️ Clones the checkout outside the replicated tree and lays the newest published versions over files this machine has not applied yet; local edits always win and nothing is written back."""
import collections, ctypes, glob, hashlib, json, os, shutil, sys

SOURCE, TARGET, STORE = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]), "/Volumes/semio-store/v1"
SHARED = (".cache", "node_modules")
SKIP = (".git", ".🧬semio", ".nx", ".attempts", ".exit")
LAID = ("🧰️framework/", "✏️s/", "🌎️hub/", "♻️mit-bestand/", ".cargo/", "Cargo", "package.json", "rust-toolchain", "bun", "📋️")
OWN = json.load(open(f"{SOURCE}/.cache/f/machine.json")).get("originId", "g1-m18")
clone = ctypes.CDLL(None, use_errno=True).clonefile


def digest(path):
    try:
        return hashlib.sha256(open(path, "rb").read()).hexdigest()
    except OSError:
        return None


assert not TARGET.startswith(SOURCE + "/") and not os.path.exists(TARGET)
os.makedirs(TARGET)
for name in os.listdir(SOURCE):
    if name in SKIP:
        continue
    if name in SHARED:
        os.symlink(f"{SOURCE}/{name}", f"{TARGET}/{name}")
    elif clone(f"{SOURCE}/{name}".encode(), f"{TARGET}/{name}".encode(), 1):
        raise OSError(ctypes.get_errno(), name)
history = collections.defaultdict(list)
for segment in glob.glob(f"{STORE}/origins/*/segments/*.jsonl"):
    origin = segment.split("/")[-3]
    for line in open(segment, encoding="utf-8", errors="ignore"):
        try:
            event = json.loads(line)
        except ValueError:
            continue
        if event.get("path", "").startswith(LAID) and "🗑️generated" not in event["path"]:
            history[event["path"]].append((event["hlc"], origin, event["operation"], event.get("sha256"), event.get("base")))
count, kept = collections.Counter(), []
for path, events in history.items():
    events.sort(key=lambda event: event[0])
    _, origin, operation, sha, base = events[-1]
    target, local = f"{TARGET}/{path}", digest(f"{TARGET}/{path}")
    if origin == OWN or operation not in ("put", "delete") or (local == sha if operation == "put" else local is None):
        continue
    known = {event[3] for event in events[:-1]} | {event[4] for event in events}
    if local is not None and local not in known:
        kept.append(path)
        continue
    if operation == "delete":
        os.remove(target)
        count["removed"] += 1
        continue
    blob = f"{STORE}/blobs/{sha[:2]}/{sha}"
    if digest(blob) != sha:
        count["blob unavailable"] += 1
        kept.append("unavailable " + path)
        continue
    os.makedirs(os.path.dirname(target), exist_ok=True)
    shutil.copyfile(blob, target)
    count["updated" if local else "added"] += 1
print(dict(count), "local versions kept:", len(kept))
json.dump(sorted(kept), open(f"{TARGET}/.kept.json", "w"), ensure_ascii=False, indent=1)
