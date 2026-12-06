"""📊 Unit work of a two-agent bench run, attributed by the Cargo lane(s) the run printed (CARGO_TARGET_DIR) inside its own window: lookups, compiles (miss), restores (local-hit, fleet-hit), and crates compiled more than once (same crate and target).
usage: bench-lanes.py <bench.json> <lane,lane> <lookups.jsonl>..."""
import json, os, sys, collections
bench = json.load(open(sys.argv[1])); lanes = set(sys.argv[2].split(","))
end = os.path.getmtime(sys.argv[1]) * 1000; start = end - bench["wallMs"] - 2000
rows = [json.loads(l) for f in sys.argv[3:] for l in open(f) if l.strip()]
rows = [r for r in rows if r["lane"] in lanes and start <= r["atMs"] <= end]
out = collections.Counter(r.get("outcome") for r in rows)
miss = [r for r in rows if r.get("outcome") == "miss"]
per = collections.Counter((r["crate"], r.get("values", {}).get("args.target", "host"), r["key"]) for r in miss)
crates = collections.Counter((r["crate"], r.get("values", {}).get("args.target", "host")) for r in miss)
print(json.dumps({"mode": bench["mode"], "lanes": sorted(lanes), "wallMin": round(bench["wallMs"] / 60000, 1), "peakRssMegabytes": bench["peakRssMegabytes"], "cargoProcesses": bench["cargoProcesses"], "lookups": len(rows), "outcomes": dict(out), "compiledUnits": len(miss), "sameKeyRecompiles": sum(n - 1 for n in per.values()), "cratesCompiledTwiceOrMore": sum(1 for n in crates.values() if n > 1)}))
