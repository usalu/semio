"""🪚 Watercolour joinery strokes in the rest coordinates of furniture."""
from garden import draw


def board(p,name,bone,ink,z,x0,x1,y0,y1,z0,z1):
    x,h=(x0+x1)/2,(z0+z1)/2
    a,b=(x1-x0)/2,(z1-z0)/2
    p.cloud(name,bone,ink,z,(x,y0,h,a*.993,b*.994,18),(x,y1,h,a,b,18))


def pool(p,names):
    for shapes in p.s.views.values():
        for shape in shapes:
            if shape["id"] in names:shape["role"]="texture"
    for solid in p.solids:
        if solid["id"] in names:solid["role"]="texture"


def pages(slug,root,inks,notes,ground,layers):
    scales=(50,100,200,500)
    draw(slug if "/" in slug else "🛋️furniture/"+slug,root,inks,notes,[(scale,artist,[*ground[:4],depth,ground[4]],simplified,omitted) for scale,(artist,depth,simplified,omitted) in zip(scales,layers)])
