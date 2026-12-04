"""🗜️ Independent oracle for book compaction: replays the fixture steps on plain per-path state and prints, per case, whether compaction is due, the path counts before and after, and the paths in their new id order."""
import json, sys

REALM = (".cache/f/index/",)


def realm(path):
    return path == ".cache/f/index-base" or path.startswith(REALM)


def play(case):
    order, files, manifest, queue, fold, directory = [], {}, set(), {}, set(), set()
    known = set()

    def intern(path):
        if path not in known:
            known.add(path)
            order.append(path)

    for step in case["steps"]:
        op, path = step["op"], step["path"]
        if op in ("forget", "unqueue", "undir") and path not in known:
            continue
        intern(path)
        if op in ("put", "link", "delete"):
            files[path] = op
            if op != "delete" and not realm(path):
                fold.add(path)
            else:
                fold.discard(path)
        elif op == "forget":
            files.pop(path, None)
            fold.discard(path)
        elif op in ("queue", "park"):
            manifest.add(path)
            queue[path] = op
        elif op == "unqueue":
            queue.pop(path, None)
        elif op == "dir":
            directory.add(path)
        elif op == "undir":
            directory.discard(path)
    live = [p for p in order if p in files or p in manifest or p in queue or p in fold or p in directory]
    rule = case["rule"]
    before, after = len(order), len(live)
    due = before >= rule["minimumPaths"] and before - after >= before * rule["deadShare"]
    return due, before, after if due else before, live if due else order


cases = json.load(open(sys.argv[1], encoding="utf8"))["cases"]
for index, case in enumerate(cases):
    due, before, after, paths = play(case)
    print(f"case:{index}:{str(due).lower()}:{before}:{after}")
    for position, path in enumerate(paths):
        print(f"path:{index}:{position}:{json.dumps(path)}")
