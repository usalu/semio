"""📏 Scores every conflict hunk of the staged merges: how alike the local and fleet sides are (difflib ratio), how many lines each side and the base have, and the lines only the local side holds, so equivalent edits can take the fleet side and only real divergences are read."""
import difflib, json, os, sys

generated = os.path.join(sys.argv[1], "🗑️generated")
plan = json.load(open(os.path.join(generated, "merge-plan.json")))
report = []
for row in plan:
    if row["action"] != "conflict": continue
    lines = open(os.path.join(generated, "merge", row["path"]), encoding="utf-8", errors="replace").read().split("\n")
    hunks, state, current = [], None, None
    for number, line in enumerate(lines, 1):
        if line.startswith("<<<<<<< "): state, current = "local", {"line": number, "local": [], "base": [], "fleet": []}; continue
        if line.startswith("||||||| ") and state: state = "base"; continue
        if line.startswith("=======") and state: state = "fleet"; continue
        if line.startswith(">>>>>>> ") and state: hunks.append(current); state = None; continue
        if state: current[state].append(line)
    for hunk in hunks:
        ratio = difflib.SequenceMatcher(None, "\n".join(hunk["local"]), "\n".join(hunk["fleet"])).ratio()
        only = [line.strip() for line in hunk["local"] if line.strip() and line not in hunk["fleet"] and line not in hunk["base"]]
        report.append({"path": row["path"], "line": hunk["line"], "ratio": round(ratio, 2), "local": len(hunk["local"]), "base": len(hunk["base"]), "fleet": len(hunk["fleet"]), "only_local": only})
json.dump(report, open(os.path.join(generated, "hunk-scores.json"), "w"), ensure_ascii=False, indent=1)
for item in report: print(f'{item["ratio"]:.2f} L{item["local"]:>3} B{item["base"]:>3} F{item["fleet"]:>3} @{item["line"]:<5} {item["path"][-90:]}')
