"""👨‍👧 Parent with child on shoulders. The structure of 1:100 was heavier than that of 1:50 (84 round bars against 65). At 1:100 the smallest feature is 15 mm and the bars of the lesser toes and of the finger ends, 16 mm thick and 12 to 21 mm apart, already run into one another: each foot carries its toes two to five as one plate that steps back from the second toe to the fifth, and each hand its four finger ends as one plate; great toe, thumb, metatarsals, metacarpals and the first finger bones stay single rays."""
from parts import say

TURN = [0, -0.70711, 0, 0.70711]


def plate(doc, scale, ident, ids):
    """One plate for the rays `ids` (capsules of one bone, side by side across `y` or `z`): at every ray end a section as wide as the rays that still run there, and a rounded tip."""
    base = ("asset", "volumes", str(scale), "structure")
    if doc.has(base, ident):
        return
    rays = [doc.get(doc.solid(scale, "structure", i)) for i in ids]
    first = rays[0]
    r = first["r0"]
    across = 1 if abs(rays[-1]["p0"][1] - first["p0"][1]) > abs(rays[-1]["p0"][2] - first["p0"][2]) else 2
    other = 3 - across
    sections = []
    for x in sorted({first["p0"][0]} | {ray["p1"][0] for ray in rays}):
        live = [ray for ray in rays if ray["p1"][0] >= x - 1e-9]
        t = [(x - ray["p0"][0]) / (ray["p1"][0] - ray["p0"][0]) for ray in live]
        at = [[ray["p0"][k] + (ray["p1"][k] - ray["p0"][k]) * s for k in range(3)] for ray, s in zip(live, t)]
        low, high = min(p[across] for p in at) - r, max(p[across] for p in at) + r
        centre = [round(x, 6), 0, 0]
        centre[across] = round((low + high) / 2, 6)
        centre[other] = round(sum(p[other] for p in at) / len(at), 6)
        half = round((high - low) / 2, 6)
        sections.append({"at": centre, "rx": half if across == 2 else r, "ry": r if across == 2 else half, "exponent": 4, "rotation": TURN})
    tip = dict(sections[-1])
    tip["at"] = [round(tip["at"][0] + r * 0.8, 6)] + tip["at"][1:]
    tip["rx"], tip["ry"] = round(tip["rx"] * 0.5, 6), round(tip["ry"] * 0.5, 6)
    sections.append(tip)
    solid = {k: first[k] for k in ("kind", "bone", "material", "role", "tone") if k in first}
    solid = {"id": ident, **solid, "kind": "loft", "sections": sections, "capStart": True, "capEnd": True, "member": first["member"], "part": "member"}
    doc.replace(doc.solid(scale, "structure", ids[0]), solid, "plate of " + ", ".join(ids))
    for i in ids[1:]:
        doc.remove(doc.solid(scale, "structure", i), "in the plate")


def apply(doc):
    for s in ("l", "r"):
        plate(doc, 100, f"toes-2-5-{s}", [f"toe-{n}-{s}" for n in (2, 3, 4, 5)])
        plate(doc, 100, f"finger-ends-{s}", [f"phalanx-distal-{n}-{s}" for n in (2, 3, 4, 5)])
    say(doc, 100, 2, "The lesser toes of each foot and the four finger ends of each hand are one plate each, because rays 16 mm thick and 12 to 21 mm apart are one mass at this scale; the great toe, the thumb and the long rays stay single.", "Die kleinen Zehen jedes Fusses und die vier Fingerenden jeder Hand sind je eine Platte, weil 16 mm dicke Strahlen im Abstand von 12 bis 21 mm in diesem Massstab eine Masse sind; Grosszehe, Daumen und die langen Strahlen bleiben einzeln.")
