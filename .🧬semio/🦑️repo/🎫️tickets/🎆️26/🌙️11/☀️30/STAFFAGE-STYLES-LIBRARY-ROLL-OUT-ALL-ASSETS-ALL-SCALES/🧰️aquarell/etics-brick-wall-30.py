"""🎨 Thick ochre wool nearly matches the depth of the brick core."""
from garden import draw

PALETTE = {
    "lime": ("lime-plaster", "paper", .8),
    "core": ("solid-brick", "burnt-sienna", .8),
    "seam": ("masonry-mortar", "neutral-tint-pale", .8),
    "wool": ("mineral-wool", "yellow-ochre-pale", .8),
    "coat": ("mineral-render", "paper", .8),
    "glue": ("etics-adhesive", "neutral-tint", .8),
}


def scale50(p):
    p.cloud("interior-finish", "root", "lime", 5, (0.0075, 0, 0, 0.0075, 0.5, 16), (0.0075, 1, 0, 0.0075, 0.5, 16))
    p.cloud("fired-clay", "root", "core", 3, (0.1975, 0, 0, 0.1825, 0.5, 16), (0.1975, 1, 0, 0.1825, 0.5, 16))
    p.cloud("adhesive", "root", "glue", 5, (0.385, 0, 0, 0.005, 0.5, 16), (0.385, 1, 0, 0.005, 0.5, 16))
    p.cloud("bottom-left", "root", "wool", 4, (0.54, 0, -0.176, 0.15, 0.324, 16), (0.54, 0.399, -0.176, 0.15, 0.324, 16))
    p.cloud("bottom-right", "root", "wool", 4, (0.54, 0, 0.324, 0.15, 0.176, 16), (0.54, 0.399, 0.324, 0.15, 0.176, 16))
    p.cloud("top-left", "root", "wool", 4, (0.54, 0.399, -0.3745, 0.15, 0.1255, 16), (0.54, 1, -0.3745, 0.15, 0.1255, 16))
    p.cloud("top-right", "root", "wool", 4, (0.54, 0.399, 0.1255, 0.15, 0.3745, 16), (0.54, 1, 0.1255, 0.15, 0.3745, 16))
    p.cloud("render", "root", "coat", 6, (0.7, 0, 0, 0.01, 0.5, 16), (0.7, 1, 0, 0.01, 0.5, 16))
    p.cloud("mortar78", "root", "seam", 5, (0.1975, 0.078, 0, 0.1815, 0.502, 16), (0.1975, 0.087, 0, 0.1815, 0.502, 16))
    p.cloud("mortar162", "root", "seam", 5, (0.1975, 0.162, 0, 0.1815, 0.502, 16), (0.1975, 0.171, 0, 0.1815, 0.502, 16))
    p.cloud("mortar245", "root", "seam", 5, (0.1975, 0.245, 0, 0.1815, 0.502, 16), (0.1975, 0.254, 0, 0.1815, 0.502, 16))
    p.cloud("mortar329", "root", "seam", 5, (0.1975, 0.329, 0, 0.1815, 0.502, 16), (0.1975, 0.338, 0, 0.1815, 0.502, 16))
    p.cloud("mortar411", "root", "seam", 5, (0.1975, 0.411, 0, 0.1815, 0.502, 16), (0.1975, 0.42, 0, 0.1815, 0.502, 16))
    p.cloud("mortar496", "root", "seam", 5, (0.1975, 0.496, 0, 0.1815, 0.502, 16), (0.1975, 0.505, 0, 0.1815, 0.502, 16))
    p.cloud("mortar580", "root", "seam", 5, (0.1975, 0.58, 0, 0.1815, 0.502, 16), (0.1975, 0.589, 0, 0.1815, 0.502, 16))
    p.cloud("mortar664", "root", "seam", 5, (0.1975, 0.664, 0, 0.1815, 0.502, 16), (0.1975, 0.673, 0, 0.1815, 0.502, 16))
    p.cloud("mortar747", "root", "seam", 5, (0.1975, 0.747, 0, 0.1815, 0.502, 16), (0.1975, 0.756, 0, 0.1815, 0.502, 16))
    p.cloud("mortar831", "root", "seam", 5, (0.1975, 0.831, 0, 0.1815, 0.502, 16), (0.1975, 0.84, 0, 0.1815, 0.502, 16))
    p.cloud("mortar916", "root", "seam", 5, (0.1975, 0.916, 0, 0.1815, 0.502, 16), (0.1975, 0.925, 0, 0.1815, 0.502, 16))
    p.cloud("head-joint9", "root", "seam", 6, (0.1345, 0.089, 0, 0.0045, 0.502, 16), (0.1345, 0.161, 0, 0.0045, 0.502, 16))
    p.cloud("head-joint26", "root", "seam", 6, (0.2625, 0.258, 0, 0.0045, 0.502, 16), (0.2625, 0.33, 0, 0.0045, 0.502, 16))
    p.cloud("head-joint43", "root", "seam", 6, (0.1345, 0.426, 0, 0.0045, 0.502, 16), (0.1345, 0.498, 0, 0.0045, 0.502, 16))
    p.cloud("head-joint59", "root", "seam", 6, (0.2625, 0.594, 0, 0.0045, 0.502, 16), (0.2625, 0.666, 0, 0.0045, 0.502, 16))
    p.cloud("head-joint76", "root", "seam", 6, (0.1345, 0.762, 0, 0.0045, 0.502, 16), (0.1345, 0.834, 0, 0.0045, 0.502, 16))


def scale100(p):
    p.cloud("interior-finish", "root", "lime", 5, (0.0075, 0, 0, 0.0075, 0.5, 16), (0.0075, 1, 0, 0.0075, 0.5, 16))
    p.cloud("fired-clay", "root", "core", 3, (0.1975, 0, 0, 0.1825, 0.5, 16), (0.1975, 1, 0, 0.1825, 0.5, 16))
    p.cloud("adhesive", "root", "glue", 5, (0.385, 0, 0, 0.005, 0.5, 16), (0.385, 1, 0, 0.005, 0.5, 16))
    p.cloud("bottom-left", "root", "wool", 4, (0.54, 0, -0.176, 0.15, 0.324, 16), (0.54, 0.399, -0.176, 0.15, 0.324, 16))
    p.cloud("bottom-right", "root", "wool", 4, (0.54, 0, 0.324, 0.15, 0.176, 16), (0.54, 0.399, 0.324, 0.15, 0.176, 16))
    p.cloud("top-left", "root", "wool", 4, (0.54, 0.399, -0.3745, 0.15, 0.1255, 16), (0.54, 1, -0.3745, 0.15, 0.1255, 16))
    p.cloud("top-right", "root", "wool", 4, (0.54, 0.399, 0.1255, 0.15, 0.3745, 16), (0.54, 1, 0.1255, 0.15, 0.3745, 16))
    p.cloud("render", "root", "coat", 6, (0.7, 0, 0, 0.01, 0.5, 16), (0.7, 1, 0, 0.01, 0.5, 16))
    p.cloud("mortar160", "root", "seam", 5, (0.1975, 0.16, 0, 0.1815, 0.502, 16), (0.1975, 0.169, 0, 0.1815, 0.502, 16))
    p.cloud("mortar330", "root", "seam", 5, (0.1975, 0.33, 0, 0.1815, 0.502, 16), (0.1975, 0.339, 0, 0.1815, 0.502, 16))
    p.cloud("mortar495", "root", "seam", 5, (0.1975, 0.495, 0, 0.1815, 0.502, 16), (0.1975, 0.504, 0, 0.1815, 0.502, 16))
    p.cloud("mortar664", "root", "seam", 5, (0.1975, 0.664, 0, 0.1815, 0.502, 16), (0.1975, 0.673, 0, 0.1815, 0.502, 16))
    p.cloud("mortar831", "root", "seam", 5, (0.1975, 0.831, 0, 0.1815, 0.502, 16), (0.1975, 0.84, 0, 0.1815, 0.502, 16))


def scale200(p):
    p.cloud("interior-finish", "root", "lime", 5, (0.0075, 0, 0, 0.0075, 0.5, 16), (0.0075, 1, 0, 0.0075, 0.5, 16))
    p.cloud("fired-clay", "root", "core", 3, (0.1975, 0, 0, 0.1825, 0.5, 16), (0.1975, 1, 0, 0.1825, 0.5, 16))
    p.cloud("adhesive", "root", "glue", 5, (0.385, 0, 0, 0.005, 0.5, 16), (0.385, 1, 0, 0.005, 0.5, 16))
    p.cloud("wool-blanket", "root", "wool", 4, (0.54, 0, 0, 0.15, 0.5, 16), (0.54, 1, 0, 0.15, 0.5, 16))
    p.cloud("render", "root", "coat", 6, (0.7, 0, 0, 0.01, 0.5, 16), (0.7, 1, 0, 0.01, 0.5, 16))
    p.cloud("mortar245", "root", "seam", 5, (0.1975, 0.245, 0, 0.1815, 0.502, 16), (0.1975, 0.254, 0, 0.1815, 0.502, 16))
    p.cloud("mortar496", "root", "seam", 5, (0.1975, 0.496, 0, 0.1815, 0.502, 16), (0.1975, 0.505, 0, 0.1815, 0.502, 16))
    p.cloud("mortar747", "root", "seam", 5, (0.1975, 0.747, 0, 0.1815, 0.502, 16), (0.1975, 0.756, 0, 0.1815, 0.502, 16))


def scale500(p):
    p.cloud("interior-finish", "root", "lime", 5, (0.0075, 0, 0, 0.0075, 0.5, 16), (0.0075, 1, 0, 0.0075, 0.5, 16))
    p.cloud("fired-clay", "root", "core", 3, (0.1975, 0, 0, 0.1825, 0.5, 16), (0.1975, 1, 0, 0.1825, 0.5, 16))
    p.cloud("adhesive", "root", "glue", 5, (0.385, 0, 0, 0.005, 0.5, 16), (0.385, 1, 0, 0.005, 0.5, 16))
    p.cloud("wool-blanket", "root", "wool", 4, (0.54, 0, 0, 0.15, 0.5, 16), (0.54, 1, 0, 0.15, 0.5, 16))
    p.cloud("render", "root", "coat", 6, (0.7, 0, 0, 0.01, 0.5, 16), (0.7, 1, 0, 0.01, 0.5, 16))


draw("🧱️components/etics-brick-wall-30", "root", PALETTE, [["Thick ochre wool nearly matches the depth of the brick core","Die dicke ockerfarbene Dämmung erreicht fast die Ziegeltiefe"],["Thirty centimetres of wool sit behind a thin mineral render","Dreißig Zentimeter Wolle liegen hinter dünnem Mineralputz"]], [
    (50, scale50, [0.35,0,0.36,0.5,0.006], ["Staggered board joints","Versetzte Plattenstöße"], ["Fibres merge into ochre","Fasern gehen in Ocker auf"]),
    (100, scale100, [0.35,0,0.36,0.5,0.006], ["Four wool boards","Vier Dämmplatten"], ["Fibres merge into ochre","Fasern gehen in Ocker auf"]),
    (200, scale200, [0.35,0,0.36,0.5,0.006], ["Three broad brick courses","Drei breite Steinschichten"], ["Fibres merge into ochre","Fasern gehen in Ocker auf"]),
    (500, scale500, [0.35,0,0.36,0.5,0.006], ["Two strong bands","Zwei kräftige Streifen"], ["Fibres merge into ochre","Fasern gehen in Ocker auf"]),
])
