"""📦️ Fetches the Cargo packages that live's manifests name and live lacks, with their sources, at most four rounds: `cargo-gaps.py` of the main session finds them, `fetch-batch.py` holds all the rules. Exit 0: no manifest is missing.

Usage: python3 -I cargo-gap-fetch.py"""
import os
import subprocess
import sys
import time

os.environ["SEMIO_REPO_SELF_REINSTALL"] = "off"
ROOT = "/Users/ueli/Documents/semio"
HERE = os.path.dirname(os.path.abspath(__file__))
GAPS = ROOT + "/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/cargo-gaps.py"


def gaps():
    text = subprocess.run(["python3", "-I", GAPS], cwd=ROOT, stdout=subprocess.PIPE).stdout.decode("utf8")
    rows = [line.split("\t")[:2] for line in text.split("\n") if "\t" in line]
    return text, [f"{manifest}={os.path.relpath(missing, os.path.dirname(manifest) or '.')}" for missing, manifest in rows]


def main():
    os.chdir(ROOT)
    for turn in range(1, 5):
        text, pairs = gaps()
        if not pairs:
            break
        print(time.strftime("%T"), "round", turn, len(pairs), "missing", flush=True)
        if subprocess.run(["nice", "python3", "-u", "-I", os.path.join(HERE, "fetch-batch.py"), *pairs]).returncode != 0:
            break
    text, pairs = gaps()
    print(time.strftime("%T"), text.strip()[-1500:], flush=True)
    return 1 if pairs else 0


if __name__ == "__main__":
    sys.exit(main())
