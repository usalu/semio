"""📏️ Read-only: matches the release unit census against the compiler telemetry of this machine. Run: python3 -I release-plan-telemetry.py <units.json>"""
import json, sys, collections, re, statistics
ROOT = "/Users/ueli/Documents/semio"
seen = collections.defaultdict(list)
for line in open(ROOT + "/.cache/b/r/m/build-telemetry/units-darwin-arm64.jsonl"):
    try: row = json.loads(line)
    except ValueError: continue
    parts = row["key"].split("|")
    if len(parts) == 4: seen[tuple(parts)].append(row)
groups = collections.Counter((k[1], k[2]) for k in seen)
for group, count in groups.most_common(12):
    rows = [v[-1] for k, v in seen.items() if (k[1], k[2]) == group]
    print(group, "units", count, "wall s sum %.0f median %.1f" % (sum(r["wallMs"] for r in rows) / 1000, statistics.median(r["wallMs"] for r in rows) / 1000), "output GiB %.2f" % (sum(r["outputBytes"] for r in rows) / 2**30), "peak MiB p99 %.0f max %.0f" % (sorted(r["peakRssBytes"] for r in rows)[int(count * .99)] / 2**20, max(r["peakRssBytes"] for r in rows) / 2**20))
census = json.load(open(sys.argv[1]))
names = {}
for item in census:
    for unit in item.get("units", []):
        package = re.sub(r".*[#/]", "", unit[0].split("#")[0] if "#" not in unit[0] else unit[0])
        match = re.search(r"#(?:([^@#]+)@)?([^@#]*)$", unit[0])
        name = match.group(1) or unit[0].split("#")[0].rstrip("/").split("/")[-1]
        names[tuple([unit[0], unit[1], unit[2], tuple(unit[3])])] = (name, unit[1], unit[2])
crates = {(n, t): p for n, t, p in names.values()}
by_crate = collections.defaultdict(dict)
for (crate, target, profile, kind), rows in seen.items():
    by_crate[(crate.split("@")[-1].split("#")[0], target)][profile] = rows[-1]
want = [p for p in names.values()]
for platform, label in (("wasm32-wasip2", "wasm"), ("host", "host")):
    mine = [u for u in want if u[2] == platform]
    for target in ([platform] if platform != "host" else ["host", "aarch64-apple-darwin"]):
        pass
    found = collections.defaultdict(list)
    for name, target_name, _ in mine:
        for key in (target_name, target_name.replace("-", "_")):
            for (crate, target), profiles in ((k, v) for k, v in by_crate.items() if k[0] == key):
                for profile, row in profiles.items():
                    if (target == platform) or (platform == "host" and target in ("host", "aarch64-apple-darwin")):
                        found[profile].append(row)
    print(label, "census units", len(mine))
    for profile, rows in sorted(found.items(), key=lambda x: -len(x[1]))[:6]:
        print("   seen with profile", profile, len(rows), "wall s", round(sum(r["wallMs"] for r in rows) / 1000), "output GiB %.2f" % (sum(r["outputBytes"] for r in rows) / 2**30), "max peak MiB %.0f" % (max(r["peakRssBytes"] for r in rows) / 2**20))
