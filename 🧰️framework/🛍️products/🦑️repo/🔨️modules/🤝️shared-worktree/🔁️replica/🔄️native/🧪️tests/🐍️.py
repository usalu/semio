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
    held = [row for row in rows if row["promoted"] and not row["withdrawn"] and case["nowMs"] - row["publishedAtMs"] <= maximum_age]
    if not held:
        return "none", None
    top = sorted(held, key=lambda row: (-row["publishedAtMs"], row["sha256"]))[0]
    have = case["installed"]
    if have["sha256"] == top["sha256"]:
        return "current", None
    if any(row["withdrawn"] and row["sha256"] == have["sha256"] for row in rows):
        return "stage", top["sha256"]
    if top["sourceDigest"] is not None and have["sourceDigest"] == top["sourceDigest"]:
        named = next((row for row in rows if row["sha256"] == have["sha256"]), None)
        mine = named is not None and named.get("publisher", "g1-m01") == top.get("publisher", "g1-m01") and named["sourceDigest"] == top["sourceDigest"] and top["publishedAtMs"] > named["publishedAtMs"]
        return ("stage", top["sha256"]) if mine else ("current", None)
    own = [row["publishedAtMs"] for row in rows if row["sha256"] == have["sha256"]]
    baseline = own[0] if own else (have["mtimeMs"] or 0)
    return ("current", None) if top["publishedAtMs"] <= baseline else ("stage", top["sha256"])


POLICY = schema["definitions"]["Publication"]["const"]
def hold(case):
    if case["rebaselineAgeMs"] is not None and case["rebaselineAgeMs"]<POLICY["rebaselineHoldMaximumMilliseconds"]: return "rebaseline"
    if case["uptimeMs"]<POLICY["takeoverDwellMilliseconds"]: return "dwell"
    if max(0,case["nowMs"]-case["topPublishedAtMs"])<POLICY["takeoverQuietMilliseconds"]: return "quiet"
    return None
for case in fixture["hold"]:
    assert hold(case)==case["expect"], case["name"]
def due(case):
    return (not case["promoted"] and case["running"] is not None and case["running"]==case["sha256"] and case["healthy"] and case["rebaselineAgeMs"] is None and case["uptimeMs"]>=POLICY["promotionDwellMilliseconds"])
for case in fixture["verify"]:
    assert due(case)==case["expect"], case["name"]
def proof(case):
    text = "\0".join(["promotion/v1", case["target"], case["sha256"], case["sourceDigest"] or "", case["flight"], str(case["promotedAtMs"])])
    return hashlib.sha256(text.encode()).hexdigest()
for case in fixture["proof"]:
    assert proof(case) == case["proof"], case["name"]
MEMBERS = {"version", "target", "sha256", "sourceDigest", "flight", "promotedAtMs", "proof"}
def holds(record, marker):
    if not isinstance(marker, dict) or set(marker) != MEMBERS or marker["version"] != 1:
        return False
    if (marker["target"], marker["sha256"], marker["sourceDigest"]) != (record["target"], record["sha256"], record["sourceDigest"]):
        return False
    return marker["proof"] == proof(marker)
for case in fixture["promotion"]:
    assert holds(case["record"], case["marker"]) == case["holds"], case["name"]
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
def prune(case):
    rows = sorted(case["records"], key=lambda row: (-row["publishedAtMs"], row["sha256"]))
    kept = rows[:case["keep"]]
    promoted = next((row for row in rows if row["promoted"] and not row["withdrawn"]), None)
    if promoted is not None and promoted not in kept:
        kept.append(promoted)
    return [row["sha256"] for row in kept]
for case in fixture["prune"]:
    assert prune(case) == case["kept"], case["name"]
WITHDRAWAL = {"version", "target", "sha256", "reason", "by", "withdrawnAtMs"}
WITHDRAWAL_POLICY = POLICY["withdrawal"]
def withdrawn(record, marker):
    if not isinstance(marker, dict) or set(marker) != WITHDRAWAL or marker["version"] != 1:
        return False
    if not isinstance(marker["reason"], str) or not 0 < len(marker["reason"]) <= WITHDRAWAL_POLICY["maximumReasonCharacters"]:
        return False
    if not isinstance(marker["by"], str) or not 0 < len(marker["by"]) <= 128 or not isinstance(marker["withdrawnAtMs"], int) or marker["withdrawnAtMs"] < 1:
        return False
    return (marker["target"], marker["sha256"]) == (record["target"], record["sha256"])
for case in fixture["withdrawal"]:
    assert withdrawn(case["record"], case["marker"]) == case["holds"], case["name"]
print("native oracle: all vectors agree")
