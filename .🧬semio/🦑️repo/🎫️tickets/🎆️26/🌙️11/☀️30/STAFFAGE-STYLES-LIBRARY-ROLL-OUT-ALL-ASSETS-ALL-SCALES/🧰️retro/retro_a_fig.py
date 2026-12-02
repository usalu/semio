"""📻 Retro-a figure board: the retro-c kit (`retro_c_kit.Fig`, one hand-set part = 2D shape of three views + 3D solid) reading the study sheets of retro-a and taking `validRange` from the asset itself.

Study sheet of an asset: `<bun> retro-b-study.ts <category/slug> ../🗑️generated/retro/retro-a/study-<slug>.json`.
@see ../🎚️retro-scale-rules.md
"""
import json

import retro_c_kit as kit
from retro_c_kit import arc, bez, blob, decisions, taper, turn  # noqa: F401

kit.STUDY = kit.TICKET / "🗑️generated" / "retro" / "retro-a"


class Fig(kit.Fig):
    """🎨 One figure of one scale; `write` states the valid range the asset has at that scale."""

    def write(self, drawn, modelled, notes=None):
        super().write(drawn, modelled, notes)
        target = kit.CATALOG / self.folder / "🎭️styles" / "retro" / "🔣️.json"
        document = json.loads(target.read_text())
        valid = json.loads((kit.STUDY / f"study-{self.slug}.json").read_text())["scales"][str(self.scale)]["validRange"]
        if document["rendition"]["representations"][str(self.scale)]["validRange"] != valid:
            document["rendition"]["representations"][str(self.scale)]["validRange"] = valid
            target.write_text(kit.dump(document) + "\n")


def spindle(length, r0, r1, nose=0.8):
    """🥕 A limb segment as a four-point lathe profile: a short nose over the joint, the taper, a short nose at the far end."""
    return [(-r0 * nose, 0), (0.0, r0), (length, r1), (length + r1 * nose, 0)]
