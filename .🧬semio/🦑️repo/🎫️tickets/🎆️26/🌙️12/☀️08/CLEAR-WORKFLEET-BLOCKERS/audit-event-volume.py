#!/usr/bin/env python3
# 📊 Tallies replica journal events (origins/*/segments/*.jsonl) inside a time window by origin, kind, directory prefix and path; read-only.
import json, os, re, sys, glob, collections

STORE = "/Users/Shared/semio-store/v1"
NOW_MS = int(sys.argv[1])
WINDOW_MS = int(sys.argv[2]) if len(sys.argv) > 2 else 3600000
CUT = NOW_MS - WINDOW_MS
OUT = sys.argv[3] if len(sys.argv) > 3 else "/tmp/unused"

HLC = re.compile(rb'"hlc":"(\d+)-\d+-([^"]+)"')

by_origin = collections.Counter()
by_origin_bytes = collections.Counter()
by_op = collections.Counter()
by_origin_op = collections.Counter()
by_dir2 = collections.Counter()
by_dir4 = collections.Counter()
by_path = collections.Counter()
by_path_bytes = collections.Counter()
by_path_origins = collections.defaultdict(set)
by_minute = collections.Counter()
bad = 0
total_lines = 0
window_lines = 0
seen_files = 0

def classify(path):
    parts = path.split("/")
    low = [p.lower() for p in parts]
    cats = []
    if any(p in ("🗑️generated", "🗑generated") for p in parts):
        cats.append("ticket-generated")
    if "node_modules" in parts:
        cats.append("node_modules")
    if any(p == "target" or p.startswith("target-") or p.startswith("target.") for p in low):
        cats.append("target-dir")
    if any(p in ("dist", "dist-ssr", "bazel-out", "build", ".nx", "out", "distribution") for p in low) or any(p.endswith("/dist") for p in low):
        cats.append("build-output")
    if any(p.startswith(".cache") or p.endswith("cache") or p == "__pycache__" or p == ".venv" or p == ".pytest_cache" or p == ".mypy_cache" for p in low) or ".nx/" in path:
        cats.append("cache")
    if any(p.endswith(".log") or ".log." in p or p == "logs" for p in low):
        cats.append("log")
    if any(p.endswith((".rlib", ".rmeta", ".wasm", ".o", ".d", ".a", ".so", ".dylib", ".pdb")) for p in low):
        cats.append("binary-artifact")
    return cats

for seg in glob.glob(os.path.join(STORE, "origins", "*", "segments", "*.jsonl")):
    if os.path.basename(seg).startswith("._"):
        continue
    seen_files += 1
    dir_origin = seg.split("/origins/")[1].split("/")[0]
    with open(seg, "rb") as fh:
        for raw in fh:
            total_lines += 1
            m = HLC.search(raw)
            if not m:
                bad += 1
                continue
            ms = int(m.group(1))
            if ms < CUT or ms > NOW_MS + 60000:
                continue
            window_lines += 1
            try:
                ev = json.loads(raw)
            except Exception:
                bad += 1
                continue
            origin = m.group(2).decode("utf-8", "replace")
            op = ev.get("operation", "?")
            path = ev.get("path", "")
            nbytes = int(ev.get("bytes") or 0)
            by_origin[origin] += 1
            by_origin_bytes[origin] += nbytes
            by_op[op] += 1
            by_origin_op[(origin, op)] += 1
            parts = path.split("/")
            by_dir2["/".join(parts[:2])] += 1
            by_dir4["/".join(parts[:4])] += 1
            by_path[path] += 1
            by_path_bytes[path] += nbytes
            by_path_origins[path].add(origin)
            by_minute[(ms - CUT) // 60000] += 1

def fmt_path(p):
    return p

def dump(counter, n):
    return [[k, v] for k, v in counter.most_common(n)]

flag_totals = collections.defaultdict(lambda: {"events": 0, "paths": set(), "bytes": 0})
for p, c in by_path.items():
    for cat in classify(p):
        flag_totals[cat]["events"] += c
        flag_totals[cat]["paths"].add(p)
        flag_totals[cat]["bytes"] += by_path_bytes[p]

flag_summary = {k: {"events": v["events"], "distinct_paths": len(v["paths"]), "bytes": v["bytes"], "examples": sorted(v["paths"], key=lambda x: -by_path[x])[:8]} for k, v in flag_totals.items()}

rewritten = [[p, c, len(by_path_origins[p]), by_path_bytes[p]] for p, c in by_path.most_common(40)]

result = {
    "now_ms": NOW_MS,
    "window_ms": WINDOW_MS,
    "cut_ms": CUT,
    "segment_files": seen_files,
    "total_lines_scanned": total_lines,
    "window_events": window_lines,
    "bad_lines": bad,
    "distinct_paths": len(by_path),
    "by_origin": dump(by_origin, 40),
    "by_origin_bytes": dump(by_origin_bytes, 40),
    "by_op": dump(by_op, 20),
    "by_origin_op": [[f"{o}|{op}", c] for (o, op), c in by_origin_op.most_common(80)],
    "top_dir2": dump(by_dir2, 30),
    "top_dir4": dump(by_dir4, 30),
    "top_paths": rewritten,
    "flags": flag_summary,
    "per_minute_last60": sorted(by_minute.items()),
    "all_paths_flagged_sample": [[p, c] for p, c in by_path.most_common() if classify(p)][:60],
}
with open(OUT, "w", encoding="utf-8") as fh:
    json.dump(result, fh, ensure_ascii=False, indent=1)
print(json.dumps({k: result[k] for k in ("segment_files", "total_lines_scanned", "window_events", "bad_lines", "distinct_paths")}))
