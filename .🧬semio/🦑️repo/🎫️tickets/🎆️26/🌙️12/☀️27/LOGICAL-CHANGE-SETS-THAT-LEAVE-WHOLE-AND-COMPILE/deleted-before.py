"""🪦️ Says which paths were deleted before, in the git history or in a replica journal, so that collecting or restoring a file never brings back what somebody removed on purpose. Run it FIRST, before asking any machine for a file.

usage: python3 -I deleted-before.py --stage <stage> | --list <file with one path per line> | <path> …

A stage is checked for the files that live does not have. Exit 0: none deleted before, 1: at least one, 2: the history could not be read, so nothing is known.
"""
import glob
import json
import os
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
import subprocess
import sys
import time

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 7))
JOURNALS = "/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"


def in_git(paths):
    found = {}
    for start in range(0, len(paths), 100):
        done = subprocess.run(
            ["git", "--literal-pathspecs", "-c", "core.quotepath=off", "log", "--no-renames", "--diff-filter=D", "--name-only", "-z", "--date=format:%d %b %H:%M", "--format=%x01%h %ad%x00", "--", *paths[start:start + 100]],
            cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env={**os.environ, "GIT_OPTIONAL_LOCKS": "0"},
        )
        if done.returncode != 0:
            print("git history not readable:", done.stderr.decode("utf8", "replace")[:200])
            sys.exit(2)
        for part in done.stdout.decode("utf8").split("\x01")[1:]:
            commit, *names = part.split("\0")
            for name in names:
                if name.strip("\n"):
                    found.setdefault(name.strip("\n"), commit)
    return found


def in_journals(paths):
    wanted, found = set(paths), {}
    for journal in glob.glob(JOURNALS):
        with open(journal, encoding="utf8", errors="replace") as lines:
            for line in lines:
                if '"delete"' not in line:
                    continue
                try:
                    event = json.loads(line)
                except ValueError:
                    continue
                if event.get("path") in wanted and event.get("operation") == "delete":
                    row = (event["hlc"], journal.split("/")[-3])
                    found[event["path"]] = max(found.get(event["path"], row), row)
    return {path: f"{origin} {time.strftime('%d %b %H:%M', time.localtime(int(hlc[:13]) / 1000))}" for path, (hlc, origin) in found.items()}


def main():
    values = sys.argv[1:]
    if values[:1] == ["--stage"]:
        bases = json.load(open(os.path.expanduser(f"~/.local/share/semio/{values[1]}/stage.json"), encoding="utf8"))["bases"]
        paths = [path for path, base in bases.items() if base is None]
    elif values[:1] == ["--list"]:
        paths = [line.strip() for line in open(values[1], encoding="utf8") if line.strip()]
    else:
        paths = values
    paths = list(dict.fromkeys(paths))
    git, journal = in_git(paths), in_journals(paths)
    hits = [path for path in paths if path in git or path in journal]
    print(f"{len(paths)} paths checked, {len(hits)} deleted before")
    for path in hits:
        print("DELETED BEFORE", path, "| git", git.get(path, "-"), "| journal", journal.get(path, "-"))
    return 1 if hits else 0


sys.exit(main())
