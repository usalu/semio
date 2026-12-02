"""🏀 Hinged playground standard with a bent orange rim and torn chain skirt."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-44-study"
def hoop(s,links,perfs,anchors):
    f=Fig("used-basketball-hoop","🪑️objects/used-basketball-hoop",s,pen={50:.012,100:.009,200:.007,500:.005}[s])
    f.board("weathered-plinth","footing",[(-.2,-.2),(.2,-.2),(.2,.2),(-.2,.2)],0,.060,"cream","concrete-weathered",1.01)
    f.board("anchor-plate","footing",[(-.150,-.145),(.15,-.145),(.15,.145),(-.150,.145)],.06,.08,"brown-black","steel-galvanised-rusty",1.05)
    for i,(x,z) in enumerate(anchors):
        f.orb("anchor-"+str(i),"footing",(x,.084,z),(.017,.014,.017),"mustard-flat","steel-galvanised-rusty",1.08)
    f.path("pivot-pin","hinge",[(.12,.095,-.10,.009),(.12,.095,.10,.009)],"mustard-flat","steel-galvanised-rusty",1.13)
    f.turned("pole","pole",[(0,0),(0,.077),(.035,.077),(.046,.057),(3.54,.057),(3.56,.053),(3.56,0)],"teal-flat","steel-powder-coated",1.17)
    f.run("outreach","arm",[(.048,3.55,.038,.038,5),(1.218,3.55,.039,.039,5)],"teal-flat","steel-powder-coated",1.21)
    f.path("diagonal-brace","arm",[(.035,2.749,0,.023),(.91,3.525,0,.023)],"mustard-flat","steel-galvanised-rusty",1.20)
    f.board("backboard","board",[(0,-.6),(.9,-.6),(.9,.6),(0,.6)],-.004,0,"cream","steel-perforated",1.31)
    for i,(left,right,lo,hi) in enumerate([(-.6,.6,0,.028),(-.6,.6,.872,.9),(-.6,-.574,.028,.872),(.574,.6,.028,.872),(-.281,.281,.154,.172),(-.281,.281,.569,.587),(-.281,-.264,.172,.569),(.264,.281,.172,.569)]):
        f.board("target-frame-"+str(i),"board",[(lo,left),(hi,left),(hi,right),(lo,right)],-.009,-.004,"burnt-orange-flat","steel-powder-coated",1.34)
    for row in range(perfs):
        for j in range(6):
            f.orb(f"perforation-{row}-{j}","board",(1.264,3.02+row*.16,-.50+j*.20),(.001,.007,.007),"teal-flat","steel-perforated",1.35)
    f.run("spring-plate","ring",[(1.256,3.039,.042,.062,8),(1.417,3.033,.014,.048,8)],"burnt-orange-flat","steel-ring-painted",1.46)
    n=32 if s<=100 else 18
    pts=[(1.633+.233*math.cos(2*math.pi*i/n),3.028-.009*math.cos(2*math.pi*i/n),.233*math.sin(2*math.pi*i/n),.0095) for i in range(n+1)]
    f.path("orange-rim","ring",pts,"burnt-orange-flat","steel-ring-painted",1.52,n=4)
    for i in range(links):
        a=2*math.pi*i/links
        def at(b,r,y):return (1.633+r*math.cos(b),y,r*math.sin(b),.0045 if s<=100 else .007)
        f.path("chain-"+str(i),"net",[at(a,.227,3.017),at(a+.14,.206,2.93),at(a,.183,2.86),at(a+.11,.167,2.77),at(a,.149,2.64 if i!=links-1 else 2.537)],"brown-black","chain-galvanised",1.45)
        if i%3!=1:
            f.path("mesh-link-"+str(i),"net",[at(a,.183,2.86),at(a+.23,.170,2.79),at(a+2*math.pi/links,.15,2.64)],"mustard-flat","chain-galvanised",1.47)
    ch=decisions(("Counterbraced outdoor basketball standard with a painted rectangular target.","Abgestrebter Freiplatzkorb mit rechteckiger Zielmarkierung."),("The hinged post carries the high backboard, tilted ring and ragged chain net.","Der klappbare Pfosten trägt Brett, geneigten Ring und ausgefranstes Kettennetz."),(f"{links} hanging chain strands.",f"{links} hängende Kettenstränge."),("Individual links merge into zigzag strands.","Einzelne Glieder sind zu gezackten Strängen zusammengefasst."))
    f.write(ch,ch,{"en":"Used hinged chain-net basketball hoop.","de":"Gebrauchter klappbarer Basketballkorb mit Kettennetz."} if s==50 else None)
if __name__=="__main__":
    hoop(50,12,5,[(-.11,-.11),(-.11,.11),(.11,-.11),(.11,.11)])
    hoop(100,10,3,[(-.11,-.11),(.11,.11)])
    hoop(200,8,0,[(-.11,-.11),(.11,.11)])
    hoop(500,6,0,[])
