"""🧥 Worn bentwood hall tree with a broken lower hook and a chrome replacement peg."""
from math import cos,sin,pi
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-36-study"

def halltree(s,scuffs,collars,tagged):
    f=Fig("used-coat-stand","🛋️furniture/used-coat-stand",s,pen={50:.023,100:.018,200:.013,500:.009}[s])
    wood="beech-stained";b="stand"
    f.slab("moving-blanket","blanket",[(-.350,.004),(-.346,0),(.343,0),(.350,.007),(.348,.042),(.339,.045),(-.340,.041),(-.350,.035)],-.280,.280,"teal-flat","blanket-polyester",1.77)
    f.stack("turned-shaft",b,[(.117,0,.032,.032,2),(.164,0,.041,.041,2),(.242,0,.035,.035,2),(.402,0,.027,.027,2),(1.322,0,.023,.023,2),(1.401,0,.029,.029,2),(1.702,0,.027,.027,2),(1.797,0,.032,.032,2),(1.834,0,.020,.020,2),(1.862,0,.031,.031,2),(1.889,0,.013,.013,2)],"burnt-orange-flat",wood,2.13)
    for i,t in enumerate([pi*.25,pi*.75,pi*1.25,pi*1.75]):
        dx=cos(t);dz=sin(t)
        f.path("bent-foot-"+str(i),b,[(dx*r,y,dz*r,w) for r,y,w in [(.021,.710,.019),(.035,.643,.019),(.062,.502,.020),(.111,.333,.022),(.185,.174,.022),(.263,.093,.019),(.324,.058,.018),(.334,.057,.015)]],"burnt-orange-flat",wood,2.20,slender=True)
    for i in range(8):
        arc=[]
        for j in range(5):
            t=pi*(i+j/4)/4;arc.append((.189*cos(t),.443,.189*sin(t),.009))
        f.path("umbrella-ring-"+str(i),b,arc,"mustard-flat",wood,2.24,slender=True)
    for i,t in enumerate([0,pi*.5,pi,pi*1.5]):
        dx=cos(t);dz=sin(t)
        f.path("outer-hook-"+str(i),b,[(dx*r,y,dz*r,w) for r,y,w in [(.019,1.725,.013),(.041,1.681,.013),(.086,1.591,.012),(.148,1.526,.012),(.213,1.505,.012),(.259,1.526,.012),(.283,1.575,.012),(.287,1.639,.011),(.279,1.706,.009)]],"burnt-orange-flat",wood,2.30,slender=True)
        f.orb("round-tip-"+str(i),b,(dx*.279,1.708,dz*.279),(.014,.017,.014),"mustard-flat","beech-worn",2.36,steps=8)
    for i,t in enumerate([pi*.25,pi*.75,pi*1.75]):
        dx=cos(t);dz=sin(t)
        f.path("short-hook-"+str(i),b,[(dx*r,y,dz*r,w) for r,y,w in [(.018,1.559,.010),(.052,1.510,.010),(.093,1.438,.011),(.133,1.414,.011),(.166,1.433,.011),(.173,1.485,.009)]],"mustard-flat","beech-worn",2.34,slender=True)
    f.path("broken-stump",b,[(-.013,1.570,-.013,.011),(-.035,1.564,-.035,.010),(-.052,1.557,-.052,.008)],"mustard-flat","beech-worn",2.38,slender=True)
    f.path("chrome-repair-peg",b,[(-.016,1.459,-.016,.005),(-.044,1.448,-.044,.006),(-.063,1.465,-.063,.006),(-.067,1.486,-.067,.005)],"cream","chrome-zinc",2.39,slender=True)
    f.orb("peg-end",b,(-.067,1.488,-.067),(.007,.007,.007),"mustard-flat","chrome-zinc",2.42,steps=8)
    for j,y in enumerate(collars):
        f.stack("shaft-collar-"+str(j),b,[(y,0,.030,.030,2),(y+.008,0,.032,.032,2),(y+.016,0,.029,.029,2)],"mustard-flat",wood,2.36)
    for j,y in enumerate(scuffs):
        f.path("finish-scuff-"+str(j),b,[(-.012,y,-.021,.0018),(-.007,y+.024,-.024,.003),(-.011,y+.055,-.022,.0014)],"mustard-flat","beech-worn",2.44,slender=True)
    if tagged:f.slab("depot-label",b,[(-.021,.904),(.021,.904),(.020,.961),(-.018,.958)],-.027,-.023,"cream","paper-label",2.49)
    ch=decisions(("Worn bentwood hall stand with umbrella ring, broken hook and chrome replacement.","Abgenutzter Bugholzständer mit Schirmring, gebrochenem Haken und verchromtem Ersatz."),("Four splayed feet and seven curved timber hooks balance a turned central pole.","Vier ausgestellte Füße und sieben gebogene Holzhaken umgeben den gedrechselten Mittelpfosten."),(f"{len(scuffs)} worn streaks and {len(collars)} turned collars.",f"{len(scuffs)} Abriebspuren und {len(collars)} gedrechselte Ringe."),("Individual wood fibres are omitted.","Einzelne Holzfasern entfallen."))
    f.write(ch,ch,{"en":"Bentwood hall stand with a repaired peg.","de":"Bugholzständer mit repariertem Haken."} if s==50 else None)

if __name__=="__main__":
    halltree(50,[.245,.580,.685,.813,1.120,1.260],[.171,.230,1.366,1.732,1.787],True)
    halltree(100,[.321,.668,1.140],[.170,1.367,1.787],True)
    halltree(200,[.695],[.170,1.787],False)
    halltree(500,[],[],False)
