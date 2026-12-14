"""🧾️ Markdown entry of one manga house from its chain log (`🗑️generated/manga/chain-<slug>.log`): catalog file, validators, shapes, solids, envelopes, like-for-like silhouette and peak memory per scale, share of the 1:50 sheet, canonical checks, pose and clip. Run: `python3 house-report.py <slug> ...` (prints; append to the report by hand)."""
import glob, os, re, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
GEN = os.path.join(os.path.dirname(HERE), "🗑️generated/manga")
for slug in sys.argv[1:]:
    log = open(os.path.join(GEN, f"chain-{slug}.log")).read()
    file = glob.glob(os.path.join(HERE, "../../../../../../../../*teaching/*architecture/*staffage/*catalog/*houses", slug, "*styles/manga/*.json"))
    rows, peaks, scale = {}, {}, None
    for line in log.splitlines():
        head = re.match(r"-- \S+ 1:(\d+) cells", line)
        scale = head.group(1) if head else None if line.startswith("-- ") else scale
        row = re.match(r"1:(\d+): shapes (\S+), solids (\d+) \| 2D envelope (.*?) \| 3D envelope (.*?) \| silhouette.*?at rest: (.*?) \|", line)
        if row and row.group(1) not in rows:
            worst = lambda text: max(float(n) for n in re.findall(r"([\d.]+) %", text))
            rows[row.group(1)] = (row.group(2), row.group(3), worst(row.group(4)), worst(row.group(5)), worst(row.group(6)))
        peak = re.search(r"peak resident memory of the process tree: (\d+) MB", line)
        if peak and scale:
            peaks[scale] = max(peaks.get(scale, 0), int(peak.group(1)))
    clean = log.count("schema ok; issues 0")
    dirty = sorted(set(re.findall(r"schema ok; issues [1-9]\d*|schema [^o;][^;]*|NOT PUBLISHED|WATCHDOG[^,]*", log)))
    ratio = subprocess.run([sys.executable, os.path.join(HERE, "house-ratio.py"), "--catalog", slug], capture_output=True, text=True).stdout.strip() if file else "not in the catalog"
    print(f"### {slug} — {'published, engine validators clean' if file and not dirty else 'NOT done: ' + ', '.join(dirty or ['no catalog file'])}\n")
    print(f"File `🗂️catalog/🏠️houses/{slug}/🎭️styles/manga/🔣️.json` ({'present' if file else 'MISSING'}), script `🧰️manga/{slug}.py`, contact sheet `🗑️generated/review/manga/{slug}.png`. Validator runs with `schema ok; issues 0`: {clean}.\n")
    print("| Scale | Shapes e/f/p | Solids | 2D envelope | 3D envelope | Silhouette | Peak |\n|---|---|---|---|---|---|---|")
    for s in ("50", "100", "200", "500"):
        if s in rows:
            r = rows[s]
            print(f"| 1:{s} | {r[0]} | {r[1]} | {r[2]:.1f} % | {r[3]:.1f} % | {r[4]:.1f} % | {peaks.get(s, 0)} MB |")
    print(f"\nShare of 1:50: `{ratio}`\n")
    checks = [line.strip()[:300] for line in log.splitlines() if re.search(r"problem|all valid|mismatch|invalid", line)]
    moves = [line.strip()[:200] for line in log.splitlines() if " pose " in line and "clip" in line]
    print("Canonical checks: " + ("; ".join(dict.fromkeys(checks)) or "no output") + ".")
    print("Pose and clip: " + ("; ".join(moves) or "not run") + ".\n")
