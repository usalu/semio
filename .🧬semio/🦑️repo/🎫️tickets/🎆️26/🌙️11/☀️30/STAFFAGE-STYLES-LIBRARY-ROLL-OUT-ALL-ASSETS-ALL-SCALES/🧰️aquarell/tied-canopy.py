"""🎨 Glass canopy on an inclined steel tie."""
from garden import draw

PALETTE = {
    "wall": ("concrete", "neutral-tint-pale", .8),
    "wool": ("mineral-wool", "yellow-ochre-pale", .8),
    "coat": ("render", "paper", .8),
    "steel": ("steel", "neutral-tint", .8),
    "pane": ("glass", "ultramarine-pale", .8),
}


def scale50(p):
    p.cloud("wall", "canopy", "wall", 1, (-0.35, 0, 0, 0.15, 0.5, 16), (-0.35, 5.35, 0, 0.15, 0.5, 16))
    p.cloud("wool", "canopy", "wool", 2, (-0.11, 0, 0, 0.09, 0.5, 16), (-0.11, 5.35, 0, 0.09, 0.5, 16))
    p.cloud("render", "canopy", "coat", 3, (-0.01, 0, 0, 0.01, 0.5, 16), (-0.01, 5.35, 0, 0.01, 0.5, 16))
    p.cloud("girder", "canopy", "steel", 4, (2.75, 2.25, 0, 2.75, 0.041, 16), (2.75, 2.41, 0, 2.75, 0.041, 16))
    p.cloud("pane-0", "canopy", "pane", 5, (0.6915, 2.418, 0, 0.6835, 0.5, 16), (0.6915, 2.435, 0, 0.6835, 0.5, 16))
    p.cloud("pane-1", "canopy", "pane", 5, (2.0665, 2.418, 0, 0.6835, 0.5, 16), (2.0665, 2.435, 0, 0.6835, 0.5, 16))
    p.cloud("pane-2", "canopy", "pane", 5, (3.4415, 2.418, 0, 0.6835, 0.5, 16), (3.4415, 2.435, 0, 0.6835, 0.5, 16))
    p.cloud("pane-3", "canopy", "pane", 5, (4.8165, 2.418, 0, 0.6835, 0.5, 16), (4.8165, 2.435, 0, 0.6835, 0.5, 16))
    p.branch("tie", "canopy", "steel", 6, (0.02, 5.21, 0, 0.03), (3.77, 2.5, 0, 0.03))
    p.cloud("anchor-2p33", "canopy", "steel", 6, (0.015, 2.23, 0, 0.025, 0.08, 16), (0.015, 2.43, 0, 0.025, 0.08, 16))
    p.cloud("anchor-5p21", "canopy", "steel", 6, (0.015, 5.11, 0, 0.025, 0.08, 16), (0.015, 5.31, 0, 0.025, 0.08, 16))
    p.cloud("clip-0", "canopy", "steel", 6, (0.05, 2.435, 0, 0.025, 0.04, 16), (0.05, 2.449, 0, 0.025, 0.04, 16))
    p.cloud("clip-1", "canopy", "steel", 6, (1.4, 2.435, 0, 0.025, 0.04, 16), (1.4, 2.449, 0, 0.025, 0.04, 16))
    p.cloud("clip-2", "canopy", "steel", 6, (2.75, 2.435, 0, 0.025, 0.04, 16), (2.75, 2.449, 0, 0.025, 0.04, 16))
    p.cloud("clip-3", "canopy", "steel", 6, (4.1, 2.435, 0, 0.025, 0.04, 16), (4.1, 2.449, 0, 0.025, 0.04, 16))
    p.cloud("clip-4", "canopy", "steel", 6, (5.45, 2.435, 0, 0.025, 0.04, 16), (5.45, 2.449, 0, 0.025, 0.04, 16))


def scale100(p):
    p.cloud("wall", "canopy", "wall", 1, (-0.35, 0, 0, 0.15, 0.5, 16), (-0.35, 5.35, 0, 0.15, 0.5, 16))
    p.cloud("wool", "canopy", "wool", 2, (-0.11, 0, 0, 0.09, 0.5, 16), (-0.11, 5.35, 0, 0.09, 0.5, 16))
    p.cloud("render", "canopy", "coat", 3, (-0.01, 0, 0, 0.01, 0.5, 16), (-0.01, 5.35, 0, 0.01, 0.5, 16))
    p.cloud("girder", "canopy", "steel", 4, (2.75, 2.25, 0, 2.75, 0.041, 16), (2.75, 2.41, 0, 2.75, 0.041, 16))
    p.cloud("pane-0", "canopy", "pane", 5, (0.6915, 2.418, 0, 0.6835, 0.5, 16), (0.6915, 2.435, 0, 0.6835, 0.5, 16))
    p.cloud("pane-1", "canopy", "pane", 5, (2.0665, 2.418, 0, 0.6835, 0.5, 16), (2.0665, 2.435, 0, 0.6835, 0.5, 16))
    p.cloud("pane-2", "canopy", "pane", 5, (3.4415, 2.418, 0, 0.6835, 0.5, 16), (3.4415, 2.435, 0, 0.6835, 0.5, 16))
    p.cloud("pane-3", "canopy", "pane", 5, (4.8165, 2.418, 0, 0.6835, 0.5, 16), (4.8165, 2.435, 0, 0.6835, 0.5, 16))
    p.branch("tie", "canopy", "steel", 6, (0.02, 5.21, 0, 0.03), (3.77, 2.5, 0, 0.03))
    p.cloud("anchor-2p33", "canopy", "steel", 6, (0.015, 2.23, 0, 0.025, 0.08, 16), (0.015, 2.43, 0, 0.025, 0.08, 16))
    p.cloud("anchor-5p21", "canopy", "steel", 6, (0.015, 5.11, 0, 0.025, 0.08, 16), (0.015, 5.31, 0, 0.025, 0.08, 16))
    p.cloud("clip-0", "canopy", "steel", 6, (0.05, 2.435, 0, 0.025, 0.04, 16), (0.05, 2.449, 0, 0.025, 0.04, 16))
    p.cloud("clip-1", "canopy", "steel", 6, (1.85, 2.435, 0, 0.025, 0.04, 16), (1.85, 2.449, 0, 0.025, 0.04, 16))
    p.cloud("clip-2", "canopy", "steel", 6, (3.65, 2.435, 0, 0.025, 0.04, 16), (3.65, 2.449, 0, 0.025, 0.04, 16))
    p.cloud("clip-3", "canopy", "steel", 6, (5.45, 2.435, 0, 0.025, 0.04, 16), (5.45, 2.449, 0, 0.025, 0.04, 16))


def scale200(p):
    p.cloud("wall", "canopy", "wall", 1, (-0.35, 0, 0, 0.15, 0.5, 16), (-0.35, 5.35, 0, 0.15, 0.5, 16))
    p.cloud("wool", "canopy", "wool", 2, (-0.11, 0, 0, 0.09, 0.5, 16), (-0.11, 5.35, 0, 0.09, 0.5, 16))
    p.cloud("render", "canopy", "coat", 3, (-0.01, 0, 0, 0.01, 0.5, 16), (-0.01, 5.35, 0, 0.01, 0.5, 16))
    p.cloud("girder", "canopy", "steel", 4, (2.75, 2.25, 0, 2.75, 0.041, 16), (2.75, 2.41, 0, 2.75, 0.041, 16))
    p.cloud("pane-0", "canopy", "pane", 5, (0.6915, 2.418, 0, 0.6835, 0.5, 16), (0.6915, 2.435, 0, 0.6835, 0.5, 16))
    p.cloud("pane-1", "canopy", "pane", 5, (2.0665, 2.418, 0, 0.6835, 0.5, 16), (2.0665, 2.435, 0, 0.6835, 0.5, 16))
    p.cloud("pane-2", "canopy", "pane", 5, (3.4415, 2.418, 0, 0.6835, 0.5, 16), (3.4415, 2.435, 0, 0.6835, 0.5, 16))
    p.cloud("pane-3", "canopy", "pane", 5, (4.8165, 2.418, 0, 0.6835, 0.5, 16), (4.8165, 2.435, 0, 0.6835, 0.5, 16))
    p.branch("tie", "canopy", "steel", 6, (0.02, 5.21, 0, 0.03), (3.77, 2.5, 0, 0.03))
    p.cloud("anchor-2p33", "canopy", "steel", 6, (0.015, 2.23, 0, 0.025, 0.08, 16), (0.015, 2.43, 0, 0.025, 0.08, 16))
    p.cloud("anchor-5p21", "canopy", "steel", 6, (0.015, 5.11, 0, 0.025, 0.08, 16), (0.015, 5.31, 0, 0.025, 0.08, 16))
    p.cloud("clip-0", "canopy", "steel", 6, (0.05, 2.435, 0, 0.025, 0.04, 16), (0.05, 2.449, 0, 0.025, 0.04, 16))
    p.cloud("clip-1", "canopy", "steel", 6, (2.75, 2.435, 0, 0.025, 0.04, 16), (2.75, 2.449, 0, 0.025, 0.04, 16))
    p.cloud("clip-2", "canopy", "steel", 6, (5.45, 2.435, 0, 0.025, 0.04, 16), (5.45, 2.449, 0, 0.025, 0.04, 16))


def scale500(p):
    p.cloud("wall", "canopy", "wall", 1, (-0.35, 0, 0, 0.15, 0.5, 16), (-0.35, 5.35, 0, 0.15, 0.5, 16))
    p.cloud("wool", "canopy", "wool", 2, (-0.11, 0, 0, 0.09, 0.5, 16), (-0.11, 5.35, 0, 0.09, 0.5, 16))
    p.cloud("render", "canopy", "coat", 3, (-0.01, 0, 0, 0.01, 0.5, 16), (-0.01, 5.35, 0, 0.01, 0.5, 16))
    p.cloud("girder", "canopy", "steel", 4, (2.75, 2.25, 0, 2.75, 0.041, 16), (2.75, 2.41, 0, 2.75, 0.041, 16))
    p.cloud("pane-0", "canopy", "pane", 5, (0.6915, 2.418, 0, 0.6835, 0.5, 16), (0.6915, 2.435, 0, 0.6835, 0.5, 16))
    p.cloud("pane-1", "canopy", "pane", 5, (2.0665, 2.418, 0, 0.6835, 0.5, 16), (2.0665, 2.435, 0, 0.6835, 0.5, 16))
    p.cloud("pane-2", "canopy", "pane", 5, (3.4415, 2.418, 0, 0.6835, 0.5, 16), (3.4415, 2.435, 0, 0.6835, 0.5, 16))
    p.cloud("pane-3", "canopy", "pane", 5, (4.8165, 2.418, 0, 0.6835, 0.5, 16), (4.8165, 2.435, 0, 0.6835, 0.5, 16))
    p.branch("tie", "canopy", "steel", 6, (0.02, 5.21, 0, 0.03), (3.77, 2.5, 0, 0.03))
    p.cloud("anchor-2p33", "canopy", "steel", 6, (0.015, 2.23, 0, 0.025, 0.08, 16), (0.015, 2.43, 0, 0.025, 0.08, 16))
    p.cloud("anchor-5p21", "canopy", "steel", 6, (0.015, 5.11, 0, 0.025, 0.08, 16), (0.015, 5.31, 0, 0.025, 0.08, 16))
    p.cloud("clip-0", "canopy", "steel", 6, (0.05, 2.435, 0, 0.025, 0.04, 16), (0.05, 2.449, 0, 0.025, 0.04, 16))
    p.cloud("clip-1", "canopy", "steel", 6, (5.45, 2.435, 0, 0.025, 0.04, 16), (5.45, 2.449, 0, 0.025, 0.04, 16))


draw("🧱️components/tied-canopy", "canopy", PALETTE, [["Glass canopy on an inclined steel tie","Glasvordach an geneigtem Stahlzug"],["Cantilever reaches beyond the tie attachment","Kragarm endet jenseits der Zugbefestigung"]], [
    (50, scale50, [2.5,0,3,0.5,0.02], ["Glass panels and two anchor seats","Glasscheiben und zwei Ankerplatten"], ["Concealed reinforcing bars","Verdeckte Bewehrung"]),
    (100, scale100, [2.5,0,3,0.5,0.02], ["Diagonal tie above glazing","Schräger Zug über Glas"], ["Concealed reinforcing bars","Verdeckte Bewehrung"]),
    (200, scale200, [2.5,0,3,0.5,0.02], ["Long tied cantilever","Langer abgespannter Kragarm"], ["Concealed reinforcing bars","Verdeckte Bewehrung"]),
    (500, scale500, [2.5,0,3,0.5,0.02], ["Wall and projecting canopy","Wand mit vorspringendem Dach"], ["Concealed reinforcing bars","Verdeckte Bewehrung"]),
])
