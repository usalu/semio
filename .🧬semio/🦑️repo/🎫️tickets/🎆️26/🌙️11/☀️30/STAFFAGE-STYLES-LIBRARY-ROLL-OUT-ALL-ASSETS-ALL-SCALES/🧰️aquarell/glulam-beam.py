"""🎨 A long glulam beam rests on two short bearings."""
from garden import draw

PALETTE = {
    "pine": ("glulam", "yellow-ochre-pale", .8),
    "grain": ("glulam", "burnt-sienna-pale", .8),
    "steel": ("steel", "neutral-tint", .8),
}


def scale50(p):
    p.cloud("west", "beam", "steel", 2, (0.06, 0, 0, 0.06, 0.08, 16), (0.06, 0.02, 0, 0.06, 0.08, 16))
    p.cloud("east", "beam", "steel", 2, (7.94, 0, 0, 0.06, 0.08, 16), (7.94, 0.02, 0, 0.06, 0.08, 16))
    p.cloud("lamella0", "beam", "pine", 3, (4, 0.02, 0, 4, 0.08, 16), (4, 0.06, 0, 4, 0.08, 16))
    p.cloud("joint0", "beam", "grain", 4, (1.866, 0.02, 0, 0.006, 0.081, 16), (1.866, 0.06, 0, 0.006, 0.081, 16))
    p.cloud("lamella1", "beam", "grain", 3, (4, 0.06, 0, 4, 0.08, 16), (4, 0.1, 0, 4, 0.08, 16))
    p.cloud("lamella2", "beam", "pine", 3, (4, 0.1, 0, 4, 0.08, 16), (4, 0.14, 0, 4, 0.08, 16))
    p.cloud("joint2", "beam", "grain", 4, (4.766, 0.1, 0, 0.006, 0.081, 16), (4.766, 0.14, 0, 0.006, 0.081, 16))
    p.cloud("lamella3", "beam", "pine", 3, (4, 0.14, 0, 4, 0.08, 16), (4, 0.18, 0, 4, 0.08, 16))
    p.cloud("lamella4", "beam", "grain", 3, (4, 0.18, 0, 4, 0.08, 16), (4, 0.22, 0, 4, 0.08, 16))
    p.cloud("joint4", "beam", "grain", 4, (1.866, 0.18, 0, 0.006, 0.081, 16), (1.866, 0.22, 0, 0.006, 0.081, 16))
    p.cloud("lamella5", "beam", "pine", 3, (4, 0.22, 0, 4, 0.08, 16), (4, 0.26, 0, 4, 0.08, 16))
    p.cloud("lamella6", "beam", "pine", 3, (4, 0.26, 0, 4, 0.08, 16), (4, 0.3, 0, 4, 0.08, 16))
    p.cloud("joint6", "beam", "grain", 4, (4.766, 0.26, 0, 0.006, 0.081, 16), (4.766, 0.3, 0, 0.006, 0.081, 16))
    p.cloud("lamella7", "beam", "grain", 3, (4, 0.3, 0, 4, 0.08, 16), (4, 0.34, 0, 4, 0.08, 16))
    p.cloud("lamella8", "beam", "pine", 3, (4, 0.34, 0, 4, 0.08, 16), (4, 0.38, 0, 4, 0.08, 16))
    p.cloud("joint8", "beam", "grain", 4, (1.866, 0.34, 0, 0.006, 0.081, 16), (1.866, 0.38, 0, 0.006, 0.081, 16))
    p.cloud("lamella9", "beam", "pine", 3, (4, 0.38, 0, 4, 0.08, 16), (4, 0.42, 0, 4, 0.08, 16))
    p.cloud("lamella10", "beam", "grain", 3, (4, 0.42, 0, 4, 0.08, 16), (4, 0.46, 0, 4, 0.08, 16))
    p.cloud("joint10", "beam", "grain", 4, (4.766, 0.42, 0, 0.006, 0.081, 16), (4.766, 0.46, 0, 0.006, 0.081, 16))
    p.cloud("lamella11", "beam", "pine", 3, (4, 0.46, 0, 4, 0.08, 16), (4, 0.5, 0, 4, 0.08, 16))
    p.cloud("lamella12", "beam", "pine", 3, (4, 0.5, 0, 4, 0.08, 16), (4, 0.54, 0, 4, 0.08, 16))
    p.cloud("joint12", "beam", "grain", 4, (1.866, 0.5, 0, 0.006, 0.081, 16), (1.866, 0.54, 0, 0.006, 0.081, 16))
    p.cloud("lamella13", "beam", "grain", 3, (4, 0.54, 0, 4, 0.08, 16), (4, 0.58, 0, 4, 0.08, 16))
    p.cloud("lamella14", "beam", "pine", 3, (4, 0.58, 0, 4, 0.08, 16), (4, 0.62, 0, 4, 0.08, 16))
    p.cloud("joint14", "beam", "grain", 4, (4.766, 0.58, 0, 0.006, 0.081, 16), (4.766, 0.62, 0, 0.006, 0.081, 16))


def scale100(p):
    p.cloud("west", "beam", "steel", 2, (0.06, 0, 0, 0.06, 0.08, 16), (0.06, 0.02, 0, 0.06, 0.08, 16))
    p.cloud("east", "beam", "steel", 2, (7.94, 0, 0, 0.06, 0.08, 16), (7.94, 0.02, 0, 0.06, 0.08, 16))
    p.cloud("lamella0", "beam", "pine", 3, (4, 0.02, 0, 4, 0.08, 16), (4, 0.095, 0, 4, 0.08, 16))
    p.cloud("joint0", "beam", "grain", 4, (1.866, 0.02, 0, 0.006, 0.081, 16), (1.866, 0.095, 0, 0.006, 0.081, 16))
    p.cloud("lamella1", "beam", "grain", 3, (4, 0.095, 0, 4, 0.08, 16), (4, 0.17, 0, 4, 0.08, 16))
    p.cloud("lamella2", "beam", "pine", 3, (4, 0.17, 0, 4, 0.08, 16), (4, 0.245, 0, 4, 0.08, 16))
    p.cloud("joint2", "beam", "grain", 4, (4.766, 0.17, 0, 0.006, 0.081, 16), (4.766, 0.245, 0, 0.006, 0.081, 16))
    p.cloud("lamella3", "beam", "pine", 3, (4, 0.245, 0, 4, 0.08, 16), (4, 0.32, 0, 4, 0.08, 16))
    p.cloud("lamella4", "beam", "grain", 3, (4, 0.32, 0, 4, 0.08, 16), (4, 0.395, 0, 4, 0.08, 16))
    p.cloud("joint4", "beam", "grain", 4, (1.866, 0.32, 0, 0.006, 0.081, 16), (1.866, 0.395, 0, 0.006, 0.081, 16))
    p.cloud("lamella5", "beam", "pine", 3, (4, 0.395, 0, 4, 0.08, 16), (4, 0.47, 0, 4, 0.08, 16))
    p.cloud("lamella6", "beam", "pine", 3, (4, 0.47, 0, 4, 0.08, 16), (4, 0.545, 0, 4, 0.08, 16))
    p.cloud("joint6", "beam", "grain", 4, (4.766, 0.47, 0, 0.006, 0.081, 16), (4.766, 0.545, 0, 0.006, 0.081, 16))
    p.cloud("lamella7", "beam", "grain", 3, (4, 0.545, 0, 4, 0.08, 16), (4, 0.62, 0, 4, 0.08, 16))


def scale200(p):
    p.cloud("west", "beam", "steel", 2, (0.06, 0, 0, 0.06, 0.08, 16), (0.06, 0.02, 0, 0.06, 0.08, 16))
    p.cloud("east", "beam", "steel", 2, (7.94, 0, 0, 0.06, 0.08, 16), (7.94, 0.02, 0, 0.06, 0.08, 16))
    p.cloud("lamella0", "beam", "pine", 3, (4, 0.02, 0, 4, 0.08, 16), (4, 0.17, 0, 4, 0.08, 16))
    p.cloud("lamella1", "beam", "grain", 3, (4, 0.17, 0, 4, 0.08, 16), (4, 0.32, 0, 4, 0.08, 16))
    p.cloud("lamella2", "beam", "pine", 3, (4, 0.32, 0, 4, 0.08, 16), (4, 0.47, 0, 4, 0.08, 16))
    p.cloud("lamella3", "beam", "pine", 3, (4, 0.47, 0, 4, 0.08, 16), (4, 0.62, 0, 4, 0.08, 16))


def scale500(p):
    p.cloud("west", "beam", "steel", 2, (0.06, 0, 0, 0.06, 0.08, 16), (0.06, 0.02, 0, 0.06, 0.08, 16))
    p.cloud("east", "beam", "steel", 2, (7.94, 0, 0, 0.06, 0.08, 16), (7.94, 0.02, 0, 0.06, 0.08, 16))
    p.cloud("lamella0", "beam", "pine", 3, (4, 0.02, 0, 4, 0.08, 16), (4, 0.32, 0, 4, 0.08, 16))
    p.cloud("lamella1", "beam", "grain", 3, (4, 0.32, 0, 4, 0.08, 16), (4, 0.62, 0, 4, 0.08, 16))


draw("🧱️components/glulam-beam", "beam", PALETTE, [["A long glulam beam rests on two short bearings","Ein langer Brettschichtträger ruht auf zwei kurzen Auflagern"],["The laminated timber spans eight metres","Das verleimte Holz überspannt acht Meter"]], [
    (50, scale50, [4,0,4,0.09,0.005], ["Individual laminations","Einzelne Lamellen"], ["Finger joints merge into the wood wash","Keilzinken gehen in der Holzlasur auf"]),
    (100, scale100, [4,0,4,0.09,0.005], ["Offset butt joints","Versetzte Stöße"], ["Finger joints merge into the wood wash","Keilzinken gehen in der Holzlasur auf"]),
    (200, scale200, [4,0,4,0.09,0.005], ["Four broad timber bands","Vier breite Holzbänder"], ["Finger joints merge into the wood wash","Keilzinken gehen in der Holzlasur auf"]),
    (500, scale500, [4,0,4,0.09,0.005], ["A single spanning stroke","Ein einziger überspannender Strich"], ["Finger joints merge into the wood wash","Keilzinken gehen in der Holzlasur auf"]),
])
