"""🪧️ Plays every mode of the eight building-area tools and checks which prompt each step shows, in English and German.

python3 -I building-area-prompts.py  (beside the simulator's folder)
"""
import json
import pathlib
import subprocess
import sys

TICKET = pathlib.Path(__file__).resolve().parents[1]
ASSETS = next(TICKET.parents[6].glob("✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions"))


def key(k):
    return {"event": "key", "key": k}


def click(x, y, z=0):
    return [["pointer.move", [x, y, z]], ["pointer.down", [x, y, z]]]


def play(tool, events):
    spec = next(ASSETS.glob(f"*aec.building*/🕹️interactions/*{tool}.json"))
    script = TICKET / "🗑️generated" / "building-area-prompts.json"
    script.parent.mkdir(exist_ok=True)
    script.write_text(json.dumps(events), encoding="utf8")
    out = subprocess.run([sys.executable, "-I", str(TICKET / "simulate-interaction.py"), str(spec), "--script", str(script)], capture_output=True, text=True, encoding="utf8", check=True).stdout
    script.unlink()
    last = out.split("\nstep ")[-1].split("\n")
    at = next(k for k, line in enumerate(last) if line.startswith("    label hint"))
    return {line.split(": ", 1)[0].strip(): line.split(": ", 1)[1] for line in last[at + 1 : at + 3]}


ROOM = [*click(0, 0), *click(4, 3)]
CASES = (
    ("placeSlab", [], "Click the first corner", "Erste Ecke"),
    ("placeSlab", [key("Tab")], "Click the start of the first edge", "Anfang der ersten Kante"),
    ("placeSlab", [*click(0, 0), ["pointer.move", [2, 2, 0]]], "Click the opposite corner", "Gegenecke"),
    ("placeSlab", [key("Tab"), *click(0, 0), *click(4, 0)], "Drag the width", "Breite zu einer Seite"),
    ("placeCeiling", [*click(0, 0)], "Click the opposite room corner", "Gegenüberliegende Raumecke"),
    ("placeCeiling", ROOM, "Grid is centred", "Raster ist mittig"),
    ("placeCeiling", [*ROOM, key("m")], "Grid starts at the corner", "Raster beginnt in der Ecke"),
    ("placeCeiling", [*ROOM, key("m"), key("m")], "Click the grid origin", "Rasterursprung"),
    ("placeRoof", [], "Gable roof", "Satteldach"),
    ("placeRoof", [key("m")], "Flat roof", "Flachdach"),
    ("placeRoof", [key("m"), key("m")], "Shed roof", "Pultdach"),
    ("placeRoof", [*ROOM], "Gable roof: drag or type the eave", "Satteldach: Traufhöhe"),
    ("placeRoof", [*ROOM, ["pointer.down", [4, 3, 0]]], "Gable roof: drag or type the pitch", "Satteldach: Neigung"),
    ("placeRoof", [key("m"), *ROOM], "Flat roof: drag", "Flachdach: Traufhöhe"),
    ("placeRoof", [key("m"), key("m"), *ROOM], "Shed roof: drag or type the eave", "Pultdach: Traufhöhe"),
    ("placeRoof", [key("m"), key("m"), *ROOM, ["pointer.down", [4, 3, 0]]], "Shed roof: drag or type the pitch", "Pultdach: Neigung"),
    ("placeStair", [], "Straight stair", "Gerade Treppe"),
    ("placeStair", [key("Tab")], "Half-turn stair", "Gegenläufige Treppe"),
    ("placeStair", [*click(0, 0)], "Straight: click the end", "Gerade: Ende"),
    ("placeStair", [key("Tab"), *click(0, 0)], "Half-turn: click the end", "Gegenläufig: Ende"),
    ("placeStair", [*click(0, 0), *click(4.5, 0)], "Drag the width", "Laufbreite"),
    ("placeFoundation", [], "Pad: click the centre", "Einzelfundament: Mitte"),
    ("placeFoundation", [*click(0, 0), ["pointer.move", [1, 1, 0]]], "Pad: drag the size", "Einzelfundament: Größe"),
    ("placeFoundation", [key("m")], "Strip: click the start", "Streifenfundament: Beginn"),
    ("placeFoundation", [key("m"), *click(0, 0)], "Strip: click along", "Streifenfundament: entlang"),
    ("placeFoundation", [key("m"), key("m")], "Raft: click the first", "Plattenfundament: erste"),
    ("placeFoundation", [key("m"), key("m"), *click(0, 0)], "Raft: click the opposite", "Plattenfundament: gegenüberliegende"),
    ("placeColumn", [], "Click to place the column", "Klicken, um die Stütze"),
    ("placeColumn", [key("Tab")], "Grid: click the first", "Raster: ersten"),
    ("placeMushroomColumn", [], "Click the column axis", ""),
    ("placeConcreteWall", [*click(0, 0)], "Click the next corner · o 45°", "Nächste Ecke anklicken · o 45°"),
    ("placeConcreteWall", [*click(0, 0), key("o")], "Click the next corner on a 45°", "Nächste Ecke in 45°"),
)
failed = 0
for tool, events, en, de in CASES:
    shown = play(tool, events)
    if not (shown["en"].startswith(en) and shown["de"].startswith(de)):
        failed += 1
        print(f"FAIL {tool} {events}: {shown}")
print(f"{len(CASES)} prompt cases, {failed} failures")
sys.exit(1 if failed else 0)
