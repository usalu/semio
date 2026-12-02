"""🏺 Hand-specified watercolour lathe profiles around a vertical world axis."""
from ra33_joinery import pages,pool,board
from board import ALL

def spin(p,name,bone,ink,z,profile):
    f=p.s.bones[bone]["frame"]
    axis="u" if f["u"][1]>.99 else "v"
    x,y,_=f["o"]
    rings=[[round(h-y,6),r] for h,r in profile]
    pts=rings if axis=="u" else [[round(r-x,6),h] for h,r in rings]
    mat,sw,tone=p.palette[ink]
    shape=dict(id=name,bone=bone,kind="poly",role="body",filled=True,closed=True,swatch=sw,tone=tone,points=pts,solid=dict(kind="revolved",axisBone=bone,axis=axis,axisX=0 if axis=="u" else -x,mirror=True))
    for j,v in enumerate(ALL):p.s._add(v,dict(shape,z=z[j] if isinstance(z,tuple) else z))
    p.add(dict(id=name,bone=bone,kind="revolve",role="body",swatch=sw,material=mat,tone=tone,profile=rings+[rings[0]] if rings[0][1] and rings[-1][1] else rings,axis=[1,0,0] if axis=="u" else [0,1,0],origin=[0,0,0] if axis=="u" else [-x,0,0]))


def panel(p,name,bone,ink,z,points,lo,hi):
    """🪵 Draw an extruded hand-cut polygon in the length and width of its bone."""
    mat,sw,tone=p.palette[ink]
    for v in ALL:p.s._add(v,dict(id=name,bone=bone,role="body",z=z,filled=True,tone=tone,swatch=sw,kind="poly",points=points,closed=True,solid=dict(kind="extruded",sweep="v",z0=lo,z1=hi)))
    p.add(dict(id=name,bone=bone,kind="extrude",material=mat,swatch=sw,tone=tone,role="body",profile=[[w,u] for u,w in points],plane="zx",**{"from":lo,"to":hi}))


def sidewash(p,name,bone,ink,z,outline,near,far):
    """🪚 Extrude an elevation contour along the lateral axis of its carrier."""
    mat,sw,tone=p.palette[ink]
    profile=[list(p.local(bone,(x,y,near))[:2]) for x,y in outline]
    lo,hi=sorted(p.local(bone,(*outline[0],w))[2] for w in [near,far])
    for v in ALL:p.s._add(v,dict(id=name,bone=bone,role="body",z=z,filled=True,tone=tone,swatch=sw,kind="poly",points=profile,closed=True,solid=dict(kind="extruded",sweep="w",z0=lo,z1=hi)))
    p.add(dict(id=name,bone=bone,kind="extrude",material=mat,swatch=sw,tone=tone,role="body",profile=profile,plane="xy",**{"from":lo,"to":hi}))
