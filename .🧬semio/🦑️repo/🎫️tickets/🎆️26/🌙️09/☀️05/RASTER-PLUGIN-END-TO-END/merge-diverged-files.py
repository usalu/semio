"""🪢️ Merges files edited here and published by another machine at the same time, from their closest published ancestor; a clean merge goes to the private copy and, with `--apply`, to the checkout."""
import collections, glob, hashlib, json, os, subprocess, sys, tempfile

ROOT, COPY, STORE = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]), "/Volumes/semio-store/v1"
APPLY = "--apply" in sys.argv
paths = {path for path in json.load(open(f"{COPY}/.kept.json")) if not path.startswith("unavailable ")}
history = collections.defaultdict(list)
for segment in glob.glob(f"{STORE}/origins/*/segments/*.jsonl"):
    for line in open(segment, encoding="utf-8", errors="ignore"):
        try:
            event = json.loads(line)
        except ValueError:
            continue
        if event.get("path") in paths:
            history[event["path"]].append((event["hlc"], segment.split("/")[-3], event["operation"], event.get("sha256"), event.get("base")))


def blob(sha):
    try:
        data = open(f"{STORE}/blobs/{sha[:2]}/{sha}", "rb").read()
        return data if hashlib.sha256(data).hexdigest() == sha else None
    except (OSError, TypeError):
        return None


def distance(left, right):
    return sum(1 for line in subprocess.run(["diff", left, right], capture_output=True).stdout.splitlines() if line[:1] in b"<>")


for path in sorted(paths):
    events = sorted(history[path])
    _, origin, operation, sha, _ = events[-1]
    head, local = blob(sha), open(f"{ROOT}/{path}", "rb").read() if os.path.exists(f"{ROOT}/{path}") else None
    if operation != "put" or head is None or local is None or local == head or origin == "g1-m18":
        print("skipped", origin, operation, "head unreadable" if head is None else "", path[-90:])
        continue
    with tempfile.TemporaryDirectory() as folder:
        write = lambda name, data: open(f"{folder}/{name}", "wb").write(data) and f"{folder}/{name}"
        mine, theirs = write("mine", local), write("theirs", head)
        ancestors = [data for data in (blob(known) for known in {event[3] for event in events[:-1]} | {event[4] for event in events}) if data]
        if not ancestors:
            print("no ancestor", origin, path[-90:])
            continue
        base = min((write(f"base{index}", data) for index, data in enumerate(ancestors)), key=lambda name: distance(name, mine))
        merged = subprocess.run(["git", "merge-file", "-p", "-q", mine, base, theirs], capture_output=True)
        print("CONFLICT" if merged.returncode else "clean", origin, f"ours {distance(base, mine)} theirs {distance(base, theirs)}", path[-100:])
        if merged.returncode or path.endswith("Cargo.lock"):
            continue
        targets = [COPY] + ([ROOT] if APPLY and open(f"{ROOT}/{path}", "rb").read() == local else [])
        for target in targets:
            open(f"{target}/{path}", "wb").write(merged.stdout)
