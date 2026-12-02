"""🎨 A honey-coloured dreadnought rests in a dark rectangular case"""
from garden import draw

PALETTE = {
    "case": ("tolex-ply", "sepia", .83),
    "lining": ("plush", "ultramarine", .72),
    "spruce": ("spruce-lacquer", "yellow-ochre-pale", .84),
    "wood": ("mahogany", "burnt-sienna-pale", .84),
    "dark": ("rosewood", "sepia", .86),
    "string": ("string-metal", "paper", .82),
    "metal": ("nickel-steel", "shadow-blue", .78),
    "sticker": ("paper-label", "paper", .89),
}


def scale50(p):
    p.cloud("case-pan", "case", "case", 1, (0, 0, 0, 0.221, 0.551, 16), (0, 0.019, 0, 0.221, 0.551, 16))
    p.cloud("plush-bed", "case", "lining", 2, (0, 0.019, 0, 0.214, 0.541, 16), (0, 0.027, 0, 0.214, 0.541, 16))
    p.cloud("tolex-side-rear", "case", "case", 3, (-0.218, 0.016, 0, 0.008, 0.553, 16), (-0.218, 0.119, 0, 0.008, 0.553, 16))
    p.cloud("tolex-side-front", "case", "case", 3, (0.218, 0.016, 0, 0.008, 0.553, 16), (0.218, 0.119, 0, 0.008, 0.553, 16))
    p.cloud("tolex-end-base", "case", "case", 3, (0, 0.016, -0.546, 0.218, 0.008, 16), (0, 0.119, -0.546, 0.218, 0.008, 16))
    p.cloud("tolex-end-head", "case", "case", 3, (0, 0.016, 0.546, 0.218, 0.008, 16), (0, 0.119, 0.546, 0.218, 0.008, 16))
    p.cloud("tolex-lid", "lid", "case", 12, (0, 0.12, 0, 0.226, 0.553, 16), (0, 0.183, 0, 0.226, 0.553, 16))
    p.branch("carry-handle", "handle", "dark", 10, (0.225, 0.101, -0.087, 0.009), (0.248, 0.064, -0.068, 0.011), (0.248, 0.064, 0.03, 0.011), (0.225, 0.101, 0.048, 0.009))
    p.cloud("clasp-0", "latch-1", "metal", 11, (0.228, 0.083, -0.42, 0.005, 0.014, 16), (0.228, 0.136, -0.42, 0.005, 0.014, 16))
    p.cloud("clasp-1", "latch-2", "metal", 11, (0.228, 0.083, -0.18, 0.005, 0.014, 16), (0.228, 0.136, -0.18, 0.005, 0.014, 16))
    p.cloud("clasp-2", "latch-3", "metal", 11, (0.228, 0.083, 0.18, 0.005, 0.014, 16), (0.228, 0.136, 0.18, 0.005, 0.014, 16))
    p.cloud("clasp-3", "latch-4", "metal", 11, (0.228, 0.083, 0.42, 0.005, 0.014, 16), (0.228, 0.136, 0.42, 0.005, 0.014, 16))
    p.cloud("mahogany-lower", "guitar", "wood", 4, (0, 0.037, -0.356, 0.18818, 0.16533), (0, 0.135, -0.356, 0.194, 0.167))
    p.cloud("spruce-lower", "guitar", "spruce", 5, (0, 0.134, -0.356, 0.194, 0.167), (0, 0.144, -0.356, 0.19206, 0.16533))
    p.cloud("mahogany-waist", "guitar", "wood", 4, (0, 0.037, -0.226, 0.13483, 0.11979), (0, 0.135, -0.226, 0.139, 0.121))
    p.cloud("spruce-waist", "guitar", "spruce", 5, (0, 0.134, -0.226, 0.139, 0.121), (0, 0.144, -0.226, 0.13761, 0.11979))
    p.cloud("mahogany-upper", "guitar", "wood", 4, (0, 0.037, -0.127, 0.14938, 0.11286), (0, 0.135, -0.127, 0.154, 0.114))
    p.cloud("spruce-upper", "guitar", "spruce", 5, (0, 0.134, -0.127, 0.154, 0.114), (0, 0.144, -0.127, 0.15246, 0.11286))
    p.dab("sound-hole", "guitar", "dark", 6, (0, 0.145, -0.154), (0.048, 0.002, 0.048))
    p.cloud("neck", "neck", "dark", 7, (0, 0.103, 0.1385, 0.026, 0.2095, 16), (0, 0.15, 0.1385, 0.026, 0.2095, 16))
    p.cloud("peghead", "head", "wood", 7, (0, 0.086, 0.429, 0.045, 0.085, 16), (0, 0.128, 0.429, 0.045, 0.085, 16))
    p.cloud("bridge", "guitar", "dark", 7, (0, 0.144, -0.313, 0.073, 0.011, 16), (0, 0.151, -0.313, 0.073, 0.011, 16))
    p.branch("string-0", "guitar", "string", 8, (-0.019, 0.153, -0.314, 0.001), (-0.01425, 0.154, 0.347, 0.001))
    p.branch("string-1", "guitar", "string", 8, (-0.0114, 0.153, -0.314, 0.001), (-0.00855, 0.154, 0.347, 0.001))
    p.branch("string-2", "guitar", "string", 8, (-0.0038, 0.153, -0.314, 0.001), (-0.00285, 0.154, 0.347, 0.001))
    p.branch("string-3", "guitar", "string", 8, (0.0038, 0.153, -0.314, 0.001), (0.00285, 0.154, 0.347, 0.001))
    p.branch("string-4", "guitar", "string", 8, (0.0114, 0.153, -0.314, 0.001), (0.00855, 0.154, 0.347, 0.001))
    p.branch("string-5", "guitar", "string", 8, (0.019, 0.153, -0.314, 0.001), (0.01425, 0.154, 0.347, 0.001))
    p.cloud("torn-label", "lid", "sticker", 13, (0.085, 0.183, -0.18, 0.035, 0.05, 16), (0.085, 0.1834, -0.18, 0.035, 0.05, 16))


def scale100(p):
    p.cloud("case-pan", "case", "case", 1, (0, 0, 0, 0.221, 0.551, 16), (0, 0.019, 0, 0.221, 0.551, 16))
    p.cloud("plush-bed", "case", "lining", 2, (0, 0.019, 0, 0.214, 0.541, 16), (0, 0.027, 0, 0.214, 0.541, 16))
    p.cloud("tolex-side-rear", "case", "case", 3, (-0.218, 0.016, 0, 0.008, 0.553, 16), (-0.218, 0.119, 0, 0.008, 0.553, 16))
    p.cloud("tolex-side-front", "case", "case", 3, (0.218, 0.016, 0, 0.008, 0.553, 16), (0.218, 0.119, 0, 0.008, 0.553, 16))
    p.cloud("tolex-end-base", "case", "case", 3, (0, 0.016, -0.546, 0.218, 0.008, 16), (0, 0.119, -0.546, 0.218, 0.008, 16))
    p.cloud("tolex-end-head", "case", "case", 3, (0, 0.016, 0.546, 0.218, 0.008, 16), (0, 0.119, 0.546, 0.218, 0.008, 16))
    p.cloud("tolex-lid", "lid", "case", 12, (0, 0.12, 0, 0.226, 0.553, 16), (0, 0.183, 0, 0.226, 0.553, 16))
    p.branch("carry-handle", "handle", "dark", 10, (0.225, 0.101, -0.087, 0.009), (0.248, 0.064, -0.068, 0.011), (0.248, 0.064, 0.03, 0.011), (0.225, 0.101, 0.048, 0.009))
    p.cloud("clasp-0", "latch-1", "metal", 11, (0.228, 0.083, -0.42, 0.005, 0.014, 16), (0.228, 0.136, -0.42, 0.005, 0.014, 16))
    p.cloud("clasp-1", "latch-2", "metal", 11, (0.228, 0.083, -0.18, 0.005, 0.014, 16), (0.228, 0.136, -0.18, 0.005, 0.014, 16))
    p.cloud("clasp-2", "latch-3", "metal", 11, (0.228, 0.083, 0.18, 0.005, 0.014, 16), (0.228, 0.136, 0.18, 0.005, 0.014, 16))
    p.cloud("clasp-3", "latch-4", "metal", 11, (0.228, 0.083, 0.42, 0.005, 0.014, 16), (0.228, 0.136, 0.42, 0.005, 0.014, 16))
    p.cloud("mahogany-lower", "guitar", "wood", 4, (0, 0.037, -0.356, 0.18818, 0.16533), (0, 0.135, -0.356, 0.194, 0.167))
    p.cloud("spruce-lower", "guitar", "spruce", 5, (0, 0.134, -0.356, 0.194, 0.167), (0, 0.144, -0.356, 0.19206, 0.16533))
    p.cloud("mahogany-waist", "guitar", "wood", 4, (0, 0.037, -0.226, 0.13483, 0.11979), (0, 0.135, -0.226, 0.139, 0.121))
    p.cloud("spruce-waist", "guitar", "spruce", 5, (0, 0.134, -0.226, 0.139, 0.121), (0, 0.144, -0.226, 0.13761, 0.11979))
    p.cloud("mahogany-upper", "guitar", "wood", 4, (0, 0.037, -0.127, 0.14938, 0.11286), (0, 0.135, -0.127, 0.154, 0.114))
    p.cloud("spruce-upper", "guitar", "spruce", 5, (0, 0.134, -0.127, 0.154, 0.114), (0, 0.144, -0.127, 0.15246, 0.11286))
    p.dab("sound-hole", "guitar", "dark", 6, (0, 0.145, -0.154), (0.048, 0.002, 0.048))
    p.cloud("neck", "neck", "dark", 7, (0, 0.103, 0.1385, 0.026, 0.2095, 16), (0, 0.15, 0.1385, 0.026, 0.2095, 16))
    p.cloud("peghead", "head", "wood", 7, (0, 0.086, 0.429, 0.045, 0.085, 16), (0, 0.128, 0.429, 0.045, 0.085, 16))
    p.cloud("bridge", "guitar", "dark", 7, (0, 0.144, -0.313, 0.073, 0.011, 16), (0, 0.151, -0.313, 0.073, 0.011, 16))
    p.branch("string-0", "guitar", "string", 8, (-0.019, 0.153, -0.314, 0.001), (-0.01425, 0.154, 0.347, 0.001))
    p.branch("string-1", "guitar", "string", 8, (-0.00633, 0.153, -0.314, 0.001), (-0.00475, 0.154, 0.347, 0.001))
    p.branch("string-2", "guitar", "string", 8, (0.00633, 0.153, -0.314, 0.001), (0.00475, 0.154, 0.347, 0.001))
    p.branch("string-3", "guitar", "string", 8, (0.019, 0.153, -0.314, 0.001), (0.01425, 0.154, 0.347, 0.001))


def scale200(p):
    p.cloud("case-pan", "case", "case", 1, (0, 0, 0, 0.221, 0.551, 16), (0, 0.019, 0, 0.221, 0.551, 16))
    p.cloud("plush-bed", "case", "lining", 2, (0, 0.019, 0, 0.214, 0.541, 16), (0, 0.027, 0, 0.214, 0.541, 16))
    p.cloud("tolex-side-rear", "case", "case", 3, (-0.218, 0.016, 0, 0.008, 0.553, 16), (-0.218, 0.119, 0, 0.008, 0.553, 16))
    p.cloud("tolex-side-front", "case", "case", 3, (0.218, 0.016, 0, 0.008, 0.553, 16), (0.218, 0.119, 0, 0.008, 0.553, 16))
    p.cloud("tolex-end-base", "case", "case", 3, (0, 0.016, -0.546, 0.218, 0.008, 16), (0, 0.119, -0.546, 0.218, 0.008, 16))
    p.cloud("tolex-end-head", "case", "case", 3, (0, 0.016, 0.546, 0.218, 0.008, 16), (0, 0.119, 0.546, 0.218, 0.008, 16))
    p.cloud("tolex-lid", "lid", "case", 12, (0, 0.12, 0, 0.226, 0.553, 16), (0, 0.183, 0, 0.226, 0.553, 16))
    p.branch("carry-handle", "handle", "dark", 10, (0.225, 0.101, -0.087, 0.009), (0.248, 0.064, -0.068, 0.011), (0.248, 0.064, 0.03, 0.011), (0.225, 0.101, 0.048, 0.009))
    p.cloud("clasp-0", "latch-1", "metal", 11, (0.228, 0.083, -0.42, 0.005, 0.014, 16), (0.228, 0.136, -0.42, 0.005, 0.014, 16))
    p.cloud("clasp-1", "latch-2", "metal", 11, (0.228, 0.083, -0.18, 0.005, 0.014, 16), (0.228, 0.136, -0.18, 0.005, 0.014, 16))
    p.cloud("clasp-2", "latch-3", "metal", 11, (0.228, 0.083, 0.18, 0.005, 0.014, 16), (0.228, 0.136, 0.18, 0.005, 0.014, 16))
    p.cloud("clasp-3", "latch-4", "metal", 11, (0.228, 0.083, 0.42, 0.005, 0.014, 16), (0.228, 0.136, 0.42, 0.005, 0.014, 16))
    p.cloud("mahogany-lower", "guitar", "wood", 4, (0, 0.037, -0.356, 0.18818, 0.16533), (0, 0.135, -0.356, 0.194, 0.167))
    p.cloud("spruce-lower", "guitar", "spruce", 5, (0, 0.134, -0.356, 0.194, 0.167), (0, 0.144, -0.356, 0.19206, 0.16533))
    p.cloud("mahogany-waist", "guitar", "wood", 4, (0, 0.037, -0.226, 0.13483, 0.11979), (0, 0.135, -0.226, 0.139, 0.121))
    p.cloud("spruce-waist", "guitar", "spruce", 5, (0, 0.134, -0.226, 0.139, 0.121), (0, 0.144, -0.226, 0.13761, 0.11979))
    p.cloud("mahogany-upper", "guitar", "wood", 4, (0, 0.037, -0.127, 0.14938, 0.11286), (0, 0.135, -0.127, 0.154, 0.114))
    p.cloud("spruce-upper", "guitar", "spruce", 5, (0, 0.134, -0.127, 0.154, 0.114), (0, 0.144, -0.127, 0.15246, 0.11286))
    p.dab("sound-hole", "guitar", "dark", 6, (0, 0.145, -0.154), (0.048, 0.002, 0.048))
    p.cloud("neck", "neck", "dark", 7, (0, 0.103, 0.1385, 0.026, 0.2095, 16), (0, 0.15, 0.1385, 0.026, 0.2095, 16))
    p.cloud("peghead", "head", "wood", 7, (0, 0.086, 0.429, 0.045, 0.085, 16), (0, 0.128, 0.429, 0.045, 0.085, 16))
    p.cloud("bridge", "guitar", "dark", 7, (0, 0.144, -0.313, 0.073, 0.011, 16), (0, 0.151, -0.313, 0.073, 0.011, 16))
    p.branch("string-0", "guitar", "string", 8, (-0.019, 0.153, -0.314, 0.001), (-0.01425, 0.154, 0.347, 0.001))
    p.branch("string-1", "guitar", "string", 8, (0, 0.153, -0.314, 0.001), (0, 0.154, 0.347, 0.001))
    p.branch("string-2", "guitar", "string", 8, (0.019, 0.153, -0.314, 0.001), (0.01425, 0.154, 0.347, 0.001))


def scale500(p):
    p.cloud("case-pan", "case", "case", 1, (0, 0, 0, 0.221, 0.551, 16), (0, 0.019, 0, 0.221, 0.551, 16))
    p.cloud("plush-bed", "case", "lining", 2, (0, 0.019, 0, 0.214, 0.541, 16), (0, 0.027, 0, 0.214, 0.541, 16))
    p.cloud("tolex-side-rear", "case", "case", 3, (-0.218, 0.016, 0, 0.008, 0.553, 16), (-0.218, 0.119, 0, 0.008, 0.553, 16))
    p.cloud("tolex-side-front", "case", "case", 3, (0.218, 0.016, 0, 0.008, 0.553, 16), (0.218, 0.119, 0, 0.008, 0.553, 16))
    p.cloud("tolex-end-base", "case", "case", 3, (0, 0.016, -0.546, 0.218, 0.008, 16), (0, 0.119, -0.546, 0.218, 0.008, 16))
    p.cloud("tolex-end-head", "case", "case", 3, (0, 0.016, 0.546, 0.218, 0.008, 16), (0, 0.119, 0.546, 0.218, 0.008, 16))
    p.cloud("tolex-lid", "lid", "case", 12, (0, 0.12, 0, 0.226, 0.553, 16), (0, 0.183, 0, 0.226, 0.553, 16))
    p.branch("carry-handle", "handle", "dark", 10, (0.225, 0.101, -0.087, 0.009), (0.248, 0.064, -0.068, 0.011), (0.248, 0.064, 0.03, 0.011), (0.225, 0.101, 0.048, 0.009))
    p.cloud("clasp-0", "latch-1", "metal", 11, (0.228, 0.083, -0.42, 0.005, 0.014, 16), (0.228, 0.136, -0.42, 0.005, 0.014, 16))
    p.cloud("clasp-1", "latch-2", "metal", 11, (0.228, 0.083, -0.18, 0.005, 0.014, 16), (0.228, 0.136, -0.18, 0.005, 0.014, 16))
    p.cloud("clasp-2", "latch-3", "metal", 11, (0.228, 0.083, 0.18, 0.005, 0.014, 16), (0.228, 0.136, 0.18, 0.005, 0.014, 16))
    p.cloud("clasp-3", "latch-4", "metal", 11, (0.228, 0.083, 0.42, 0.005, 0.014, 16), (0.228, 0.136, 0.42, 0.005, 0.014, 16))
    p.cloud("mahogany-lower", "guitar", "wood", 4, (0, 0.037, -0.356, 0.18818, 0.16533), (0, 0.135, -0.356, 0.194, 0.167))
    p.cloud("spruce-lower", "guitar", "spruce", 5, (0, 0.134, -0.356, 0.194, 0.167), (0, 0.144, -0.356, 0.19206, 0.16533))
    p.cloud("mahogany-waist", "guitar", "wood", 4, (0, 0.037, -0.226, 0.13483, 0.11979), (0, 0.135, -0.226, 0.139, 0.121))
    p.cloud("spruce-waist", "guitar", "spruce", 5, (0, 0.134, -0.226, 0.139, 0.121), (0, 0.144, -0.226, 0.13761, 0.11979))
    p.cloud("mahogany-upper", "guitar", "wood", 4, (0, 0.037, -0.127, 0.14938, 0.11286), (0, 0.135, -0.127, 0.154, 0.114))
    p.cloud("spruce-upper", "guitar", "spruce", 5, (0, 0.134, -0.127, 0.154, 0.114), (0, 0.144, -0.127, 0.15246, 0.11286))
    p.dab("sound-hole", "guitar", "dark", 6, (0, 0.145, -0.154), (0.048, 0.002, 0.048))
    p.cloud("neck", "neck", "dark", 7, (0, 0.103, 0.1385, 0.026, 0.2095, 16), (0, 0.15, 0.1385, 0.026, 0.2095, 16))
    p.cloud("peghead", "head", "wood", 7, (0, 0.086, 0.429, 0.045, 0.085, 16), (0, 0.128, 0.429, 0.045, 0.085, 16))
    p.cloud("bridge", "guitar", "dark", 7, (0, 0.144, -0.313, 0.073, 0.011, 16), (0, 0.151, -0.313, 0.073, 0.011, 16))
    p.branch("string-0", "guitar", "string", 8, (-0.019, 0.153, -0.314, 0.001), (-0.01425, 0.154, 0.347, 0.001))
    p.branch("string-1", "guitar", "string", 8, (0.019, 0.153, -0.314, 0.001), (0.01425, 0.154, 0.347, 0.001))


draw("🪑️objects/used-steel-string-acoustic-guitar", "case", PALETTE, [["A honey-coloured dreadnought rests in a dark rectangular case","Eine honigfarbene Dreadnought liegt im dunklen Rechteckkoffer"],["The wide lower bout narrows into a long fretted neck","Der breite Unterbug verjüngt sich zum langen Bundhals"]], [
    (50, scale50, [0,0,0.2,0.52,0.002], ["Metal corner caps protect the case","Metallkappen schützen den Koffer"], ["Fine wood pores merge in the spruce wash","Feine Holzporen gehen in der Fichtenlasur auf"]),
    (100, scale100, [0,0,0.2,0.52,0.002], ["A dark sound hole anchors the face","Ein dunkles Schallloch gliedert die Decke"], ["Fine wood pores merge in the spruce wash","Feine Holzporen gehen in der Fichtenlasur auf"]),
    (200, scale200, [0,0,0.2,0.52,0.002], ["The wide lower bout narrows into a long fretted neck","Der breite Unterbug verjüngt sich zum langen Bundhals"], ["Fine wood pores merge in the spruce wash","Feine Holzporen gehen in der Fichtenlasur auf"]),
    (500, scale500, [0,0,0.2,0.52,0.002], ["A honey-coloured dreadnought rests in a dark rectangular case","Eine honigfarbene Dreadnought liegt im dunklen Rechteckkoffer"], ["Fine wood pores merge in the spruce wash","Feine Holzporen gehen in der Fichtenlasur auf"]),
])
