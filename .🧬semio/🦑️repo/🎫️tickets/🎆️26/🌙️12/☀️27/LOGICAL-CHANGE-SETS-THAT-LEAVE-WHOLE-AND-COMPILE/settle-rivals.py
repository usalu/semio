"""⚖️ Reads every version of a stage's files that live lacks from all machines, finds the live file that imports each one and who sent it, and says what the main session's rule of 27 December gives: `sender` (the sender's version is the oldest, or no other version has a line of its own), `look` (an older version with own lines), `no-sender`. Writes nothing into live; the versions and `table.json` go to `<stage>-rivals`.

Usage: python3 -I settle-rivals.py <stage> [<path part> …]"""
import base64
import glob
import hashlib
import json
import os
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mesh_read

os.environ["SEMIO_REPO_SELF_REINSTALL"] = "off"
ROOT = "/Users/ueli/Documents/semio"
HOME = os.path.expanduser("~/.local/share/semio/")
REPO = HOME + "repo/g/f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f/repo"
ORIGINS = "/Users/Shared/semio-store/v1/origins/"
MACHINES = [f"g1-m{number:02d}" for number in (1, 2, 3, 6, 7, 8, 10, 11, 14, 15, 16, 17, 18, 20, 21, 22)]


def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def clock(milliseconds):
    return time.strftime("%d %H:%M:%S", time.localtime(milliseconds / 1000))


def ask(machine, paths):
    rows = mesh_read.read(machine, paths)
    return machine, rows and list(rows.values())


def importer(path):
    folder = os.path.dirname(path)
    for _ in range(5):
        if os.path.isdir(folder):
            for base, _, names in os.walk(folder):
                for name in names:
                    if name.endswith((".ts", ".tsx", ".mjs", ".rs", ".py", ".css")):
                        text = open(os.path.join(base, name), encoding="utf8", errors="replace").read()
                        if os.path.basename(path) in text and any(os.path.normpath(os.path.join(base, found)) == path for found in re.findall(r'"([^"\n]+)"', text)):
                            return os.path.join(base, name)
        folder = os.path.dirname(folder)
    return None


def lines(path):
    try:
        return [line.strip() for line in open(path, encoding="utf8").read().split("\n") if line.strip()]
    except UnicodeDecodeError:
        return None


def main():
    os.chdir(ROOT)
    stage, parts = sys.argv[1], sys.argv[2:]
    tree, out = HOME + stage + "/tree/", HOME + stage + "-rivals/"
    os.makedirs(out, exist_ok=True)
    paths = sorted(path for path in json.load(open(HOME + stage + "/stage.json"))["bases"] if not os.path.exists(path) and (not parts or any(part in path for part in parts)))
    held = {path: [] for path in paths}
    silent = []
    for machine, rows in ThreadPoolExecutor(3).map(lambda name: ask(name, paths), MACHINES):
        if rows is None:
            silent.append(machine)
        for row in rows or []:
            if row.get("sha256") and row.get("base64") is not None:
                open(out + row["sha256"], "wb").write(base64.b64decode(row["base64"]))
                held[row["path"]].append((row["mtimeMs"], machine, row["sha256"]))
    needs = {path: importer(path) for path in paths}
    wanted = {name: sha(name) for name in set(filter(None, needs.values()))}
    sent = {}
    for segment in glob.glob(ORIGINS + "*/segments/*.jsonl"):
        for line in open(segment, encoding="utf8", errors="replace"):
            for name in wanted:
                if name + '"' in line:
                    event = json.loads(line)
                    if event.get("sha256") == wanted[name]:
                        sent[name] = min(sent.get(name, ("9",)), (event["hlc"], segment.split("/")[-3]))
    print(len(paths), "files not on live; no answer:", silent)
    table = {}
    for path in paths:
        name = needs[path]
        when, who = sent.get(name, (None, None))
        versions = sorted(held[path])
        own = next((version for version in versions if version[1] == who), None)
        others = {}
        for moment, machine, content in versions:
            if own and content != own[2]:
                mine, theirs = lines(out + own[2]), lines(out + content)
                others[content] = (moment, machine, None if mine is None or theirs is None else len([line for line in theirs if line not in set(mine)]))
        verdict = "no-sender" if own is None else "sender" if all(moment > own[0] or count == 0 for moment, _, count in others.values()) else "look"
        table[path] = {"importer": name, "sender": who, "verdict": verdict, "sha256": own and own[2], "versions": versions}
        print(f"\n{verdict.upper()} {path[-105:]}\n   importer {name and os.path.basename(name)} sent by {who} {when and clock(int(when[:13]))}")
        for content in dict.fromkeys(version[2] for version in versions):
            rows = [version for version in versions if version[2] == content]
            print("     ", content[:8], ", ".join(f"{machine} {clock(moment)}" for moment, machine, _ in rows), "| sender's" if own and content == own[2] else f"| own lines {others[content][2]}" if own else "")
    json.dump(table, open(out + "table.json", "w"), ensure_ascii=False, indent=1)
    print(time.strftime("%T"), {verdict: sum(row["verdict"] == verdict for row in table.values()) for verdict in ("sender", "look", "no-sender")})


if __name__ == "__main__":
    main()
