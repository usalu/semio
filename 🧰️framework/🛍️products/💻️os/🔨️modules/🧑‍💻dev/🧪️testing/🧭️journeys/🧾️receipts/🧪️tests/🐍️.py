"""🐍️ Independent oracle of the resume and attribution decision table of receipts: re-derives every decision vector, every fault attribution, the phase and step extraction and every campaign round (which cases run, the status, attribution and attempts afterwards, the exit code) from the language-neutral fixture alone, and prints each vector it disagrees with."""
import json, pathlib, re, sys

here = pathlib.Path(__file__).parent
fx = json.loads((here / "🧫️fixtures" / "🔣️.json").read_text())
schema = json.loads((here.parent / "🧬️schema" / "🔣️.json").read_text())
policy = schema["definitions"]["Policy"]["const"]
ceiling = fx["maximumAttempts"]
assert ceiling == policy["maximumAttempts"]


def decide(lookup, identity, options):
    if options.get("fresh"): return "run-fresh"
    if lookup["state"] != "found": return "run-" + lookup["state"]
    r = lookup["receipt"]
    if (r["sourceDigest"], r["publicationDigest"]) != (identity["sourceDigest"], identity["publicationDigest"]): return "run-stale"
    if r["status"] == "passed": return "keep-passed"
    if r["status"] == "cancelled": return "run-cancelled"
    if r["attribution"] == "transport": return "keep-exhausted" if r["attempts"] >= ceiling else "run-transport"
    return "run-product" if options.get("retryProduct") else "keep-product"


def attribute(kind, tail, steps):
    if kind == "passed": return "none"
    if kind == "cancelled": return "cancelled"
    low = tail.lower()
    if any(s in low for s in policy["productSignatures"]): return "product"
    if any(s in low for s in policy["transportSignatures"]): return "transport"
    return "transport" if steps == 0 else "product"


def steps_of(tail):
    return [l.strip() for l in tail.split("\n") if re.search(r"\b\d+/\d+\b", l.strip())][: policy["maximumSteps"]]


def phases_of(tail):
    sums = {}
    for l in tail.split("\n"):
        m = re.fullmatch(policy["phaseLinePrefix"] + r" (\w+)=(\d+)", l.strip())
        if m: sums[m[1]] = sums.get(m[1], 0) + int(m[2])
    return sums


failures = []
for v in fx["decisions"]:
    got = decide(v["lookup"], v["identity"], v["options"])
    if got != v["action"]: failures.append(["decision", v["name"], got])
for v in fx["attributions"]:
    got = attribute(v["kind"], v["tail"], v["steps"])
    if got != v["attribution"]: failures.append(["attribution", v["name"], got])
ph = fx["phases"]
seen = phases_of(ph["tail"])
scenario = round(ph["seconds"] * 1000) - seen.get("browserStartupMs", 0) - seen.get("previewSuspendedMs", 0)
got = {**seen, "scenarioMs": scenario, "admissionWaitMs": round(ph["waitSeconds"] * 1000)}
if got != ph["expected"]: failures.append(["phases", got])
if steps_of(fx["steps"]["tail"]) != fx["steps"]["expected"]: failures.append(["steps"])

for camp in fx["campaigns"]:
    ids = [c["id"] for c in camp["cases"]]
    digest = dict(camp["sources"])
    store = {i: ("corrupt" if camp.get("seed", {}).get(i) == "corrupt" else None) for i in ids}
    for index, rnd in enumerate(camp["rounds"]):
        for i in rnd.get("sourceChange", []): digest[i] = str(index) + camp["sources"][i][1:]
        opts = rnd["options"]
        ran = []
        for i in ids:
            entry = store[i]
            lookup = {"state": "missing"} if entry is None else {"state": "corrupt"} if entry == "corrupt" else {"state": "found", "receipt": entry}
            action = decide(lookup, {"sourceDigest": digest[i], "publicationDigest": rnd["publication"]}, opts)
            if not action.startswith("run-"): continue
            ran.append(i)
            same = isinstance(entry, dict) and (entry["sourceDigest"], entry["publicationDigest"]) == (digest[i], rnd["publication"])
            attempts = entry["attempts"] + 1 if same and entry["status"] != "passed" and not opts.get("fresh") else 1
            if rnd.get("abort"): kind, tail = "cancelled", ""
            elif i in rnd["outcomes"]: kind, tail = rnd["outcomes"][i]["kind"], rnd["outcomes"][i]["tail"]
            else: kind, tail = "failed", ""
            attr = attribute(kind, tail, len(steps_of(tail)))
            store[i] = {"status": kind, "attribution": attr, "attempts": attempts, "sourceDigest": digest[i], "publicationDigest": rnd["publication"]}
        tag = [camp["name"], index, rnd["note"]]
        if ran != rnd["ran"]: failures.append([*tag, "ran", ran])
        statuses = {i: store[i]["status"] for i in ids}
        if statuses != rnd["statuses"]: failures.append([*tag, "statuses", statuses])
        if {i: store[i]["attribution"] for i in ids} != rnd["attributions"]: failures.append([*tag, "attributions"])
        if {i: store[i]["attempts"] for i in ids} != rnd["attempts"]: failures.append([*tag, "attempts", {i: store[i]["attempts"] for i in ids}])
        if (0 if all(s == "passed" for s in statuses.values()) else 1) != rnd["exitCode"]: failures.append([*tag, "exit"])

print(json.dumps({"failures": failures}, ensure_ascii=False))
sys.exit(1 if failures else 0)
