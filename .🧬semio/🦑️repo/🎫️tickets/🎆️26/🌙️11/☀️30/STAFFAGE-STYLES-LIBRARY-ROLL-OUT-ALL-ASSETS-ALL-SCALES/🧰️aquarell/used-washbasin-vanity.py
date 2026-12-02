"""🎨 A white vanity and mirror cabinet travel on a pallet"""
from garden import draw

PALETTE = {
    "wood": ("pallet-spruce", "yellow-ochre-pale", .77),
    "white": ("melamine-chipboard", "paper", .88),
    "basin": ("vitreous-china", "paper", .95),
    "shadow": ("vitreous-china", "shadow-blue", .65),
    "door": ("mdf-gloss", "paper", .91),
    "chrome": ("chrome-brass", "neutral-tint", .78),
    "mirror": ("mirror-glass", "ultramarine-pale", .7),
}


def scale50(p):
    p.cloud("pallet-block-rear", "pallet", "wood", 1, (-0.5, 0, 0, 0.072, 0.395, 16), (-0.5, 0.107, 0, 0.072, 0.395, 16))
    p.cloud("pallet-block-mid", "pallet", "wood", 1, (0, 0, 0, 0.072, 0.395, 16), (0, 0.107, 0, 0.072, 0.395, 16))
    p.cloud("pallet-block-front", "pallet", "wood", 1, (0.5, 0, 0, 0.072, 0.395, 16), (0.5, 0.107, 0, 0.072, 0.395, 16))
    p.cloud("slat-0", "pallet", "wood", 2, (-0.51429, 0.106, 0, 0.08286, 0.4, 16), (-0.51429, 0.144, 0, 0.08286, 0.4, 16))
    p.cloud("slat-1", "pallet", "wood", 2, (-0.34286, 0.106, 0, 0.08286, 0.4, 16), (-0.34286, 0.144, 0, 0.08286, 0.4, 16))
    p.cloud("slat-2", "pallet", "wood", 2, (-0.17143, 0.106, 0, 0.08286, 0.4, 16), (-0.17143, 0.144, 0, 0.08286, 0.4, 16))
    p.cloud("slat-3", "pallet", "wood", 2, (0, 0.106, 0, 0.08286, 0.4, 16), (0, 0.144, 0, 0.08286, 0.4, 16))
    p.cloud("slat-4", "pallet", "wood", 2, (0.17143, 0.106, 0, 0.08286, 0.4, 16), (0.17143, 0.144, 0, 0.08286, 0.4, 16))
    p.cloud("slat-5", "pallet", "wood", 2, (0.34286, 0.106, 0, 0.08286, 0.4, 16), (0.34286, 0.144, 0, 0.08286, 0.4, 16))
    p.cloud("slat-6", "pallet", "wood", 2, (0.51429, 0.106, 0, 0.08286, 0.4, 16), (0.51429, 0.144, 0, 0.08286, 0.4, 16))
    p.cloud("cabinet-carcass", "vanity", "white", 3, (0.0595, 0.144, 0, 0.2195, 0.29, 16), (0.0595, 0.644, 0, 0.2195, 0.29, 16))
    p.cloud("drawer-front", "drawer", "door", 4, (0.2885, 0.181, 0, 0.0095, 0.284, 16), (0.2885, 0.585, 0, 0.0095, 0.284, 16))
    p.cloud("drawer-handle", "drawer", "chrome", 6, (0.305, 0.528, 0, 0.007, 0.092, 16), (0.305, 0.542, 0, 0.007, 0.092, 16))
    p.cloud("porcelain-deck", "basin", "basin", 5, (0.08, 0.644, 0, 0.226, 0.291, 11), (0.08, 0.699, 0, 0.24, 0.3, 12), (0.08, 0.715, 0, 0.24, 0.3, 12))
    p.dab("basin-interior", "basin", "shadow", 6, (0.112, 0.714, 0), (0.161, 0.002, 0.221))
    p.dab("waste-grate", "basin", "chrome", 7, (0.065, 0.718, 0), (0.017, 0.002, 0.017))
    p.branch("mixer", "basin", "chrome", 7, (-0.094, 0.715, 0, 0.019), (-0.094, 0.76, 0, 0.016), (-0.078, 0.779, 0, 0.012), (-0.054, 0.781, 0, 0.012), (0.031, 0.768, 0, 0.013))
    p.branch("mixer-lever", "lever", "chrome", 8, (-0.105, 0.802, 0, 0.008), (-0.045, 0.814, 0, 0.007))
    p.cloud("mirror-carcass", "mirror", "white", 3, (-0.352, 0.144, 0, 0.062, 0.296, 16), (-0.352, 0.894, 0, 0.062, 0.296, 16))
    p.cloud("glass-r", "mirror", "mirror", 4, (-0.285, 0.171, -0.15, 0.003, 0.148, 16), (-0.285, 0.859, -0.15, 0.003, 0.148, 16))
    p.cloud("glass-l", "mirror", "mirror", 4, (-0.285, 0.171, 0.15, 0.003, 0.148, 16), (-0.285, 0.859, 0.15, 0.003, 0.148, 16))
    p.cloud("mirror-light", "mirror", "basin", 6, (-0.346, 0.87, 0, 0.071, 0.3, 16), (-0.346, 0.904, 0, 0.071, 0.3, 16))


def scale100(p):
    p.cloud("pallet-block-rear", "pallet", "wood", 1, (-0.5, 0, 0, 0.072, 0.395, 16), (-0.5, 0.107, 0, 0.072, 0.395, 16))
    p.cloud("pallet-block-mid", "pallet", "wood", 1, (0, 0, 0, 0.072, 0.395, 16), (0, 0.107, 0, 0.072, 0.395, 16))
    p.cloud("pallet-block-front", "pallet", "wood", 1, (0.5, 0, 0, 0.072, 0.395, 16), (0.5, 0.107, 0, 0.072, 0.395, 16))
    p.cloud("slat-0", "pallet", "wood", 2, (-0.48, 0.106, 0, 0.116, 0.4, 16), (-0.48, 0.144, 0, 0.116, 0.4, 16))
    p.cloud("slat-1", "pallet", "wood", 2, (-0.24, 0.106, 0, 0.116, 0.4, 16), (-0.24, 0.144, 0, 0.116, 0.4, 16))
    p.cloud("slat-2", "pallet", "wood", 2, (0, 0.106, 0, 0.116, 0.4, 16), (0, 0.144, 0, 0.116, 0.4, 16))
    p.cloud("slat-3", "pallet", "wood", 2, (0.24, 0.106, 0, 0.116, 0.4, 16), (0.24, 0.144, 0, 0.116, 0.4, 16))
    p.cloud("slat-4", "pallet", "wood", 2, (0.48, 0.106, 0, 0.116, 0.4, 16), (0.48, 0.144, 0, 0.116, 0.4, 16))
    p.cloud("cabinet-carcass", "vanity", "white", 3, (0.0595, 0.144, 0, 0.2195, 0.29, 16), (0.0595, 0.644, 0, 0.2195, 0.29, 16))
    p.cloud("drawer-front", "drawer", "door", 4, (0.2885, 0.181, 0, 0.0095, 0.284, 16), (0.2885, 0.585, 0, 0.0095, 0.284, 16))
    p.cloud("drawer-handle", "drawer", "chrome", 6, (0.305, 0.528, 0, 0.007, 0.092, 16), (0.305, 0.542, 0, 0.007, 0.092, 16))
    p.cloud("porcelain-deck", "basin", "basin", 5, (0.08, 0.644, 0, 0.226, 0.291, 11), (0.08, 0.699, 0, 0.24, 0.3, 12), (0.08, 0.715, 0, 0.24, 0.3, 12))
    p.dab("basin-interior", "basin", "shadow", 6, (0.112, 0.714, 0), (0.161, 0.002, 0.221))
    p.dab("waste-grate", "basin", "chrome", 7, (0.065, 0.718, 0), (0.017, 0.002, 0.017))
    p.branch("mixer", "basin", "chrome", 7, (-0.094, 0.715, 0, 0.019), (-0.094, 0.76, 0, 0.016), (-0.078, 0.779, 0, 0.012), (-0.054, 0.781, 0, 0.012), (0.031, 0.768, 0, 0.013))
    p.branch("mixer-lever", "lever", "chrome", 8, (-0.105, 0.802, 0, 0.008), (-0.045, 0.814, 0, 0.007))
    p.cloud("mirror-carcass", "mirror", "white", 3, (-0.352, 0.144, 0, 0.062, 0.296, 16), (-0.352, 0.894, 0, 0.062, 0.296, 16))
    p.cloud("glass-r", "mirror", "mirror", 4, (-0.285, 0.171, -0.15, 0.003, 0.148, 16), (-0.285, 0.859, -0.15, 0.003, 0.148, 16))
    p.cloud("glass-l", "mirror", "mirror", 4, (-0.285, 0.171, 0.15, 0.003, 0.148, 16), (-0.285, 0.859, 0.15, 0.003, 0.148, 16))
    p.cloud("mirror-light", "mirror", "basin", 6, (-0.346, 0.87, 0, 0.071, 0.3, 16), (-0.346, 0.904, 0, 0.071, 0.3, 16))


def scale200(p):
    p.cloud("pallet-block-rear", "pallet", "wood", 1, (-0.5, 0, 0, 0.072, 0.395, 16), (-0.5, 0.107, 0, 0.072, 0.395, 16))
    p.cloud("pallet-block-mid", "pallet", "wood", 1, (0, 0, 0, 0.072, 0.395, 16), (0, 0.107, 0, 0.072, 0.395, 16))
    p.cloud("pallet-block-front", "pallet", "wood", 1, (0.5, 0, 0, 0.072, 0.395, 16), (0.5, 0.107, 0, 0.072, 0.395, 16))
    p.cloud("slat-0", "pallet", "wood", 2, (-0.45, 0.106, 0, 0.145, 0.4, 16), (-0.45, 0.144, 0, 0.145, 0.4, 16))
    p.cloud("slat-1", "pallet", "wood", 2, (-0.15, 0.106, 0, 0.145, 0.4, 16), (-0.15, 0.144, 0, 0.145, 0.4, 16))
    p.cloud("slat-2", "pallet", "wood", 2, (0.15, 0.106, 0, 0.145, 0.4, 16), (0.15, 0.144, 0, 0.145, 0.4, 16))
    p.cloud("slat-3", "pallet", "wood", 2, (0.45, 0.106, 0, 0.145, 0.4, 16), (0.45, 0.144, 0, 0.145, 0.4, 16))
    p.cloud("cabinet-carcass", "vanity", "white", 3, (0.0595, 0.144, 0, 0.2195, 0.29, 16), (0.0595, 0.644, 0, 0.2195, 0.29, 16))
    p.cloud("drawer-front", "drawer", "door", 4, (0.2885, 0.181, 0, 0.0095, 0.284, 16), (0.2885, 0.585, 0, 0.0095, 0.284, 16))
    p.cloud("drawer-handle", "drawer", "chrome", 6, (0.305, 0.528, 0, 0.007, 0.092, 16), (0.305, 0.542, 0, 0.007, 0.092, 16))
    p.cloud("porcelain-deck", "basin", "basin", 5, (0.08, 0.644, 0, 0.226, 0.291, 11), (0.08, 0.699, 0, 0.24, 0.3, 12), (0.08, 0.715, 0, 0.24, 0.3, 12))
    p.dab("basin-interior", "basin", "shadow", 6, (0.112, 0.714, 0), (0.161, 0.002, 0.221))
    p.dab("waste-grate", "basin", "chrome", 7, (0.065, 0.718, 0), (0.017, 0.002, 0.017))
    p.branch("mixer", "basin", "chrome", 7, (-0.094, 0.715, 0, 0.019), (-0.094, 0.76, 0, 0.016), (-0.078, 0.779, 0, 0.012), (-0.054, 0.781, 0, 0.012), (0.031, 0.768, 0, 0.013))
    p.branch("mixer-lever", "lever", "chrome", 8, (-0.105, 0.802, 0, 0.008), (-0.045, 0.814, 0, 0.007))
    p.cloud("mirror-carcass", "mirror", "white", 3, (-0.352, 0.144, 0, 0.062, 0.296, 16), (-0.352, 0.894, 0, 0.062, 0.296, 16))
    p.cloud("glass-r", "mirror", "mirror", 4, (-0.285, 0.171, -0.15, 0.003, 0.148, 16), (-0.285, 0.859, -0.15, 0.003, 0.148, 16))
    p.cloud("glass-l", "mirror", "mirror", 4, (-0.285, 0.171, 0.15, 0.003, 0.148, 16), (-0.285, 0.859, 0.15, 0.003, 0.148, 16))
    p.cloud("mirror-light", "mirror", "basin", 6, (-0.346, 0.87, 0, 0.071, 0.3, 16), (-0.346, 0.904, 0, 0.071, 0.3, 16))


def scale500(p):
    p.cloud("pallet-block-rear", "pallet", "wood", 1, (-0.5, 0, 0, 0.072, 0.395, 16), (-0.5, 0.107, 0, 0.072, 0.395, 16))
    p.cloud("pallet-block-mid", "pallet", "wood", 1, (0, 0, 0, 0.072, 0.395, 16), (0, 0.107, 0, 0.072, 0.395, 16))
    p.cloud("pallet-block-front", "pallet", "wood", 1, (0.5, 0, 0, 0.072, 0.395, 16), (0.5, 0.107, 0, 0.072, 0.395, 16))
    p.cloud("slat-0", "pallet", "wood", 2, (-0.4, 0.106, 0, 0.19333, 0.4, 16), (-0.4, 0.144, 0, 0.19333, 0.4, 16))
    p.cloud("slat-1", "pallet", "wood", 2, (0, 0.106, 0, 0.19333, 0.4, 16), (0, 0.144, 0, 0.19333, 0.4, 16))
    p.cloud("slat-2", "pallet", "wood", 2, (0.4, 0.106, 0, 0.19333, 0.4, 16), (0.4, 0.144, 0, 0.19333, 0.4, 16))
    p.cloud("cabinet-carcass", "vanity", "white", 3, (0.0595, 0.144, 0, 0.2195, 0.29, 16), (0.0595, 0.644, 0, 0.2195, 0.29, 16))
    p.cloud("drawer-front", "drawer", "door", 4, (0.2885, 0.181, 0, 0.0095, 0.284, 16), (0.2885, 0.585, 0, 0.0095, 0.284, 16))
    p.cloud("drawer-handle", "drawer", "chrome", 6, (0.305, 0.528, 0, 0.007, 0.092, 16), (0.305, 0.542, 0, 0.007, 0.092, 16))
    p.cloud("porcelain-deck", "basin", "basin", 5, (0.08, 0.644, 0, 0.226, 0.291, 11), (0.08, 0.699, 0, 0.24, 0.3, 12), (0.08, 0.715, 0, 0.24, 0.3, 12))
    p.dab("basin-interior", "basin", "shadow", 6, (0.112, 0.714, 0), (0.161, 0.002, 0.221))
    p.dab("waste-grate", "basin", "chrome", 7, (0.065, 0.718, 0), (0.017, 0.002, 0.017))
    p.branch("mixer", "basin", "chrome", 7, (-0.094, 0.715, 0, 0.019), (-0.094, 0.76, 0, 0.016), (-0.078, 0.779, 0, 0.012), (-0.054, 0.781, 0, 0.012), (0.031, 0.768, 0, 0.013))
    p.branch("mixer-lever", "lever", "chrome", 8, (-0.105, 0.802, 0, 0.008), (-0.045, 0.814, 0, 0.007))
    p.cloud("mirror-carcass", "mirror", "white", 3, (-0.352, 0.144, 0, 0.062, 0.296, 16), (-0.352, 0.894, 0, 0.062, 0.296, 16))
    p.cloud("glass-r", "mirror", "mirror", 4, (-0.285, 0.171, -0.15, 0.003, 0.148, 16), (-0.285, 0.859, -0.15, 0.003, 0.148, 16))
    p.cloud("glass-l", "mirror", "mirror", 4, (-0.285, 0.171, 0.15, 0.003, 0.148, 16), (-0.285, 0.859, 0.15, 0.003, 0.148, 16))
    p.cloud("mirror-light", "mirror", "basin", 6, (-0.346, 0.87, 0, 0.071, 0.3, 16), (-0.346, 0.904, 0, 0.071, 0.3, 16))


draw("🪑️objects/used-washbasin-vanity", "ground", PALETTE, [["A white vanity and mirror cabinet travel on a pallet","Waschtisch und Spiegelschrank reisen auf einer Palette"],["A chrome mixer projects over the basin","Ein verchromter Mischer ragt über das Becken"]], [
    (50, scale50, [0,0,0.55,0.37,0.004], ["A central seam divides the mirror","Eine Mittelfuge teilt den Spiegel"], ["Small lime spots disappear in the porcelain","Kleine Kalkflecken verschwinden im Porzellan"]),
    (100, scale100, [0,0,0.55,0.37,0.004], ["The drawer sits below the basin lip","Die Schublade liegt unter dem Beckenrand"], ["Small lime spots disappear in the porcelain","Kleine Kalkflecken verschwinden im Porzellan"]),
    (200, scale200, [0,0,0.55,0.37,0.004], ["A chrome mixer projects over the basin","Ein verchromter Mischer ragt über das Becken"], ["Small lime spots disappear in the porcelain","Kleine Kalkflecken verschwinden im Porzellan"]),
    (500, scale500, [0,0,0.55,0.37,0.004], ["A white vanity and mirror cabinet travel on a pallet","Waschtisch und Spiegelschrank reisen auf einer Palette"], ["Small lime spots disappear in the porcelain","Kleine Kalkflecken verschwinden im Porzellan"]),
])
