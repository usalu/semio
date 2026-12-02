"""🧱 Cavity wall with brick piers, precast lintel leaves, plastered reveals and a projecting sill."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-64-study"
def wall(s,outerPitch,brickPitch,innerPitch,ties,drip):
    f=Fig("masonry-wall-with-lintel","🧱️components/masonry-wall-with-lintel",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    regions=[("sill",0,3,0,.83333),("left-pier",0,.870,.83333,2.25),("right-pier",2.13,3,.83333,2.25),("left-bearing",0,.625,2.25,2.50),("right-bearing",2.375,3,2.25,2.50),("crown",0,3,2.50,2.75)]
    for tag,a,b,lo,hi in regions:
        box(tag+"-pointing","wall",a,b,lo,hi,-.2195,-.1075,"cream","mortar",1.14)
        box(tag+"-wool","wall",a,b,lo,hi,-.1075,.0325,"mustard-flat","wool",1.13)
        box(tag+"-inner","wall",a,b,lo,hi,.0325,.2075,"cream","block",1.12)
        box(tag+"-plaster","wall",a,b,lo,hi,.2075,.2225,"cream","plaster",1.14)
        rows=max(1,round((hi-lo)/outerPitch))
        rowH=(hi-lo)/rows
        for row in range(rows):
            y=lo+row*rowH
            x=a-brickPitch*.5 if row%2 else a
            j=0
            while x<b-.002:
                x0=max(a,x)+(.002 if x>a else 0)
                x1=min(b,x+brickPitch)-(.002 if x+brickPitch<b else 0)
                if x1>x0+.003:box(tag+"-brick-"+str(row)+"-"+str(j),"wall",x0,x1,y+.006,y+rowH,-.2225,-.218,"burnt-orange-flat","brick",1.20)
                x+=brickPitch
                j+=1
        for j in range(1,round((hi-lo)/innerPitch)):box(tag+"-block-joint-"+str(j),"wall",a,b,lo+j*innerPitch,lo+j*innerPitch+.004,.031,.208,"mustard-flat","mortar",1.14)
    box("outer-lintel","lintel",.625,2.375,2.250,2.500,-.2225,-.0475,"teal-flat","concrete",1.21)
    box("lintel-insulation","lintel",.625,2.375,2.250,2.500,-.0475,.0325,"mustard-flat","wool",1.18)
    box("inner-lintel","lintel",.625,2.375,2.250,2.500,.0325,.2075,"cream","concrete",1.19)
    for k,x in enumerate([.855,2.130]):box("reveal-"+str(k),"wall",x,x+.015,.9167,2.235,.0325,.2075,"cream","plaster",1.18)
    box("soffit","lintel",.855,2.145,2.235,2.250,.0325,.2075,"cream","plaster",1.18)
    f.slab("sill","sill",[(.870,.83333),(2.130,.83333),(2.130,.91666),(.870,.91666)],-.2725,-.0475,"mustard-flat","concrete",1.21)
    if drip:box("sill-edge","sill",.870,2.130,.838,.848,-.273,-.271,"teal-flat","concrete",1.22)
    for j,(x,y) in enumerate(ties):f.path("wall-tie-"+str(j),"wall",[(x,y,-.171,.002),(x,y,.081,.002)],"teal-flat","tie-steel",1.13)
    ch=decisions(("Two-leaf insulated masonry wall around a window opening.","Zweischalige gedämmte Mauerwerkswand mit Fensteröffnung."),("The two lintels, sill, jambs and offset facing bond remain readable around the opening.","Beide Stürze, Sohlbank, Laibungen und versetzter Sichtverband bleiben an der Öffnung lesbar."),(f"Drawn facing-brick module {brickPitch:.2f} m.",f"Gezeichnetes Verblenderformat {brickPitch:.2f} m."),("Individual mortar pores are omitted.","Einzelne Mörtelporen entfallen."))
    f.write(ch,ch,{"en":"Masonry wall with precast lintels.","de":"Mauerwerkswand mit Fertigteilstürzen."} if s==50 else None)
if __name__=="__main__":
    wall(50,.08333,.250,.250,[(.25,1.008),(.750,1.508),(2.250,1.758),(2.750,1.258)],True)
    wall(100,.125,.375,.327,[(.38,1.010),(2.61,1.510)],True)
    wall(200,.220,.540,.480,[(.46,1.260),(2.55,1.260)],False)
    wall(500,.375,.800,.660,[],False)
