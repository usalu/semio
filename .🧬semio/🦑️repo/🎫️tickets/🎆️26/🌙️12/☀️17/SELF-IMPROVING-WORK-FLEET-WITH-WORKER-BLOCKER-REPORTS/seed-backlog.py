"""🌱️ Reports every blocker of open-blockers-backlog.md through `repo blocker report` as the coordinator origin.

Usage: python3 seed-backlog.py <repo-binary> [--dry-run]
"""
import json, pathlib, re, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[6]
repo, dry = sys.argv[1], "--dry-run" in sys.argv
items = json.loads(re.search(r"```json\n(.*?)\n```", (HERE / "open-blockers-backlog.md").read_text(), re.S).group(1))
for item in items:
    command = [repo, "blocker", "report", f"--severity={item['severity']}", f"--category={item['category']}", f"--summary={item['summary']}", f"--suggestion={item['suggestion']}", f"--suggestion-kind={item['suggestion_kind']}", f"--scope={item['scope']}", "--ticket=26/12/17/SELF-IMPROVING-WORK-FLEET-WITH-WORKER-BLOCKER-REPORTS"]
    command += [f"--area={item['area']}"] if item["area"] else []
    command += [f"--detail=Seen on {', '.join(item['origins'])}"] if item["origins"] else []
    command += [f"--evidence={item['evidence']}"] if item["evidence"] else []
    if dry:
        print(" ".join(command))
        continue
    result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    print(result.returncode, item["summary"][:70], result.stderr.strip()[:200])
