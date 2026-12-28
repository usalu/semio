"""🚑️ Keeps the interface bundling: after each change of a script of the interface it runs the main session's bundle check, and when that fails `heal-by-journal.py` (the sender from the journals, create-only), then its `who-has.py --fetch` (one question per machine for all missing files), then its `heal-now.py`; what that cannot close goes to `ui-gap-fetch.py`, which asks every machine. After a repair the shell has to start in both languages. A gap gets 75 seconds first, because a change arrives in several turns. Each gap is counted in `~/.local/share/semio/ui-gaps.tsv`: opened, closed, minutes, closed by `sync`, `watcher` or `hand` (`open`: given up), missing imports. Silent while all is well. After each new Cargo.toml it also looks for packages that live's manifests name and live lacks, and fetches them with `cargo-gap-fetch.py`.

Usage: python3 -I heal-watch.py [--minutes 900]; exit 1 when somebody has to look: a changed second half (3), nobody has the file (4), two versions of a fetched file, or a shell that does not start. Log: `~/.local/share/semio/heal-watch.log`."""
import glob
import json
import os
import re
import subprocess
import sys
import time

ROOT = "/Users/ueli/Documents/semio"
MAIN = ROOT + "/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/"
HERE = os.path.dirname(os.path.abspath(__file__)) + "/"
BUN = os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun")
JOURNALS = "/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"
GAPS = HERE + "cargo-gaps-all.py"
LOG = os.path.expanduser("~/.local/share/semio/heal-watch.log")
COUNT = os.path.expanduser("~/.local/share/semio/ui-gaps.tsv")
SCRIPT = (".ts", ".tsx", ".json", ".mjs", ".css")


def say(*words):
    line = time.strftime("%T ") + " ".join(str(word) for word in words)
    print(line, flush=True)
    open(LOG, "a", encoding="utf8").write(line + "\n")


def run(command, limit):
    try:
        done = subprocess.run(["nice", *command], capture_output=True, text=True, timeout=limit, env={**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off", "BUN_RUNTIME_TRANSPILER_CACHE_PATH": "0"})
        return done.returncode, (done.stdout + done.stderr).strip()
    except subprocess.TimeoutExpired:
        return 124, "time limit"


def changed(offsets):
    hit = False
    for journal in glob.glob(JOURNALS):
        size, at = os.path.getsize(journal), offsets.get(journal)
        if at is None:
            at = 0 if offsets.get("ready") else size
        if size <= at:
            offsets[journal] = size
            continue
        with open(journal, "rb") as handle:
            handle.seek(at)
            data = handle.read(size - at)
        end = data.rfind(b"\n") + 1
        offsets[journal] = at + end
        for line in data[:end].decode("utf8", "replace").split("\n"):
            if line and (not hit or "Cargo.toml" in line):
                path = json.loads(line)["path"]
                offsets["package"] = offsets.get("package", False) or path.endswith("/Cargo.toml")
                hit = hit or path.startswith("🧰️framework/") and path.endswith(SCRIPT) and "/🦑️repo/" not in path
    offsets["ready"] = True
    return hit


def count(opened, how, text):
    missing = len(set(re.findall(r'Could not resolve: "([^"]+)"', text)))
    with open(COUNT, "a", encoding="utf8") as handle:
        handle.write("\t".join([time.strftime("%Y-%m-%d %T", time.localtime(opened)), time.strftime("%T"), str(round((time.time() - opened) / 60, 1)), how, str(missing)]) + "\n")


def bundles():
    code, text = run([BUN, MAIN + "ui-bundle-check.ts"], 120)
    if code or "FAILS" in text:
        return False, text
    code, text = run([BUN, HERE + "shell-start-check.ts"], 150)
    return code == 0, text


def main():
    os.chdir(ROOT)
    limit = time.time() + 60 * int(sys.argv[sys.argv.index("--minutes") + 1] if "--minutes" in sys.argv else 900)
    offsets, due, packages = {}, True, 0
    changed(offsets)
    while time.time() < limit:
        due = changed(offsets) or due
        packages = time.time() + 90 if offsets.pop("package", False) else packages
        if packages and time.time() >= packages:
            packages = 0
            code, answer = run(["python3", "-I", GAPS], 300)
            if " 0 missing" not in answer:
                say("PACKAGES MISSING", answer[-600:])
                code, answer = run(["python3", "-I", HERE + "cargo-gap-fetch.py"], 1800)
                say("cargo-gap-fetch exit", code, answer[-900:])
                if code:
                    return 1
        if due:
            due = False
            good, text = bundles()
            if not good:
                opened, first = time.time(), text
                say("BROKEN", text[-700:])
                time.sleep(75)
                good, text = bundles()
                if good:
                    count(opened, "sync", first)
                    say("closed by the sync")
                    continue
                healed = ""
                code, answer = run(["python3", "-I", HERE + "heal-by-journal.py"], 1500)
                say("heal-by-journal exit", code, answer[-900:])
                healed += answer
                if code not in (0, 3):
                    answer = run(["python3", "-I", MAIN + "who-has.py", "--fetch"], 600)[1]
                    healed += answer
                    say("who-has", answer[-900:])
                    code = 0 if bundles()[0] else 5
                if code not in (0, 3):
                    code, answer = run(["python3", "-I", MAIN + "heal-now.py"], 1500)
                    healed += answer
                    say("heal-now exit", code, answer[-900:])
                good, text = bundles()
                rivals = "versions " in answer and "versions 1" not in answer
                if not good and code != 3:
                    answer = run(["python3", "-I", HERE + "ui-gap-fetch.py"], 1500)[1]
                    healed += answer
                    say("ui-gap-fetch", answer[-700:])
                    good, text = bundles()
                if not good:
                    count(opened, "open", first)
                    say("STILL BROKEN", text[-900:])
                    return 1
                count(opened, "watcher" if " LIVE" in healed else "sync", first)
                code, answer = run([BUN, HERE + "shell-start-check.ts"], 120)
                say("HEALED, shell", code, answer[:200])
                if code or rivals:
                    say("LOOK: the shell does not start" if code else "LOOK: a fetched file has more than one version")
                    return 1
        time.sleep(30)
    return 0


if __name__ == "__main__":
    sys.exit(main())
