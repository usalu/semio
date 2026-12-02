"""📊 Rollout status of the staffage styles: per style and category how many assets have a rendition and for which scales (2D drawn and 3D modelled), against what the asset itself offers.

Run from anywhere: `repo tools exec python -- 🧰️rollout-status.py [--style goofy,retro] [--validate] [--require-complete]`.
`--validate` also runs the real validators (`🧰️check-styles-all.ts`, under a capacity grant) and reports problems with their style and scale.
`--require-complete` also requires exact queue membership, chunk review reports and done marks, and every eligible drawing and volume.
Reads the catalog only; writes nothing.
"""
import collections, json, pathlib, re, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
S = HERE.parents[6] / "🎓️teaching" / "🏛️architecture" / "🧍️staffage"
CAT = S / "🗂️catalog"
STYLES = ["goofy", "aquarell", "manga", "futuristic", "retro"]
SCALES = ["50", "100", "200", "500"]
args = sys.argv[1:]
only = args[args.index("--style") + 1].split(",") if "--style" in args else STYLES
if not set(only) <= set(STYLES):
    sys.exit(f"Unknown styles: {sorted(set(only) - set(STYLES))}")
require_complete = "--require-complete" in args
failed = False

manifest = json.loads((CAT / "🔣️.json").read_text(encoding="utf8"))
folders = {c["id"]: c["folder"] for c in manifest["categories"]}
# asset -> (category, scales its drawings exist at, scales its volumes exist at)
assets = {}
for entry in manifest["entries"]:
    path = CAT / folders[entry["category"]] / entry["id"] / "🔣️.json"
    a = json.loads(path.read_text(encoding="utf8"))["asset"]
    drawn = [k for k in SCALES if a["representations"].get(k, {}).get("status") == "authored"]
    modelled = [k for k in SCALES if a.get("volumes", {}).get(k, {}).get("status") == "authored"]
    assets[f"{folders[entry['category']]}/{entry['id']}"] = (entry["category"], drawn, modelled, path.parent)

if require_complete:
    chunks = json.loads((HERE / "🗂️queue.json").read_text(encoding="utf8"))["chunks"]
    queued = collections.Counter(asset for chunk in chunks for asset in chunk["assets"])
    expected = collections.Counter(assets.keys())
    if queued != expected:
        print(f"Queue membership: missing {sorted(expected - queued)}, extra or repeated {sorted(queued - expected)}", file=sys.stderr)
        failed = True

    for style in only:
        marks = HERE / "🔒️claims" / style
        reports = HERE / f"🧾️{style}"
        pending = [
            chunk["id"] for chunk in chunks
            if not (marks / chunk["id"] / "done").is_file() or not (reports / (chunk["id"] + ".md")).is_file()
        ]
        if pending:
            print(f"{style}: {len(pending)} chunks lack a done mark or report, starting with {', '.join(pending[:3])}", file=sys.stderr)
            failed = True

total = collections.Counter(c for c, *_ in assets.values())
for style in only:
    per = collections.defaultdict(lambda: [0, collections.Counter(), collections.Counter(), 0])
    for slug, (category, drawn, modelled, folder) in assets.items():
        file = folder / "🎭️styles" / style / "🔣️.json"
        row = per[category]
        if not file.is_file():
            continue
        r = json.loads(file.read_text(encoding="utf8"))["rendition"]
        row[0] += 1
        for k in r.get("representations", {}):
            row[1][k] += 1
        for k in r.get("volumes", {}):
            row[2][k] += 1
        row[3] += set(r.get("representations", {})) == set(drawn) and set(r.get("volumes", {})) == set(modelled)
    goal = collections.Counter()
    for category, drawn, modelled, _ in assets.values():
        for k in drawn:
            goal[("2d", k)] += 1
        for k in modelled:
            goal[("3d", k)] += 1
    print(f"\n== {style} ==")
    print(f"{'category':<14}{'assets':>8}{'complete':>10}   2D drawn at 50/100/200/500        3D modelled at 50/100/200/500")
    sums = [0, collections.Counter(), collections.Counter(), 0]
    for category in sorted(total):
        row = per[category]
        for i in (1, 2):
            sums[i].update(row[i])
        sums[0] += row[0]
        sums[3] += row[3]
        two = "/".join(f"{row[1][k]:>3}" for k in SCALES)
        three = "/".join(f"{row[2][k]:>3}" for k in SCALES)
        print(f"{category:<14}{row[0]:>4}/{total[category]:<3}{row[3]:>10}   {two:<31}   {three}")
    two = "/".join(f"{sums[1][k]:>3}" for k in SCALES)
    three = "/".join(f"{sums[2][k]:>3}" for k in SCALES)
    print(f"{'ALL':<14}{sums[0]:>4}/{len(assets):<3}{sums[3]:>10}   {two:<31}   {three}")
    print(f"{'goal':<14}{len(assets):>8}{len(assets):>10}   " + "/".join(f"{goal[('2d', k)]:>3}" for k in SCALES) + " " * 14 + "/".join(f"{goal[('3d', k)]:>3}" for k in SCALES))
    if require_complete and sums[3] != len(assets):
        print(f"{style}: {len(assets) - sums[3]} assets lack exact scale coverage", file=sys.stderr)
        failed = True

if "--validate" in args:
    print(f"Validating {', '.join(only)} at all scales", flush=True)
    command = ["repo", "tools", "exec", "bun", "--", str(HERE / "🧰️check-styles-all.ts")]
    if "--style" in args:
        command.extend(["--style", ",".join(only)])
    result = subprocess.run(command, stdout=subprocess.PIPE, encoding="utf-8")
    summary = re.search(r"renditions \d+, scales \d+.*problems (\d+)", result.stdout)
    print(result.stdout, end="")
    if not summary:
        print("Validator did not report a summary", file=sys.stderr)
    failed |= result.returncode != 0 or not summary or int(summary[1]) != 0
if failed:
    sys.exit(1)
