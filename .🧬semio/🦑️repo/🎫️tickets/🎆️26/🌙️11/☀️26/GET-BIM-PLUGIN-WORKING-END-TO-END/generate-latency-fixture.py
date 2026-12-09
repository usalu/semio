import json, sys
from pathlib import Path

LATENCY = Path(sys.argv[1])

def op(kind, **fields):
    return {"op": kind, **fields}

def press(at, **f): return op("press", at=at, **f)
def release(at, **f): return op("release", at=at, **f)
def click(at, **f): return op("click", at=at, **f)
def double(at, **f): return op("double", at=at, **f)
def finish(**f): return op("finish", **f)
def escape(**f): return op("escape", **f)
def hover(a, b, **f): return op("hover", **{"from": a, "to": b}, **f)
def typing(value, **f): return op("type", value=value, **f)
def submit(value, **f): return op("submit", value=value, **f)
def commit(step):
    return {**step, "commit": True}
def select(at):
    return click(at, utility="select")

def scenario(sid, utility, family, steps, edits, window="plan", description=""):
    return {"id": sid, "utility": utility, "window": window, "family": family, "description": description, "expectEdits": edits, "steps": steps}

chain_line = lambda sid, family, edits=1, d="": scenario(sid, sid, family, [press("f1"), hover("f1", "f2"), commit(click("f2")), escape()], edits, description=d or "Anchor the chain, rubber-band to the second point, click it to write the segment.")
arc = lambda sid: scenario(sid, sid, "chain", [click("f1"), click("f2"), hover("f2", "f3"), commit(click("f3")), escape()], 1, description="Start, end, then the through point of the arc.")
polyline = lambda sid: scenario(sid, sid, "chain", [click("f1"), click("f2"), hover("f2", "f3"), click("f3"), commit(double("f3")), escape()], 1, description="Three vertices, a double click writes the whole polyline.")
rect = lambda sid: scenario(sid, sid, "area", [press("f1"), hover("f1", "f3"), commit(release("f3"))], 1, description="Drag a rectangle from the first to the second corner and release.")
room = lambda sid: scenario(sid, sid, "area", [hover("p1", "p2"), commit(click("f2"))], "any", description="Click inside a room: the room is probed through a model clone.")
hostclick = lambda sid, family: scenario(sid, sid, family, [hover("s1", "s2"), commit(click("wS"))], 1, description="Hover along the south wall, click a free spot of it.")
drag = lambda sid: scenario(sid, sid, "duplicate" if sid == "copy" else "transform", [press("wH"), hover("wH", "f3"), commit(release("f3"))], 1, description="Press the wall, drag to the target, release.")

S = []
S += [chain_line("wall", "chain"), arc("wall-arc"), chain_line("curtain-wall", "chain"), chain_line("beam", "chain"), arc("beam-arc"), chain_line("grid", "chain"), polyline("railing"), polyline("ramp")]
S += [scenario("measure", "measure", "chain", [click("f1"), hover("f1", "f2"), commit(click("f2")), escape()], 0, description="Measure between two points; nothing is written.")]
S += [rect("slab"), room("slab-walls"), rect("ceiling"), room("ceiling-space"), rect("roof")]
S += [hostclick("window", "opening"), hostclick("door", "opening"), hostclick("opening", "opening")]
S += [scenario("column", "column", "point", [hover("p1", "p2"), commit(click("f2"))], 1, description="Hover the plan, click a free spot."),
      scenario("space", "space", "point", [hover("p1", "p2"), commit(click("f2"))], 1, description="Hover the plan, click inside a room."),
      scenario("stair", "stair", "point", [press("f1"), hover("f1", "f2"), commit(release("f2"))], 1, description="Press the foot, drag to the direction, release.")]
S += [scenario("component", "component", "place", [hover("p1", "p2"), commit(click("f2"))], 1, description="Hover the ghost of the first family over the plan, click to place.")]
S += [scenario("select", "select", "select", [hover("p1", "p2"), commit(click("wS"))], 0, description="Hover the plan, pick the wall under the pointer."),
      scenario("marquee", "select", "select", [press("p2"), hover("p2", "p1"), commit(release("p1"))], 0, description="Press on nothing and drag a right-to-left marquee over the plan.")]
S += [drag("move"), scenario("rotate", "rotate", "transform", [click("wV"), click("f2"), hover("f2", "f3"), commit(click("f3"))], 1, description="Pivot on a wall, reference direction, then the target direction.")]
S += [drag("copy"),
      scenario("mirror", "mirror", "duplicate", [click("wH"), hover("wH", "f3"), commit(click("f3"))], 1, description="Two clicks define the mirror line of the wall under the first."),
      scenario("array", "array", "duplicate", [click("wH"), click("f3"), hover("f3", "p2"), commit(click("p2"))], 1, description="Base, first copy, then the count along the direction."),
      scenario("array-radial", "array-radial", "duplicate", [click("wH"), click("f3"), hover("f3", "p2"), commit(click("p2"))], 1, description="Centre, reference point, then the angle step.")]
S += [scenario("offset", "offset", "reshape", [press("wV"), hover("wV", "side"), commit(press("side"))], 1, description="Press the wall, move to the side, click to write the parallel wall."),
      scenario("trim", "trim", "reshape", [click("wV"), hover("wV", "wH"), commit(click("wH"))], "any", description="Press the target wall, then the wall to meet it."),
      scenario("extend", "extend", "reshape", [click("wV"), hover("wV", "wH"), commit(click("wH"))], "any", description="Press the target wall, then the wall to extend to it."),
      scenario("align", "align", "reshape", [select("wV"), hover("wV", "wH"), commit(click("wH"))], "any", description="Select a wall, press the reference wall."),
      scenario("split", "split", "reshape", [hover("p1", "p2"), click("beamP"), hover("beamP", "f3"), commit(click("f3"))], "any", description="Press a beam where it parts, or a slab and its cut line."),
      scenario("split-wall", "split-wall", "split", [hover("s1", "s2"), commit(click("wS"))], 1, description="Hover along the south wall, click where it parts.")]
S += [scenario("sweep", "sweep", "sweep", [hover("s1", "s2"), commit(click("wS"))], 1, description="Hover along the south wall, click to write the baseboard sweep.")]
S += [scenario("dimension", "dimension", "annotate", [click("a1"), click("a2"), hover("a2", "dl"), commit(click("dl"))], 1, description="Two anchors, then the place of the dimension line."),
      scenario("tag", "tag", "annotate", [hover("p1", "p2"), commit(click("wS"))], 1, description="Hover the plan, click an element to tag."),
      scenario("text-note", "text-note", "annotate", [hover("p1", "p2"), commit(click("f2"))], 1, description="Hover the plan, click a place for the note."),
      scenario("leader", "leader", "annotate", [click("wS"), hover("wS", "f3"), commit(click("f3"))], 1, description="Click what to point at, then where the text goes.")]
S += [scenario("column-tilt", "column-tilt", "frame", [click("colP"), hover("colP", "f2"), commit(click("f2"))], "any", description="Click a column, then the point its top leans over."),
      scenario("curtain-grid", "curtain-grid", "frame", [hover("p1", "p2"), commit(click("cwP"))], "any", description="Hover, click near a curtain wall to add a grid line."),
      scenario("curtain-cell", "curtain-cell", "frame", [hover("p1", "p2"), commit(click("cwP"))], "any", description="Hover, click a curtain cell to open it.")]
S += [scenario("route", "route", "route", [click("f1"), hover("f1", "f2"), click("f2"), hover("f2", "f3"), click("f3"), commit(double("f3")), escape()], "any", description="Three vertices of a duct, a double click writes the element.")]
S += [scenario("support", "support", "structure", [hover("p1", "p2"), commit(click("wS"))], "any", description="Hover, click an analytical member."),
      scenario("load-point", "load-point", "structure", [hover("p1", "p2"), commit(click("wS"))], "any", description="Hover, click an analytical member."),
      scenario("load-line", "load-line", "structure", [click("wS"), hover("wS", "wH"), commit(click("wS"))], "any", description="Two stations on one member."),
      scenario("load-area", "load-area", "structure", [hover("p1", "p2"), commit(click("wS"))], "any", description="Hover, click an analytical member.")]
S += [scenario("viewport", "viewport", "viewports", [hover("p1", "p2"), commit(click("f2"))], "any", window="sheet", description="Hover the sheet window, click to place the next view."),
      scenario("select-sheet", "select", "viewports", [press("f2"), hover("f2", "f3"), commit(release("f3"))], "any", window="sheet", description="Press a viewport of the sheet, drag it, release.")]
S += [scenario("typed-line", "wall", "typed", [submit("1, 1"), typing("@4.25<30"), commit(submit("@4<0")), escape()], 1, description="Type an anchor point, keystroke the polar offset, submit it.")]

models = {
  "house": {
    "description": "The bundled family house: nine ground-floor walls, openings, families and components, three sheets. The basement plan view is dropped so the ground plan is the active plan, and one ground beam and one ground curtain wall are added.",
    "source": "house-asset",
    "dropViews": ["v-plan-st-basement"],
    "extras": {"beams": [{"id": "bm-latency", "storey": "st-ground", "from": [4.5, 1.0], "to": [9.0, 1.0]}], "curtainWalls": [{"id": "cw-latency", "storey": "st-ground", "from": [0.0, -2.0], "to": [6.0, -2.0]}]},
    "anchors": {"f1": [1.0, 1.0], "f2": [6.0, 2.5], "f3": [6.0, 6.5], "p1": [0.5, 0.5], "p2": [9.5, 6.5], "s1": [0.5, 0.1], "s2": [9.5, 0.1], "wS": [4.3, 0.0], "wV": [3.6, 3.4], "wH": [9.0, 5.0], "side": [6.0, 3.4], "empty": [8.7, 3.0], "a1": [0.0, 0.0], "a2": [10.0, 0.0], "dl": [5.0, -1.5], "colP": [4.0, 3.0], "beamP": [6.0, 1.0], "cwP": [3.0, -2.0]}
  },
  "large": {
    "description": "A generated lattice tower: the house asset as template, every storey a 16 by 15 bay lattice of 4 m bays with windows, doors, columns, beams, a slab, curtain walls, components and spaces, 33 grid lines for the building.",
    "source": "house-asset",
    "dropViews": ["v-plan-st-basement"],
    "lattice": {"storeys": 20, "rows": 15, "columns": 16, "bay": 4.0, "storeyHeight": 3.0, "windowEvery": 3, "windowsPerStorey": 64, "doorEvery": 7, "doorsPerStorey": 16, "columnEvery": 2, "beamsPerStorey": 16, "curtainWallsPerStorey": 4, "componentsPerStorey": 8, "spacesPerStorey": 16},
    "extras": {"beams": [], "curtainWalls": []},
    "anchors": {"f1": [1.0, 1.0], "f2": [6.0, 2.5], "f3": [6.0, 6.5], "p1": [0.5, 0.5], "p2": [9.5, 6.5], "s1": [0.5, 0.1], "s2": [9.5, 0.1], "wS": [6.0, 0.0], "wV": [4.0, 2.0], "wH": [6.0, 4.0], "side": [6.0, 2.0], "empty": [2.0, 3.0], "a1": [0.0, 0.0], "a2": [4.0, 0.0], "dl": [2.0, -1.5], "colP": [8.0, 8.0], "beamP": [6.0, 2.0], "cwP": [2.0, -2.0]}
  }
}

budgets = {
  "interactive": {"description": "The interactive feel on an optimised build: a pointer move, including the render of the window body, fits a quarter of a 60 Hz frame; a commit fits one frame.", "perMoveP95Ms": 4.0, "perMoveMaxMs": 16.0, "firstMoveMaxMs": 50.0, "commitP95Ms": 16.0, "scalingFactor": 2.0, "scalingFloorMs": 0.25},
  "prototype": {"description": "The prototype test profile: the BIM crates compile at opt-level 1 (the profile constraints file), every other crate unoptimised with debug assertions. Ten times the interactive budget, so a regression of the hot path still fails while the unoptimised host plumbing does not.", "perMoveP95Ms": 40.0, "perMoveMaxMs": 160.0, "firstMoveMaxMs": 2000.0, "commitP95Ms": 160.0, "scalingFactor": 4.0, "scalingFloorMs": 2.0}
}

doc = {
  "schema": "bim.tool-latency.scenarios/v1",
  "description": "One scripted pointer interaction per tool of the BIM gesture registry, replayed on a small and a large model through the mounted editor app. Language-agnostic: any runner that replays these scripts and writes bim.tool-latency.results/v1 is judged by the same budgets.",
  "sampling": {"percentile": "nearest-rank", "unit": "microseconds"},
  "defaults": {"moves": 200, "wobbleMetres": 0.12, "wobbleCycles": 3, "toolTimeCapSeconds": 150, "canvas": {"width": 800, "height": 600, "pixelsPerMetre": 40}},
  "budgets": budgets,
  "models": models,
  "scenarios": S,
}
out = LATENCY / "🧫️fixtures" / "🔣️.json"
out.write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
print(len(S), "scenarios ->", out)
