"""🎨 A long tilted larch beam balances on a steel bearing"""
from garden import draw

PALETTE = {
    "wood": ("larch-weathered", "burnt-sienna-pale", .77),
    "new": ("larch-fresh", "yellow-ochre-pale", .85),
    "post": ("steel-galvanised", "shadow-blue", .78),
    "grip": ("steel-painted", "sap-green", .83),
    "rubber": ("rubber-tyre", "sepia", .83),
    "base": ("concrete", "neutral-tint", .63),
}


def scale50(p):
    p.cloud("concrete-pad", "footing", "base", 1, (0, 0, 0, 0.221, 0.225, 16), (0, 0.026, 0, 0.221, 0.225, 16))
    p.cloud("steel-post", "post", "post", 3, (0, 0.025, 0, 0.069, 0.067, 16), (0, 0.423, 0, 0.069, 0.067, 16))
    p.dab("bearing", "beam", "post", 5, (0, 0.418, 0), (0.104, 0.097, 0.129))
    p.blade("timber-fore", "beam-fore", "wood", 4, (0.001, 0, 0.096, 0.073), (0.016, 0, 0.097, 0.073), (1.731, 0, 0.096, 0.07), (1.751, 0, 0.095, 0.07))
    p.cloud("seat-fore", "beam-fore", "new", 6, (1.5, 0.9035, 0, 0.252, 0.148, 12), (1.5, 0.9465, 0, 0.254, 0.151, 12))
    p.branch("t-handle-fore", "beam-fore", "grip", 6, (1.08, 0.82516, 0, 0.02), (1.031, 1.20216, 0, 0.023))
    p.branch("handbar-fore", "beam-fore", "grip", 7, (1.03, 1.20216, -0.204, 0.023), (1.03, 1.20216, 0.204, 0.023))
    p.cloud("tyre-stop-fore", "tyre-fore", "rubber", 2, (1.5, 0.002, 0, 0.242, 0.077), (1.5, 0.071, 0, 0.215, 0.083), (1.5, 0.132, 0, 0.171, 0.079), (1.5, 0.173, 0, 0.079, 0.065))
    p.branch("polished-forer", "beam-fore", "post", 8, (1.03, 1.20216, -0.115, 0.024), (1.03, 1.20216, -0.197, 0.024))
    p.branch("polished-forel", "beam-fore", "post", 8, (1.03, 1.20216, 0.115, 0.024), (1.03, 1.20216, 0.197, 0.024))
    p.blade("timber-aft", "beam-aft", "wood", 4, (0.001, 0, 0.096, 0.073), (0.016, 0, 0.097, 0.073), (1.731, 0, 0.096, 0.07), (1.751, 0, 0.095, 0.07))
    p.cloud("seat-aft", "beam-aft", "wood", 6, (-1.5, 0.3725, 0, 0.252, 0.148, 12), (-1.5, 0.4155, 0, 0.254, 0.151, 12))
    p.branch("t-handle-aft", "beam-aft", "grip", 6, (-1.08, 0.44284, 0, 0.02), (-1.129, 0.81984, 0, 0.023))
    p.branch("handbar-aft", "beam-aft", "grip", 7, (-1.13, 0.81984, -0.204, 0.023), (-1.13, 0.81984, 0.204, 0.023))
    p.cloud("tyre-stop-aft", "tyre-aft", "rubber", 2, (-1.5, 0.002, 0, 0.242, 0.077), (-1.5, 0.071, 0, 0.215, 0.083), (-1.5, 0.132, 0, 0.171, 0.079), (-1.5, 0.173, 0, 0.079, 0.065))
    p.branch("polished-aftr", "beam-aft", "post", 8, (-1.13, 0.81984, -0.115, 0.024), (-1.13, 0.81984, -0.197, 0.024))
    p.branch("polished-aftl", "beam-aft", "post", 8, (-1.13, 0.81984, 0.115, 0.024), (-1.13, 0.81984, 0.197, 0.024))


def scale100(p):
    p.cloud("concrete-pad", "footing", "base", 1, (0, 0, 0, 0.221, 0.225, 16), (0, 0.026, 0, 0.221, 0.225, 16))
    p.cloud("steel-post", "post", "post", 3, (0, 0.025, 0, 0.069, 0.067, 16), (0, 0.423, 0, 0.069, 0.067, 16))
    p.dab("bearing", "beam", "post", 5, (0, 0.418, 0), (0.104, 0.097, 0.129))
    p.blade("timber-fore", "beam-fore", "wood", 4, (0.001, 0, 0.096, 0.073), (0.016, 0, 0.097, 0.073), (1.731, 0, 0.096, 0.07), (1.751, 0, 0.095, 0.07))
    p.cloud("seat-fore", "beam-fore", "new", 6, (1.5, 0.9035, 0, 0.252, 0.148, 12), (1.5, 0.9465, 0, 0.254, 0.151, 12))
    p.branch("t-handle-fore", "beam-fore", "grip", 6, (1.08, 0.82516, 0, 0.02), (1.031, 1.20216, 0, 0.023))
    p.branch("handbar-fore", "beam-fore", "grip", 7, (1.03, 1.20216, -0.204, 0.023), (1.03, 1.20216, 0.204, 0.023))
    p.cloud("tyre-stop-fore", "tyre-fore", "rubber", 2, (1.5, 0.002, 0, 0.242, 0.077), (1.5, 0.071, 0, 0.215, 0.083), (1.5, 0.132, 0, 0.171, 0.079), (1.5, 0.173, 0, 0.079, 0.065))
    p.branch("polished-forer", "beam-fore", "post", 8, (1.03, 1.20216, -0.115, 0.024), (1.03, 1.20216, -0.197, 0.024))
    p.branch("polished-forel", "beam-fore", "post", 8, (1.03, 1.20216, 0.115, 0.024), (1.03, 1.20216, 0.197, 0.024))
    p.blade("timber-aft", "beam-aft", "wood", 4, (0.001, 0, 0.096, 0.073), (0.016, 0, 0.097, 0.073), (1.731, 0, 0.096, 0.07), (1.751, 0, 0.095, 0.07))
    p.cloud("seat-aft", "beam-aft", "wood", 6, (-1.5, 0.3725, 0, 0.252, 0.148, 12), (-1.5, 0.4155, 0, 0.254, 0.151, 12))
    p.branch("t-handle-aft", "beam-aft", "grip", 6, (-1.08, 0.44284, 0, 0.02), (-1.129, 0.81984, 0, 0.023))
    p.branch("handbar-aft", "beam-aft", "grip", 7, (-1.13, 0.81984, -0.204, 0.023), (-1.13, 0.81984, 0.204, 0.023))
    p.cloud("tyre-stop-aft", "tyre-aft", "rubber", 2, (-1.5, 0.002, 0, 0.242, 0.077), (-1.5, 0.071, 0, 0.215, 0.083), (-1.5, 0.132, 0, 0.171, 0.079), (-1.5, 0.173, 0, 0.079, 0.065))
    p.branch("polished-aftr", "beam-aft", "post", 8, (-1.13, 0.81984, -0.115, 0.024), (-1.13, 0.81984, -0.197, 0.024))
    p.branch("polished-aftl", "beam-aft", "post", 8, (-1.13, 0.81984, 0.115, 0.024), (-1.13, 0.81984, 0.197, 0.024))


def scale200(p):
    p.cloud("concrete-pad", "footing", "base", 1, (0, 0, 0, 0.221, 0.225, 16), (0, 0.026, 0, 0.221, 0.225, 16))
    p.cloud("steel-post", "post", "post", 3, (0, 0.025, 0, 0.069, 0.067, 16), (0, 0.423, 0, 0.069, 0.067, 16))
    p.dab("bearing", "beam", "post", 5, (0, 0.418, 0), (0.104, 0.097, 0.129))
    p.blade("timber-fore", "beam-fore", "wood", 4, (0.001, 0, 0.096, 0.073), (0.016, 0, 0.097, 0.073), (1.731, 0, 0.096, 0.07), (1.751, 0, 0.095, 0.07))
    p.cloud("seat-fore", "beam-fore", "new", 6, (1.5, 0.9035, 0, 0.252, 0.148, 12), (1.5, 0.9465, 0, 0.254, 0.151, 12))
    p.branch("t-handle-fore", "beam-fore", "grip", 6, (1.08, 0.82516, 0, 0.02), (1.031, 1.20216, 0, 0.023))
    p.branch("handbar-fore", "beam-fore", "grip", 7, (1.03, 1.20216, -0.204, 0.023), (1.03, 1.20216, 0.204, 0.023))
    p.cloud("tyre-stop-fore", "tyre-fore", "rubber", 2, (1.5, 0.002, 0, 0.242, 0.077), (1.5, 0.071, 0, 0.215, 0.083), (1.5, 0.132, 0, 0.171, 0.079), (1.5, 0.173, 0, 0.079, 0.065))
    p.blade("timber-aft", "beam-aft", "wood", 4, (0.001, 0, 0.096, 0.073), (0.016, 0, 0.097, 0.073), (1.731, 0, 0.096, 0.07), (1.751, 0, 0.095, 0.07))
    p.cloud("seat-aft", "beam-aft", "wood", 6, (-1.5, 0.3725, 0, 0.252, 0.148, 12), (-1.5, 0.4155, 0, 0.254, 0.151, 12))
    p.branch("t-handle-aft", "beam-aft", "grip", 6, (-1.08, 0.44284, 0, 0.02), (-1.129, 0.81984, 0, 0.023))
    p.branch("handbar-aft", "beam-aft", "grip", 7, (-1.13, 0.81984, -0.204, 0.023), (-1.13, 0.81984, 0.204, 0.023))
    p.cloud("tyre-stop-aft", "tyre-aft", "rubber", 2, (-1.5, 0.002, 0, 0.242, 0.077), (-1.5, 0.071, 0, 0.215, 0.083), (-1.5, 0.132, 0, 0.171, 0.079), (-1.5, 0.173, 0, 0.079, 0.065))


def scale500(p):
    p.cloud("concrete-pad", "footing", "base", 1, (0, 0, 0, 0.221, 0.225, 16), (0, 0.026, 0, 0.221, 0.225, 16))
    p.cloud("steel-post", "post", "post", 3, (0, 0.025, 0, 0.069, 0.067, 16), (0, 0.423, 0, 0.069, 0.067, 16))
    p.dab("bearing", "beam", "post", 5, (0, 0.418, 0), (0.104, 0.097, 0.129))
    p.blade("timber-fore", "beam-fore", "wood", 4, (0.001, 0, 0.096, 0.073), (0.016, 0, 0.097, 0.073), (1.731, 0, 0.096, 0.07), (1.751, 0, 0.095, 0.07))
    p.cloud("seat-fore", "beam-fore", "new", 6, (1.5, 0.9035, 0, 0.252, 0.148, 12), (1.5, 0.9465, 0, 0.254, 0.151, 12))
    p.branch("t-handle-fore", "beam-fore", "grip", 6, (1.08, 0.82516, 0, 0.02), (1.031, 1.20216, 0, 0.023))
    p.branch("handbar-fore", "beam-fore", "grip", 7, (1.03, 1.20216, -0.204, 0.023), (1.03, 1.20216, 0.204, 0.023))
    p.cloud("tyre-stop-fore", "tyre-fore", "rubber", 2, (1.5, 0.002, 0, 0.242, 0.077), (1.5, 0.071, 0, 0.215, 0.083), (1.5, 0.132, 0, 0.171, 0.079), (1.5, 0.173, 0, 0.079, 0.065))
    p.blade("timber-aft", "beam-aft", "wood", 4, (0.001, 0, 0.096, 0.073), (0.016, 0, 0.097, 0.073), (1.731, 0, 0.096, 0.07), (1.751, 0, 0.095, 0.07))
    p.cloud("seat-aft", "beam-aft", "wood", 6, (-1.5, 0.3725, 0, 0.252, 0.148, 12), (-1.5, 0.4155, 0, 0.254, 0.151, 12))
    p.branch("t-handle-aft", "beam-aft", "grip", 6, (-1.08, 0.44284, 0, 0.02), (-1.129, 0.81984, 0, 0.023))
    p.branch("handbar-aft", "beam-aft", "grip", 7, (-1.13, 0.81984, -0.204, 0.023), (-1.13, 0.81984, 0.204, 0.023))
    p.cloud("tyre-stop-aft", "tyre-aft", "rubber", 2, (-1.5, 0.002, 0, 0.242, 0.077), (-1.5, 0.071, 0, 0.215, 0.083), (-1.5, 0.132, 0, 0.171, 0.079), (-1.5, 0.173, 0, 0.079, 0.065))


draw("🪑️objects/used-seesaw", "ground", PALETTE, [["A long tilted larch beam balances on a steel bearing","Ein langer geneigter Lärchenbalken balanciert auf einem Stahllager"],["Half-buried tyres soften each landing","Halb eingegrabene Reifen dämpfen jede Landung"]], [
    (50, scale50, [0,0,1.58,0.2,0.004], ["Pale grips mark the hand positions","Helle Griffe markieren die Handpositionen"], ["Fine hairline checks fade in the wood","Haarrisse gehen im Holz auf"]),
    (100, scale100, [0,0,1.58,0.2,0.004], ["The renewed seat stays honey coloured","Der neue Sitz bleibt honigfarben"], ["Fine hairline checks fade in the wood","Haarrisse gehen im Holz auf"]),
    (200, scale200, [0,0,1.58,0.2,0.004], ["Half-buried tyres soften each landing","Halb eingegrabene Reifen dämpfen jede Landung"], ["Fine hairline checks fade in the wood","Haarrisse gehen im Holz auf"]),
    (500, scale500, [0,0,1.58,0.2,0.004], ["A long tilted larch beam balances on a steel bearing","Ein langer geneigter Lärchenbalken balanciert auf einem Stahllager"], ["Fine hairline checks fade in the wood","Haarrisse gehen im Holz auf"]),
])
