#!/usr/bin/env python3
"""🩺️ Run right after a landed batch and again about ten minutes later: `python3 landing-settled-2026-12-25.py <out>
--batch=N [--repair]`. The replica service may put an older version back over a landed file; only such a file (live is
again exactly what it was before the landing) is written again, with the current time. Any other difference is another
worker's change and is only reported. `--test` runs the shared cases."""
import hashlib, json, os, pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent


def classify(found, before, after):
    """🚦️ `landed`, `reverted` (the pre-landing bytes are back) or `changed` (someone else wrote)."""
    return "landed" if found == after else "reverted" if found == before else "changed"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None


def run(out, landing, repair):
    tool = {"__name__": "landing", "__file__": str(HERE / "landing-l2n-merged-2026-12-24.py")}
    exec(compile((HERE / "landing-l2n-merged-2026-12-24.py").read_text(encoding="utf-8"), "landing", "exec"), tool)
    live, landing_tool = pathlib.Path(tool["tool"]["LIVE"]), tool["tool"]
    entries = [e for e in json.loads(landing_tool["PLAN"].read_text(encoding="utf-8"))["entries"] if landing_tool["batch"](e) <= landing]
    states = {e["path"]: classify(digest(live / e["path"]), e["live"], e["result"]) for e in entries}
    for entry in entries:
        path, state = entry["path"], states[entry["path"]]
        if state == "landed":
            continue
        print(state, path)
        if state == "reverted" and repair and digest(live / path) == entry["live"]:
            target = live / path
            if entry["action"] == "delete":
                target.unlink()
            else:
                target.parent.mkdir(parents=True, exist_ok=True)
                staged = target.with_name(target.name + ".landing")
                staged.write_bytes(pathlib.Path(out, entry["part"], path).read_bytes())
                os.replace(staged, target)
            print("written again", path)
    log = live / ".cache" / "f" / "lost" / "stale-writes.jsonl"
    lost = [json.loads(line) for line in log.read_text(encoding="utf-8").splitlines() if line.strip()] if log.is_file() else []
    for row in lost:
        if row.get("path") in states:
            print("replica log names", row["path"], "at", row.get("atMs"), "loser", row.get("loser", {}).get("origin"))
    print(len(entries), "landed files checked,", sum(state != "landed" for state in states.values()), "differ")


if __name__ == "__main__":
    if "--test" in sys.argv:
        cases = json.loads((HERE / "landing-settled-cases.json").read_text(encoding="utf-8"))
        for case in cases:
            assert classify(case["found"], case["before"], case["after"]) == case["state"], case
        print(len(cases), "cases pass")
    else:
        run(sys.argv[1], int(next(a for a in sys.argv if a.startswith("--batch=")).split("=")[1]), "--repair" in sys.argv)
