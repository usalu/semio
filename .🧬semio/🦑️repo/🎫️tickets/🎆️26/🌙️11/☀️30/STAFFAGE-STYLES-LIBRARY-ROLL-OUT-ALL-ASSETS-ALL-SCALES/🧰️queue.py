"""🎟️ Roll-out work queue: atomic claims of asset chunks per style.

Usage: python3 🧰️queue.py claim <style> <worker> [chunk] | done <style> <chunk> | release <style> <chunk> | status [style]
"""
import json, os, sys, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
CHUNKS = json.loads((HERE / "🗂️queue.json").read_text(encoding="utf-8"))["chunks"]
STYLES = ["goofy", "aquarell", "manga", "futuristic", "retro"]


def mark(style, chunk):
    return HERE / "🔒️claims" / style / chunk["id"]


def claim(style, worker, chunk_id=None):
    (HERE / "🔒️claims" / style).mkdir(parents=True, exist_ok=True)
    chunks = CHUNKS if chunk_id is None else (find(chunk_id),)
    for chunk in chunks:
        try:
            mark(style, chunk).mkdir()
        except FileExistsError:
            continue
        (mark(style, chunk) / "claim.json").write_text(json.dumps({"worker": worker, "at": time.strftime("%Y-%m-%dT%H:%M:%S")}), encoding="utf-8")
        print(json.dumps(chunk, ensure_ascii=False, indent=1))
        return
    print("EMPTY")


def find(cid):
    return next(c for c in CHUNKS if c["id"] == cid)


def done(style, cid):
    (mark(style, find(cid)) / "done").write_text(time.strftime("%Y-%m-%dT%H:%M:%S"), encoding="utf-8")
    print("done", style, cid)


def release(style, cid):
    path = mark(style, find(cid))
    for f in path.iterdir():
        f.unlink()
    path.rmdir()
    print("released", style, cid)


def status(styles):
    for style in styles:
        state = {"done": [], "claimed": [], "open": []}
        for chunk in CHUNKS:
            path = mark(style, chunk)
            state["done" if (path / "done").exists() else "claimed" if path.exists() else "open"].append(chunk["id"])
        print(style, {k: len(v) for k, v in state.items()}, "claimed:", " ".join(state["claimed"]))


if __name__ == "__main__":
    cmd, *args = sys.argv[1:]
    {"claim": lambda: claim(*args), "done": lambda: done(*args), "release": lambda: release(*args),
     "status": lambda: status(args or STYLES)}[cmd]()
