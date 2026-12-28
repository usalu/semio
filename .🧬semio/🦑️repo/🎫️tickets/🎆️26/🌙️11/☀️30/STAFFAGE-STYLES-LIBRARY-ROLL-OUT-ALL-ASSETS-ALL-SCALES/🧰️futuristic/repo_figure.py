"""🧭 Open a modelling bench using the repository-managed runtime."""
import json
import sys
from pathlib import Path
from bench_c import CATALOG, HERE, Fig
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import engine

def figure(folder):
    artist=Fig.__new__(Fig)
    artist.folder=folder
    artist.asset=json.loads((CATALOG/folder/"🔣️.json").read_text())["asset"]
    artist.materials={m["id"] for m in artist.asset["materials"]}
    dump=json.loads(engine.facts("futuristic",folder).read_text(encoding="utf-8"))
    artist.frames,artist.bounds,artist.sheets=dump["frames"],dump["bounds"],{}
    return artist
