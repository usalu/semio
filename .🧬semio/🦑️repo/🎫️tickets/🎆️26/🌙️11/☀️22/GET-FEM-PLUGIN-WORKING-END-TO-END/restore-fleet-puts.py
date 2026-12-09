"""🧲️ Materialises files that are missing from the worktree although the fleet's newest event for their path is a put: folds every origin's segments written since a cut-off into the newest event per path (by hlc), and writes each missing put byte-exactly from its content-addressed store blob (hash checked, temporary file renamed over the target). Paths whose newest event is a delete, existing paths and `.git`/`.cache` paths are left alone.

Usage: python -I restore-fleet-puts.py <worktree> <store root> <since YYYY-MM-DDTHH:MM> [--apply] [--prefix <path prefix>]
See ../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/README.md (Verify, Writes) and replica-schema-deadlock-2026-12-08.md
"""
import datetime
import hashlib
import json
import os
import sys


def main():
    """🧲️ Plans or applies the restore and prints one summary line."""
    sys.stdout.reconfigure(encoding="utf-8")
    worktree, store, since = sys.argv[1], sys.argv[2], datetime.datetime.fromisoformat(sys.argv[3]).timestamp()
    apply, prefix = "--apply" in sys.argv, sys.argv[sys.argv.index("--prefix") + 1] if "--prefix" in sys.argv else ""
    origins = os.path.join(store, "v1", "origins")
    newest = {}
    for origin in sorted(os.listdir(origins)):
        segments = os.path.join(origins, origin, "segments")
        if not os.path.isdir(segments):
            continue
        for name in sorted(os.listdir(segments)):
            path = os.path.join(segments, name)
            if not name.endswith(".jsonl") or os.path.getmtime(path) < since:
                continue
            for line in open(path, encoding="utf8", errors="replace"):
                try:
                    event = json.loads(line)
                except ValueError:
                    continue
                target = event.get("path", "")
                if event.get("operation") not in ("put", "delete") or not target.startswith(prefix) or target.startswith((".git/", ".cache/")):
                    continue
                if target not in newest or event["hlc"] > newest[target]["hlc"]:
                    newest[target] = event
    counts = {"paths": len(newest), "missing": 0, "restored": 0, "no_blob": 0, "bad_blob": 0}
    for target, event in sorted(newest.items()):
        destination = os.path.join(worktree, *target.split("/"))
        if event["operation"] != "put" or os.path.lexists(destination):
            continue
        counts["missing"] += 1
        if not apply:
            if counts["missing"] <= 10:
                print("plan", target)
            continue
        sha = event["sha256"]
        blob = os.path.join(store, "v1", "blobs", sha[:2], sha)
        try:
            body = open(blob, "rb").read()
        except OSError:
            counts["no_blob"] += 1
            continue
        if hashlib.sha256(body).hexdigest() != sha:
            counts["bad_blob"] += 1
            continue
        temporary = destination + ".fleet-restore.tmp"
        try:
            os.makedirs(os.path.dirname(destination), exist_ok=True)
            with open(temporary, "wb") as handle:
                handle.write(body)
            if event.get("executable"):
                os.chmod(temporary, 0o755)
            if os.path.lexists(destination):
                os.remove(temporary)
                continue
            os.replace(temporary, destination)
            counts["restored"] += 1
        except OSError as error:
            counts["busy"] = counts.get("busy", 0) + 1
            print("busy", target, error.strerror)
            if os.path.lexists(temporary):
                os.remove(temporary)
    print(json.dumps(counts))


main()
