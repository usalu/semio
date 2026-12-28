"""🛟️ Independent model of what a worker does while it is behind: the identity of tool sources, which held group may run a request, when a put-off promotion is due, the offset of each worker and how many promotions a burst of edits costs.
Das unabhängige Modell eines Workers, der hinter dem Stand seines Baums liegt."""
import hashlib
import json
import sys
import unicodedata


def identity(files):
    return hashlib.sha256("".join(sorted({f"{unicodedata.normalize('NFC', row[0])}\0{row[1]}\n" for row in files})).encode()).hexdigest()


def choose(vectors, row):
    whole = [group for group in vectors["groups"] if all(name in group["kernels"] for name in vectors["needed"])]
    if row.get("wanted") is not None:
        return next((group["digest"] for group in whole if group["digest"] == row["wanted"]), None)
    need = row["need"]
    if need is None:
        return None
    if need == "any":
        return whole[0]["digest"] if whole else None
    return next((group["digest"] for group in vectors["groups"] if group["sources"].get(" ".join(need["entries"])) == need["sources"]), None)


def due(since, changed, now, offset, rule):
    return now - changed >= rule["quietMilliseconds"] + offset or now - since >= rule["maximumMilliseconds"] + offset


def burst(vectors):
    rule, plan = vectors["debounce"], vectors["burst"]
    since = changed = None
    seen, promoted = 0, []
    for now in range(0, plan["untilSeconds"] + 1, plan["stepSeconds"]):
        edits = sum(1 for at in plan["editsAtSeconds"] if at <= now)
        behind = edits > seen or since is not None
        if not behind:
            continue
        if since is None:
            since = changed = now * 1000
            seen = edits
        elif edits > seen:
            changed, seen = now * 1000, edits
        if due(since, changed, now * 1000, 0, rule):
            promoted.append(now)
            since = changed = None
    return promoted


if __name__ == "__main__":
    vectors = json.load(sys.stdin)
    spread = vectors["debounce"]["spreadMilliseconds"]
    json.dump({
        "identity": [identity(row["files"]) == identity(row["equals"]) for row in vectors["identity"]],
        "selection": [choose(vectors, row) for row in vectors["selection"]],
        "due": [due(row["sinceMs"], row["changedMs"], row["nowMs"], row["offsetMs"], vectors["debounce"]) for row in vectors["due"]],
        "offsets": [int(hashlib.sha256(origin.encode()).hexdigest()[:8], 16) % spread for origin in vectors["origins"]],
        "burst": burst(vectors),
        "behind": ["run" if row["proven"] else "refuse" if row["others"] and not row["pinned"] else "wait" for row in vectors["behind"]],
    }, sys.stdout)
