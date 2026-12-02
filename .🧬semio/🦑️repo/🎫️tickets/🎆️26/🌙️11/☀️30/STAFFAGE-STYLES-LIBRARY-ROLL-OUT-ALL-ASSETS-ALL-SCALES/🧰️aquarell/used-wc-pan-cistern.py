"""🎨 A white close-coupled WC waits on a small wooden pallet"""
from garden import draw

PALETTE = {
    "wood": ("spruce-pallet", "yellow-ochre-pale", .78),
    "china": ("vitreous-china-pan", "paper", .93),
    "tank": ("vitreous-china-cistern", "paper", .9),
    "seat": ("duroplast-seat", "yellow-ochre-pale", .72),
    "metal": ("chromed-zinc", "shadow-blue", .79),
    "red": ("pe-cap", "alizarin-pale", .79),
}


def scale50(p):
    p.cloud("pallet-block-rear", "pallet", "wood", 1, (-0.31, 0, 0, 0.065, 0.29, 16), (-0.31, 0.111, 0, 0.065, 0.29, 16))
    p.cloud("pallet-block-mid", "pallet", "wood", 1, (0, 0, 0, 0.065, 0.29, 16), (0, 0.111, 0, 0.065, 0.29, 16))
    p.cloud("pallet-block-front", "pallet", "wood", 1, (0.31, 0, 0, 0.065, 0.29, 16), (0.31, 0.111, 0, 0.065, 0.29, 16))
    p.cloud("pallet-slat-0", "pallet", "wood", 2, (0, 0.109, -0.24, 0.4, 0.057, 16), (0, 0.144, -0.24, 0.4, 0.057, 16))
    p.cloud("pallet-slat-1", "pallet", "wood", 2, (0, 0.109, -0.12, 0.4, 0.057, 16), (0, 0.144, -0.12, 0.4, 0.057, 16))
    p.cloud("pallet-slat-2", "pallet", "wood", 2, (0, 0.109, 0, 0.4, 0.057, 16), (0, 0.144, 0, 0.4, 0.057, 16))
    p.cloud("pallet-slat-3", "pallet", "wood", 2, (0, 0.109, 0.12, 0.4, 0.057, 16), (0, 0.144, 0.12, 0.4, 0.057, 16))
    p.cloud("pallet-slat-4", "pallet", "wood", 2, (0, 0.109, 0.24, 0.4, 0.057, 16), (0, 0.144, 0.24, 0.4, 0.057, 16))
    p.cloud("pedestal", "pan", "china", 4, (-0.061, 0.149, 0, 0.172, 0.137, 6), (-0.072, 0.195, 0, 0.174, 0.143, 6), (-0.083, 0.326, 0, 0.099, 0.085), (-0.028, 0.413, 0, 0.158, 0.121), (0.022, 0.49, 0, 0.215, 0.157))
    p.cloud("pan-bowl", "pan", "china", 5, (0.012, 0.362, 0, 0.155, 0.112), (0.042, 0.415, 0, 0.216, 0.145), (0.046, 0.508, 0, 0.255, 0.183), (0.037, 0.569, 0, 0.258, 0.184))
    p.cloud("closed-seat", "lid", "seat", 7, (0.055, 0.565, 0, 0.246, 0.176), (0.055, 0.585, 0, 0.245, 0.178), (0.055, 0.597, 0, 0.229, 0.166))
    p.cloud("cistern", "cistern", "tank", 6, (-0.252, 0.546, 0, 0.083, 0.162, 8), (-0.252, 0.624, 0, 0.089, 0.169, 8), (-0.253, 0.916, 0, 0.087, 0.181, 8))
    p.cloud("cistern-lid", "cistern-lid", "china", 7, (-0.252, 0.917, 0, 0.089, 0.182, 16), (-0.252, 0.94, 0, 0.089, 0.182, 16))
    p.dab("flush-button", "button", "metal", 8, (-0.253, 0.94, 0), (0.025, 0.004, 0.024))
    p.dab("outlet-cap", "pan", "red", 6, (-0.264, 0.327, 0), (0.018, 0.053, 0.055))


def scale100(p):
    p.cloud("pallet-block-rear", "pallet", "wood", 1, (-0.31, 0, 0, 0.065, 0.29, 16), (-0.31, 0.111, 0, 0.065, 0.29, 16))
    p.cloud("pallet-block-mid", "pallet", "wood", 1, (0, 0, 0, 0.065, 0.29, 16), (0, 0.111, 0, 0.065, 0.29, 16))
    p.cloud("pallet-block-front", "pallet", "wood", 1, (0.31, 0, 0, 0.065, 0.29, 16), (0.31, 0.111, 0, 0.065, 0.29, 16))
    p.cloud("pallet-slat-0", "pallet", "wood", 2, (0, 0.109, -0.225, 0.4, 0.07125, 16), (0, 0.144, -0.225, 0.4, 0.07125, 16))
    p.cloud("pallet-slat-1", "pallet", "wood", 2, (0, 0.109, -0.075, 0.4, 0.07125, 16), (0, 0.144, -0.075, 0.4, 0.07125, 16))
    p.cloud("pallet-slat-2", "pallet", "wood", 2, (0, 0.109, 0.075, 0.4, 0.07125, 16), (0, 0.144, 0.075, 0.4, 0.07125, 16))
    p.cloud("pallet-slat-3", "pallet", "wood", 2, (0, 0.109, 0.225, 0.4, 0.07125, 16), (0, 0.144, 0.225, 0.4, 0.07125, 16))
    p.cloud("pedestal", "pan", "china", 4, (-0.061, 0.149, 0, 0.172, 0.137, 6), (-0.072, 0.195, 0, 0.174, 0.143, 6), (-0.083, 0.326, 0, 0.099, 0.085), (-0.028, 0.413, 0, 0.158, 0.121), (0.022, 0.49, 0, 0.215, 0.157))
    p.cloud("pan-bowl", "pan", "china", 5, (0.012, 0.362, 0, 0.155, 0.112), (0.042, 0.415, 0, 0.216, 0.145), (0.046, 0.508, 0, 0.255, 0.183), (0.037, 0.569, 0, 0.258, 0.184))
    p.cloud("closed-seat", "lid", "seat", 7, (0.055, 0.565, 0, 0.246, 0.176), (0.055, 0.585, 0, 0.245, 0.178), (0.055, 0.597, 0, 0.229, 0.166))
    p.cloud("cistern", "cistern", "tank", 6, (-0.252, 0.546, 0, 0.083, 0.162, 8), (-0.252, 0.624, 0, 0.089, 0.169, 8), (-0.253, 0.916, 0, 0.087, 0.181, 8))
    p.cloud("cistern-lid", "cistern-lid", "china", 7, (-0.252, 0.917, 0, 0.089, 0.182, 16), (-0.252, 0.94, 0, 0.089, 0.182, 16))
    p.dab("flush-button", "button", "metal", 8, (-0.253, 0.94, 0), (0.025, 0.004, 0.024))
    p.dab("outlet-cap", "pan", "red", 6, (-0.264, 0.327, 0), (0.018, 0.053, 0.055))


def scale200(p):
    p.cloud("pallet-block-rear", "pallet", "wood", 1, (-0.31, 0, 0, 0.065, 0.29, 16), (-0.31, 0.111, 0, 0.065, 0.29, 16))
    p.cloud("pallet-block-mid", "pallet", "wood", 1, (0, 0, 0, 0.065, 0.29, 16), (0, 0.111, 0, 0.065, 0.29, 16))
    p.cloud("pallet-block-front", "pallet", "wood", 1, (0.31, 0, 0, 0.065, 0.29, 16), (0.31, 0.111, 0, 0.065, 0.29, 16))
    p.cloud("pallet-slat-0", "pallet", "wood", 2, (0, 0.109, -0.2, 0.4, 0.095, 16), (0, 0.144, -0.2, 0.4, 0.095, 16))
    p.cloud("pallet-slat-1", "pallet", "wood", 2, (0, 0.109, 0, 0.4, 0.095, 16), (0, 0.144, 0, 0.4, 0.095, 16))
    p.cloud("pallet-slat-2", "pallet", "wood", 2, (0, 0.109, 0.2, 0.4, 0.095, 16), (0, 0.144, 0.2, 0.4, 0.095, 16))
    p.cloud("pedestal", "pan", "china", 4, (-0.061, 0.149, 0, 0.172, 0.137, 6), (-0.072, 0.195, 0, 0.174, 0.143, 6), (-0.083, 0.326, 0, 0.099, 0.085), (-0.028, 0.413, 0, 0.158, 0.121), (0.022, 0.49, 0, 0.215, 0.157))
    p.cloud("pan-bowl", "pan", "china", 5, (0.012, 0.362, 0, 0.155, 0.112), (0.042, 0.415, 0, 0.216, 0.145), (0.046, 0.508, 0, 0.255, 0.183), (0.037, 0.569, 0, 0.258, 0.184))
    p.cloud("closed-seat", "lid", "seat", 7, (0.055, 0.565, 0, 0.246, 0.176), (0.055, 0.585, 0, 0.245, 0.178), (0.055, 0.597, 0, 0.229, 0.166))
    p.cloud("cistern", "cistern", "tank", 6, (-0.252, 0.546, 0, 0.083, 0.162, 8), (-0.252, 0.624, 0, 0.089, 0.169, 8), (-0.253, 0.916, 0, 0.087, 0.181, 8))
    p.cloud("cistern-lid", "cistern-lid", "china", 7, (-0.252, 0.917, 0, 0.089, 0.182, 16), (-0.252, 0.94, 0, 0.089, 0.182, 16))
    p.dab("flush-button", "button", "metal", 8, (-0.253, 0.94, 0), (0.025, 0.004, 0.024))
    p.dab("outlet-cap", "pan", "red", 6, (-0.264, 0.327, 0), (0.018, 0.053, 0.055))


def scale500(p):
    p.cloud("pallet-block-rear", "pallet", "wood", 1, (-0.31, 0, 0, 0.065, 0.29, 16), (-0.31, 0.111, 0, 0.065, 0.29, 16))
    p.cloud("pallet-block-mid", "pallet", "wood", 1, (0, 0, 0, 0.065, 0.29, 16), (0, 0.111, 0, 0.065, 0.29, 16))
    p.cloud("pallet-block-front", "pallet", "wood", 1, (0.31, 0, 0, 0.065, 0.29, 16), (0.31, 0.111, 0, 0.065, 0.29, 16))
    p.cloud("pallet-slat-0", "pallet", "wood", 2, (0, 0.109, -0.2, 0.4, 0.095, 16), (0, 0.144, -0.2, 0.4, 0.095, 16))
    p.cloud("pallet-slat-1", "pallet", "wood", 2, (0, 0.109, 0, 0.4, 0.095, 16), (0, 0.144, 0, 0.4, 0.095, 16))
    p.cloud("pallet-slat-2", "pallet", "wood", 2, (0, 0.109, 0.2, 0.4, 0.095, 16), (0, 0.144, 0.2, 0.4, 0.095, 16))
    p.cloud("pedestal", "pan", "china", 4, (-0.061, 0.149, 0, 0.172, 0.137, 6), (-0.072, 0.195, 0, 0.174, 0.143, 6), (-0.083, 0.326, 0, 0.099, 0.085), (-0.028, 0.413, 0, 0.158, 0.121), (0.022, 0.49, 0, 0.215, 0.157))
    p.cloud("pan-bowl", "pan", "china", 5, (0.012, 0.362, 0, 0.155, 0.112), (0.042, 0.415, 0, 0.216, 0.145), (0.046, 0.508, 0, 0.255, 0.183), (0.037, 0.569, 0, 0.258, 0.184))
    p.cloud("closed-seat", "lid", "seat", 7, (0.055, 0.565, 0, 0.246, 0.176), (0.055, 0.585, 0, 0.245, 0.178), (0.055, 0.597, 0, 0.229, 0.166))
    p.cloud("cistern", "cistern", "tank", 6, (-0.252, 0.546, 0, 0.083, 0.162, 8), (-0.252, 0.624, 0, 0.089, 0.169, 8), (-0.253, 0.916, 0, 0.087, 0.181, 8))
    p.cloud("cistern-lid", "cistern-lid", "china", 7, (-0.252, 0.917, 0, 0.089, 0.182, 16), (-0.252, 0.94, 0, 0.089, 0.182, 16))
    p.dab("flush-button", "button", "metal", 8, (-0.253, 0.94, 0), (0.025, 0.004, 0.024))


draw("🪑️objects/used-wc-pan-cistern", "ground", PALETTE, [["A white close-coupled WC waits on a small wooden pallet","Ein weißes Stand-WC steht auf einer kleinen Holzpalette"],["A yellowed lid projects in front of the cistern","Ein vergilbter Deckel ragt vor den Spülkasten"]], [
    (50, scale50, [0,0,0.38,0.28,0.004], ["A red outlet cap marks the rear","Eine rote Verschlusskappe kennzeichnet die Rückseite"], ["Hairline ceramic wear fades into the wash","Feine Glasurspuren gehen in der Lasur auf"]),
    (100, scale100, [0,0,0.38,0.28,0.004], ["A chrome button tops the cistern","Eine verchromte Taste krönt den Spülkasten"], ["Hairline ceramic wear fades into the wash","Feine Glasurspuren gehen in der Lasur auf"]),
    (200, scale200, [0,0,0.38,0.28,0.004], ["A yellowed lid projects in front of the cistern","Ein vergilbter Deckel ragt vor den Spülkasten"], ["Hairline ceramic wear fades into the wash","Feine Glasurspuren gehen in der Lasur auf"]),
    (500, scale500, [0,0,0.38,0.28,0.004], ["A white close-coupled WC waits on a small wooden pallet","Ein weißes Stand-WC steht auf einer kleinen Holzpalette"], ["Hairline ceramic wear fades into the wash","Feine Glasurspuren gehen in der Lasur auf"]),
])
