"""🩹️ Starts the shell from live and closes the gaps that stop it: every relative import that does not resolve goes to `fetch-batch.py`, which holds all the rules (never deleted before, every machine asked, the sender's version, stand-ins only when certainly later), then the shell starts again. At most four rounds.

usage: python3 -I ui-gap-fetch.py [--dry]

It never overwrites, never decides between two versions and never repairs a missing export; all of that is only reported. Exit 0: the shell starts, 1: it does not and somebody has to look, 5: a file could not be fetched under the rules.
"""
import glob
import hashlib
import os
import re
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
APPLY = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py"
FETCH = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/fetch-missing.py"
LOG = os.path.expanduser("~/.local/share/semio/m10-restored-live.tsv")
GAP = re.compile(r'^Could not resolve: "(\.{1,2}/[^"]+)" <- (.+)$', re.M)
ENVIRONMENT = {**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off", "BUN_RUNTIME_TRANSPILER_CACHE_PATH": "0"}


def run(*command):
    done = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=ENVIRONMENT)
    return done.returncode, done.stdout.decode("utf8", "replace").strip()


def start():
    bun = glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun"))[0]
    return run("nice", "-n", "10", bun, os.path.join(HERE, "shell-start-check.ts"))


def main():
    os.chdir(ROOT)
    for _ in range(4):
        code, text = start()
        print(time.strftime("%H:%M:%S"), text[:1200], flush=True)
        if code == 0:
            return 0
        wanted = {}
        for specifier, importer in GAP.findall(text):
            target = os.path.normpath(os.path.join(os.path.dirname(importer), specifier))
            if target.startswith("🧰️framework/") and target.endswith((".ts", ".tsx", ".json", ".css")) and os.path.isfile(importer) and not os.path.exists(target):
                wanted.setdefault(target, (importer, specifier))
        if not wanted or "--dry" in sys.argv:
            print("nothing to fetch by itself" if not wanted else f"would fetch {sorted(wanted)}")
            return 1
        code, text = run("python3", "-I", os.path.join(HERE, "fetch-batch.py"), *[f"{importer}={specifier}" for importer, specifier in wanted.values()])
        print(text, flush=True)
        stopped = re.findall(r"^NOT FETCHED (\S.*?) \| .*$", text, re.M)
        if stopped:
            print("SOMEBODY HAS TO LOOK", *stopped, sep="\n")
            return 5
    return 1


sys.exit(main())
