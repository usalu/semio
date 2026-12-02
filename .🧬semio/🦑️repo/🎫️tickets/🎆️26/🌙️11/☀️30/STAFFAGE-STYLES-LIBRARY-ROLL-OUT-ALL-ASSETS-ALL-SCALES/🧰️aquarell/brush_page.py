"""🎨 Bone-local brush sections in millimetres for individually authored Aquarell sheets."""
import board
from c_kit import ALL, FLAT, soft, text
from wash_study import WashStudy


class Page(WashStudy):
    """🖌️ Place a wash through (distance, sagittal offset, half depth, half width) sections."""
    def _brush(self, paired, name, bone, ink, z, tips, sections, offset, glaze):
        rings = [tuple(value / 1000 for value in section) for section in sections]
        self.put(name, bone, ink, z, rings, tuple(t / 1000 for t in tips),
                 pair=paired, off=offset / 1000, glaze=glaze)

    def brush(self, name, bone, ink, z, tips, *sections, off=0, glaze=False):
        self._brush(False, name, bone, ink, z, tips, sections, off, glaze)

    def pair(self, name, bone, ink, z, tips, *sections, off=0, glaze=False):
        self._brush(True, name, bone, ink, z, tips, sections, off, glaze)

    def stroke(self, name, bone, ink, z, points):
        """🖋️ Place a curved stroke through explicit (u,v,w,half depth,half width) sections."""
        material, swatch, tone = self.palette[ink]
        self.tube(name, bone, [tuple(v/1000 for v in point) for point in points], swatch, material, tone, z)

    def upright(self, name, bone, ink, z, rings, glaze=False):
        """🏺 Paint a vertical cross-section stack, with explicit corner exponents."""
        material, swatch, tone = self.palette[ink]
        sections = [(u/1000,v/1000,w/1000,rx/1000,ry/1000,ex) for u,v,w,rx,ry,ex in rings]
        role = "texture" if glaze else "body"
        self._loft(name,bone,sections,FLAT,swatch,tone,z,role,ALL)
        self.add(soft(name,bone,material,swatch,sections,rot=FLAT,role=role,tone=tone))

    def pencil_mm(self, name, bone, points, z=9):
        self.pencil(name,bone,[tuple(v/1000 for v in p) for p in points],z)

    def finish(self, ground_bone, footprints, notes, words):
        """🌫️ Paint three ground marks, then write the paired depictions and model."""
        for view,ring in zip(ALL, footprints):
            self.s.ground(view,"ground-pool",ground_bone,[(x/1000,y/1000) for x,y in ring])
        essence,proportions,simplified,omitted=words
        decisions={"essence":text(*essence),"proportions":text(*proportions),
                   "simplified":text(*simplified),"omitted":text(*omitted)}
        model=dict(decisions,essence=text("Articulated washes. "+essence[0],"Gegliederte Lasuren. "+essence[1]))
        self.write(decisions,model,text(*notes))


def paint(slug,palette,ground_bone,notes,proportion,sheets):
    """🖼️ Write each hand-painted scale to the asset's own catalog directory."""
    board.AUTHOR="Semio staffage aquarell modelling artist (Astra)"
    board.CREATED="2026-12-01"
    for denominator,artist,footprints,essence,simplified,omitted in sheets:
        page=Page("👤️humans/"+slug,denominator,palette)
        artist(page)
        page.finish(ground_bone,footprints,notes,(essence,proportion,simplified,omitted))
