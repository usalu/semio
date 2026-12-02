"""🎨 Two tall pull-up posts lead a row of exercise bars"""
from garden import draw

PALETTE = {
    "steel": ("steel-painted", "sap-green", .79),
    "zinc": ("steel-galvanised", "shadow-blue", .78),
    "wood": ("robinia-weathered", "yellow-ochre-pale", .78),
    "block": ("concrete", "neutral-tint", .63),
    "wear": ("steel-worn", "paper", .76),
}


def scale50(p):
    p.cloud("buried-block-a", "footing-a", "block", 1, (0, -0.8, 0, 0.25, 0.21, 16), (0, -0.012, 0, 0.25, 0.21, 16))
    p.cloud("buried-block-b", "footing-b", "block", 1, (1.4, -0.8, 0, 0.25, 0.21, 16), (1.4, -0.012, 0, 0.25, 0.21, 16))
    p.cloud("buried-block-dip-front", "footing-dip-front", "block", 1, (2.1, -0.8, 0, 0.15, 0.46, 16), (2.1, -0.012, 0, 0.15, 0.46, 16))
    p.cloud("buried-block-dip-rear", "footing-dip-rear", "block", 1, (3.5, -0.8, 0, 0.15, 0.46, 16), (3.5, -0.012, 0, 0.15, 0.46, 16))
    p.cloud("buried-block-bench-low", "footing-bench-low", "block", 1, (4.421, -0.8, 0, 0.15, 0.21, 16), (4.421, -0.012, 0, 0.15, 0.21, 16))
    p.cloud("buried-block-bench-high", "footing-bench-high", "block", 1, (5.472, -0.8, 0, 0.15, 0.21, 16), (5.472, -0.012, 0, 0.15, 0.21, 16))
    p.cloud("mast-a", "post-a", "steel", 5, (0, -0.6, 0, 0.057, 0.057), (0, 2.495, 0, 0.057, 0.057), (0, 2.52, 0, 0.05, 0.05))
    p.cloud("mast-b", "post-b", "steel", 5, (1.4, -0.6, 0, 0.057, 0.057), (1.4, 2.495, 0, 0.057, 0.057), (1.4, 2.52, 0, 0.05, 0.05))
    p.branch("bar-high", "bar-high", "zinc", 5, (0.052, 2.35, 0, 0.02), (1.349, 2.35, 0, 0.02))
    p.branch("high-worn-1", "bar-high", "wear", 6, (0.35, 2.35, 0, 0.021), (0.51, 2.35, 0, 0.021))
    p.branch("high-worn-2", "bar-high", "wear", 6, (0.89, 2.35, 0, 0.021), (1.05, 2.35, 0, 0.021))
    p.branch("bar-low", "bar-low", "zinc", 5, (0.052, 1, 0, 0.02), (1.349, 1, 0, 0.02))
    p.branch("low-worn-1", "bar-low", "wear", 6, (0.35, 1, 0, 0.021), (0.51, 1, 0, 0.021))
    p.branch("low-worn-2", "bar-low", "wear", 6, (0.89, 1, 0, 0.021), (1.05, 1, 0, 0.021))
    p.branch("dip-l", "dip-bar-l", "zinc", 5, (1.95, 1.25, 0.26, 0.023), (3.65, 1.25, 0.26, 0.023))
    p.branch("dip-leg-lfront", "dip-post-front", "steel", 3, (2.1, -0.42, 0.26, 0.027), (2.1, 1.24, 0.26, 0.028))
    p.branch("dip-leg-lrear", "dip-post-rear", "steel", 3, (3.5, -0.42, 0.26, 0.027), (3.5, 1.24, 0.26, 0.028))
    p.branch("dip-r", "dip-bar-r", "zinc", 5, (1.95, 1.25, -0.26, 0.023), (3.65, 1.25, -0.26, 0.023))
    p.branch("dip-leg-rfront", "dip-post-front", "steel", 3, (2.1, -0.42, -0.26, 0.027), (2.1, 1.24, -0.26, 0.028))
    p.branch("dip-leg-rrear", "dip-post-rear", "steel", 3, (3.5, -0.42, -0.26, 0.027), (3.5, 1.24, -0.26, 0.028))
    p.branch("bench-support-low", "bench-frame-low", "steel", 3, (4.421, -0.48, 0, 0.047), (4.421, 0.37, 0, 0.043))
    p.branch("bench-support-high", "bench-frame-high", "steel", 3, (5.472, -0.48, 0, 0.047), (5.472, 0.82, 0, 0.043))
    p.branch("inclined-slat-0", "bench-board", "wood", 5, (4.31, 0.355, -0.184, 0.044), (5.61, 0.865, -0.184, 0.044))
    p.branch("inclined-slat-1", "bench-board", "wood", 5, (4.31, 0.355, -0.092, 0.044), (5.61, 0.865, -0.092, 0.044))
    p.branch("inclined-slat-2", "bench-board", "wood", 5, (4.31, 0.355, 0, 0.044), (5.61, 0.865, 0, 0.044))
    p.branch("inclined-slat-3", "bench-board", "wood", 5, (4.31, 0.355, 0.092, 0.044), (5.61, 0.865, 0.092, 0.044))
    p.branch("inclined-slat-4", "bench-board", "wood", 5, (4.31, 0.355, 0.184, 0.044), (5.61, 0.865, 0.184, 0.044))


def scale100(p):
    p.cloud("buried-block-a", "footing-a", "block", 1, (0, -0.8, 0, 0.25, 0.21, 16), (0, -0.012, 0, 0.25, 0.21, 16))
    p.cloud("buried-block-b", "footing-b", "block", 1, (1.4, -0.8, 0, 0.25, 0.21, 16), (1.4, -0.012, 0, 0.25, 0.21, 16))
    p.cloud("buried-block-dip-front", "footing-dip-front", "block", 1, (2.1, -0.8, 0, 0.15, 0.46, 16), (2.1, -0.012, 0, 0.15, 0.46, 16))
    p.cloud("buried-block-dip-rear", "footing-dip-rear", "block", 1, (3.5, -0.8, 0, 0.15, 0.46, 16), (3.5, -0.012, 0, 0.15, 0.46, 16))
    p.cloud("buried-block-bench-low", "footing-bench-low", "block", 1, (4.421, -0.8, 0, 0.15, 0.21, 16), (4.421, -0.012, 0, 0.15, 0.21, 16))
    p.cloud("buried-block-bench-high", "footing-bench-high", "block", 1, (5.472, -0.8, 0, 0.15, 0.21, 16), (5.472, -0.012, 0, 0.15, 0.21, 16))
    p.cloud("mast-a", "post-a", "steel", 5, (0, -0.6, 0, 0.057, 0.057), (0, 2.495, 0, 0.057, 0.057), (0, 2.52, 0, 0.05, 0.05))
    p.cloud("mast-b", "post-b", "steel", 5, (1.4, -0.6, 0, 0.057, 0.057), (1.4, 2.495, 0, 0.057, 0.057), (1.4, 2.52, 0, 0.05, 0.05))
    p.branch("bar-high", "bar-high", "zinc", 5, (0.052, 2.35, 0, 0.02), (1.349, 2.35, 0, 0.02))
    p.branch("high-worn-1", "bar-high", "wear", 6, (0.35, 2.35, 0, 0.021), (0.51, 2.35, 0, 0.021))
    p.branch("high-worn-2", "bar-high", "wear", 6, (0.89, 2.35, 0, 0.021), (1.05, 2.35, 0, 0.021))
    p.branch("bar-low", "bar-low", "zinc", 5, (0.052, 1, 0, 0.02), (1.349, 1, 0, 0.02))
    p.branch("low-worn-1", "bar-low", "wear", 6, (0.35, 1, 0, 0.021), (0.51, 1, 0, 0.021))
    p.branch("low-worn-2", "bar-low", "wear", 6, (0.89, 1, 0, 0.021), (1.05, 1, 0, 0.021))
    p.branch("dip-l", "dip-bar-l", "zinc", 5, (1.95, 1.25, 0.26, 0.023), (3.65, 1.25, 0.26, 0.023))
    p.branch("dip-leg-lfront", "dip-post-front", "steel", 3, (2.1, -0.42, 0.26, 0.027), (2.1, 1.24, 0.26, 0.028))
    p.branch("dip-leg-lrear", "dip-post-rear", "steel", 3, (3.5, -0.42, 0.26, 0.027), (3.5, 1.24, 0.26, 0.028))
    p.branch("dip-r", "dip-bar-r", "zinc", 5, (1.95, 1.25, -0.26, 0.023), (3.65, 1.25, -0.26, 0.023))
    p.branch("dip-leg-rfront", "dip-post-front", "steel", 3, (2.1, -0.42, -0.26, 0.027), (2.1, 1.24, -0.26, 0.028))
    p.branch("dip-leg-rrear", "dip-post-rear", "steel", 3, (3.5, -0.42, -0.26, 0.027), (3.5, 1.24, -0.26, 0.028))
    p.branch("bench-support-low", "bench-frame-low", "steel", 3, (4.421, -0.48, 0, 0.047), (4.421, 0.37, 0, 0.043))
    p.branch("bench-support-high", "bench-frame-high", "steel", 3, (5.472, -0.48, 0, 0.047), (5.472, 0.82, 0, 0.043))
    p.branch("inclined-slat-0", "bench-board", "wood", 5, (4.31, 0.355, -0.1725, 0.055), (5.61, 0.865, -0.1725, 0.055))
    p.branch("inclined-slat-1", "bench-board", "wood", 5, (4.31, 0.355, -0.0575, 0.055), (5.61, 0.865, -0.0575, 0.055))
    p.branch("inclined-slat-2", "bench-board", "wood", 5, (4.31, 0.355, 0.0575, 0.055), (5.61, 0.865, 0.0575, 0.055))
    p.branch("inclined-slat-3", "bench-board", "wood", 5, (4.31, 0.355, 0.1725, 0.055), (5.61, 0.865, 0.1725, 0.055))


def scale200(p):
    p.cloud("buried-block-a", "footing-a", "block", 1, (0, -0.8, 0, 0.25, 0.21, 16), (0, -0.012, 0, 0.25, 0.21, 16))
    p.cloud("buried-block-b", "footing-b", "block", 1, (1.4, -0.8, 0, 0.25, 0.21, 16), (1.4, -0.012, 0, 0.25, 0.21, 16))
    p.cloud("buried-block-dip-front", "footing-dip-front", "block", 1, (2.1, -0.8, 0, 0.15, 0.46, 16), (2.1, -0.012, 0, 0.15, 0.46, 16))
    p.cloud("buried-block-dip-rear", "footing-dip-rear", "block", 1, (3.5, -0.8, 0, 0.15, 0.46, 16), (3.5, -0.012, 0, 0.15, 0.46, 16))
    p.cloud("buried-block-bench-low", "footing-bench-low", "block", 1, (4.421, -0.8, 0, 0.15, 0.21, 16), (4.421, -0.012, 0, 0.15, 0.21, 16))
    p.cloud("buried-block-bench-high", "footing-bench-high", "block", 1, (5.472, -0.8, 0, 0.15, 0.21, 16), (5.472, -0.012, 0, 0.15, 0.21, 16))
    p.cloud("mast-a", "post-a", "steel", 5, (0, -0.6, 0, 0.057, 0.057), (0, 2.495, 0, 0.057, 0.057), (0, 2.52, 0, 0.05, 0.05))
    p.cloud("mast-b", "post-b", "steel", 5, (1.4, -0.6, 0, 0.057, 0.057), (1.4, 2.495, 0, 0.057, 0.057), (1.4, 2.52, 0, 0.05, 0.05))
    p.branch("bar-high", "bar-high", "zinc", 5, (0.052, 2.35, 0, 0.02), (1.349, 2.35, 0, 0.02))
    p.branch("bar-low", "bar-low", "zinc", 5, (0.052, 1, 0, 0.02), (1.349, 1, 0, 0.02))
    p.branch("dip-l", "dip-bar-l", "zinc", 5, (1.95, 1.25, 0.26, 0.023), (3.65, 1.25, 0.26, 0.023))
    p.branch("dip-leg-lfront", "dip-post-front", "steel", 3, (2.1, -0.42, 0.26, 0.027), (2.1, 1.24, 0.26, 0.028))
    p.branch("dip-leg-lrear", "dip-post-rear", "steel", 3, (3.5, -0.42, 0.26, 0.027), (3.5, 1.24, 0.26, 0.028))
    p.branch("dip-r", "dip-bar-r", "zinc", 5, (1.95, 1.25, -0.26, 0.023), (3.65, 1.25, -0.26, 0.023))
    p.branch("dip-leg-rfront", "dip-post-front", "steel", 3, (2.1, -0.42, -0.26, 0.027), (2.1, 1.24, -0.26, 0.028))
    p.branch("dip-leg-rrear", "dip-post-rear", "steel", 3, (3.5, -0.42, -0.26, 0.027), (3.5, 1.24, -0.26, 0.028))
    p.branch("bench-support-low", "bench-frame-low", "steel", 3, (4.421, -0.48, 0, 0.047), (4.421, 0.37, 0, 0.043))
    p.branch("bench-support-high", "bench-frame-high", "steel", 3, (5.472, -0.48, 0, 0.047), (5.472, 0.82, 0, 0.043))
    p.branch("inclined-slat-0", "bench-board", "wood", 5, (4.31, 0.355, -0.15333, 0.07333), (5.61, 0.865, -0.15333, 0.07333))
    p.branch("inclined-slat-1", "bench-board", "wood", 5, (4.31, 0.355, 0, 0.07333), (5.61, 0.865, 0, 0.07333))
    p.branch("inclined-slat-2", "bench-board", "wood", 5, (4.31, 0.355, 0.15333, 0.07333), (5.61, 0.865, 0.15333, 0.07333))


def scale500(p):
    p.cloud("buried-block-a", "footing-a", "block", 1, (0, -0.8, 0, 0.25, 0.21, 16), (0, -0.012, 0, 0.25, 0.21, 16))
    p.cloud("buried-block-b", "footing-b", "block", 1, (1.4, -0.8, 0, 0.25, 0.21, 16), (1.4, -0.012, 0, 0.25, 0.21, 16))
    p.cloud("buried-block-dip-front", "footing-dip-front", "block", 1, (2.1, -0.8, 0, 0.15, 0.46, 16), (2.1, -0.012, 0, 0.15, 0.46, 16))
    p.cloud("buried-block-dip-rear", "footing-dip-rear", "block", 1, (3.5, -0.8, 0, 0.15, 0.46, 16), (3.5, -0.012, 0, 0.15, 0.46, 16))
    p.cloud("buried-block-bench-low", "footing-bench-low", "block", 1, (4.421, -0.8, 0, 0.15, 0.21, 16), (4.421, -0.012, 0, 0.15, 0.21, 16))
    p.cloud("buried-block-bench-high", "footing-bench-high", "block", 1, (5.472, -0.8, 0, 0.15, 0.21, 16), (5.472, -0.012, 0, 0.15, 0.21, 16))
    p.cloud("mast-a", "post-a", "steel", 5, (0, -0.6, 0, 0.057, 0.057), (0, 2.495, 0, 0.057, 0.057), (0, 2.52, 0, 0.05, 0.05))
    p.cloud("mast-b", "post-b", "steel", 5, (1.4, -0.6, 0, 0.057, 0.057), (1.4, 2.495, 0, 0.057, 0.057), (1.4, 2.52, 0, 0.05, 0.05))
    p.branch("bar-high", "bar-high", "zinc", 5, (0.052, 2.35, 0, 0.02), (1.349, 2.35, 0, 0.02))
    p.branch("bar-low", "bar-low", "zinc", 5, (0.052, 1, 0, 0.02), (1.349, 1, 0, 0.02))
    p.branch("dip-l", "dip-bar-l", "zinc", 5, (1.95, 1.25, 0.26, 0.023), (3.65, 1.25, 0.26, 0.023))
    p.branch("dip-leg-lfront", "dip-post-front", "steel", 3, (2.1, -0.42, 0.26, 0.027), (2.1, 1.24, 0.26, 0.028))
    p.branch("dip-leg-lrear", "dip-post-rear", "steel", 3, (3.5, -0.42, 0.26, 0.027), (3.5, 1.24, 0.26, 0.028))
    p.branch("dip-r", "dip-bar-r", "zinc", 5, (1.95, 1.25, -0.26, 0.023), (3.65, 1.25, -0.26, 0.023))
    p.branch("dip-leg-rfront", "dip-post-front", "steel", 3, (2.1, -0.42, -0.26, 0.027), (2.1, 1.24, -0.26, 0.028))
    p.branch("dip-leg-rrear", "dip-post-rear", "steel", 3, (3.5, -0.42, -0.26, 0.027), (3.5, 1.24, -0.26, 0.028))
    p.branch("bench-support-low", "bench-frame-low", "steel", 3, (4.421, -0.48, 0, 0.047), (4.421, 0.37, 0, 0.043))
    p.branch("bench-support-high", "bench-frame-high", "steel", 3, (5.472, -0.48, 0, 0.047), (5.472, 0.82, 0, 0.043))
    p.branch("inclined-slat-0", "bench-board", "wood", 5, (4.31, 0.355, -0.115, 0.11), (5.61, 0.865, -0.115, 0.11))
    p.branch("inclined-slat-1", "bench-board", "wood", 5, (4.31, 0.355, 0.115, 0.11), (5.61, 0.865, 0.115, 0.11))


draw("🪑️objects/used-outdoor-fitness-station", "ground", PALETTE, [["Two tall pull-up posts lead a row of exercise bars","Zwei hohe Klimmzugpfosten beginnen die Reihe der Geräte"],["A low dip frame precedes the inclined board","Ein niedriger Stützbarren steht vor dem Schrägbrett"]], [
    (50, scale50, [2.7,0,2.77,0.41,0.01], ["Light bands mark polished grips","Helle Bänder markieren polierte Griffe"], ["Fine zinc pitting fades into the wash","Feine Zinkporen gehen in der Lasur auf"]),
    (100, scale100, [2.7,0,2.77,0.41,0.01], ["Separate boards line the inclined bench","Einzelne Bretter bilden die Schrägbank"], ["Fine zinc pitting fades into the wash","Feine Zinkporen gehen in der Lasur auf"]),
    (200, scale200, [2.7,0,2.77,0.41,0.01], ["A low dip frame precedes the inclined board","Ein niedriger Stützbarren steht vor dem Schrägbrett"], ["Fine zinc pitting fades into the wash","Feine Zinkporen gehen in der Lasur auf"]),
    (500, scale500, [2.7,0,2.77,0.41,0.01], ["Two tall pull-up posts lead a row of exercise bars","Zwei hohe Klimmzugpfosten beginnen die Reihe der Geräte"], ["Fine zinc pitting fades into the wash","Feine Zinkporen gehen in der Lasur auf"]),
])
