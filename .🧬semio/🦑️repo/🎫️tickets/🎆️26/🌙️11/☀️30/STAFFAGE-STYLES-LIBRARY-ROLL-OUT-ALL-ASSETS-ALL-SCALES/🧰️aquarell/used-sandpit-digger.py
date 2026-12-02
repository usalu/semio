"""🎨 A seated digger works inside a square timber sandpit"""
from garden import draw

PALETTE = {
    "wood": ("larch-weathered", "neutral-tint", .7),
    "new": ("larch-fresh", "burnt-sienna-pale", .78),
    "sand": ("play-sand", "yellow-ochre-pale", .71),
    "frame": ("steel-painted", "sap-green", .83),
    "bucket": ("steel-galvanised-weathered", "shadow-blue", .78),
    "seat": ("hdpe-board", "alizarin-pale", .79),
    "toy": ("polypropylene-toy", "ultramarine", .8),
}


def scale50(p):
    p.cloud("timber-west", "frame", "wood", 3, (-1.91, 0, 0, 0.09, 2, 16), (-1.91, 0.238, 0, 0.09, 2, 16))
    p.cloud("timber-east", "frame", "new", 3, (1.91, 0, 0, 0.09, 2, 16), (1.91, 0.238, 0, 0.09, 2, 16))
    p.cloud("timber-south", "frame", "wood", 3, (0, 0, -1.91, 1.82, 0.09, 16), (0, 0.238, -1.91, 1.82, 0.09, 16))
    p.cloud("timber-north", "frame", "wood", 3, (0, 0, 1.91, 1.82, 0.09, 16), (0, 0.238, 1.91, 1.82, 0.09, 16))
    p.cloud("sand-bed", "sand", "sand", 1, (0, 0.012, 0, 1.85, 1.85, 16), (0, 0.122, 0, 1.85, 1.85, 16))
    p.cloud("slewing-column", "post", "frame", 4, (-0.55, 0.09, 0, 0.063, 0.063), (-0.55, 0.494, 0, 0.067, 0.067))
    p.branch("swing-arm-crossbeam", "beam", "frame", 5, (-0.958,0.531,0,0.024), (-0.621,0.53,0,0.028), (-0.548,0.505,0,0.032), (-0.452,0.591,0,0.03), (-0.429,0.614,0,0.028))
    p.cloud("turret-seat", "beam", "seat", 6, (-0.8525, 0.51, 0, 0.1525, 0.16, 16), (-0.8525, 0.58, 0, 0.1525, 0.16, 16))
    p.branch("main-boom", "boom", "frame", 5, (-0.431, 0.61, 0, 0.045), (-0.21, 0.783, 0, 0.042), (0.108, 0.827, 0.046, 0.039))
    p.branch("lower-arm", "dipper", "frame", 6, (0.108, 0.827, 0.046, 0.027), (0.285, 0.445, 0.046, 0.026), (0.37, 0.265, 0.046, 0.031))
    p.cloud("digging-scoop", "bucket", "bucket", 7, (0.419, 0.179, 0.046, 0.079, 0.102, 5), (0.429, 0.204, 0.046, 0.118, 0.111, 5), (0.392, 0.279, 0.046, 0.077, 0.113, 5), (0.365, 0.3, 0.046, 0.042, 0.107, 5))
    p.branch("control-boom", "lever-boom", "frame", 6, (-0.63, 0.597, 0.1, 0.014), (-0.57, 0.839, 0.1, 0.015), (-0.583, 0.905, 0.1, 0.018))
    p.branch("control-dipper", "lever-dipper", "frame", 6, (-0.63, 0.597, -0.1, 0.014), (-0.57, 0.839, -0.1, 0.015), (-0.583, 0.905, -0.1, 0.018))
    p.cloud("toy-pail", "sand", "toy", 5, (0.82, 0.122, -0.92, 0.057, 0.058), (0.82, 0.261, -0.92, 0.076, 0.076))
    p.branch("spade-shaft", "sand", "toy", 5, (0.89, 0.129, -0.87, 0.012), (1.121, 0.155, -0.83, 0.012))


def scale100(p):
    p.cloud("timber-west", "frame", "wood", 3, (-1.91, 0, 0, 0.09, 2, 16), (-1.91, 0.238, 0, 0.09, 2, 16))
    p.cloud("timber-east", "frame", "new", 3, (1.91, 0, 0, 0.09, 2, 16), (1.91, 0.238, 0, 0.09, 2, 16))
    p.cloud("timber-south", "frame", "wood", 3, (0, 0, -1.91, 1.82, 0.09, 16), (0, 0.238, -1.91, 1.82, 0.09, 16))
    p.cloud("timber-north", "frame", "wood", 3, (0, 0, 1.91, 1.82, 0.09, 16), (0, 0.238, 1.91, 1.82, 0.09, 16))
    p.cloud("sand-bed", "sand", "sand", 1, (0, 0.012, 0, 1.85, 1.85, 16), (0, 0.122, 0, 1.85, 1.85, 16))
    p.cloud("slewing-column", "post", "frame", 4, (-0.55, 0.09, 0, 0.063, 0.063), (-0.55, 0.494, 0, 0.067, 0.067))
    p.branch("swing-arm-crossbeam", "beam", "frame", 5, (-0.958,0.531,0,0.024), (-0.621,0.53,0,0.028), (-0.548,0.505,0,0.032), (-0.452,0.591,0,0.03), (-0.429,0.614,0,0.028))
    p.cloud("turret-seat", "beam", "seat", 6, (-0.8525, 0.51, 0, 0.1525, 0.16, 16), (-0.8525, 0.58, 0, 0.1525, 0.16, 16))
    p.branch("main-boom", "boom", "frame", 5, (-0.431, 0.61, 0, 0.045), (-0.21, 0.783, 0, 0.042), (0.108, 0.827, 0.046, 0.039))
    p.branch("lower-arm", "dipper", "frame", 6, (0.108, 0.827, 0.046, 0.027), (0.285, 0.445, 0.046, 0.026), (0.37, 0.265, 0.046, 0.031))
    p.cloud("digging-scoop", "bucket", "bucket", 7, (0.419, 0.179, 0.046, 0.079, 0.102, 5), (0.429, 0.204, 0.046, 0.118, 0.111, 5), (0.392, 0.279, 0.046, 0.077, 0.113, 5), (0.365, 0.3, 0.046, 0.042, 0.107, 5))
    p.branch("control-boom", "lever-boom", "frame", 6, (-0.63, 0.597, 0.1, 0.014), (-0.57, 0.839, 0.1, 0.015), (-0.583, 0.905, 0.1, 0.018))
    p.branch("control-dipper", "lever-dipper", "frame", 6, (-0.63, 0.597, -0.1, 0.014), (-0.57, 0.839, -0.1, 0.015), (-0.583, 0.905, -0.1, 0.018))
    p.cloud("toy-pail", "sand", "toy", 5, (0.82, 0.122, -0.92, 0.057, 0.058), (0.82, 0.261, -0.92, 0.076, 0.076))


def scale200(p):
    p.cloud("timber-west", "frame", "wood", 3, (-1.91, 0, 0, 0.09, 2, 16), (-1.91, 0.238, 0, 0.09, 2, 16))
    p.cloud("timber-east", "frame", "new", 3, (1.91, 0, 0, 0.09, 2, 16), (1.91, 0.238, 0, 0.09, 2, 16))
    p.cloud("timber-south", "frame", "wood", 3, (0, 0, -1.91, 1.82, 0.09, 16), (0, 0.238, -1.91, 1.82, 0.09, 16))
    p.cloud("timber-north", "frame", "wood", 3, (0, 0, 1.91, 1.82, 0.09, 16), (0, 0.238, 1.91, 1.82, 0.09, 16))
    p.cloud("sand-bed", "sand", "sand", 1, (0, 0.012, 0, 1.85, 1.85, 16), (0, 0.122, 0, 1.85, 1.85, 16))
    p.cloud("slewing-column", "post", "frame", 4, (-0.55, 0.09, 0, 0.063, 0.063), (-0.55, 0.494, 0, 0.067, 0.067))
    p.branch("swing-arm-crossbeam", "beam", "frame", 5, (-0.958,0.531,0,0.024), (-0.621,0.53,0,0.028), (-0.548,0.505,0,0.032), (-0.452,0.591,0,0.03), (-0.429,0.614,0,0.028))
    p.cloud("turret-seat", "beam", "seat", 6, (-0.8525, 0.51, 0, 0.1525, 0.16, 16), (-0.8525, 0.58, 0, 0.1525, 0.16, 16))
    p.branch("main-boom", "boom", "frame", 5, (-0.431, 0.61, 0, 0.045), (-0.21, 0.783, 0, 0.042), (0.108, 0.827, 0.046, 0.039))
    p.branch("lower-arm", "dipper", "frame", 6, (0.108, 0.827, 0.046, 0.027), (0.285, 0.445, 0.046, 0.026), (0.37, 0.265, 0.046, 0.031))
    p.cloud("digging-scoop", "bucket", "bucket", 7, (0.419, 0.179, 0.046, 0.079, 0.102, 5), (0.429, 0.204, 0.046, 0.118, 0.111, 5), (0.392, 0.279, 0.046, 0.077, 0.113, 5), (0.365, 0.3, 0.046, 0.042, 0.107, 5))
    p.branch("control-boom", "lever-boom", "frame", 6, (-0.63, 0.597, 0.1, 0.014), (-0.57, 0.839, 0.1, 0.015), (-0.583, 0.905, 0.1, 0.018))
    p.branch("control-dipper", "lever-dipper", "frame", 6, (-0.63, 0.597, -0.1, 0.014), (-0.57, 0.839, -0.1, 0.015), (-0.583, 0.905, -0.1, 0.018))
    p.cloud("toy-pail", "sand", "toy", 5, (0.82, 0.122, -0.92, 0.057, 0.058), (0.82, 0.261, -0.92, 0.076, 0.076))


def scale500(p):
    p.cloud("timber-west", "frame", "wood", 3, (-1.91, 0, 0, 0.09, 2, 16), (-1.91, 0.238, 0, 0.09, 2, 16))
    p.cloud("timber-east", "frame", "new", 3, (1.91, 0, 0, 0.09, 2, 16), (1.91, 0.238, 0, 0.09, 2, 16))
    p.cloud("timber-south", "frame", "wood", 3, (0, 0, -1.91, 1.82, 0.09, 16), (0, 0.238, -1.91, 1.82, 0.09, 16))
    p.cloud("timber-north", "frame", "wood", 3, (0, 0, 1.91, 1.82, 0.09, 16), (0, 0.238, 1.91, 1.82, 0.09, 16))
    p.cloud("sand-bed", "sand", "sand", 1, (0, 0.012, 0, 1.85, 1.85, 16), (0, 0.122, 0, 1.85, 1.85, 16))
    p.cloud("slewing-column", "post", "frame", 4, (-0.55, 0.09, 0, 0.063, 0.063), (-0.55, 0.494, 0, 0.067, 0.067))
    p.branch("swing-arm-crossbeam", "beam", "frame", 5, (-0.958,0.531,0,0.024), (-0.621,0.53,0,0.028), (-0.548,0.505,0,0.032), (-0.452,0.591,0,0.03), (-0.429,0.614,0,0.028))
    p.cloud("turret-seat", "beam", "seat", 6, (-0.8525, 0.51, 0, 0.1525, 0.16, 16), (-0.8525, 0.58, 0, 0.1525, 0.16, 16))
    p.branch("main-boom", "boom", "frame", 5, (-0.431, 0.61, 0, 0.045), (-0.21, 0.783, 0, 0.042), (0.108, 0.827, 0.046, 0.039))
    p.branch("lower-arm", "dipper", "frame", 6, (0.108, 0.827, 0.046, 0.027), (0.285, 0.445, 0.046, 0.026), (0.37, 0.265, 0.046, 0.031))
    p.cloud("digging-scoop", "bucket", "bucket", 7, (0.419, 0.179, 0.046, 0.079, 0.102, 5), (0.429, 0.204, 0.046, 0.118, 0.111, 5), (0.392, 0.279, 0.046, 0.077, 0.113, 5), (0.365, 0.3, 0.046, 0.042, 0.107, 5))
    p.branch("control-boom", "lever-boom", "frame", 6, (-0.63, 0.597, 0.1, 0.014), (-0.57, 0.839, 0.1, 0.015), (-0.583, 0.905, 0.1, 0.018))
    p.branch("control-dipper", "lever-dipper", "frame", 6, (-0.63, 0.597, -0.1, 0.014), (-0.57, 0.839, -0.1, 0.015), (-0.583, 0.905, -0.1, 0.018))


draw("🪑️objects/used-sandpit-digger", "ground", PALETTE, [["A seated digger works inside a square timber sandpit","Ein Sitzbagger arbeitet in einem quadratischen Holzsandkasten"],["A hook-shaped scoop hangs from two articulated arms","Eine gebogene Schaufel hängt an zwei Gelenkarmen"]], [
    (50, scale50, [0,0,1.87,1.87,0.007], ["A toy pail sits by a replacement board","Ein Spieleimer steht am Austauschbrett"], ["Sand grains merge into the ochre wash","Sandkörner gehen in der Ockerlasur auf"]),
    (100, scale100, [0,0,1.87,1.87,0.007], ["Two separate levers flank the seat","Zwei getrennte Hebel flankieren den Sitz"], ["Sand grains merge into the ochre wash","Sandkörner gehen in der Ockerlasur auf"]),
    (200, scale200, [0,0,1.87,1.87,0.007], ["A hook-shaped scoop hangs from two articulated arms","Eine gebogene Schaufel hängt an zwei Gelenkarmen"], ["Sand grains merge into the ochre wash","Sandkörner gehen in der Ockerlasur auf"]),
    (500, scale500, [0,0,1.87,1.87,0.007], ["A seated digger works inside a square timber sandpit","Ein Sitzbagger arbeitet in einem quadratischen Holzsandkasten"], ["Sand grains merge into the ochre wash","Sandkörner gehen in der Ockerlasur auf"]),
])
