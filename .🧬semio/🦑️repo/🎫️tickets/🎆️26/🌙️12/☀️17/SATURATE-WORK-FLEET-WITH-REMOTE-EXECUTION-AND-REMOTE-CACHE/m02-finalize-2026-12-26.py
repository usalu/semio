"""🧾️ Refines the classes of the saved comparison and writes the README of the backup folder.
Usage: python3 -I m02-finalize-2026-12-26.py <full-state.json>"""
import collections, datetime, glob, hashlib, json, os, sys

SAVE = os.path.expanduser("~/.local/share/semio/m02-before-restart-2026-12-26")
STORE = "/Users/Shared/semio-store/v1"
m = json.load(open(os.path.join(SAVE, "manifest.json")))
state = json.load(open(sys.argv[1]))
rows = {r[0]: r for r in state["rows"]}
wanted = {r["path"] for r in m["differing"]}
seen = collections.defaultdict(set)
for file in glob.glob(f"{STORE}/origins/*/segments/*.jsonl"):
    with open(file, encoding="utf-8", errors="replace") as handle:
        for line in handle:
            try:
                e = json.loads(line)
            except ValueError:
                continue
            if e.get("path") in wanted and e.get("sha256"):
                seen[e["path"]].add(e["sha256"])
for r in m["differing"]:
    head, mine, hub = r["head"], r["m02"]["sha256"], r["hub"]
    if head and head["operation"] == "put" and head["sha256"] == mine:
        r["class"], r["meaning"] = "h", "m02 holds the fleet head, the hub's file differs from it"
        r["hubContent"] = "gone" if not hub else "older version of the path" if hub["sha256"] in seen[r["path"]] else "not in the journals"
    elif r["class"] == "a" and not head and "git" not in r["knownIn"]:
        r["class"], r["meaning"] = "d", "no journal event for this path; the same bytes are a blob of the store"
    r["heldAs"] = os.path.join(SAVE, r["saved"])
m["classes"] = {"a": "m02 has an older version known for the path", "b": "m02 content unknown to the fleet and newer than the fleet head", "c": "m02 content unknown to the fleet, the fleet head is newer", "d": "path never published; only on m02", "h": "m02 equals the fleet head; only the hub differs"}
large = []
for x in m["notRead"]:
    row = rows.get(x["path"])
    x["differsBySize"] = bool(row and x["hub"] and row[3] != x["hub"]["bytes"])
    x["m02Sha256"] = None
with open(os.path.join(SAVE, "manifest.json"), "w") as handle:
    json.dump(m, handle, ensure_ascii=False, indent=1)
bad = 0
for r in m["differing"]:
    with open(os.path.join(SAVE, r["saved"]), "rb") as handle:
        bad += hashlib.sha256(handle.read()).hexdigest() != r["m02"]["sha256"]
for r in m["lostUnknown"]:
    with open(os.path.join(SAVE, r["saved"]), "rb") as handle:
        bad += hashlib.sha256(handle.read()).hexdigest() != r["sha256Saved"]
with open(os.path.join(SAVE, "README.md"), "w") as handle:
    handle.write("""# 💾️ g1-m02 before restart, 26 December 2026

EN: `manifest.json` lists every saved file. `differing[]`: `path` (relative to the worktree), `class` (see `classes`), `m02` and `hub` (`sha256`, `bytes`, `mtimeMs`; `hub` null means missing on the hub), `head` (latest journal event of the path), `saved` (m02's bytes, relative to this folder, sha256 verified). `lostUnknown[]`: versions the replica on m02 had already moved aside and that no journal knows (`path`, `writtenMs`, `saved`). `notRead[]`: files the read verb could not return, their bytes are NOT here. `hubOnly[]`: files only on the hub. `manifest-priority.json` is the earlier partial run for ✏️s, 🏢️semio-tech and 🌎️hub; prefer `manifest.json`. To restore one file, copy `saved` to `path`.

Query: `python3 -c "import json;[print(r['class'],r['path']) for r in json.load(open('manifest.json'))['differing'] if r['class'] in 'bcd']"`
""")
print("verification failures", bad, "of", len(m["differing"]) + len(m["lostUnknown"]))
C = collections.Counter(r["class"] for r in m["differing"])
print(C)
for c in "abcdh":
    R = [r for r in m["differing"] if r["class"] == c]
    print(c, len(R), collections.Counter(r["path"].split("/")[0] for r in R))
    if c == "h":
        print(collections.Counter((r["hubContent"], "/".join(r["path"].split("/")[:3])) for r in R).most_common(8))
    if c == "a":
        print([r["path"] for r in R])
print("notRead differing by size", [(x["path"], x["m02Bytes"], x["hub"] and x["hub"]["bytes"], x["m02MtimeMs"], x["reason"][:12]) for x in m["notRead"]])
