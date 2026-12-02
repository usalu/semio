"""🎒 Bench of goofy worker e for people who carry something or someone: the `Kit` of `c_kit.py` (every part typed once as a round body in space, the solid and one loft for the three views) on rigs that rest with the pelvis at the origin, lifted by `lift` so the soles are typed at y = 0, plus a fat doughnut wheel in the frame of its bone.

Nothing here derives a form: every number comes from the per-asset script beside this file.
Usage in a script: `k = Carry("👤️humans/parent-with-stroller", 50, lift=0.9252)`, parts, `k.finish()`, `k.write(decisions, decisions, notes)`.
See ./c_kit.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import json
import os
import subprocess

from board import GENERATED, HERE, ROOT
from c_kit import Kit, n, text  # noqa: F401


class Carry(Kit):
    def __init__(self, slug, scale, lift=0.0, pen=None):
        super().__init__(slug, scale, pen)
        self.lift = lift

    def carried(self):
        """States the paint order for the default pose instead of the rest pose: the place of every part is carried with its bone into the pose in which the asset is shown (a child that rests lying is painted where it rides)."""
        path = os.path.join(GENERATED, "frames", self.slug.split("/")[-1] + ".posed.json")
        if not os.path.exists(path):
            subprocess.run(["repo", "capacity", "run", "--memory=1500", "--cpu=1", "--", "repo", "tools", "exec", "--light", "bun", "--", os.path.join(HERE, "e-posed.ts"), self.slug, "-", "json"], check=True)
        with open(path, encoding="utf8") as file:
            posed = json.load(file)
        bone = {shape["id"]: shape["bone"] for (view, _), (shape, _, _) in self.flat.items()}
        for id, centre in self.centre.items():
            a, b, c = self.point(bone[id], centre)
            f = posed[bone[id]]
            self.centre[id] = tuple(f["o"][i] + f["u"][i] * a + f["v"][i] * b + f["w"][i] * c for i in range(3))

    def frame(self, bone):
        o, u, v, w = super().frame(bone)
        return (o[0], o[1] + self.lift, o[2]), u, v, w

    def local(self, bone, p):
        return super().local(bone, (p[0], p[1] - self.lift))

    def own_wheel(self, id, bone, sw, mat, c, r, half, role="body", near=None):
        """A fat disc about the lateral axis of its bone (centre along, normal, lateral; radius; half thickness): one loft with rounded shoulders, the solid and the drawing."""
        sections = [{"at": [n(c[0]), n(c[1]), n(c[2] + half * t)], "rx": n(r * s), "ry": n(r * s)} for t, s in ((-1, 0.72), (-0.62, 0.94), (-0.2, 1), (0.2, 1), (0.62, 0.94), (1, 0.72))]
        self._both(id, bone, sw, mat, role, sections, self.world(bone, c), near)

    def lead(self, prefixes, view, amount):
        """Paints every part on a bone whose name starts with one of `prefixes` nearer by `amount` in `view`: for a prop that rests somewhere else than it is carried."""
        for solid in self.solids:
            if solid["id"] in self.near and solid["bone"].startswith(tuple(prefixes)):
                self.near[solid["id"]] = {**self.near[solid["id"]], view: self.near[solid["id"]].get(view, 0.0) + amount}
