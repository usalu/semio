"""🕸️ Two padded posts, cord mesh, taped pocket and striped court antennas."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-80-study"
def net(s,columns,rows,stripes):
    f=Fig("volleyball-net-system","🪑️objects/volleyball-net-system",s,pen=.0013)
    def cord(t,b,p,q,r,c,m,l):f.path(t,b,[(*p,r),(*q,r)],c,m,l)
    def tape(t,b,y,v,z,w,c,l):f.slab(t,b,[(-.001,y),(.001,y),(.001,v),(-.001,v)],z,w,c,"canvas-polyester",l)
    for b,z in [("post-left",5.5),("post-right",-5.5)]:
        f.turned(b+"-shaft",b,[(0,0),(0,.057),(2.55,.057),(2.55,0)],"teal-flat","steel-coated",1.14)
        f.turned(b+"-pad",b,[(.02,0),(.02,.085),(1.91,.085),(1.95,.078),(1.95,0)],"burnt-orange-flat","padding-foam",1.15)
        f.turned(b+"-collar",b,[(2.385,0),(2.385,.076),(2.445,.076),(2.445,0)],"mustard-flat","steel-coated",1.16)
    cord("tension-cable","net-height",(0,2.418,-5.45),(0,2.418,5.45),.003,"teal-flat","steel-cable",1.05)
    cord("tie-rope","net-height",(0,1.455,-5.45),(0,1.455,5.45),.004,"teal-flat","mesh-cord",1.05)
    for k in range(columns+1):
        z=-4.75+9.50*k/columns
        if abs(z)<.31:
            for j,(y,v,b) in enumerate([(1.48,1.76,"net-height"),(1.76,2.06,"pocket"),(2.06,2.36,"net-height")]):
                cord(f"mesh-vertical-{k}-{j}",b,(0,y,z),(0,v,z),.004,"teal-flat","mesh-cord",1.08)
        else:cord("mesh-vertical-"+str(k),"net-height",(0,1.48,z),(0,2.36,z),.004,"teal-flat","mesh-cord",1.08)
    for k in range(rows+1):
        y=1.48+.88*k/rows
        if 1.76<=y<=2.06:
            for j,(z,w,b) in enumerate([(-4.75,-.30,"net-height"),(-.30,.30,"pocket"),(.30,4.75,"net-height")]):
                cord(f"mesh-horizontal-{k}-{j}",b,(0,y,z),(0,y,w),.004,"teal-flat","mesh-cord",1.09)
        else:cord("mesh-horizontal-"+str(k),"net-height",(0,y,-4.75),(0,y,4.75),.004,"teal-flat","mesh-cord",1.09)
    tape("head-tape","net-height",2.36,2.43,-4.75,4.75,"cream",1.12)
    tape("foot-tape","net-height",1.43,1.48,-4.75,4.75,"mustard-flat",1.12)
    for side,z in [("left",4.505),("right",-4.505)]:
        tape("side-tape-"+side,"net-height",1.43,2.43,z-.025,z+.025,"cream",1.13)
        b="antenna-"+side;h=1.8/stripes
        for k in range(stripes):
            y=1.43+h*k
            cord(b+"-stripe-"+str(k),b,(0,y,z),(0,y+h,z),.005,"burnt-orange-flat" if k%2 else "cream","grp-red" if k%2 else "grp-white",1.18)
    ch=decisions(("Padded uprights carry the mesh and two striped antennas.","Gepolsterte Pfosten tragen das Netz und zwei gestreifte Antennen."),("The central pocket follows the impact bone independently.","Die mittlere Netztasche folgt dem Aufprallgelenk."),(f"{columns} drawn mesh intervals across the court.",f"{columns} gezeichnete Maschenintervalle über die Feldbreite."),("Individual net knots are omitted.","Einzelne Netzknoten entfallen."))
    f.write(ch,ch,{"en":"Volleyball net system.","de":"Volleyballnetzanlage."} if s==50 else None)
if __name__=="__main__":
    net(50,94,9,18)
    net(100,62,7,12)
    net(200,40,5,8)
    net(500,24,3,6)
