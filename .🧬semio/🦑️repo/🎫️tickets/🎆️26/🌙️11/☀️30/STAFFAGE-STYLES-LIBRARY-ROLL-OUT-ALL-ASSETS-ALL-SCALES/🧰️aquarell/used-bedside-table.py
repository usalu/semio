"""🎨 A faded teak nightstand rests on a folded moving blanket"""
from garden import draw

PALETTE = {
    "felt": ("moving-blanket", "shadow-blue", .78),
    "top": ("teak-top-faded", "yellow-ochre-pale", .79),
    "teak": ("teak-veneer-chipboard", "burnt-sienna-pale", .85),
    "leg": ("beech-stained", "sepia", .83),
    "pull": ("teak-solid", "sepia", .78),
    "inner": ("hardboard", "burnt-sienna-pale", .63),
}


def scale50(p):
    p.cloud("folded-removal-blanket", "blanket", "felt", 1, (0, 0, 0, 0.331, 0.369, 10), (0, 0.011, 0, 0.333, 0.375, 10), (0.004, 0.019, -0.003, 0.325, 0.365, 9))
    p.cloud("tapered-foot-r-back", "carcass", "leg", 2, (-0.14256, 0.018, -0.17496, 0.011, 0.011), (-0.132, 0.13, -0.162, 0.018, 0.019), (-0.132, 0.159, -0.162, 0.019, 0.02))
    p.cloud("tapered-foot-r-front", "carcass", "leg", 2, (-0.14256, 0.018, 0.17496, 0.011, 0.011), (-0.132, 0.13, 0.162, 0.018, 0.019), (-0.132, 0.159, 0.162, 0.019, 0.02))
    p.cloud("tapered-foot-l-back", "carcass", "leg", 2, (0.14256, 0.018, -0.17496, 0.011, 0.011), (0.132, 0.13, -0.162, 0.018, 0.019), (0.132, 0.159, -0.162, 0.019, 0.02))
    p.cloud("tapered-foot-l-front", "carcass", "leg", 2, (0.14256, 0.018, 0.17496, 0.011, 0.011), (0.132, 0.13, 0.162, 0.018, 0.019), (0.132, 0.159, 0.162, 0.019, 0.02))
    p.cloud("case-side-r", "carcass", "teak", 4, (-0.165, 0.14, -0.003, 0.009, 0.202, 16), (-0.165, 0.551, -0.003, 0.009, 0.202, 16))
    p.cloud("case-side-l", "carcass", "teak", 4, (0.165, 0.14, -0.003, 0.009, 0.202, 16), (0.165, 0.551, -0.003, 0.009, 0.202, 16))
    p.cloud("shelf", "carcass", "teak", 4, (0, 0.14, 0, 0.166, 0.201, 15), (0, 0.161, 0, 0.166, 0.203, 15))
    p.cloud("back-lining", "carcass", "inner", 2, (0, 0.158, -0.19, 0.155, 0.008, 14), (0, 0.55, -0.19, 0.155, 0.008, 14))
    p.cloud("drawer-face", "drawer", "teak", 5, (0, 0.398, 0.196, 0.153, 0.012, 13), (0, 0.532, 0.196, 0.154, 0.013, 13))
    p.cloud("teak-underlip", "drawer", "pull", 6, (0, 0.477, 0.212, 0.059, 0.009, 9), (0, 0.496, 0.217, 0.067, 0.012, 9))
    p.cloud("sun-faded-top", "carcass", "top", 7, (0, 0.547, 0, 0.174, 0.214, 16), (0, 0.567, 0, 0.175, 0.215, 16))
    p.dab("cigarette-burn", "carcass", "leg", 8, (0.108, 0.567, -0.131), (0.015, 0.001, 0.005))
    p.branch("water-ring", "carcass", "teak", 8, (-0.068, 0.568, 0.072, 0.002), (-0.086, 0.568, 0.056, 0.002), (-0.079, 0.568, 0.036, 0.002), (-0.057, 0.568, 0.031, 0.002), (-0.045, 0.568, 0.045, 0.002))


def scale100(p):
    p.cloud("folded-removal-blanket", "blanket", "felt", 1, (0, 0, 0, 0.331, 0.369, 10), (0, 0.011, 0, 0.333, 0.375, 10), (0.004, 0.019, -0.003, 0.325, 0.365, 9))
    p.cloud("tapered-foot-r-back", "carcass", "leg", 2, (-0.14256, 0.018, -0.17496, 0.011, 0.011), (-0.132, 0.13, -0.162, 0.018, 0.019), (-0.132, 0.159, -0.162, 0.019, 0.02))
    p.cloud("tapered-foot-r-front", "carcass", "leg", 2, (-0.14256, 0.018, 0.17496, 0.011, 0.011), (-0.132, 0.13, 0.162, 0.018, 0.019), (-0.132, 0.159, 0.162, 0.019, 0.02))
    p.cloud("tapered-foot-l-back", "carcass", "leg", 2, (0.14256, 0.018, -0.17496, 0.011, 0.011), (0.132, 0.13, -0.162, 0.018, 0.019), (0.132, 0.159, -0.162, 0.019, 0.02))
    p.cloud("tapered-foot-l-front", "carcass", "leg", 2, (0.14256, 0.018, 0.17496, 0.011, 0.011), (0.132, 0.13, 0.162, 0.018, 0.019), (0.132, 0.159, 0.162, 0.019, 0.02))
    p.cloud("case-side-r", "carcass", "teak", 4, (-0.165, 0.14, -0.003, 0.009, 0.202, 16), (-0.165, 0.551, -0.003, 0.009, 0.202, 16))
    p.cloud("case-side-l", "carcass", "teak", 4, (0.165, 0.14, -0.003, 0.009, 0.202, 16), (0.165, 0.551, -0.003, 0.009, 0.202, 16))
    p.cloud("shelf", "carcass", "teak", 4, (0, 0.14, 0, 0.166, 0.201, 15), (0, 0.161, 0, 0.166, 0.203, 15))
    p.cloud("back-lining", "carcass", "inner", 2, (0, 0.158, -0.19, 0.155, 0.008, 14), (0, 0.55, -0.19, 0.155, 0.008, 14))
    p.cloud("drawer-face", "drawer", "teak", 5, (0, 0.398, 0.196, 0.153, 0.012, 13), (0, 0.532, 0.196, 0.154, 0.013, 13))
    p.cloud("teak-underlip", "drawer", "pull", 6, (0, 0.477, 0.212, 0.059, 0.009, 9), (0, 0.496, 0.217, 0.067, 0.012, 9))
    p.cloud("sun-faded-top", "carcass", "top", 7, (0, 0.547, 0, 0.174, 0.214, 16), (0, 0.567, 0, 0.175, 0.215, 16))
    p.dab("cigarette-burn", "carcass", "leg", 8, (0.108, 0.567, -0.131), (0.015, 0.001, 0.005))


def scale200(p):
    p.cloud("folded-removal-blanket", "blanket", "felt", 1, (0, 0, 0, 0.331, 0.369, 10), (0, 0.011, 0, 0.333, 0.375, 10), (0.004, 0.019, -0.003, 0.325, 0.365, 9))
    p.cloud("tapered-foot-r-back", "carcass", "leg", 2, (-0.14256, 0.018, -0.17496, 0.011, 0.011), (-0.132, 0.13, -0.162, 0.018, 0.019), (-0.132, 0.159, -0.162, 0.019, 0.02))
    p.cloud("tapered-foot-r-front", "carcass", "leg", 2, (-0.14256, 0.018, 0.17496, 0.011, 0.011), (-0.132, 0.13, 0.162, 0.018, 0.019), (-0.132, 0.159, 0.162, 0.019, 0.02))
    p.cloud("tapered-foot-l-back", "carcass", "leg", 2, (0.14256, 0.018, -0.17496, 0.011, 0.011), (0.132, 0.13, -0.162, 0.018, 0.019), (0.132, 0.159, -0.162, 0.019, 0.02))
    p.cloud("tapered-foot-l-front", "carcass", "leg", 2, (0.14256, 0.018, 0.17496, 0.011, 0.011), (0.132, 0.13, 0.162, 0.018, 0.019), (0.132, 0.159, 0.162, 0.019, 0.02))
    p.cloud("case-side-r", "carcass", "teak", 4, (-0.165, 0.14, -0.003, 0.009, 0.202, 16), (-0.165, 0.551, -0.003, 0.009, 0.202, 16))
    p.cloud("case-side-l", "carcass", "teak", 4, (0.165, 0.14, -0.003, 0.009, 0.202, 16), (0.165, 0.551, -0.003, 0.009, 0.202, 16))
    p.cloud("shelf", "carcass", "teak", 4, (0, 0.14, 0, 0.166, 0.201, 15), (0, 0.161, 0, 0.166, 0.203, 15))
    p.cloud("back-lining", "carcass", "inner", 2, (0, 0.158, -0.19, 0.155, 0.008, 14), (0, 0.55, -0.19, 0.155, 0.008, 14))
    p.cloud("drawer-face", "drawer", "teak", 5, (0, 0.398, 0.196, 0.153, 0.012, 13), (0, 0.532, 0.196, 0.154, 0.013, 13))
    p.cloud("teak-underlip", "drawer", "pull", 6, (0, 0.477, 0.212, 0.059, 0.009, 9), (0, 0.496, 0.217, 0.067, 0.012, 9))
    p.cloud("sun-faded-top", "carcass", "top", 7, (0, 0.547, 0, 0.174, 0.214, 16), (0, 0.567, 0, 0.175, 0.215, 16))


def scale500(p):
    p.cloud("folded-removal-blanket", "blanket", "felt", 1, (0, 0, 0, 0.331, 0.369, 10), (0, 0.011, 0, 0.333, 0.375, 10), (0.004, 0.019, -0.003, 0.325, 0.365, 9))
    p.cloud("tapered-foot-r-back", "carcass", "leg", 2, (-0.14256, 0.018, -0.17496, 0.011, 0.011), (-0.132, 0.13, -0.162, 0.018, 0.019), (-0.132, 0.159, -0.162, 0.019, 0.02))
    p.cloud("tapered-foot-r-front", "carcass", "leg", 2, (-0.14256, 0.018, 0.17496, 0.011, 0.011), (-0.132, 0.13, 0.162, 0.018, 0.019), (-0.132, 0.159, 0.162, 0.019, 0.02))
    p.cloud("tapered-foot-l-back", "carcass", "leg", 2, (0.14256, 0.018, -0.17496, 0.011, 0.011), (0.132, 0.13, -0.162, 0.018, 0.019), (0.132, 0.159, -0.162, 0.019, 0.02))
    p.cloud("tapered-foot-l-front", "carcass", "leg", 2, (0.14256, 0.018, 0.17496, 0.011, 0.011), (0.132, 0.13, 0.162, 0.018, 0.019), (0.132, 0.159, 0.162, 0.019, 0.02))
    p.cloud("case-side-r", "carcass", "teak", 4, (-0.165, 0.14, -0.003, 0.009, 0.202, 16), (-0.165, 0.551, -0.003, 0.009, 0.202, 16))
    p.cloud("case-side-l", "carcass", "teak", 4, (0.165, 0.14, -0.003, 0.009, 0.202, 16), (0.165, 0.551, -0.003, 0.009, 0.202, 16))
    p.cloud("shelf", "carcass", "teak", 4, (0, 0.14, 0, 0.166, 0.201, 15), (0, 0.161, 0, 0.166, 0.203, 15))
    p.cloud("back-lining", "carcass", "inner", 2, (0, 0.158, -0.19, 0.155, 0.008, 14), (0, 0.55, -0.19, 0.155, 0.008, 14))
    p.cloud("drawer-face", "drawer", "teak", 5, (0, 0.398, 0.196, 0.153, 0.012, 13), (0, 0.532, 0.196, 0.154, 0.013, 13))
    p.cloud("teak-underlip", "drawer", "pull", 6, (0, 0.477, 0.212, 0.059, 0.009, 9), (0, 0.496, 0.217, 0.067, 0.012, 9))
    p.cloud("sun-faded-top", "carcass", "top", 7, (0, 0.547, 0, 0.174, 0.214, 16), (0, 0.567, 0, 0.175, 0.215, 16))


draw("🛋️furniture/used-bedside-table", "ground", PALETTE, [["A faded teak nightstand rests on a folded moving blanket","Ein ausgeblichener Teaknachttisch steht auf einer gefalteten Möbeldecke"],["A single drawer bridges the open shelf and four tapered legs","Eine Schublade überspannt das offene Fach und vier konische Beine"]], [
    (50, scale50, [0,0,0.32,0.36,0.003], ["Burn and worn edge break the pale top","Brandfleck und abgenutzte Kante unterbrechen die helle Platte"], ["Lacquer scratches merge into the top wash","Lackkratzer gehen in der Decklasur auf"]),
    (100, scale100, [0,0,0.32,0.36,0.003], ["Folded felt shows under the legs","Gefalteter Filz liegt unter den Beinen"], ["Lacquer scratches merge into the top wash","Lackkratzer gehen in der Decklasur auf"]),
    (200, scale200, [0,0,0.32,0.36,0.003], ["An inset handle casts a dark stroke","Ein versetzter Griff wirft einen dunklen Strich"], ["Lacquer scratches merge into the top wash","Lackkratzer gehen in der Decklasur auf"]),
    (500, scale500, [0,0,0.32,0.36,0.003], ["One dark drawer floats over an open shelf","Eine dunkle Schublade liegt über dem offenen Fach"], ["Lacquer scratches merge into the top wash","Lackkratzer gehen in der Decklasur auf"]),
])
