"""🧺️ Fetches many missing new files at once: ONE round over all machines for every target and importer, then a second one only for what the fetched files import themselves. Same rules as `fetch-missing.py` and `rival-check.py`, file by file:
the sender of the importer has the file; never deleted before (git and journals); every machine answered (g1-m03 refuses reads and is named); no machine has other bytes, or every rival is newer than the sender's version and was written after this importer had arrived there. Create-only; every version seen is saved; each file is logged and must be in the hub's journal at the end.

usage: python3 -I fetch-batch.py <importer>=<specifier> [<importer>=<specifier> …]

Exit 0: all fetched and published, 5: at least one was not, the others are live.
"""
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

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
HOME = os.path.expanduser("~/.local/share/semio/")
REPO = HOME + "repo/g/f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f/repo"
MACHINES = [f"g1-m{number:02d}" for number in (1, 2, 3, 6, 7, 8, 10, 11, 14, 15, 16, 17, 18, 20, 21, 22)]
ENVIRONMENT = {**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off", "GIT_OPTIONAL_LOCKS": "0"}
CODE = (".ts", ".tsx", ".mjs", ".mts")


def digest(content):
    return hashlib.sha256(content).hexdigest()


def ask(machine, paths):
    return machine, mesh_read.read(machine, paths)


def survey(paths):
    with ThreadPoolExecutor(4) as pool:
        return dict(pool.map(lambda machine: ask(machine, paths), MACHINES))


def sender_of(importer, content):
    first = None
    for journal in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
        if os.path.getmtime(journal) < time.time() - 2 * 86400:
            continue
        with open(journal, encoding="utf8", errors="replace") as lines:
            for line in lines:
                if content in line:
                    event = json.loads(line)
                    if event.get("path") == importer and (first is None or event["hlc"] < first[0]):
                        first = (event["hlc"], journal.split("/")[-3])
    if first and first[1] == "g1-server":
        with open(HOME + "m10-restored-live.tsv", encoding="utf8") as rows:
            for row in rows:
                cells = row.rstrip("\n").split("\t")
                if content in cells and importer in cells:
                    return next((cell for cell in cells if cell.startswith("g1-m")), first[1])
    return first and first[1]


def main():
    os.chdir(ROOT)
    wanted = {}
    for pair in sys.argv[1:]:
        importer, specifier = pair.rsplit("=", 1)
        target = os.path.normpath(os.path.join(os.path.dirname(importer), specifier))
        if not os.path.exists(target):
            wanted.setdefault(target, importer)
    live, refused = [], []
    for depth in range(4):
        wanted = {target: importer for target, importer in wanted.items() if not os.path.exists(target)}
        if not wanted:
            break
        importers = sorted({importer for importer in wanted.values() if os.path.isfile(importer)})
        contents = {importer: digest(open(importer, "rb").read()) for importer in importers}
        senders = {importer: sender_of(importer, contents[importer]) for importer in importers}
        answers = survey(sorted(wanted) + importers)
        silent = [machine for machine in MACHINES if answers[machine] is None]
        print(time.strftime("%H:%M:%S"), len(wanted), "wanted, no answer:", silent, flush=True)
        following = {}
        for target, importer in wanted.items():
            rows = {machine: answers[machine].get(target) or {} for machine in MACHINES if answers[machine]}
            have = {machine: row for machine, row in rows.items() if row.get("sha256")}
            for machine, row in have.items():
                folder = f"{HOME}restore-reads-{time.strftime('%Y-%m-%d')}/{machine}/"
                os.makedirs(folder, exist_ok=True)
                with open(folder + digest(target.encode())[:10] + "-" + row["sha256"][:8], "wb") as file:
                    file.write(base64.b64decode(row["base64"]))
            sender = senders.get(importer)
            if sender is None and len({row["sha256"] for row in have.values()}) == 1:
                sender = min(have, key=lambda machine: have[machine]["mtimeMs"])
            reasons = [f"no answer from {silent}"] if silent else []
            if sender not in have:
                reasons.append(f"the sender {sender} does not have it, but {sorted(have)}" if have else "nobody has it")
            else:
                own = have[sender]
                for machine, row in have.items():
                    if row["sha256"] == own["sha256"]:
                        continue
                    there = answers[machine].get(importer) or {}
                    if not (own["mtimeMs"] < row["mtimeMs"] and there.get("sha256") == contents.get(importer) and there["mtimeMs"] < row["mtimeMs"]):
                        reasons.append(f"{machine} has {row['sha256'][:8]}, not certainly a later stand-in")
            if subprocess.run(["python3", "-I", os.path.join(HERE, "forbidden.py"), target], stdout=subprocess.DEVNULL).returncode != 0:
                reasons.append("no standing permission covers this path")
            if subprocess.run(["python3", "-I", os.path.join(HERE, "deleted-before.py"), target], stdout=subprocess.DEVNULL).returncode != 0:
                reasons.append("deleted before, or the history could not be read")
            if reasons:
                refused.append(target)
                print("NOT FETCHED", target, "|", "; ".join(reasons), flush=True)
                continue
            content = base64.b64decode(own["base64"])
            assert digest(content) == own["sha256"]
            os.makedirs(os.path.dirname(target), exist_ok=True)
            part = os.path.expanduser(f"~/.local/share/semio/fetch-batch-{os.getpid()}.part")
            with open(part, "wb") as file:
                file.write(content)
            try:
                os.link(part, target)
            except FileExistsError:
                print("already there", target)
                continue
            finally:
                os.unlink(part)
            rivals = sorted({row["sha256"][:8] for row in have.values()} - {own["sha256"][:8]})
            live.append(target)
            print(time.strftime("%H:%M:%S"), "LIVE", own["sha256"][:8], "from", sender, "stand-ins " + ",".join(rivals) if rivals else "no rival", target, flush=True)
            with open(HOME + "m10-restored-live.tsv", "a", encoding="utf8") as log:
                log.write("\t".join([target, own["sha256"], time.strftime("%H:%M:%S"), sender, "change-sets, standing yes, fetch-batch.py", "imported by " + importer]) + "\n")
            if target.endswith(CODE):
                for specifier in re.findall(r'(?:from|import)\s*\(?\s*"(\.{1,2}/[^"?]+)"', content.decode("utf8", "replace")):
                    needed = os.path.normpath(os.path.join(os.path.dirname(target), specifier))
                    if not os.path.exists(needed) and needed not in refused:
                        following[needed] = target
            if target.endswith((".toml", ".rs")):
                text = content.decode("utf8", "replace")
                named = re.findall(r'#\[path\s*=\s*"([^"]+)"\]', text) + re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"', text)
                if target.endswith(".toml"):
                    named = [path if path.endswith(".rs") else path + "/Cargo.toml" for path in re.findall(r'\bpath\s*=\s*"([^"]+)"', text)]
                for path in named:
                    needed = os.path.normpath(os.path.join(os.path.dirname(target), path))
                    if not os.path.exists(needed) and needed not in refused:
                        following[needed] = target
        wanted = following
    if live:
        done = subprocess.run(["python3", "-I", os.path.join(HERE, "published-paths.py"), *live], stdout=subprocess.PIPE)
        print(done.stdout.decode("utf8", "replace").strip(), flush=True)
    return 5 if refused else 0


sys.exit(main())
