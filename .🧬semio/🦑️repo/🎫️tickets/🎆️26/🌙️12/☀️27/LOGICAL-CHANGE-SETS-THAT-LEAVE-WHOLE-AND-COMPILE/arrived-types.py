"""🧷️ Type-checks the renderer files that machines sent since the last call, with their direct importers: finds a changed interface whose caller did not come along, which still bundles. One call takes about 20 s and 1.8 GB.

usage: python3 -I arrived-types.py [--minutes <how far back at the first call, default 10>]

State: `~/.local/share/semio/arrived-types-state.json` (time of the newest entry looked at) and `arrived-types-known.json` (errors already told). Exit 0: nothing new, 1: new errors.
"""
import glob
import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
HOME = os.path.expanduser("~/.local/share/semio/")
STATE, KNOWN = HOME + "arrived-types-state.json", HOME + "arrived-types-known.json"
RENDERER = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/"


def main():
    os.chdir(ROOT)
    minutes = float(sys.argv[sys.argv.index("--minutes") + 1]) if "--minutes" in sys.argv else 10
    seen = json.load(open(STATE, encoding="utf8")) if os.path.exists(STATE) else {}
    paths, newest = {}, dict(seen)
    for journal in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
        if os.path.getmtime(journal) < time.time() - 86400:
            continue
        origin = journal.split("/")[-3]
        since = seen.get(origin) or f"{int((time.time() - minutes * 60) * 1000):013d}"
        with open(journal, encoding="utf8", errors="replace") as lines:
            for line in lines:
                if RENDERER not in line:
                    continue
                try:
                    event = json.loads(line)
                except ValueError:
                    continue
                path, hlc = event.get("path", ""), event.get("hlc", "")
                if hlc <= since or event.get("operation") != "put" or not path.startswith(RENDERER) or not path.endswith((".ts", ".tsx")) or "🧪️tests" in path:
                    continue
                paths[path] = origin
                newest[origin] = max(newest.get(origin, ""), hlc)
    present = [path for path in paths if os.path.isfile(path)]
    if present:
        bun = glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun"))[0]
        done = subprocess.run(["nice", "-n", "15", bun, os.path.join(HERE, "importer-types.ts"), "--since", KNOWN, *present], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        print(time.strftime("%H:%M:%S"), "from", ", ".join(sorted(set(paths.values()))), "|", done.stdout.decode("utf8", "replace").strip()[:3000])
        if done.returncode not in (0, 1):
            return 2
    with open(STATE + ".tmp", "w", encoding="utf8") as file:
        json.dump(newest, file)
    os.replace(STATE + ".tmp", STATE)
    return done.returncode if present else 0


sys.exit(main())
