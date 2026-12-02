"""🔴 Three red heating expansion vessels in a wire-sided returnable pallet cage."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-72-study"
def vessels(s,spacing,belts,knuckle):
    f=Fig("used-expansion-vessels","🧱️components/used-expansion-vessels",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    metal="galvanised-weathered"
    for j,x in enumerate([0,1.12]):
        for k,z in enumerate([-.4175,.2975]):box("stack-foot-"+str(j)+str(k),"cage",x,x+.12,0,.105,z,z+.12,"mustard-flat",metal,1.01)
    box("base-deck","cage",0,1.24,.105,.17,-.4175,.4175,"teal-flat",metal,1.02)
    for j,x in enumerate([0,1.20]):
        for k,z in enumerate([-.4175,.3775]):box("corner-post-"+str(j)+str(k),"cage",x,x+.04,.17,.97,z,z+.04,"teal-flat",metal,1.22)
        box("cage-end-"+str(j),"cage",x,x+.04,.93,.97,-.4175,.4175,"teal-flat",metal,1.23)
    for j,z in enumerate([-.4175,.3775]):box("top-side-"+str(j),"cage",0,1.24,.93,.97,z,z+.04,"teal-flat",metal,1.23)
    for j,z in enumerate([-.399,.397]):
        for k,x in enumerate(spacing):box("grid-side-"+str(j)+str(k),"cage",x,x+.006,.17,.93,z,z+.006,"teal-flat","mesh-wire",1.20 if j else 1.07)
        for k,y in enumerate([.35,.55,.75]):box("side-wire-"+str(j)+str(k),"cage",.04,1.20,y,y+.006,z,z+.006,"teal-flat","mesh-wire",1.20 if j else 1.07)
    for j,x in enumerate([.019,1.217]):
        for k,z in enumerate([-.29,-.15,0,.15,.29]):box("end-mesh-"+str(j)+str(k),"cage",x,x+.005,.17,.93,z,z+.005,"teal-flat","mesh-wire",1.20 if j else 1.07)
    for b,x,z,y0,y1,r in [("vessel-80",.29,-.130,.214,.736,.240),("vessel-50",.75,.165,.225,.6736,.204),("vessel-35",1,-.185,.205,.620,.177)]:
        h=y1-y0
        f.stack(b+"-shell",b,[(y0,x,.12*r,.12*r,2),(y0+.08*h,x,.63*r,.63*r,2),(y0+knuckle*h,x,.94*r,.94*r,2),(y0+.32*h,x,r,r,2),(y1-.32*h,x,r,r,2),(y1-knuckle*h,x,.94*r,.94*r,2),(y1-.08*h,x,.63*r,.63*r,2),(y1,x,.12*r,.12*r,2)],"burnt-orange-flat","powder-red",1.14,zc=z)
        for k,t in enumerate([.4,2.50,4.59]):
            xx=x+r*.58*math.cos(t);zz=z+r*.58*math.sin(t)
            box(b+"-foot-"+str(k),b,xx-.020,xx+.020,.170,y0+.074,zz-.017,zz+.017,"burnt-orange-flat","powder-red",1.12)
        f.path(b+"-gas-valve",b,[(x,y1-.004,z,.014),(x,y1+.028,z,.014)],"mustard-flat","pa-cap",1.17)
        if belts:f.stack(b+"-weld",b,[(y0+h*.49,x,r+.002,r+.002,2),(y0+h*.51,x,r+.002,r+.002,2)],"mustard-flat","powder-red",1.16,zc=z)
    box("wall-clip","vessel-35",.969,1.032,.39,.45,-.371,-.361,"teal-flat","galvanised-strap",1.17)
    for shape in f.views["plan"]:
        if shape["id"].endswith("-weld"):shape["z"]=1.13
    ch=decisions(("Three red diaphragm vessels of different capacities sit within a galvanised wire cage.","Drei rote Membrangefäße verschiedener Größe stehen in einem verzinkten Gitterbehälter."),("Each vessel retains its feet and gas cap. The smallest carries the wall clip.","Jedes Gefäß behält Füße und Gaskappe. Das kleinste trägt die Wandhalterung."),(f"{len(spacing)} upright side wires per cage face.",f"{len(spacing)} senkrechte Seitendrähte je Käfigseite."),("Small paint chips are omitted.","Kleine Lackabplatzer entfallen."))
    f.write(ch,ch,{"en":"Used heating expansion vessels.","de":"Gebrauchte Heizungsausdehnungsgefäße."} if s==50 else None)
if __name__=="__main__":
    vessels(50,[.12,.22,.32,.42,.52,.62,.72,.82,.92,1.02,1.12],True,.21)
    vessels(100,[.14,.30,.46,.62,.78,.94,1.10],True,.22)
    vessels(200,[.20,.41,.62,.83,1.04],True,.23)
    vessels(500,[.31,.62,.93],False,.24)
