"""🕳️ Reclaimed prestressed plank with six longitudinal voids, cut strand ends and four hinged lifting bails."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-66-study"
def plank(s,segments,groutRuns,ends,eye):
    f=Fig("reclaimed-hollow-core-slab","🧱️components/reclaimed-hollow-core-slab",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    def longitudinal(tag,zy,col,mat,z):
        local=[(y-.2,l) for l,y in zy]
        f.shape(kit.VIEWS,{**f.base(tag,"slab",col,z,"body"),"kind":"poly","points":kit.pts(local),"closed":True,"solid":{"kind":"extruded","sweep":"u","z0":0,"z1":6}})
        f.solid(tag,"extrude","slab",col,mat,"body",{"profile":kit.pts(local),"plane":"yz","from":0,"to":6})
    for j,c in enumerate([-.490,-.294,-.098,.098,.294,.490]):
        l=c-.098 if j else -.598
        r=c+.098 if j!=5 else .598
        arch=[(c+.071*math.cos(math.pi*(1-i/segments)),.201+.071*math.sin(math.pi*i/segments)) for i in range(segments+1)]
        inv=[(z,.402-y) for z,y in arch]
        longitudinal("crown-"+str(j),[(l,.300),(l,.201),*arch,(r,.201),(r,.300)],"cream","concrete",1.14)
        longitudinal("soffit-"+str(j),[(l,.101),(l,.201),*inv,(r,.201),(r,.101)],"cream","concrete",1.13)
    box("painted-soffit","slab",0,6,.100,.102,-.598,.598,"teal-flat","soffit-paint",1.15)
    for i,z in enumerate(ends):
        for j,(a,b) in enumerate([(-.0015,.0025),(5.9975,6.0015)]):f.run("strand-"+str(i)+str(j),"slab",[(a,.140,.006,.006,2),(b,.140,.006,.006,2)],"brown-black","strand",1.18,zc=z)
    for i,(a,b,z) in enumerate(groutRuns):f.slab("edge-grout-"+str(i),"slab",[(a,.162),(b-.026,.165),(b,.230),(b-.033,.269),(a+.05,.260)],z-.006,z+.006,"mustard-flat","grout",1.19)
    for tag,x in [("a",.600),("b",5.400)]:
        bearer=.450 if tag=="a" else 5.550
        box("timber-"+tag,"bearer-"+tag,bearer-.050,bearer+.050,0,.100,-.700,.700,"mustard-flat","softwood",1.10)
        for side,z in [("l",.475),("r",-.475)]:
            f.stack("washer-"+tag+side,"slab",[(.300,x,.050,.050,2),(.311,x,.050,.050,2)],"teal-flat","lifting-steel",1.21,zc=z)
            box("bolt-block-"+tag+side,"slab",x-.035,x+.035,.310,.350,z-.034,z+.034,"burnt-orange-flat","lifting-steel",1.22)
            sign=1 if tag=="a" else -1
            f.path("bail-"+tag+side,"bail-"+tag+"-"+side,[(x+sign*u,.360,z+d,.010) for u,d in eye],"teal-flat","lifting-steel",1.23)
    for sh in f.views["plan"]:
        if sh["id"]=="painted-soffit":sh["z"]=1.09
    ch=decisions(("Prestressed floor plank with six open cores on two bearers.","Spannbetondiele mit sechs offenen Hohlkammern auf zwei Unterlegern."),("All six cores run through the slab, with remnants of joint grout and four folding bails.","Alle sechs Kammern verlaufen durch die Platte, mit Vergussresten und vier klappbaren Hebebügeln."),(f"{segments} segments per half core.",f"{segments} Segmente je Kammerhälfte."),("Individual strand wires are omitted.","Einzelne Litzendrähte entfallen."))
    f.write(ch,ch,{"en":"Reclaimed prestressed hollow-core plank.","de":"Wiedergewonnene Spannbeton-Hohlplatte."} if s==50 else None)
if __name__=="__main__":
    plank(50,9,[(.52,1.08,-.595),(2.60,3.30,.595),(4.36,5.08,-.595)],[-.38,-.19,0,.19,.38],[(0,-.025),(.049,-.025),(.071,-.014),(.075,0),(.071,.014),(.049,.025),(0,.025)])
    plank(100,7,[(.55,1.07,-.595),(2.61,3.30,.595),(4.38,5.07,-.595)],[-.38,-.19,0,.19,.38],[(0,-.025),(.052,-.025),(.075,-.008),(.075,.008),(.052,.025),(0,.025)])
    plank(200,5,[(.58,1.06,-.595),(2.62,3.28,.595)],[-.38,0,.38],[(0,-.025),(.051,-.025),(.075,0),(.051,.025),(0,.025)])
    plank(500,3,[(2.64,3.26,.595)],[],[(0,-.025),(.058,-.024),(.074,0),(.058,.024),(0,.025)])
