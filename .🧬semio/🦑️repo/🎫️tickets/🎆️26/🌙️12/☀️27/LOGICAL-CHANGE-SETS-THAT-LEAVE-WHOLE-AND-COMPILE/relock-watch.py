"""🔁️ Starts lean-builds' `relock.py` once no manifest has changed for five minutes and wakes somebody only when there is something to tell: a stage was made, a workspace is left out that was not before, or the run failed. It writes nothing to live; the main session lands the stages.

Usage: python3 -I relock-watch.py [--minutes 600]; exit 1 with the reason. Its memory is `~/.local/share/semio/relock-watch.json`."""
import glob
import json
import os
import subprocess
import sys
import time

RELOCK = "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/relock/relock.py"
JOURNALS = "/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"
MEMORY = os.path.expanduser("~/.local/share/semio/relock-watch.json")
QUIET = 300


def newest(offsets, last):
    for journal in glob.glob(JOURNALS):
        size, at = os.path.getsize(journal), offsets.get(journal, 0)
        if size <= at:
            continue
        with open(journal, "rb") as handle:
            handle.seek(at)
            data = handle.read(size - at)
        end = data.rfind(b"\n") + 1
        offsets[journal] = at + end
        for line in data[:end].decode("utf8", "replace").split("\n"):
            if 'Cargo.toml"' in line:
                event = json.loads(line)
                if os.path.basename(event["path"]) == "Cargo.toml":
                    last = max(last, int(event["hlc"][:13]) / 1000)
    return last


def names(rows):
    return sorted(rows) if isinstance(rows, dict) else sorted(row if isinstance(row, str) else str(row.get("workspace") or row.get("name") or row) for row in rows or [])


def main():
    limit = time.time() + 60 * int(sys.argv[sys.argv.index("--minutes") + 1] if "--minutes" in sys.argv else 600)
    memory = json.load(open(MEMORY)) if os.path.exists(MEMORY) else {"judged": 0, "left_out": None}
    offsets, last, again = {}, 0, 0
    while time.time() < limit:
        last = newest(offsets, last)
        now = time.time()
        if (last > memory["judged"] or again and now >= again) and now - last >= QUIET:
            begin = now
            done = subprocess.run(["nice", "python3", "-I", RELOCK, "--language=en"], capture_output=True, text=True, env={**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off"})
            if done.returncode == 4:
                time.sleep(120)
                continue
            try:
                answer = json.loads(done.stdout.strip().split("\n")[-1])
            except (ValueError, IndexError):
                print(time.strftime("%T"), "FAILED, exit", done.returncode, "\n", (done.stdout + done.stderr)[-1500:])
                return 1
            waits = [name for name, why in answer["left_out"].items() if str(why).startswith("waits until")]
            left = sorted(set(names(answer.get("left_out"))) - set(waits))
            fresh = sorted(set(left) - set(memory["left_out"])) if memory["left_out"] is not None else []
            again = time.time() + QUIET if answer.get("again") or waits else 0
            print(time.strftime("%T"), f"exit {done.returncode}, {time.time() - begin:.0f} s, stages {names(answer.get('stages'))}, again {names(answer.get('again')) + waits}, left out {len(left)}, new among them {fresh}", flush=True)
            open_now = set(waits) | set(names(answer.get("again")))
            memory = {"judged": begin, "left_out": sorted(set(left) | (set(memory["left_out"] or []) & open_now))}
            json.dump(memory, open(MEMORY, "w"), ensure_ascii=False)
            if answer.get("stages") or fresh or done.returncode not in (0, 3):
                print(done.stdout.strip().split("\n")[-1][:4000])
                return 1
        time.sleep(30)
    return 0


if __name__ == "__main__":
    sys.exit(main())
