"""🌿 Aquarell drawing primitives in rest-world metres for articulated vegetation."""
import math
import board
from board import ALL, soft, text
from c_kit import Kit


def orient(rows):
    """🧭 Unit quaternion for the three section axes in a bone frame."""
    m = rows
    t = m[0][0]+m[1][1]+m[2][2]
    if t>0:
        s=2*math.sqrt(1+t)
        return [(m[2][1]-m[1][2])/s,(m[0][2]-m[2][0])/s,(m[1][0]-m[0][1])/s,s/4]
    i=max(range(3),key=lambda j:m[j][j])
    j,k=(i+1)%3,(i+2)%3
    s=2*math.sqrt(1+m[i][i]-m[j][j]-m[k][k])
    q=[0.,0.,0.,(m[k][j]-m[j][k])/s]
    q[i],q[j],q[k]=s/4,(m[i][j]+m[j][i])/s,(m[i][k]+m[k][i])/s
    return q


class Garden(Kit):
    def __init__(self,slug,scale,palette):
        super().__init__(slug if "/" in slug else "🌳️vegetation/"+slug,scale)
        self.palette=palette

    def local(self,bone,point):
        f=self.s.bones[bone]["frame"]
        return tuple(sum((p-o)*s for p,o,s in zip(point,f["o"],f[a])) for a in "uvw")

    def cloud(self,name,bone,ink,z,*rings):
        """☁️ Horizontally sliced, hand-shaped crown washes in world coordinates."""
        mat,sw,tone=self.palette[ink]
        f=self.s.bones[bone]["frame"]
        q=orient([[f[a][0],-f[a][2],f[a][1]] for a in "uvw"])
        sections=[(*self.local(bone,r[:3]),*r[3:]) for r in rings]
        self._loft(name,bone,sections,q,sw,tone,z,"body",ALL)
        self.add(soft(name,bone,mat,sw,sections,rot=q,tone=tone))

    def dab(self,name,bone,ink,z,centre,radii):
        """🟢 An elliptical watercolour dab with horizontal elliptical sections."""
        x,y,h=centre
        rx,ry,rh=radii
        rings=[(x,y+ry*v,h,max(.001,rx*c),max(.001,rh*c)) for v,c in [(-1,.03),(-.83,.56),(-.5,.87),(0,1),(.48,.88),(.82,.57),(1,.03)]]
        self.cloud(name,bone,ink,z,*rings)

    def branch(self,name,bone,ink,z,*points):
        """🪵 A freehand tapered line in three dimensions."""
        mat,sw,tone=self.palette[ink]
        self.tube(name,bone,[(*self.local(bone,p[:3]),p[3],p[3]) for p in points],sw,mat,tone,z,tips=False)

    def blade(self,name,bone,ink,z,*points):
        """🌱 Explicit blade sections in the articulated leaf frame."""
        mat,sw,tone=self.palette[ink]
        self.soft(name,bone,[(u,v,0,d,w) for u,v,d,w in points],sw,mat,tone,z,flow=0,cap=(.001,.001))

    def finish(self,root,stamp,words):
        """🌫️ A hand-positioned wash beneath the plant."""
        x,z,rx,rz,h,*lift=stamp
        if lift:
            self.s.lift=lift[0]
        for view,start,radius in [(ALL[0],x,rx),(ALL[1],z,rz)]:
            self.s.ground(view,"ground-pool",root,[(start-radius,0),(start-radius*.38,h*.16),(start+radius*.52,0),(start+radius,-h*.23),(start+radius*.16,-h),(start-radius*.7,-h*.69)])
        self.s.ground(ALL[2],"ground-pool",root,[(x-rx,z-rz*.23),(x-rx*.36,z-rz),(x+rx*.48,z-rz*.78),(x+rx,z+rz*.12),(x+rx*.31,z+rz),(x-rx*.68,z+rz*.65)])
        choices={key:text(*entry) for key,entry in zip(("essence","proportions","simplified","omitted"),words)}
        if not self.s.drawn:
            for strokes in self.s.views.values():
                strokes.clear()
        self.write(choices,dict(choices),text(*words[0]))


def draw(slug,root,palette,notes,pages):
    board.AUTHOR="Semio staffage aquarell modelling artist (Astra)"
    board.CREATED="2026-12-01"
    for scale,artist,ground,flatten,omit in pages:
        page=Garden(slug,scale,palette)
        artist(page)
        page.finish(root,ground,(*notes,flatten,omit))
