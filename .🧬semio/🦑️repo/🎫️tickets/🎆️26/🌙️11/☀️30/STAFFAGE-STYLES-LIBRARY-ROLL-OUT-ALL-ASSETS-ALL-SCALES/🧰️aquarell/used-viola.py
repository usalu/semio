"""🎨 An amber viola lies inside a tapered cloth case"""
from garden import draw

PALETTE = {
    "shell": ("case-fabric", "shadow-blue", .78),
    "plush": ("velour", "ultramarine", .7),
    "maple": ("maple", "burnt-sienna-pale", .83),
    "top": ("spruce", "yellow-ochre-pale", .81),
    "finger": ("ebony", "sepia", .87),
    "hair": ("horsehair", "paper", .9),
    "stick": ("pernambuco", "burnt-sienna-pale", .86),
}


def scale50(p):
    p.cloud("case-broad-end", "case", "shell", 2, (0.239, 0, 0, 0.239, 0.133, 5), (0.239, 0.091, 0, 0.239, 0.135, 5))
    p.cloud("case-narrow-end", "case", "shell", 2, (0.529, 0, 0, 0.268, 0.095, 3), (0.529, 0.091, 0, 0.271, 0.096, 3))
    p.cloud("lid-broad-end", "lid", "shell", 10, (0.239, 0.092, 0, 0.239, 0.133, 5), (0.239, 0.15, 0, 0.239, 0.135, 5))
    p.cloud("lid-narrow-end", "lid", "shell", 10, (0.529, 0.092, 0, 0.268, 0.095, 3), (0.529, 0.15, 0, 0.271, 0.096, 3))
    p.cloud("rib-lower", "viola", "maple", 4, (0.153, 0.028, 0, 0.108, 0.115), (0.153, 0.073, 0, 0.108, 0.115))
    p.dab("belly-lower", "viola", "top", 5, (0.153, 0.076, 0), (0.108, 0.017, 0.115))
    p.cloud("rib-waist", "viola", "maple", 4, (0.263, 0.028, 0, 0.084, 0.071), (0.263, 0.073, 0, 0.084, 0.071))
    p.dab("belly-waist", "viola", "top", 5, (0.263, 0.076, 0), (0.084, 0.017, 0.071))
    p.cloud("rib-upper", "viola", "maple", 4, (0.36, 0.028, 0, 0.091, 0.092), (0.36, 0.073, 0, 0.091, 0.092))
    p.dab("belly-upper", "viola", "top", 5, (0.36, 0.076, 0), (0.091, 0.017, 0.092))
    p.cloud("fingerboard", "viola", "finger", 6, (0.4975, 0.072, 0, 0.1395, 0.017, 16), (0.4975, 0.088, 0, 0.1395, 0.017, 16))
    p.branch("pegbox", "viola", "maple", 6, (0.601, 0.073, 0, 0.017), (0.663, 0.049, 0, 0.014), (0.693, 0.051, 0, 0.015))
    p.dab("scroll", "viola", "maple", 7, (0.703, 0.051, 0), (0.019, 0.024, 0.016))
    p.dab("chinrest", "viola", "finger", 6, (0.106, 0.084, 0.053), (0.047, 0.012, 0.042))
    p.branch("bow-stick", "bow-stroke", "stick", 8, (0.046, 0.108, -0.052, 0.004), (0.397, 0.127, -0.028, 0.004), (0.764, 0.113, -0.007, 0.003))
    p.branch("horsehair", "bow-stroke", "hair", 8, (0.051, 0.105, -0.051, 0.002), (0.761, 0.109, -0.007, 0.002))
    p.branch("string-0", "viola", "hair", 8, (0.157, 0.092, -0.009, 0.001), (0.288, 0.101, -0.009, 0.001), (0.635, 0.088, -0.009, 0.001))
    p.branch("string-1", "viola", "hair", 8, (0.157, 0.092, -0.003, 0.001), (0.288, 0.101, -0.003, 0.001), (0.635, 0.088, -0.003, 0.001))
    p.branch("string-2", "viola", "hair", 8, (0.157, 0.092, 0.003, 0.001), (0.288, 0.101, 0.003, 0.001), (0.635, 0.088, 0.003, 0.001))
    p.branch("string-3", "viola", "hair", 8, (0.157, 0.092, 0.009, 0.001), (0.288, 0.101, 0.009, 0.001), (0.635, 0.088, 0.009, 0.001))
    p.dab("handle", "case", "finger", 8, (0.37, 0.078, 0.134), (0.073, 0.011, 0.012))


def scale100(p):
    p.cloud("case-broad-end", "case", "shell", 2, (0.239, 0, 0, 0.239, 0.133, 5), (0.239, 0.091, 0, 0.239, 0.135, 5))
    p.cloud("case-narrow-end", "case", "shell", 2, (0.529, 0, 0, 0.268, 0.095, 3), (0.529, 0.091, 0, 0.271, 0.096, 3))
    p.cloud("lid-broad-end", "lid", "shell", 10, (0.239, 0.092, 0, 0.239, 0.133, 5), (0.239, 0.15, 0, 0.239, 0.135, 5))
    p.cloud("lid-narrow-end", "lid", "shell", 10, (0.529, 0.092, 0, 0.268, 0.095, 3), (0.529, 0.15, 0, 0.271, 0.096, 3))
    p.cloud("rib-lower", "viola", "maple", 4, (0.153, 0.028, 0, 0.108, 0.115), (0.153, 0.073, 0, 0.108, 0.115))
    p.dab("belly-lower", "viola", "top", 5, (0.153, 0.076, 0), (0.108, 0.017, 0.115))
    p.cloud("rib-waist", "viola", "maple", 4, (0.263, 0.028, 0, 0.084, 0.071), (0.263, 0.073, 0, 0.084, 0.071))
    p.dab("belly-waist", "viola", "top", 5, (0.263, 0.076, 0), (0.084, 0.017, 0.071))
    p.cloud("rib-upper", "viola", "maple", 4, (0.36, 0.028, 0, 0.091, 0.092), (0.36, 0.073, 0, 0.091, 0.092))
    p.dab("belly-upper", "viola", "top", 5, (0.36, 0.076, 0), (0.091, 0.017, 0.092))
    p.cloud("fingerboard", "viola", "finger", 6, (0.4975, 0.072, 0, 0.1395, 0.017, 16), (0.4975, 0.088, 0, 0.1395, 0.017, 16))
    p.branch("pegbox", "viola", "maple", 6, (0.601, 0.073, 0, 0.017), (0.663, 0.049, 0, 0.014), (0.693, 0.051, 0, 0.015))
    p.dab("scroll", "viola", "maple", 7, (0.703, 0.051, 0), (0.019, 0.024, 0.016))
    p.dab("chinrest", "viola", "finger", 6, (0.106, 0.084, 0.053), (0.047, 0.012, 0.042))
    p.branch("bow-stick", "bow-stroke", "stick", 8, (0.046, 0.108, -0.052, 0.004), (0.397, 0.127, -0.028, 0.004), (0.764, 0.113, -0.007, 0.003))
    p.branch("horsehair", "bow-stroke", "hair", 8, (0.051, 0.105, -0.051, 0.002), (0.761, 0.109, -0.007, 0.002))
    p.branch("string-0", "viola", "hair", 8, (0.157, 0.092, -0.009, 0.001), (0.288, 0.101, -0.009, 0.001), (0.635, 0.088, -0.009, 0.001))
    p.branch("string-1", "viola", "hair", 8, (0.157, 0.092, -0.003, 0.001), (0.288, 0.101, -0.003, 0.001), (0.635, 0.088, -0.003, 0.001))
    p.branch("string-2", "viola", "hair", 8, (0.157, 0.092, 0.003, 0.001), (0.288, 0.101, 0.003, 0.001), (0.635, 0.088, 0.003, 0.001))


def scale200(p):
    p.cloud("case-broad-end", "case", "shell", 2, (0.239, 0, 0, 0.239, 0.133, 5), (0.239, 0.091, 0, 0.239, 0.135, 5))
    p.cloud("case-narrow-end", "case", "shell", 2, (0.529, 0, 0, 0.268, 0.095, 3), (0.529, 0.091, 0, 0.271, 0.096, 3))
    p.cloud("lid-broad-end", "lid", "shell", 10, (0.239, 0.092, 0, 0.239, 0.133, 5), (0.239, 0.15, 0, 0.239, 0.135, 5))
    p.cloud("lid-narrow-end", "lid", "shell", 10, (0.529, 0.092, 0, 0.268, 0.095, 3), (0.529, 0.15, 0, 0.271, 0.096, 3))
    p.cloud("rib-lower", "viola", "maple", 4, (0.153, 0.028, 0, 0.108, 0.115), (0.153, 0.073, 0, 0.108, 0.115))
    p.dab("belly-lower", "viola", "top", 5, (0.153, 0.076, 0), (0.108, 0.017, 0.115))
    p.cloud("rib-waist", "viola", "maple", 4, (0.263, 0.028, 0, 0.084, 0.071), (0.263, 0.073, 0, 0.084, 0.071))
    p.dab("belly-waist", "viola", "top", 5, (0.263, 0.076, 0), (0.084, 0.017, 0.071))
    p.cloud("rib-upper", "viola", "maple", 4, (0.36, 0.028, 0, 0.091, 0.092), (0.36, 0.073, 0, 0.091, 0.092))
    p.dab("belly-upper", "viola", "top", 5, (0.36, 0.076, 0), (0.091, 0.017, 0.092))
    p.cloud("fingerboard", "viola", "finger", 6, (0.4975, 0.072, 0, 0.1395, 0.017, 16), (0.4975, 0.088, 0, 0.1395, 0.017, 16))
    p.branch("pegbox", "viola", "maple", 6, (0.601, 0.073, 0, 0.017), (0.663, 0.049, 0, 0.014), (0.693, 0.051, 0, 0.015))
    p.dab("scroll", "viola", "maple", 7, (0.703, 0.051, 0), (0.019, 0.024, 0.016))
    p.dab("chinrest", "viola", "finger", 6, (0.106, 0.084, 0.053), (0.047, 0.012, 0.042))
    p.branch("bow-stick", "bow-stroke", "stick", 8, (0.046, 0.108, -0.052, 0.004), (0.397, 0.127, -0.028, 0.004), (0.764, 0.113, -0.007, 0.003))
    p.branch("horsehair", "bow-stroke", "hair", 8, (0.051, 0.105, -0.051, 0.002), (0.761, 0.109, -0.007, 0.002))
    p.branch("string-0", "viola", "hair", 8, (0.157, 0.092, -0.009, 0.001), (0.288, 0.101, -0.009, 0.001), (0.635, 0.088, -0.009, 0.001))
    p.branch("string-1", "viola", "hair", 8, (0.157, 0.092, -0.003, 0.001), (0.288, 0.101, -0.003, 0.001), (0.635, 0.088, -0.003, 0.001))


def scale500(p):
    p.cloud("case-broad-end", "case", "shell", 2, (0.239, 0, 0, 0.239, 0.133, 5), (0.239, 0.091, 0, 0.239, 0.135, 5))
    p.cloud("case-narrow-end", "case", "shell", 2, (0.529, 0, 0, 0.268, 0.095, 3), (0.529, 0.091, 0, 0.271, 0.096, 3))
    p.cloud("lid-broad-end", "lid", "shell", 10, (0.239, 0.092, 0, 0.239, 0.133, 5), (0.239, 0.15, 0, 0.239, 0.135, 5))
    p.cloud("lid-narrow-end", "lid", "shell", 10, (0.529, 0.092, 0, 0.268, 0.095, 3), (0.529, 0.15, 0, 0.271, 0.096, 3))
    p.cloud("rib-lower", "viola", "maple", 4, (0.153, 0.028, 0, 0.108, 0.115), (0.153, 0.073, 0, 0.108, 0.115))
    p.dab("belly-lower", "viola", "top", 5, (0.153, 0.076, 0), (0.108, 0.017, 0.115))
    p.cloud("rib-waist", "viola", "maple", 4, (0.263, 0.028, 0, 0.084, 0.071), (0.263, 0.073, 0, 0.084, 0.071))
    p.dab("belly-waist", "viola", "top", 5, (0.263, 0.076, 0), (0.084, 0.017, 0.071))
    p.cloud("rib-upper", "viola", "maple", 4, (0.36, 0.028, 0, 0.091, 0.092), (0.36, 0.073, 0, 0.091, 0.092))
    p.dab("belly-upper", "viola", "top", 5, (0.36, 0.076, 0), (0.091, 0.017, 0.092))
    p.cloud("fingerboard", "viola", "finger", 6, (0.4975, 0.072, 0, 0.1395, 0.017, 16), (0.4975, 0.088, 0, 0.1395, 0.017, 16))
    p.branch("pegbox", "viola", "maple", 6, (0.601, 0.073, 0, 0.017), (0.663, 0.049, 0, 0.014), (0.693, 0.051, 0, 0.015))
    p.dab("scroll", "viola", "maple", 7, (0.703, 0.051, 0), (0.019, 0.024, 0.016))
    p.dab("chinrest", "viola", "finger", 6, (0.106, 0.084, 0.053), (0.047, 0.012, 0.042))
    p.branch("bow-stick", "bow-stroke", "stick", 8, (0.046, 0.108, -0.052, 0.004), (0.397, 0.127, -0.028, 0.004), (0.764, 0.113, -0.007, 0.003))
    p.branch("horsehair", "bow-stroke", "hair", 8, (0.051, 0.105, -0.051, 0.002), (0.761, 0.109, -0.007, 0.002))
    p.branch("string-0", "viola", "hair", 8, (0.157, 0.092, -0.009, 0.001), (0.288, 0.101, -0.009, 0.001), (0.635, 0.088, -0.009, 0.001))


draw("🪑️objects/used-viola", "case", PALETTE, [["An amber viola lies inside a tapered cloth case","Eine bernsteinfarbene Bratsche liegt im spitzen Stoffkasten"],["The bow lies along the narrow fingerboard","Der Bogen liegt längs zum schmalen Griffbrett"]], [
    (50, scale50, [0.4,0,0.38,0.127,0.002], ["The case broadens around the lower bout","Der Kasten weitet sich am Unterbug"], ["Rosin specks fade into the spruce wash","Kolophoniumstaub geht in der Fichtenlasur auf"]),
    (100, scale100, [0.4,0,0.38,0.127,0.002], ["The bow keeps its taut pale hair","Der Bogen behält seinen gespannten hellen Bezug"], ["Rosin specks fade into the spruce wash","Kolophoniumstaub geht in der Fichtenlasur auf"]),
    (200, scale200, [0.4,0,0.38,0.127,0.002], ["The bow lies along the narrow fingerboard","Der Bogen liegt längs zum schmalen Griffbrett"], ["Rosin specks fade into the spruce wash","Kolophoniumstaub geht in der Fichtenlasur auf"]),
    (500, scale500, [0.4,0,0.38,0.127,0.002], ["An amber viola lies inside a tapered cloth case","Eine bernsteinfarbene Bratsche liegt im spitzen Stoffkasten"], ["Rosin specks fade into the spruce wash","Kolophoniumstaub geht in der Fichtenlasur auf"]),
])
