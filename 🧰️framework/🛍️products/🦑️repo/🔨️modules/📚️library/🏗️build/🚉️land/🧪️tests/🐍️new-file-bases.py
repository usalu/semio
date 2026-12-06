import json
import os
import subprocess
import sys
import tempfile


def merge_empty_base(staged, live):
    with tempfile.TemporaryDirectory() as folder:
        paths = {name: os.path.join(folder, name) for name in ("ours", "base", "theirs")}
        for name, text in (("ours", staged), ("base", ""), ("theirs", live)):
            with open(paths[name], "w", newline="") as handle:
                handle.write(text)
        run = subprocess.run(["git", "merge-file", "-p", paths["ours"], paths["base"], paths["theirs"]], capture_output=True, text=True)
        return run.returncode, run.stdout


def hunk(merged):
    lines = merged.split("\n")
    start = next(index for index, text in enumerate(lines) if text.startswith("<<<<<<<"))
    middle = next(index for index, text in enumerate(lines) if index > start and text.startswith("======="))
    end = next(index for index, text in enumerate(lines) if index > middle and text.startswith(">>>>>>>"))
    return {"line": start + 1, "staged": middle - start - 1, "live": end - middle - 1}


def verdict(case):
    if case["staged"] == case["live"]:
        return {"verdict": "present"}
    if not (case["chained"] and case["rebase"]):
        return {"verdict": "refused"}
    status, merged = merge_empty_base(case["staged"], case["live"])
    if status == 0:
        return {"verdict": "merged", "content": merged}
    return {"verdict": "conflict", **hunk(merged)}


print(json.dumps([verdict(case) for case in json.load(sys.stdin)["cases"]]))
