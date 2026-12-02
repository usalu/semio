"""🏐 Close a hand-painted ball panel and place its projected brush silhouette."""
from board import ALL


def patch(page, bone, ink, rows, mid):
    """🧵 Sew a closed surface between the painted panel and the ball centre."""
    verts, faces, index = [], [], {}
    def vertex(point):
        key=tuple(round(n,7) for n in point)
        if key not in index:
            index[key]=len(verts)
            verts.append(page.local(bone,key))
        return index[key]
    grid=[[vertex(p) for p in row] for row in rows]
    def face(a,b,c):
        if len({a,b,c})==3:
            faces.append([a,b,c])
    for upper,lower in zip(grid,grid[1:]):
        for a,b,c,d in zip(upper,upper[1:],lower,lower[1:]):
            face(a,b,d)
            face(a,d,c)
    rim=grid[0]+[r[-1] for r in grid[1:]]+list(reversed(grid[-1][:-1]))+[r[0] for r in reversed(grid[1:-1])]
    centre=vertex(mid)
    for a,b in zip(rim,rim[1:]+rim[:1]):
        face(b,a,centre)
    signed=sum(sum(verts[a][i]*(verts[b][(i+1)%3]*verts[c][(i+2)%3]-verts[b][(i+2)%3]*verts[c][(i+1)%3]) for i in range(3)) for a,b,c in faces)
    if signed<0:
        faces=[f[::-1] for f in faces]
    mat,sw,tone=page.palette[ink]
    ident="wash-"+bone
    page.add(dict(id=ident,kind="polyhedron",bone=bone,material=mat,swatch=sw,role="body",tone=tone,vertices=verts,triangles=faces))
    from math import sqrt
    from garden import orient
    frame=page.s.bones[bone]["frame"]
    def unit(v):
        size=sqrt(sum(n*n for n in v))
        return [n/size for n in v]
    def cross(a,b):
        return [a[(i+1)%3]*b[(i+2)%3]-a[(i+2)%3]*b[(i+1)%3] for i in range(3)]
    def dot(a,b):
        return sum(x*y for x,y in zip(a,b))
    for k in range(len(rows[0])-1):
        sections=[]
        for j,row in enumerate(rows):
            a,b=row[k:k+2]
            width=[y-x for x,y in zip(a,b)]
            radius=sqrt(dot(width,width))*.502
            if radius<.00001:
                neighbour=rows[1 if j==0 else -2]
                width=[y-x for x,y in zip(neighbour[k],neighbour[k+1])]
            axis=unit(width)
            centre=[(x+y)*.5 for x,y in zip(a,b)]
            radial=unit([x-m for x,m in zip(centre,mid)])
            along=unit(cross(axis,radial))
            thick=cross(along,axis)
            q=orient([[dot(frame[t],v) for v in (axis,thick,along)] for t in "uvw"])
            u,v,w=page.local(bone,centre)
            sections.append(dict(at=[u,v,w],rx=max(.0005,radius),ry=.00055,exponent=10,rotation=q))
        shape=dict(id=ident+"-"+str(k),kind="loft",bone=bone,swatch=sw,role="body",z=4,filled=True,tone=tone,sections=sections)
        for view in ALL:
            page.s._add(view,dict(shape))
