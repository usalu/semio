"""🏗️ Insulated wall cut, projecting balcony plate, thermal break and base-plated steel balustrade."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-63-study"
def balcony(s,nose,pickets,anchors,breakZ):
    f=Fig("cantilever-balcony","🧱️components/cantilever-balcony",s,pen={50:.0044,100:.0035,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    f.slab("concrete-plate","slab",nose,-.500,.500,"cream","concrete",1.14)
    box("wall-core","slab",-.300,-.120,0,1.300,-.500,.500,"burnt-orange-flat","concrete",1.10)
    box("insulation-return","slab",-.120,-.020,.200,1.300,-.500,.500,"mustard-flat","mineral-wool",1.11)
    box("render","slab",-.020,0,.200,1.300,-.500,.500,"cream","render",1.12)
    box("thermal-break","slab",-.120,0,0,.200,-.500,.500,"teal-flat","break-module",1.13)
    for i,z in enumerate(breakZ):
        f.path("steel-link-"+str(i),"slab",[(-.119,.158,z,.005),(-.003,.158,z,.005)],"brown-black","steel",1.14)
    box("bedding","railing",1.300,1.460,.186,.193,-.080,.080,"cream","concrete",1.15)
    box("post-foot","railing",1.305,1.455,.192,.205,-.075,.075,"burnt-orange-flat","steel",1.17)
    for j,(x,z) in enumerate(anchors):
        f.stack("base-nut-"+str(j),"railing",[(.205,x,.012,.012,4),(.215,x,.012,.012,4)],"mustard-flat","steel",1.18,zc=z)
    box("upright","railing",1.355,1.405,.204,1.174,-.025,.025,"teal-flat","steel",1.20)
    f.path("rail-stub","railing",[(1.380,1.174,0,.014),(1.380,1.232,0,.014)],"teal-flat","steel",1.21)
    f.path("handrail","railing",[(1.380,1.249,-.500,.030),(1.380,1.249,.500,.030)],"burnt-orange-flat","steel",1.24)
    for tag,y in [("bottom",.264),("upper",1.134)]:
        box(tag+"-chord","railing",1.360,1.400,y-.005,y+.005,-.500,.500,"teal-flat","steel",1.21)
    for j,z in enumerate(pickets):
        box("picket-"+str(j),"railing",1.374,1.386,.269,1.130,z-.006,z+.006,"teal-flat","steel",1.20)
    ch=decisions(("Steel balcony guard on a cantilevered concrete slab.","Stahlgeländer auf auskragender Betonplatte."),("The thermal break is visible at the junction between slab and insulated wall.","Der thermische Trennkörper bleibt am Anschluss zwischen Platte und gedämmter Wand sichtbar."),(f"{len(pickets)} vertical pickets.",f"{len(pickets)} senkrechte Füllstäbe."),("Fine concrete pores are omitted.","Feine Betonporen entfallen."))
    f.write(ch,ch,{"en":"Cantilever balcony and insulated wall connection.","de":"Kragbalkon mit gedämmtem Wandanschluss."} if s==50 else None)
if __name__=="__main__":
    balcony(50,[(0,0),(1.486,0),(1.500,.014),(1.500,.189),(1.490,.200),(0,.200)],[-.446,-.339,-.232,-.126,.126,.232,.339,.446],[(1.325,-.054),(1.435,-.054),(1.325,.054),(1.435,.054)],[-.410,-.245,-.080,.080,.245,.410])
    balcony(100,[(0,0),(1.484,0),(1.500,.016),(1.500,.187),(1.487,.200),(0,.200)],[-.446,-.339,-.232,-.126,.126,.232,.339,.446],[(1.327,-.053),(1.433,.053)],[-.390,-.130,.130,.390])
    balcony(200,[(0,0),(1.481,0),(1.500,.019),(1.500,.200),(0,.200)],[-.428,-.284,-.140,.140,.284,.428],[],[-.300,.300])
    balcony(500,[(0,0),(1.477,0),(1.500,.023),(1.500,.200),(0,.200)],[-.396,-.185,.185,.396],[],[])
