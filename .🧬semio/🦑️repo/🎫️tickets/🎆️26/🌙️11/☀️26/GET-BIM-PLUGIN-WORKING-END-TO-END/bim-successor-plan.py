#!/usr/bin/env python3
"""🧩 Rebase a pinned BIM release stage onto reviewed concurrent changes."""

import importlib.util
import json
import re
import sys
from pathlib import Path

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
LIVE = TICKET.parents[6]
sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location("overlay_preflight", TICKET / "overlay-preflight-1229.py")
PREFLIGHT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PREFLIGHT)
digest, read, require = PREFLIGHT.digest, PREFLIGHT.read, PREFLIGHT.require


def checked_live(path, expected):
    target = LIVE / path
    require(not target.is_symlink(), "live source became a symlink: " + path)
    data = read(target)
    require(digest(data) == (expected if expected is not None else "-"), "live source differs from review: " + path)
    return data


def apply_revision(path, expected, review):
    require(review["prior"] == expected, "change does not describe the pinned preimage: " + path)
    return checked_live(path, review["live"])



def owner_union(path, live, staged, revision):
    incoming = PREFLIGHT.stage_json(live)
    previous = PREFLIGHT.stage_json(staged)
    current_rows = {row["name"]: row for row in incoming["owners"]}
    prior_rows = {row["name"]: row for row in previous["owners"]}
    require(len(current_rows) == len(incoming["owners"]) and len(prior_rows) == len(previous["owners"]), "duplicate owner names")
    old_base = {**previous, "owners": [row for row in previous["owners"] if row["name"] in current_rows]}
    base_bytes = (json.dumps(old_base, ensure_ascii=False, indent=2) + "\n").encode()
    require(digest(base_bytes) == revision["prior"], "owner union does not recover the exact prior base: " + path)
    require(all(row == current_rows[row["name"]] for row in old_base["owners"])
            and {key: value for key, value in previous.items() if key != "owners"} ==
                {key: value for key, value in incoming.items() if key != "owners"}, "concurrent owner records overlap")
    additions = [prior_rows[name] for name in sorted(prior_rows.keys() - current_rows.keys(), key=lambda value: value.encode())]
    merged = {**incoming, "owners": incoming["owners"] + additions}
    for key in ("name", "root", "manifest"):
        values = [row[key] for row in merged["owners"]]
        require(len(values) == len(set(values)), "owner union duplicates " + key)
    return (json.dumps(merged, ensure_ascii=False, indent=2) + "\n").encode()

def source_plan(prior, old_plan, review):
    changes, blobs = [], {}
    source_revisions = dict(review["sources"])
    managed = dict(old_plan["managedLockBases"])
    prerequisites = dict(old_plan["sourcePrerequisites"])
    for index, chunk in enumerate(old_plan["stages"], 1):
        objects = GENERATED / prior / f"{index:02}" / "objects"
        for previous in chunk:
            path = previous["path"]
            row = dict(previous)
            if row["after"] is not None:
                blob = objects / row["after"]
                require(not blob.is_symlink(), "prior staged payload is a symlink: " + path)
                payload = blob.read_bytes()
                require(digest(payload) == row["after"] and len(payload) == row["bytes"], "prior staged payload changed: " + path)
            else:
                payload = None
            if path in source_revisions:
                revision = source_revisions.pop(path)
                live = apply_revision(path, row["before"], revision)
                require(revision["priorAfter"] == row["after"] and live is not None, "unstaged postimage changed: " + path)
                patch_name = revision.get("patch")
                if revision.get("mode") == "owner-union":
                    require(path == "📋️build-owners.json" and patch_name is None, "invalid owner union request")
                    payload = owner_union(path, live, payload, revision)
                elif patch_name is None:
                    payload = live
                else:
                    require(Path(patch_name).name == patch_name and patch_name.endswith(".diff"), "invalid review patch name")
                    patch = (TICKET / patch_name).read_bytes()
                    require(digest(patch) == revision["patchSha256"], "review patch changed: " + path)
                    lines = patch.decode("utf-8")
                    require(lines.startswith(f"--- current-live/{path}\n+++ proposed/{path}\n"), "review patch describes another path")
                    payload = PREFLIGHT.apply_diff(live, lines)
                require(digest(payload) == revision["after"], "reviewed postimage differs: " + path)
                row = {"path": path, "before": revision["live"], "after": revision["after"], "bytes": len(payload)}
                if path.endswith(".json"):
                    PREFLIGHT.stage_json(payload)
            else:
                checked_live(path, row["before"])
            if row["before"] != row["after"]:
                changes.append(row)
                if payload is not None:
                    blobs[path] = payload
    require(not source_revisions, "review names a source outside the previous stage")
    for path, revision in review["locks"].items():
        apply_revision(path, managed[path], revision)
        managed[path] = revision["live"]
    for path in managed:
        checked_live(path, managed[path])
    for path, revision in review["prerequisites"].items():
        apply_revision(path, prerequisites[path], revision)
        prerequisites[path] = revision["live"]
    for path in prerequisites:
        checked_live(path, prerequisites[path])
    deferred = dict(old_plan["deferredWrites"])
    for path, revision in review.get("deferred", {}).items():
        previous = deferred[path]
        require(previous == revision["prior"], "deferred change does not describe the pinned preimage: " + path)
        live = checked_live(path, revision["live"])
        report_name = revision["report"]
        require(Path(report_name).name == report_name and report_name.endswith(".md"), "invalid deferred review report name")
        report = (TICKET / report_name).read_bytes()
        require(digest(report) == revision["reportSha256"], "deferred review report changed: " + path)
        patches = re.findall(r"^\x60\x60\x60diff\n(.*?)^\x60\x60\x60[ \t]*$", report.decode("utf-8"), flags=re.M | re.S)
        require(len(patches) == 1 and patches[0].startswith(f"--- current-live/{path}\n+++ proposed/{path}\n"), "invalid deferred review patch: " + path)
        require(digest(PREFLIGHT.apply_diff(live, patches[0])) == revision["after"], "deferred reviewed postimage differs: " + path)
        deferred[path] = {"before": revision["live"], "after": revision["after"]}
    for path, expected in deferred.items():
        checked_live(path, expected["before"])
    result = {**old_plan, "stages": PREFLIGHT.partition_changes(changes, 512, 32 * 1024 * 1024),
              "managedLockBases": managed, "sourcePrerequisites": prerequisites, "deferredWrites": deferred}
    return result, blobs


def main():
    args = sys.argv[1:]
    require(len(args) in (4, 5), "usage: BIM-successor-plan.py PRIOR NEXT PRIOR_PLAN_SHA REVIEW_SHA [NEW_PLAN_SHA]")
    prior, successor, prior_pin, review_pin = args[:4]
    require(prior != successor and all(re.fullmatch(r"[a-z0-9][a-z0-9-]{0,15}", name) for name in (prior, successor)), "invalid stage names")
    require(all(re.fullmatch(r"[a-f0-9]{64}", pin) for pin in args[2:]), "invalid digest")
    source_file = GENERATED / "overlay-batch-plan.json"
    old = source_file.read_bytes()
    require(digest(old) == prior_pin, "prior plan digest differs")
    review_bytes = (TICKET / f"{successor}-reviewed-rebase.json").read_bytes()
    require(digest(review_bytes) == review_pin, "review identity differs")
    plan, blobs = source_plan(prior, PREFLIGHT.stage_json(old), PREFLIGHT.stage_json(review_bytes))
    proposed = (json.dumps(plan, ensure_ascii=False, indent=2) + "\n").encode()
    report = {"planPin": digest(proposed), "closure": PREFLIGHT.stage_closure_identity(successor, plan["stages"]),
              "sourceEntries": sum(map(len, plan["stages"])), "parts": len(plan["stages"])}
    if len(args) == 5:
        require(digest(proposed) == args[-1], "reviewed successor pin differs")
        stages = PREFLIGHT.materialize_stages(GENERATED / successor, plan, blobs)
        historical = GENERATED / f"overlay-batch-plan-{prior}-{prior_pin[:8]}.json"
        if historical.exists():
            require(historical.read_bytes() == old, "historical plan differs")
        else:
            with historical.open("xb") as file:
                file.write(old)
        replacement = GENERATED / f"{successor}-next-plan.json"
        with replacement.open("xb") as file:
            file.write(proposed)
        require(source_file.read_bytes() == old, "current plan changed while materializing")
        replacement.replace(source_file)
        report["stages"] = [str(stage) for stage in stages]
    print(json.dumps(report, ensure_ascii=False))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, UnicodeError, IndexError, KeyError) as error:
        print(json.dumps({"ok": False, "fatal": str(error)}, ensure_ascii=False), file=sys.stderr)
        sys.exit(2)
