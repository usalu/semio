"""🚿 Four-zone jacketed storage cylinder with a domed cap and a working thermometer."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-57-study"
def tank(s,dome,n,ticks,labels):
    f=Fig("hot-water-cylinder","🔌️appliances/hot-water-cylinder",s,pen={50:.0075,100:.0055,200:.004,500:.003}[s])
    for side,x in [("left",-.250),("right",.250)]:
        f.stack("foot-"+side,"base",[(0,x,.025,.025,2),(.045,x,.025,.025,2)],"brown-black","cap-plastic",1.01)
    f.stack("base-ring","base",[(.04,0,.276,.276,2),(.052,0,.28,.28,2),(.065,0,.28,.28,2)],"brown-black","powder-steel",1.04)
    for k,y,col in [("4",.060,"teal-flat"),("3",.390,"teal-flat"),("2",.720,"mustard-flat"),("1",1.050,"burnt-orange-flat")]:
        b="zone-"+k
        f.stack("jacket-"+k,b,[(y,0,.294,.294,2),(y+.008,0,.30,.30,2),(y+.324,0,.30,.30,2),(y+.33,0,.294,.294,2)],col,"foam-jacket",1.09)
        f.stack("jacket-welt-"+k,b,[(y+.319,0,.299,.299,2),(y+.324,0,.302,.302,2),(y+.329,0,.299,.299,2)],"cream","powder-steel",1.10)
    f.stack("top-dome","cap",dome,"cream","cap-plastic",1.12)
    for i,(sg,y) in enumerate([(-1,1.1977),(-1,.7852),(-1,.1893),(1,.760),(1,.260)]):
        f.path("brass-port-"+str(i),"connections",[(sg*.279,y,0,.012),(sg*.330,y,0,.012)],"mustard-flat","brass",1.14)
        f.run("union-"+str(i),"connections",[(x,y,.019,.016,5) for x in sorted([sg*.304,sg*.320])],"burnt-orange-flat","brass",1.15)
    for name,y,r,lo,hi,col,mat,z in [("access-cover",.230,.080,-.310,-.269,"burnt-orange-flat","powder-steel",1.16),("gauge-rim",.885,.051,-.310,-.270,"brown-black","powder-steel",1.17),("dial",.885,.044,-.3102,-.308,"cream","window-glass",1.19)]:
        pts=[(r*math.cos(math.tau*j/n),y+r*math.sin(math.tau*j/n)) for j in range(n)]
        f.slab(name,"base",pts,lo,hi,col,mat,z)
    for i in range(ticks):
        a=math.pi*(.10+.80*i/max(1,ticks-1))
        f.path("tick-"+str(i),"base",[(.030*math.cos(a),.885+.030*math.sin(a),-.310,.0015),(.039*math.cos(a),.885+.039*math.sin(a),-.310,.0015)],"brown-black","powder-steel",1.21)
    f.path("thermometer-needle","needle",[(0,.885,-.310,.002),(.024,.906,-.310,.0015)],"burnt-orange-flat","powder-steel",1.22)
    if labels:f.slab("nameplate","zone-3",[(-.091,.484),(.091,.484),(.091,.563),(-.091,.563)],-.301,-.284,"cream","powder-steel",1.17)
    ch=decisions(("Free-standing insulated cylinder with four jacket bands and a domed cap.","Freistehender, gedämmter Speicher mit vier Mantelzonen und gewölbter Haube."),("Five brass side stubs flank the thermometer and inspection cover.","Fünf seitliche Messingstutzen flankieren Thermometer und Revisionsdeckel."),(f"{ticks} thermometer ticks.",f"{ticks} Thermometerstriche."),("Small rating-plate text is omitted.","Kleine Typenschildschrift entfällt."))
    f.write(ch,ch,{"en":"Insulated hot-water storage cylinder.","de":"Gedämmter Warmwasserspeicher."} if s==50 else None)
if __name__=="__main__":
    tank(50,[(1.380,0,.297,.297,2),(1.392,0,.300,.300,2),(1.422,0,.278,.278,2),(1.454,0,.205,.205,2),(1.476,0,.096,.096,2),(1.480,0,.019,.019,2)],24,7,True)
    tank(100,[(1.380,0,.297,.297,2),(1.395,0,.300,.300,2),(1.430,0,.262,.262,2),(1.464,0,.173,.173,2),(1.480,0,.020,.020,2)],20,5,True)
    tank(200,[(1.380,0,.297,.297,2),(1.399,0,.300,.300,2),(1.448,0,.224,.224,2),(1.480,0,.023,.023,2)],16,3,False)
    tank(500,[(1.380,0,.298,.298,2),(1.403,0,.300,.300,2),(1.453,0,.211,.211,2),(1.480,0,.025,.025,2)],12,1,False)
