"""🪨 Eight yard-stored granite kerbs, a scissor grab and an empty concrete setting bed."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-66-study"
def kerbs(s,bevel,scars,chainN,cheek):
    f=Fig("reclaimed-granite-kerbs","🧱️components/reclaimed-granite-kerbs",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for j,x in enumerate([.200,.600]):
        box("timber-bearer-"+str(j),"bearers",x-.050,x+.050,0,.100,-.9375,.0125,"mustard-flat","softwood",1.04)
        box("separator-"+str(j),"battens",x-.040,x+.040,.400,.450,-.8875,-.0375,"mustard-flat","softwood",1.09)
    lengths=[1.20,.95,1.10,.85,1.00,1.15,.80,1.10]
    for i,span in enumerate(lengths):
        tag="kerb-"+str(i+1)
        z=-.7625+.200*(i%4);y=.100 if i<4 else .450
        f.run(tag+"-stone",tag,[(0,y+.150,.145,.070,9),(bevel,y+.150,.150,.075,10),(span-bevel,y+.150,.150,.075,10),(span,y+.146,.142,.070,9)],"teal-flat" if i%3 else "brown-black","granite",1.13+i*.002,zc=z)
        if i in scars:f.slab("old-bedding-"+str(i),tag,[(span*.20,y),(span*.27,y-.017),(span*.41,y-.020),(span*.47,y-.009),(span*.45,y+.002)],z-.052,z+.043,"cream","old-mortar",1.17)
    box("setting-bed","bed",-.950,2.300,0,.200,.4875,.9375,"cream","bed-concrete",1.04)
    box("back-haunch","bed",-.950,2.300,.200,.350,.7875,.9375,"mustard-flat","bed-concrete",1.05)
    box("stop-plate","clamp",.440,.560,.750,.765,-.818,-.707,"mustard-flat","clamp-steel",1.20)
    for side,sgn in [("a",-1),("b",1)]:
        b="clamp-arm-"+side
        f.path("grab-arm-"+side,b,[(.5,.762,-.7625+sgn*.104,.012),(.5,.930,-.7625,.014),(.5,1.091,-.7625-sgn*.103,.012)],"burnt-orange-flat","clamp-steel",1.21)
        f.path("upper-link-"+side,b,[(.5,1.091,-.7625-sgn*.103,.009),(.5,1.228,-.7625,.010)],"mustard-flat","clamp-steel",1.22)
        box("clamp-pad-"+side,b,.425,.575,.620,.780,-.7625+sgn*.091-.006,-.7625+sgn*.091+.006,"brown-black","grip-rubber",1.23)
    f.run("pivot-pin","clamp",[(.460,.930,.0125,.0125,2),(.540,.930,.0125,.0125,2)],"mustard-flat","clamp-steel",1.23,zc=-.7625)
    box("hanger-eye","clamp",.485,.515,1.200,1.310,-.793,-.732,"burnt-orange-flat","clamp-steel",1.22)
    step=.614/chainN
    for j in range(chainN):
        y=1.267+step*j
        for half in [0,1]:
            pts=[(.5+(.011 if j%2==0 else .004)*math.sin(math.pi*(half+k/6)),y+step*.5+step*.50*math.cos(math.pi*(half+k/6)),-.7625+(.011 if j%2 else .004)*math.sin(math.pi*(half+k/6)),.003) for k in range(7)]
            f.path("link-"+str(j)+"-"+str(half),"sling",pts,"brown-black","clamp-steel",1.24)
    for half in [0,1]:
        pts=[(.5+.037*math.sin(math.pi*(half+k/8)),1.938+.062*math.cos(math.pi*(half+k/8)),-.7625,.006) for k in range(9)]
        f.path("master-link-"+str(half),"sling",pts,"burnt-orange-flat","clamp-steel",1.25)
    if cheek:f.path("grab-stem","clamp",[(.50,.765,-.7625,.010),(.50,.924,-.7625,.010)],"teal-flat","clamp-steel",1.20)
    ch=decisions(("Eight reclaimed kerbs in two lifts on timber and an empty kerb bed.","Acht wiedergewonnene Borde in zwei Lagen auf Holz neben dem leeren Bordbett."),("The worn granite heads, bedding remnants and scissor clamp distinguish the stored pieces.","Abgegriffene Granitköpfe, Bettungsreste und Scherengreifer kennzeichnen die gelagerten Steine."),(f"{chainN} chain links.",f"{chainN} Kettenglieder."),("Individual hammer marks are omitted.","Einzelne Stockhiebe entfallen."))
    f.write(ch,ch,{"en":"Reclaimed granite kerbs with clamp.","de":"Wiedergewonnene Granitborde mit Greifer."} if s==50 else None)
if __name__=="__main__":
    kerbs(50,.014,[0,2,4,5,7],13,True)
    kerbs(100,.017,[0,2,4,7],9,True)
    kerbs(200,.021,[0,4],6,False)
    kerbs(500,.026,[4],4,False)
