import json, pathlib

here = pathlib.Path(__file__).parent
policy = json.loads((here / ".." / "🧬️schema" / "🔣️.json").read_text())["$defs"]["Policy"]["const"]
data = json.loads((here / "🔣️.json").read_text())

def scope(case):
    env, probe = case["environment"], case["probe"]
    if not (env["pin"] or env["digest"]):
        return "none"
    owner = env["owner"]
    parts = owner.split(":") if owner else []
    if len(parts) != 2 or not all(p.isdigit() and not p.startswith("0") for p in parts):
        return "ownerAbsent"
    pid, start = int(parts[0]), int(parts[1])
    seen = probe["starts"][str(pid)]
    if seen == "gone" or (seen != "unknown" and abs(seen - start) > 3000):
        return "ownerGone"
    if seen == "unknown":
        return "ownerUnknown"
    if pid in (probe["own"]["pid"], probe["parent"]):
        return "inherit"
    chain = probe["ancestors"][: policy["ancestryLimit"]]
    return "ownerUnknown" if not chain else "inherit" if pid in chain else "notAncestor"

def reach(argv):
    own = argv[: argv.index("--")] if "--" in argv else argv
    words = [w for w in own if not w.startswith("--")]
    verb = (words[1] if words[:1] == ["repo"] else words[0]) if words else ""
    verb = verb if verb else ""
    return verb not in policy["unbounded"]["verbs"] and not any(w in policy["unbounded"]["flags"] for w in own)

bad = [c["name"] for c in data["cases"] if scope(c) != c["expected"]] + [c["name"] for c in data["reach"] if reach(c["argv"]) != c["expected"]]
if bad:
    print("disagree:", bad)
    raise SystemExit(1)
print(f"{len(data['cases'])} scope cases and {len(data['reach'])} reach cases agree")
