"""🐴 Walking beam pump with curved horsehead, twin pitmans and opposed crank weights."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-77-study"
def pump(s,rungs,braces):
    f=Fig("oil-pumpjack","🏗️machinery/oil-pumpjack",s,pen=.004)
    def plate(t,b,xy,z,w,c,m,l):f.slab(t,b,xy,z,w,c,m,l)
    def box(t,b,x,u,y,v,z,w,c,m,l):plate(t,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    def pipe(t,b,a,c,m,l):f.path(t,b,a,c,m,l)
    box("foundation","base",-1.9,5.9,0,.30,-1.2,1.2,"cream","concrete",1.01)
    for k,z in enumerate([-.98,.82]):box("skid-rail-"+str(k),"skid",-1.60,5.60,.30,.55,z,z+.16,"teal-flat","painted-steel",1.04)
    box("skid-bed","skid",-1.60,5.60,.52,.56,-1,1,"burnt-orange-flat","painted-steel",1.06)
    for i,x in enumerate([-1.53,1.53]):
        for j,z in enumerate([-.87,.87]):
            pipe(f"samson-leg-{i}-{j}","post",[(x,.52,z,.115),(0,4.14,z*.22,.12)],"mustard-flat","painted-steel",1.11)
    if braces:
        for i,z in enumerate([-.77,.77]):
            pipe("brace-"+str(i),"post",[(-1.3,1.05,z,.048),(.58,2.77,z*.55,.048)],"burnt-orange-flat","painted-steel",1.12)
    box("saddle","post",-.16,.16,4.06,4.47,-.38,.38,"teal-flat","cast-iron",1.13)
    plate("beam","beam",[(-2.16,4.67),(2.83,4.64),(2.92,4.72),(2.92,5.10),(1.60,5.15),(0,5.23),(-2.16,5.13)],-.16,.16,"teal-flat","painted-steel",1.16)
    plate("centre-yoke","beam",[(-.21,4.70),(-.14,4.34),(.14,4.34),(.21,4.70)],-.23,.23,"burnt-orange-flat","cast-iron",1.17)
    plate("horsehead","horsehead",[(-2.02,4.66),(-2.16,4.13),(-2.85,3.38),(-2.97,3.39),(-2.97,4.46),(-2.92,4.88),(-2.80,5.42),(-2.54,5.41),(-2.02,5.10)],-.28,.28,"burnt-orange-flat","painted-steel",1.20)
    plate("gear-housing","gearbox",[(2,.72),(4.34,.72),(4.42,1.17),(4.31,1.49),(3.67,1.65),(3.04,2.27),(2.68,2.35),(2.28,2.19),(2.06,1.82)],-.42,.42,"mustard-flat","cast-iron",1.14)
    for j,z in enumerate([-.83,.83]):
        pipe("connecting-link-"+str(j),"pitman",[(2.70,4.4,z,.092),(2.70,1.75,z,.086)],"teal-flat","painted-steel",1.24)
        off=1 if z>0 else -1
        plate("crank-throw-"+str(j),"crank",[(2.40,1.62),(2.58,1.53),(3.82,1.53),(3.82,1.97),(2.58,1.97),(2.40,1.88)],min(off*.59,off*.75),max(off*.59,off*.75),"burnt-orange-flat","cast-iron",1.22)
        plate("counterweight-"+str(j),"crank",[(3.13,1.52),(3.38,1.09),(3.72,1.18),(3.82,1.45),(3.82,2.04),(3.66,2.38),(3.43,2.41),(3.14,1.95)],min(off*.43,off*.59),max(off*.43,off*.59),"teal-flat","cast-iron",1.21)
    box("tail-crosshead","pitman",2.57,2.83,4.24,4.61,-.87,.87,"burnt-orange-flat","cast-iron",1.25)
    pipe("motor","motor",[(4.9,.9,-.48,.265),(4.9,.9,.07,.265)],"teal-flat","motor-steel",1.15)
    plate("belt-cover","gearbox",[(3.37,1.13),(3.48,1.59),(3.73,1.78),(4.02,1.74),(5.09,1.06),(5.10,.80),(4.96,.62),(4.71,.66)],-1.13,-.93,"burnt-orange-flat","painted-steel",1.20)
    pipe("well-casing","base",[(-3,-1.30,0,.085),(-3,0,0,.085),(-3,.045,0,.20),(-3,.12,0,.20),(-3,.124,0,.112),(-3,.55,0,.112),(-3,.60,0,.095),(-3,.98,0,.095)],"teal-flat","cast-iron",1.10)
    pipe("flow-line","base",[(-2.99,.68,0,.056),(-2.00,.68,0,.056)],"burnt-orange-flat","painted-steel",1.11)
    pipe("rod","rod",[(-3,-.035,0,.025),(-3,3.36,0,.025)],"cream","chrome",1.14)
    for i in range(7):
        b="bridle-"+str(i+1)
        for j,z in enumerate([-.19,.19]):f.limb("rope-"+str(i)+"-"+str(j),b,[(0,0,.012,.012,2,z),(.324,0,.012,.012,2,z)],"teal-flat","painted-steel",1.27)
    for j,z in enumerate([.33,.68]):pipe("ladder-rail-"+str(j),"post",[(1.56,.60,z,.026),(.09,4.18,z,.026)],"burnt-orange-flat","painted-steel",1.16)
    for j,y in enumerate(rungs):
        x=1.56-(y-.60)*1.47/3.58
        pipe("rung-"+str(j),"post",[(x,y,.33,.022),(x,y,.68,.022)],"burnt-orange-flat","painted-steel",1.17)
    ch=decisions(("Walking-beam pump with tall Samson post and curved horsehead.","Tiefpumpe mit hohem Bock und gebogenem Pferdekopf."),("Two pitmans straddle the reducer and crank weights.","Zwei Pleuel flankieren Getriebe und Kurbelgewichte."),(f"{len(rungs)} ladder rungs.",f"{len(rungs)} Leitersprossen."),("Bearing bolts are omitted.","Lagerschrauben entfallen."))
    f.write(ch,ch,{"en":"Walking beam oil pump.","de":"Pferdekopfpumpe."} if s==50 else None)
if __name__=="__main__":
    pump(50,[.85,1.13,1.41,1.69,1.97,2.25,2.53,2.81,3.09,3.37,3.65,3.93],True)
    pump(100,[.88,1.27,1.66,2.05,2.44,2.83,3.22,3.61,4.0],True)
    pump(200,[.90,1.51,2.12,2.73,3.34,3.95],True)
    pump(500,[1.0,2.0,3.0,3.9],False)
