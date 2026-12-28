"""📖️ Closes 'could not resolve' the short way: the journals say who sent the importer that live has now, and that machine alone is asked for all files it imports and live lacks, round by round, with the main session's `fetch-from-sender.py` (create-only, checks deletions, follows further imports). No search over the fleet.

It judges by the main session's bundle check and then by a real start of the shell, which also sees the shared interface package. Exit 0: the shell starts, 3: not by missing files, 5: the sender lacks a file, did not answer, or its importer is not the one on live."""
import glob
import hashlib
import json
import os
import re
import subprocess
import sys
import time

ROOT = "/Users/ueli/Documents/semio"
MAIN = ROOT + "/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/"
BUN = os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun")


def senders(importers):
    wanted = {path: hashlib.sha256(open(path, "rb").read()).hexdigest() for path in importers}
    found = {}
    for journal in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
        origin = journal.split("/")[-3]
        if origin == "g1-server":
            continue
        for line in open(journal, encoding="utf8", errors="replace"):
            if '"put"' in line and "🧰️framework/" in line:
                event = json.loads(line)
                if wanted.get(event["path"]) == event.get("sha256"):
                    found[event["path"]] = min(found.get(event["path"], ("~", "")), (event["hlc"], origin))
    return {path: origin for path, (_, origin) in found.items()}


def main():
    os.chdir(ROOT)
    elements = [path for path in glob.glob("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/*/🧱️elements")][0] + "/"
    for turn in range(10):
        check = subprocess.run(["nice", BUN, MAIN + "ui-bundle-check.ts"], capture_output=True, text=True, timeout=120)
        text = check.stdout + check.stderr
        if check.returncode == 0 and "FAILS" not in text:
            start = subprocess.run(["nice", BUN, os.path.dirname(os.path.abspath(__file__)) + "/shell-start-check.ts"], capture_output=True, text=True, timeout=150, env={**os.environ, "BUN_RUNTIME_TRANSPILER_CACHE_PATH": "0"})
            text = start.stdout + start.stderr
            if start.returncode == 0:
                print(time.strftime("%T"), "BUNDLES, the shell starts", flush=True)
                return 0
        pairs = set()
        for target, importer in re.findall(r'Could not resolve: "(\.[^"]+)" <- (\S.*)', text):
            importer = importer.strip()
            importer = importer if os.path.exists(importer) else elements + importer
            missing = os.path.normpath(os.path.join(os.path.dirname(importer), target))
            if os.path.exists(importer) and not os.path.exists(missing):
                pairs.add((importer, missing))
        if not pairs:
            print(time.strftime("%T"), "NOT BY MISSING FILES\n" + text[-900:])
            return 3
        known = senders({importer for importer, _ in pairs})
        wanted = {}
        for importer, missing in pairs:
            wanted.setdefault(known.get(importer), set()).add(missing)
        for machine, files in wanted.items():
            print(time.strftime("%T"), machine, "is asked for", [path.replace(elements, "") for path in sorted(files)], flush=True)
            if machine is None:
                return 5
            done = subprocess.run(["python3", "-I", MAIN + "fetch-from-sender.py", machine, *sorted(files)], capture_output=True, text=True, timeout=600)
            print((done.stdout + done.stderr).strip()[-900:], flush=True)
            if done.returncode:
                return 5
    return 5


if __name__ == "__main__":
    sys.exit(main())
