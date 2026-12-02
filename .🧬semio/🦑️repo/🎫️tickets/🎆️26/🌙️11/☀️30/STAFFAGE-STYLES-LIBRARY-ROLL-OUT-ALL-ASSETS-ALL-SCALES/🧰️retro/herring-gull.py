"""🪽 Herring gull with silver coverts, ink primaries and ochre webbing."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-30-study"

def larus(s,primaries,secondaries,mirrors,beakspot):
    f=Fig("herring-gull","🐕️animals/herring-gull",s,pen={50:.009,100:.007,200:.005,500:.004}[s])
    f.run("breast","trunk",[(-.119,.006,.010,.014,2),(-.079,.004,.024,.030,2),(-.018,-.003,.045,.044,2),(.049,-.004,.052,.050,2),(.098,-.001,.045,.045,2),(.138,.001,.030,.032,2)],"cream","plumage",2.0)
    f.run("silver-mantle","trunk",[(-.109,.014,.010,.020,2),(-.045,.021,.024,.042,2),(.031,.025,.023,.042,2),(.095,.023,.020,.030,2)],"teal-flat","plumage",2.11)
    f.run("tail-fan","tail",[(-.243,.039,.003,.022,3),(-.224,.035,.005,.033,3),(-.15,.027,.009,.031,3),(-.078,.016,.012,.021,3)],"cream","plumage",1.82)
    f.run("throat","neck-1",[(.094,.012,.037,.036,2),(.14,.013,.037,.032,2),(.165,.033,.031,.028,2),(.180,.048,.022,.021,2)],"cream","plumage",2.21)
    f.path("standing-neck","neck-2",[(.155,.027,0,.029),(.170,.053,0,.028),(.186,.087,0,.026)],"cream","plumage",2.26,slender=True)
    f.orb("round-crown","head",(.193,.089,0),(.041,.036,.027),"cream","plumage",2.34,steps=12 if s<=100 else 8)
    f.run("hooked-bill","head",[(.214,.085,.011,.014,3),(.238,.077,.010,.013,3),(.268,.064,.008,.009,3),(.283,.055,.010,.007,3),(.297,.046,.003,.002,3)],"mustard-flat","bill-keratin",2.51)
    if beakspot:
        f.orb("gonys-spot","head",(.278,.054,0),(.008,.005,.0075),"burnt-orange-flat","bill-keratin",2.57,steps=8)
    for side,sign in [("n",-1),("f",1)]:
        f.orb("eye-"+side,"head",(.208,.096,sign*.023),(.005,.005,.003),"brown-black","eye-tissue",2.54,steps=8)
        f.run("wing-shoulder-"+side,"humerus-"+side,[(-.051,.022,.009,.006,2),(-.014,.016,.025,.012,2),(.040,.004,.033,.014,2),(.088,.007,.023,.011,2),(.104,.017,.007,.006,2)],"teal-flat","wing-feathers",2.22,zc=sign*.040)
        f.run("greater-coverts-"+side,"forearm-"+side,[(-.109,.025,.006,.004,3),(-.060,.019,.016,.007,3),(.009,.008,.021,.010,3),(.074,-.005,.014,.006,3),(.093,-.012,.004,.003,3)],"teal-flat","wing-feathers",2.24,zc=sign*.049)
        hand="hand-"+side
        f.limb("hand-coverts-"+side,hand,[(-.007,.002,.013,.010,3),(.032,.006,.020,.013,3),(.074,.006,.018,.014,3),(.114,.004,.014,.012,3),(.141,0,.005,.006,2)],"teal-flat","wing-feathers",2.25)
        for family,indices in [("p",primaries),("s",secondaries)]:
            for i in indices:
                b=f"{family}{i}-{side}";L=f.rest[b]["length"]
                h=.013 if family=="p" else .016
                f.limb("vane-"+b,b,[(0,0,.005,.007,2,-sign*.002),(.21*L,-.0006,h*.90,.014,3,-sign*.006),(.56*L,.001,h,.018,3,-sign*.009),(.84*L,.002,h*.76,.013,3,-sign*.006),(.997*L,0,.0013,.0013,2)],"brown-black" if family=="p" and i>=5 else "teal-flat","wing-feathers",2.26+i*.004)
                if family=="p" and i in mirrors:
                    f.limb("mirror-"+b,b,[(.84*L,.0006,h*.47,.004,2),(.91*L,.0006,h*.56,.0046,2),(.956*L,.0006,h*.22,.0031,2)],"cream","wing-feathers",2.34+i*.004)
        for tag,r in [("thigh",.010),("shank",.005),("tarsus",.004)]:
            b=tag+"-"+side;L=f.rest[b]["length"]
            f.limb("leg-"+b,b,[(-.003,0,r,r*.80,2),(.43*L,0,r*.91,r*.80,2),(L+.002,0,r*.62,r*.63,2)],"cream" if tag=="thigh" else "burnt-orange-flat","plumage" if tag=="thigh" else "scaled-skin",1.96)
        b="foot-"+side;x,y,z=f.rest[b]["o"]
        f.path("web-mid-"+side,b,[(x,y,z,.004),(x+.015,y-.007,z,.005),(x+.054,y-.016,z,.0025)],"burnt-orange-flat","scaled-skin",2.10,slender=True)
        for j,off in enumerate([-.013,.013]):
            f.path(f"web-toe-{side}-{j}",b,[(x,y,z,.004),(x+.017,y-.008,z+off*.45,.0045),(x+.047,y-.015,z+off,.002)],"burnt-orange-flat","scaled-skin",2.12,slender=True)
        f.orb("webbing-"+side,b,(x+.026,y-.010,z),(.020,.003,.010),"burnt-orange-flat","scaled-skin",2.11,steps=8)
    ch=decisions(("Coastal gull with a silver saddle and ink primary tips.","Küstenmöwe mit silbrigem Sattel und dunklen Handschwingenspitzen."),("The white head and hooked bill lead the long folding wings.","Weißer Kopf und Hakenschnabel stehen vor den langen Faltflügeln."),(f"{len(primaries)} primaries and {len(secondaries)} secondaries per wing.",f"{len(primaries)} Hand- und {len(secondaries)} Armschwingen je Flügel."),("Feather barbs are omitted.","Einzelne Federäste entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Silver-backed gull with ink-black primaries.","de":"Silbermöwe mit tintenschwarzen Handschwingen."} if s==50 else None)

if __name__=="__main__":
    larus(50,list(range(1,11)),[1,3,5,7,9,11],[8,9,10],True)
    larus(100,[1,2,3,4,5,6,7,8,9,10],[1,2,4,6,8,10,12],[8,9],True)
    larus(200,[1,2,3,4,5,6,7,8,9,10],[1,3,5,7,9,11],[9],False)
    larus(500,[1,2,3,4,5,6,7,8,9,10],[1,3,5,7,9,11],[9],False)
