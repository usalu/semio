"""📊️ Pass counts of the slider matrix: `fallback-summary.py <folder>`."""
import glob, json, os, sys

for path in sorted(glob.glob(f"{sys.argv[1]}/matrix-*.jsonl")):
    rows = [json.loads(line) for line in open(path)]
    after = [row.get("after") or {} for row in rows]
    notices = sum(1 for a in after if a.get("notices"))
    failed = sum(1 for a in after if any("could not be computed" in n for n in a.get("notices", [])))
    print(f"{os.path.basename(path)[7:-6]:18} runs={len(rows)} drawn={sum(bool(a.get('drawn')) for a in after)} clean={sum(bool(a.get('ok')) for a in after)} notice={notices} extension-failure={failed} driver-error={sum('error' in r for r in rows)}")
