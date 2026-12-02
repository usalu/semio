"""🎨 Place hand-drawn Goofy solids and drawing sections at the chosen paper scale."""
from math import cos,sin,pi
from e_kit import Carry,text


class Board(Carry):
    def __init__(self,slug,scale):
        super().__init__(slug,scale)
        reference=self.data["real"][self.scale]
        elevation=(reference.get("box2d") or {}).get("elevation")
        if elevation:
            length,height=elevation[2]-elevation[0],elevation[3]-elevation[1]
        else:
            lo,hi=reference["box3d"]["min"],reference["box3d"]["max"]
            length,height=hi[2]-lo[2],hi[1]-lo[1]
        if max(length,height)<{50:.8,100:1.,200:1.2,500:2.5}[scale]:
            self.pen={50:.12,100:.08,200:.06,500:.04}[scale]
        self.layers={}
        self.i=(50,100,200,500).index(scale)
    def pick(self,*v):return v[self.i]
    def box(self,id,b,sw,m,x,y,z,rx,ry,rz):
        self.egg(id,b,sw,m,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    def bar(self,id,b,sw,m,p,q,r,r1=None):
        self.rope(id,b,sw,m,p,q,r,r if r1 is None else r1)
    def publish(self,en,de,notes):
        story=text(en,de)
        if self.data["real"][self.scale]["status"]=="authored":
            self.carried()
            for part,views in self.layers.items():self.near[part].update(views)
            self.finish()
        details=text(*notes[self.i])
        decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
        self.write(decisions,decisions,story,created="2026-12-01")
