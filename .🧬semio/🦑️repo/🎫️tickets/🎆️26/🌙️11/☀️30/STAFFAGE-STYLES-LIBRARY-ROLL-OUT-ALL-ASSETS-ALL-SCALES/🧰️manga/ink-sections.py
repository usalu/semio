"""🖋️ Serialize hand-plotted manga sections in millimetres. Every coordinate lives in the asset sheet."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())
SCALES=["50","100","200","500"]
AUTHOR="semio manga atelier (Astra)"
CREATED="2026-12-01"
SWATCH={"W":"white","K":"black","L":"tone-light","D":"tone-dark"}
def bilingual_decisions(notes, proportion, omitted):
    return {s:{"essence":text(*v),"simplified":text(*v),"proportions":text(*proportion),"omitted":text(*omitted)} for s,v in zip(SCALES,notes)}
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body"):
    """📐 A section lists centre X/Y/Z and two half widths in world millimetres of the rest rig."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    depth=tuple(max(row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows) for a in (2,0,1))
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=depth,material=material,role=role)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture"):
    """🖌️ The two endpoints each give the centre and ink radius in millimetres."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    depth=tuple(max(a[i]+r,b[i]+t) for i in (2,0,1))
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=depth,material=material,role=role)

def plates(k,s,materials,table):
    """🗂️ Read one sheet of explicit sections. Paired bone names carry an asterisk."""
    for row in table.strip().splitlines():
        limits,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if limits!="all" and s not in limits.split("/"):
            continue
        axis,_,exponent=axis.partition("/")
        sides=(("l",1),("r",-1)) if "*" in bone else (("",1),)
        for suffix,sign in sides:
            name=id+"-"+suffix if suffix else id
            profile(k,name,bone.replace("*",suffix),ink,axis,materials[int(slot)],sections,sign,exp=float(exponent or 3))
