"""🧭️ Read only: per file, which side wins when sync is switched on, and why. Rows come from the state checkpoint, the other side from the journals of the store.

Usage (from the worktree root): python3 -I <this file> [store-root]
The paths are those of `fate.json` next to this file. Nothing is written except temporary merge inputs under TMPDIR.
"""
import collections, datetime, glob, hashlib, json, os, struct, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
STORE = sys.argv[1] if len(sys.argv) > 1 else "/Volumes/semio-store"
WINDOW = datetime.datetime(2026, 12, 21, 12, 0).timestamp()
PATHS = [row[0] for row in json.load(open(os.path.join(HERE, "fate.json")))]


def rows(checkpoint):
    """📇️ Path to (content, flags) of every live row."""
    with open(checkpoint, "rb") as handle:
        data = handle.read()
    count = struct.unpack("<4I", data[16:32])[3]
    payload = struct.unpack("<Q", data[32:40])[0]
    start = len(data) - payload
    for entry in (32, 40, 48):
        table = data[start:start + entry * count]
        parts = [(table[i * entry:(i + 1) * entry - 8].split(b"\0")[0].decode("latin-1"), struct.unpack("<Q", table[(i + 1) * entry - 8:(i + 1) * entry])[0]) for i in range(count)]
        if sum(length for _, length in parts) + entry * count == payload:
            break
    at, position = {}, start + entry * count
    for name, length in parts:
        at[name] = data[position:position + length]
        position += length
    starts = struct.unpack("<%dd" % (len(at["book.starts"]) // 8), at["book.starts"])
    lengths = struct.unpack("<%dH" % (len(at["book.lengths"]) // 2), at["book.lengths"])
    found = {}
    for index, flag in enumerate(at["files.flags"]):
        if flag & 1:
            path = at["book.pages"][int(starts[index]):int(starts[index]) + lengths[index]].decode("utf8", "replace")
            found[path] = at["files.sha"][32 * index:32 * index + 32].hex()
    return found


def events(wanted):
    """📒️ The put events of the wanted paths since the window, oldest first."""
    found = collections.defaultdict(list)
    for segment in glob.glob(os.path.join(STORE, "v1/origins/*/segments/*.jsonl")):
        if os.path.getmtime(segment) < WINDOW:
            continue
        origin = segment.split("/")[-3]
        with open(segment, "rb") as handle:
            for line in handle:
                try:
                    event = json.loads(line)
                except ValueError:
                    continue
                if event.get("path") in wanted and event.get("operation") == "put":
                    event["origin"] = origin
                    found[event["path"]].append(event)
    for entries in found.values():
        entries.sort(key=lambda event: event["hlc"])
    return found


def committed(paths):
    """🌿️ The content of each path in git HEAD."""
    process = subprocess.Popen(["git", "--no-optional-locks", "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    found = {}
    for path in paths:
        process.stdin.write(("HEAD:" + path + "\n").encode())
        process.stdin.flush()
        header = process.stdout.readline().split()
        if len(header) == 3 and header[1] == b"blob":
            found[path] = hashlib.sha256(process.stdout.read(int(header[2]))).hexdigest()
            process.stdout.read(1)
    process.stdin.close()
    return found


def blob(sha):
    """🫙️ The bytes of a store blob, if it is there."""
    path = os.path.join(STORE, "v1/blobs", sha[:2], sha)
    if not os.path.exists(path):
        return None
    with open(path, "rb") as handle:
        return handle.read()


def merged(base, ours, theirs):
    """🔀️ `git merge-file` of three byte strings: `clean` or `conflict`."""
    with tempfile.TemporaryDirectory() as folder:
        files = []
        for name, content in (("ours", ours), ("base", base), ("theirs", theirs)):
            files.append(os.path.join(folder, name))
            with open(files[-1], "wb") as handle:
                handle.write(content)
        return "clean" if subprocess.run(["git", "merge-file", "-p", *files], capture_output=True).returncode == 0 else "conflict"


def judge(disk, row, head, path):
    """⚖️ (winner, why) by the rules of follow and publish."""
    if disk is None:
        return "theirs", "no file here: the newest version is written"
    if disk == head:
        return "same", "both sides hold the same content"
    if disk == row:
        return "theirs", "unchanged known version: replaced without a copy"
    if row == head:
        return "ours", "the row holds their content: ours is an edit on top and is published"
    base, theirs = blob(row) if row else None, blob(head)
    if base is None or theirs is None:
        return "open", "base or incoming content is not in the store"
    with open(path, "rb") as handle:
        ours = handle.read()
    if merged(base, ours, theirs) == "clean":
        return "merge", "their change since the row is merged into ours; ours is copied to lost/"
    return "ours", "the merge clashes: theirs goes to lost/, ours is published"


row_of, history, head_of = rows(".cache/f/state.ckp"), events(set(PATHS)), committed(PATHS)
totals, lines = collections.Counter(), []
for path in PATHS:
    disk = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.isfile(path) else None
    entries = history.get(path, [])
    if not entries:
        totals["open"] += 1
        lines.append((path, "open", "no event since the window", "-", "-"))
        continue
    last = entries[-1]
    winner, why = judge(disk, row_of.get(path), last["sha256"], path)
    source = "%s %s%s" % (last["origin"], datetime.datetime.fromtimestamp(int(last["hlc"].split("-")[0]) / 1000).strftime("%H:%M:%S"), ", committed text" if last["sha256"] == head_of.get(path) else "")
    undone = "-"
    if last["sha256"] == head_of.get(path):
        replaced = next((event.get("base") for event in entries if event["sha256"] == last["sha256"] and event.get("base") not in (None, last["sha256"])), None)
        undone = "no" if replaced else "nothing replaced in the window"
    elif any(event["sha256"] == head_of.get(path) for event in entries):
        undone = "a later version followed the committed text"
    totals[winner] += 1
    lines.append((path, winner, why, source, undone))
print("Checked %s: %s\n" % (datetime.datetime.now().strftime("%Y-%m-%d %H:%M"), ", ".join("%s %d" % item for item in sorted(totals.items()))))
print("| file | wins | why | newest remote | revert undone |\n|---|---|---|---|---|")
for line in lines:
    print("| `%s` | %s | %s | %s | %s |" % line)
