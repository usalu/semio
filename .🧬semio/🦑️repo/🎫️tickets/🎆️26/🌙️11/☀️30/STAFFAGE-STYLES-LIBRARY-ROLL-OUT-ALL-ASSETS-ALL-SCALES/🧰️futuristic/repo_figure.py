"""🧭 Open a modelling bench using the repository-managed runtime."""
import json
import subprocess
from bench_c import CATALOG, HERE, Fig

def figure(folder):
    artist=Fig.__new__(Fig)
    artist.folder=folder
    artist.asset=json.loads((CATALOG/folder/"🔣️.json").read_text())["asset"]
    artist.materials={m["id"] for m in artist.asset["materials"]}
    dump=json.loads(subprocess.check_output(["repo","tools","exec","--light","bun","--",str(HERE/"🔎️inspect-c.ts"),folder,"--json"],text=True))
    artist.frames,artist.bounds,artist.sheets=dump["frames"],dump["bounds"],{}
    return artist
