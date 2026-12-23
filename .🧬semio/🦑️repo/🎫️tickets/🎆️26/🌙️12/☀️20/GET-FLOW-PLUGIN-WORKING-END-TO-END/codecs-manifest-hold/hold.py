"""🪝 Holds the pixels-codecs manifest that matches the local sources and puts the synced bytes back before the replica can publish.

Usage: python3 -I hold.py <repository root>. Ends when the replica leaves `consent-pending`, on SIGTERM/SIGINT or when someone else edits the manifest.
"""
import json
import pathlib
import signal
import sys
import time

here = pathlib.Path(__file__).resolve().parent
target = pathlib.Path(sys.argv[1]) / "🧰️framework/🔨️modules/🔲️pixels/🎞️codecs/📦️packages/🦀️rust/Cargo.toml"
state = pathlib.Path.home() / "Library/Application Support/semio/fleet/entry/state.json"
synced, matching = (here / "synced.toml").read_bytes(), (here / "matching.toml").read_bytes()


def phase():
    try:
        return json.loads(state.read_text())["phase"]
    except (OSError, ValueError, KeyError):
        return "unreadable"


def stop(*_):
    raise SystemExit


signal.signal(signal.SIGTERM, stop)
signal.signal(signal.SIGINT, stop)
if phase() != "consent-pending" or target.read_bytes() != synced:
    sys.exit("not swapped: the replica is active or the manifest differs")
reason = "stopped"
try:
    target.write_bytes(matching)
    print("swapped", flush=True)
    while True:
        time.sleep(0.25)
        now = phase()
        if now not in ("consent-pending", "unreadable"):
            reason = f"replica {now}"
            break
        if target.read_bytes() != matching:
            reason = "edited elsewhere"
            break
finally:
    if target.read_bytes() == matching:
        target.write_bytes(synced)
    print("restored:", reason, flush=True)
