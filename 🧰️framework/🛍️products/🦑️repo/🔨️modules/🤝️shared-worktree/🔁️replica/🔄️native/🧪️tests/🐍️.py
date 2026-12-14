"""🐍️ Oracle of the native binary rules with the standard library only: the snapshot names of the targets and the sha256 vectors of the fixture (hashlib), the same file `🦀️.rs` plays."""
import hashlib, json, pathlib

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🔣️.json").read_text())
for row in fixture["targets"]:
    name = f"bin/repo-{row['os']}-{row['arch']}" + (".exe" if row["os"] == "win32" else "")
    assert name == row["name"], (row, name)
for row in fixture["digests"]:
    assert hashlib.sha256(row["text"].encode()).hexdigest() == row["sha256"], row
schema = json.loads((pathlib.Path(__file__).parent.parent / "🧬️schema" / "🔣️.json").read_text())
maximum_age = schema["definitions"]["Publication"]["const"]["maximumAgeMilliseconds"]


def upgrade(case):
    rows = [row for row in case["records"] if row["target"] == case["target"]]
    held = [row for row in rows if case["nowMs"] - row["publishedAtMs"] <= maximum_age]
    if not held:
        return "none", None
    top = sorted(held, key=lambda row: (-row["publishedAtMs"], row["sha256"]))[0]
    have = case["installed"]
    if have["sha256"] == top["sha256"]:
        return "current", None
    if top["sourceDigest"] is not None and have["sourceDigest"] == top["sourceDigest"]:
        named = next((row for row in rows if row["sha256"] == have["sha256"]), None)
        mine = named is not None and named.get("publisher", "g1-m01") == top.get("publisher", "g1-m01") and named["sourceDigest"] == top["sourceDigest"] and top["publishedAtMs"] > named["publishedAtMs"]
        return ("stage", top["sha256"]) if mine else ("current", None)
    own = [row["publishedAtMs"] for row in rows if row["sha256"] == have["sha256"]]
    baseline = own[0] if own else (have["mtimeMs"] or 0)
    return ("current", None) if top["publishedAtMs"] <= baseline else ("stage", top["sha256"])


for case in fixture["upgrade"]:
    assert upgrade(case) == (case["expect"]["action"], case["expect"]["sha256"]), case["name"]
bootstrap = schema["definitions"]["Publication"]["const"]["bootstrap"]
for case in fixture["bootstrap"]:
    digest = case["sourceDigest"]
    name = "bin/repo-" + case["target"] + (".exe" if case["target"].startswith("win32") else "")
    entry = None if digest is None else "/".join(bootstrap["directory"] + [digest])
    assert entry == case["entry"], case["name"]
    assert (None if digest is None else bootstrap["files"] + "/" + name) == case["binary"], case["name"]
    assert ([] if digest is None else [name]) == case["files"], case["name"]
print("native oracle: all vectors agree")
