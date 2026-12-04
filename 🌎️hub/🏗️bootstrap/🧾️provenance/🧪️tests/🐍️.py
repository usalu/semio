"""🧾 Python oracle for the provenance test digests: hashes the fixture bytes itself, independent of the TypeScript owner.
Run `python3 🐍️.py` to verify, `python3 🐍️.py --write` to regenerate `🧫️digests/🔣️.json`."""
import hashlib, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
NAMES = ["component", "descriptor", "actor", "cargo", "policy", "compiler"]

def sha(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()

def compact(value):
    return json.dumps(value, separators=(",", ":"), ensure_ascii=False)

def build(fixture):
    bundle = sha(compact({"profiles": [{"id": fixture["profileId"], "generationId": fixture["generationId"]}], "packages": []}))
    pointer = sha(compact({"profileId": fixture["profileId"], "generationId": fixture["generationId"], "bundleSha256": bundle, "publicationRevision": fixture["revision"]}))
    return {"files": {name: sha(fixture["files"][name]) for name in NAMES}, "bundle": bundle, "pointer": pointer, "provenanceFile": pointer + ".json"}

if __name__ == "__main__":
    fixture = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
    rows = build(fixture)
    path = os.path.join(HERE, "🧫️digests", "🔣️.json")
    if "--write" in sys.argv:
        open(path, "w", encoding="utf-8").write(json.dumps(rows, indent=1, ensure_ascii=False) + "\n")
    elif json.load(open(path, encoding="utf-8")) != rows:
        sys.exit("provenance digest fixture differs from the oracle")
    assert len(set(rows["files"].values())) == len(NAMES) and rows["bundle"] != rows["pointer"]
    print("provenance oracle: %d file digests, bundle and pointer ok" % len(NAMES))
