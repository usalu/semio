"""📮️ Waits until the hub's journal names given live files with exactly their present content, so nobody gets an importer whose file never left the hub; after 90 s it rewrites a file with the same bytes, because the daemon can miss a created file.

usage: python3 -I published-paths.py [--wait <seconds, default 240>] <path> [<path> …]

Exit 0: all published, 1: some are not.
"""
import glob
import hashlib
import json
import os
import sys
import time

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 7))
SEGMENTS = "/Users/Shared/semio-store/v1/origins/g1-server/segments/*.jsonl"


def digest(path):
    with open(path, "rb") as file:
        return hashlib.sha256(file.read()).hexdigest()


def missing(paths):
    newest = {}
    for journal in sorted(glob.glob(SEGMENTS), key=os.path.getmtime)[-12:]:
        with open(journal, encoding="utf8", errors="replace") as lines:
            for line in lines:
                if not any(path in line for path in paths):
                    continue
                try:
                    event = json.loads(line)
                except ValueError:
                    continue
                if event.get("path") in paths and event["hlc"] > newest.get(event["path"], ("",))[0]:
                    newest[event["path"]] = (event["hlc"], event.get("sha256"))
    return [path for path in paths if newest.get(path, (None, None))[1] != digest(path)]


def main():
    os.chdir(ROOT)
    values, wait = sys.argv[1:], 240.0
    if values[:1] == ["--wait"]:
        wait, values = float(values[1]), values[2:]
    paths, started, again = [path for path in dict.fromkeys(values) if os.path.isfile(path)], time.time(), False
    while True:
        left = missing(paths)
        if not left or time.time() - started >= wait:
            print(time.strftime("%H:%M:%S"), len(paths) - len(left), "of", len(paths), "published", *(f"\nNOT PUBLISHED {path}" for path in left))
            return 1 if left else 0
        if not again and time.time() - started > 90:
            again = True
            for path in left:
                with open(path, "rb") as file:
                    content = file.read()
                copy = path + ".tmp-main"
                with open(copy, "wb") as file:
                    file.write(content)
                os.chmod(copy, os.stat(path).st_mode & 0o777)
                os.replace(copy, path)
        time.sleep(8)


sys.exit(main())
