"""🎨 Place hand-drawn, bone-local brush sections in three views and a watertight body."""
from c_kit import Kit

class WashStudy(Kit):
    """🧣 Brush strokes in metres along a local bone, centred laterally unless offset."""
    def __init__(self, path, scale, palette):
        super().__init__(path, scale)
        self.palette = palette

    def put(self,id,bone,color,z,rings,tips,*,pair=False,off=0,glaze=False):
        material,swatch,tone=self.palette[color]
        for side in (("l","r") if pair else ("",)):
            suf="-"+side if side else ""
            pts=[(u,v,off,d,b) for u,v,d,b in rings]
            self.soft(id+suf,bone+suf,pts,swatch,material,tone,(z+(4 if side=="r" else 0),z,z),line=not glaze,
                cap=tips,flow={50:2,100:1,200:0,500:0}[self.s.scale])

