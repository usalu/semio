"""🌳 Hand-plotted overlapping leaf sprays and stemmed fruit for the approval apple tree."""
from pathlib import Path
import json
import runpy
import sys

here = Path(__file__).resolve().parent
ticket = here.parent
asset_path = Path("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/apple-tree/🎭️styles/manga/🔣️.json")
target = ticket / "🗑️generated/manga/apple-final/revision.json"
facts = json.loads((ticket / "🗑️generated/manga/eval/apple-tree.json").read_text())
source = json.loads(asset_path.read_text())
sys.argv = [str(here / "author.py")]
helpers = runpy.run_path(str(here / "author.py"))
flat, solid = helpers["FLAT"], helpers["SOLID"]
inks = {"W": "white", "L": "tone-light", "D": "tone-dark", "K": "black"}
crown = """west-canopy w1 W x -3.32,3.35,-.3,.12,.19 -3.09,3.35,-.35,.49,.59 -2.63,3.38,-.3,.75,.91 -1.96,3.48,-.22,.84,1.26 -1.22,3.62,-.13,.53,.98 -.68,3.65,-.04,.17,.4
west-fore w1 W z -1.42,3.34,-3.02,.16,.12 -1.5,3.39,-2.83,.56,.47 -1.62,3.43,-2.43,.93,.68 -1.91,3.52,-1.73,1.03,.82 -1.94,3.55,-.84,.76,.6 -1.61,3.58,-.38,.29,.26
west-skirt w1 L z -1.59,3.48,.15,.46,.38 -1.84,3.26,.94,.98,.69 -1.57,3.27,1.74,1.07,.8 -1.24,3.25,2.38,.81,.62 -.85,3.16,2.84,.43,.33 -.63,3.09,2.98,.11,.08
east-long e1 L x .43,3.5,.51,.22,.35 .98,3.44,.55,.69,.97 1.65,3.4,.52,.87,1.31 2.44,3.36,.41,.8,1.19 3.04,3.38,.31,.52,.81 3.35,3.43,.17,.12,.18
east-facing e1 W z 1.23,3.14,-2.84,.15,.13 1.38,3.21,-2.67,.56,.4 1.65,3.31,-2.19,.88,.64 1.88,3.43,-1.56,1.02,.78 1.81,3.48,-.92,.86,.61 1.6,3.6,-.38,.31,.33
east-fringe e1 L z 1.97,3.44,.58,.5,.5 1.95,3.37,1.25,1.08,.81 1.68,3.26,2,1.15,.77 1.32,3.18,2.63,.69,.54 .96,3.25,3.03,.12,.12
west-fork w2 W x -2.89,4.52,1.11,.12,.16 -2.62,4.62,1.19,.49,.64 -2.15,4.75,1.36,.84,.9 -1.56,4.9,1.38,.9,1.13 -.95,5.02,1.22,.61,.92 -.52,5.04,1.09,.23,.33
west-curl w2 L z -1.19,4.94,1.48,.47,.45 -1.41,4.73,1.98,.73,.65 -1.53,4.63,2.43,.65,.48 -1.67,4.62,2.82,.14,.12
east-fork e2 W x .36,5.01,-1.12,.15,.32 .86,5.08,-1.26,.64,.92 1.39,5.04,-1.45,.9,1.18 2.1,4.83,-1.5,.78,1.0 2.58,4.79,-1.48,.52,.64 2.86,4.68,-1.34,.12,.17
east-curl e2 L z 1.61,4.61,-2.84,.14,.11 1.52,4.72,-2.65,.53,.43 1.38,4.81,-2.22,.78,.62 1.2,4.9,-1.64,.52,.49
crown-crest top W x -1.77,5.36,.25,.19,.3 -1.47,5.5,.24,.46,.69 -.94,5.64,.15,.64,.94 -.24,5.72,.02,.66,1.16 .53,5.61,-.14,.59,1.09 1.2,5.44,-.29,.49,.71 1.71,5.39,-.43,.1,.18
crown-facing top W z -.25,5.31,-1.84,.09,.07 -.14,5.45,-1.66,.47,.32 -.23,5.58,-1.21,.68,.51 -.43,5.64,-.55,.7,.53 -.58,5.61,.12,.28,.23
crown-turn top L z .35,5.59,.13,.4,.34 .28,5.55,.8,.83,.49 .11,5.44,1.35,.71,.44 -.13,5.41,1.79,.19,.14
west-shade w1 K z -1.29,2.8,-2.57,.14,.07 -1.51,2.72,-2.24,.5,.12 -1.78,2.63,-1.63,.67,.23 -2.18,2.7,-1.04,.56,.17 -2.41,2.83,-.7,.16,.06
east-shade e1 D x .52,2.79,1.92,.06,.17 .98,2.63,1.91,.19,.54 1.57,2.56,1.64,.19,.73 2.1,2.66,1.37,.17,.6 2.51,2.82,1.15,.06,.16
west-down w1 W x -2.96,2.99,.89,.06,.12 -2.67,3.05,.96,.29,.42 -2.36,3.12,1.04,.46,.64 -1.98,3.29,1.19,.43,.51
east-down e1 W z 1.62,3.12,-2.77,.12,.06 1.41,3.17,-2.49,.47,.22 1.29,3.26,-2.13,.63,.36 1.22,3.42,-1.71,.52,.42"""
fruit = [
    ("w1", -2.91, 2.90, -.67, .086, -.065),
    ("w1", -2.70, 2.82, -.78, .074, -.058),
    ("w1", -1.60, 2.75, -2.53, .082, .05),
    ("e1", 2.33, 2.84, 1.99, .088, .06),
    ("e1", 2.15, 2.79, 2.09, .074, .054),
    ("e2", 1.96, 4.31, -2.42, .076, -.052),
    ("w2", -2.45, 4.12, 1.68, .082, -.06),
]
v = source["rendition"]["volumes"]["50"]
model = solid["Model"]("apple-tree", facts["frames"], facts["scales"]["50"]["lift"], facts["materials"])
for line in crown.splitlines():
    name, bone, ink, axis, *rings = line.split()
    model.loft(name, "fol-" + bone, inks[ink], axis, [tuple(map(float, s.split(","))) for s in rings], exponent=1.85, material="apple-leaf-sun" if ink == "W" else "apple-leaf-shade")
for j, (bone, x, y, z, r, lean) in enumerate(fruit):
    bone = "fol-" + bone
    model.material = "apple-fruit"
    model.loft(f"pendant-{j}", bone, "tone-dark", "y", [(x-.008,y-r,z,.023,.019),(x,y-r*.56,z,r*.8,r*.72),(x,y+r*.24,z,r,r*.86),(x+.008,y+r*.79,z,r*.77,r*.67),(x+.011,y+r*.88,z,.025,.023)], exponent=2.1)
    model.material = "apple-twig"
    model.cap(f"stem-{j}", bone, "black", (x+.011,y+r*.84,z),(x+lean,y+r+.132,z+.043), .012,.008)
    model.material = "apple-leaf-shade"
    model.loft(f"fruit-leaf-{j}",bone,"tone-dark","x",[(x+lean-.13,y+r+.14,z+.02,.007,.012),(x+lean-.055,y+r+.127,z+.02,.024,.044),(x+lean+.005,y+r+.105,z+.04,.009,.014)], exponent=1.4)
v["body"] = [s for s in v["body"] if s["id"] in {"core-up","core-low","core-low-under"} or s["bone"] not in [f"fol-{x}" for x in ("w1","w2","e1","e2","top")]] + model.serialise()
v["decisions"]["essence"] = flat["text"]("Overlapping, pointed apple-leaf sprays with a light-facing shoulder and interrupted lower shadow. Small apples hang from visible stems at branch edges.", "Überlappende, zugespitzte Laubgruppen mit heller Schulter und unterbrochenem Schatten. Kleine Äpfel hängen an sichtbaren Stielen am Rand der Äste.")
v["decisions"]["simplified"] = flat["text"]("Seventeen uneven crown profiles and seven fruit, including two paired clusters; leaf shade follows the edge of a spray.", "Siebzehn ungleichmäßige Kronenprofile und sieben Früchte, darunter zwei Paare; der Laubschatten folgt den Gruppenrändern.")
drawing = source["rendition"]["representations"]["50"]
sheet = flat["Sheet"].__new__(flat["Sheet"])
sheet.slug, sheet.affines, sheet.lift, sheet.pens = "apple-tree", facts["affines"], facts["scales"]["50"]["lift"], {}
sheet.views = {view: [r for r in rows if not r["id"].startswith(("apple-","fruit-stem-","hanging-fruit-")) and not (view=="plan" and r["id"] in {"trunk","trunk-core"})] for view,rows in drawing["geometry"].items()}
placements = {
    "elevation": [("w1",-2.76,2.83,15),("w1",-2.59,2.80,15),("w2",-2.33,4.24,12),("e2",2.01,4.37,13),("e1",2.56,2.92,16),("e1",2.42,2.84,16)],
    "front": [("w2",2.33,4.18,13),("w2",2.17,4.09,13),("e2",-2.26,4.08,13),("e1",-1.92,2.85,15),("e1",-1.76,2.78,15)],
    "plan": [("w1",-2.86,-.69,1),("w1",-2.69,-.8,1),("e1",2.3,1.98,2),("e1",2.11,2.07,2),("e2",1.94,-2.39,5),("w2",-2.42,1.68,4)],
}
for view, rows in placements.items():
    for i, (bone,x,y,depth) in enumerate(rows):
        pts = [(x+dx,y+dy) for dx,dy in [(-.079,.044),(-.048,.068),(-.005,.047),(.041,.064),(.076,.03),(.068,-.038),(.027,-.083),(-.026,-.074),(-.075,-.028)]]
        sheet.add(view,f"hanging-fruit-{i}","fol-"+bone,flat["P"](pts),"tone-dark",role="detail",z=depth+.55)
        sheet.add(view,f"fruit-stem-{i}","fol-"+bone,flat["K"]([(x-.005,y+.049),(x+.021,y+.116),(x+.061,y+.157)],.018),"black",role="detail",z=depth+.6)
drawing["geometry"] = sheet.views
drawing["decisions"]["simplified"] = flat["text"]("Scalloped foliage and torn shadow edges surround small stemmed fruit clusters on the branch margins.", "Bogige Laubkonturen und zackige Schattenränder rahmen kleine gestielte Fruchtgruppen am Rand der Äste.")
for scale, profiles, picks, drawing_picks in [
    ("100", """west-half w1 W x -3.34,3.37,-.31,.13,.22 -2.92,3.38,-.37,.64,1.05 -2.24,3.39,-.44,.95,1.56 -1.32,3.48,-.35,.76,1.71 -.42,3.57,-.19,.25,.7
west-extension w1 L z -1.21,3.29,-3.04,.18,.13 -1.49,3.37,-2.62,.76,.58 -1.66,3.45,-1.85,1.03,.79 -1.67,3.41,-.89,.83,.62 -1.48,3.31,.41,1.16,.85 -1.33,3.22,1.81,1.1,.72 -1.03,3.21,2.77,.57,.45 -.82,3.14,2.98,.12,.1
east-half e1 L x .37,3.58,.52,.2,.39 .94,3.48,.46,.68,1.3 1.65,3.39,.42,.94,1.67 2.45,3.35,.32,.82,1.35 3.09,3.41,.2,.55,.69 3.37,3.43,.17,.12,.2
east-extension e1 W z 1.22,3.22,-2.89,.17,.12 1.57,3.29,-2.51,.72,.54 1.68,3.33,-1.81,1.03,.73 1.77,3.41,-.65,.91,.72 1.65,3.34,.83,1.18,.77 1.46,3.25,1.93,1.02,.68 1.15,3.15,2.65,.59,.49 .95,3.1,3.04,.13,.1
west-rise w2 W x -2.93,4.52,1.28,.13,.23 -2.57,4.68,1.39,.54,.88 -1.95,4.85,1.41,.88,1.31 -1.33,4.97,1.36,.91,1.23 -.71,4.99,1.22,.55,.84 -.39,5.02,1.1,.18,.29
east-rise e2 W x .36,5.07,-1.16,.15,.25 .82,5.13,-1.33,.63,.94 1.48,5.06,-1.49,.95,1.34 2.16,4.86,-1.47,.76,1.04 2.65,4.77,-1.37,.46,.67 2.92,4.71,-1.21,.13,.24
top-paper top W x -1.82,5.43,.28,.14,.24 -1.41,5.55,.19,.57,.98 -.69,5.68,.09,.66,1.39 .01,5.71,-.07,.67,1.47 .7,5.57,-.23,.67,1.24 1.35,5.48,-.33,.45,.83 1.76,5.39,-.43,.1,.21
lower-cut e1 D x .46,2.8,1.36,.07,.17 .93,2.61,1.57,.18,.55 1.59,2.53,1.51,.2,.74 2.1,2.63,1.24,.17,.56 2.61,2.83,1.05,.05,.11""", [0,1,3,4], {"elevation":[0,1,4,5],"front":[0,1,3],"plan":[0,1,2,3]}),
    ("200", """low-west w1 W x -3.38,3.35,-.2,.1,.24 -2.95,3.37,-.34,.6,1.07 -2.11,3.43,-.46,.92,1.85 -1.24,3.52,-.4,.74,2.1 -.36,3.58,-.26,.19,.84
low-near w1 L z -1.27,3.28,-3.01,.14,.09 -1.49,3.37,-2.51,.78,.62 -1.64,3.41,-1.68,.91,.74 -1.53,3.39,-.19,1.18,.82 -1.4,3.26,1.53,1.03,.72 -1.16,3.21,2.6,.6,.48 -.91,3.2,2.93,.13,.1
low-east e1 L x .21,3.54,.07,.19,.47 .91,3.46,.14,.71,2.02 1.58,3.38,.22,.93,2.8 2.37,3.37,.24,.82,2.14 3.04,3.39,.18,.58,.91 3.36,3.42,.09,.13,.25
up-west w2 W x -2.85,4.57,1.2,.14,.25 -2.38,4.75,1.33,.74,1.12 -1.54,4.91,1.39,.95,1.39 -.83,5.02,1.26,.57,.98 -.37,5.07,1.14,.18,.22
up-east e2 L x .34,5.06,-1.18,.14,.25 .88,5.11,-1.29,.65,1.08 1.55,5.03,-1.38,.93,1.42 2.32,4.86,-1.35,.69,.97 2.86,4.75,-1.22,.14,.25
leader-foliage top W x -1.84,5.41,.22,.13,.25 -1.26,5.61,.14,.58,1.02 -.49,5.71,.03,.68,1.47 .25,5.67,-.11,.63,1.5 1.01,5.55,-.25,.56,1.12 1.75,5.43,-.35,.11,.24""", [0,3], {"elevation":[0,4],"front":[0,3],"plan":[0,2]})
]:
    body = source["rendition"]["volumes"][scale]
    model = solid["Model"]("apple-tree",facts["frames"],facts["scales"][scale]["lift"],facts["materials"])
    for line in profiles.splitlines():
        name,bone,ink,axis,*rings = line.split()
        model.loft(name, "fol-"+bone, inks[ink], axis, [tuple(map(float,r.split(","))) for r in rings], exponent=1.85, material="apple-leaf-sun" if ink=="W" else "apple-leaf-shade")
    for j in picks:
        bone,x,y,z,r,lean = fruit[j]
        model.material = "apple-fruit"
        model.loft(f"pendant-{j}","fol-"+bone,"tone-dark","y",[(x,y-r,z,.023,.02),(x,y+r*.12,z,r,r*.79),(x+.012,y+r*.74,z,r*.72,r*.62),(x+.018,y+r*.87,z,.021,.022)],exponent=2.1)
        model.material = "apple-twig"
        model.cap(f"stem-{j}","fol-"+bone,"black",(x+.014,y+r*.77,z),(x+lean,y+r+.128,z+.039),.014,.01)
    body["body"] = [s for s in body["body"] if s["bone"] not in ["fol-"+x for x in ("w1","w2","e1","e2","top")]] + model.serialise()
    body["decisions"]["essence"] = flat["text"]("Overlapping asymmetric sprays, reinforced branch ends and fruit below the canopy.","Überlappende asymmetrische Laubgruppen, betonte Astenden und Früchte unter der Krone.")
    body["decisions"]["simplified"] = flat["text"]("Eight sprays with two hanging fruit pairs." if scale=="100" else "Six sprays and two isolated hanging fruit.","Acht Laubgruppen mit zwei hängenden Fruchtpaaren." if scale=="100" else "Sechs Laubgruppen mit zwei einzelnen hängenden Früchten.")
    plan = source["rendition"]["representations"][scale]
    for view,rows in plan["geometry"].items():
        plan["geometry"][view] = [r for r in rows if not r["id"].startswith(("apple-","fruit-stem-","hanging-fruit-")) and not (view=="plan" and r["id"] in {"trunk","trunk-core"})]
        for j in drawing_picks[view]:
            plan["geometry"][view].extend(row for row in sheet.views[view] if row["id"] in [f"hanging-fruit-{j}",f"fruit-stem-{j}"])
    plan["decisions"]["simplified"] = body["decisions"]["simplified"]

target.parent.mkdir(parents=True,exist_ok=True)
target.write_text(flat["dump"](source)+"\n")
