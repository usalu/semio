"""🎾 Club player in a terry headband holding a strung oval racket."""
from math import cos,sin,pi,sqrt
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-13-study"
SLUG="tennis-player"


def club(s,n,mesh,vertices):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("tennis-shorts","pelvis",[(-.128,-.016,.112,.141,4),(.073,-.015,.104,.134,4)],"teal-flat","nylon-clothing",3)
    f.stack("polo-hem","torso",[(.039,-.019,.111,.14,4),(.194,-.03,.119,.146,4),(.297,-.03,.121,.15,3)],"mustard-flat","cotton-clothing",3.2)
    f.stack("polo-yoke","chest",[(.256,-.03,.12,.15,3),(.457,-.029,.124,.163,3),(.537,-.031,.109,.147,3),(.577,-.03,.075,.117,3)],"mustard-flat","cotton-clothing",3.3)
    if s<=200:
        f.slab("sailor-collar","chest",[(.035,.565),(.069,.561),(.102,.503),(.092,.481),(.06,.531)],-.085,.076,"teal-flat","cotton-clothing",3.4)
    f.turned("neck","neck",taper(.094,.046,.039,n=n),"cream","skin",3.5,role="detail")
    f.orb("face","head",(-.027,.711,0),(.096,.107,.074),"cream","skin",4,role="detail",steps=n+3)
    f.stack("curls","head",[(.735,-.054,.077,.077,3),(.781,-.037,.095,.08,3),(.816,-.045,.074,.067,3),(.833,-.056,.04,.043,2)],"brown-black","hair",4.4)
    f.stack("terry-headband","head",[(.744,-.032,.098,.08,3),(.767,-.033,.099,.081,3)],red,"cotton-clothing",4.5)
    for side,sign in (("l",1),("r",-1)):
        rank=2.7 if sign>0 else 6
        for part,end,base,finish in [("upper-arm",.309,.064,.046),("forearm",.256,.048,.033),("hand",.16,.038,.023),("thigh",.426,.078,.056),("shank",.416,.059,.038)]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),"cream","skin",rank,role="detail",flat=.73 if part=="hand" else 1)
        f.turned("short-leg-"+side,"thigh-"+side,[(0,0),(0,.089),(.145,.08),(.153,.079),(.153,0)],"teal-flat","nylon-clothing",rank+.15)
        f.turned("polo-sleeve-"+side,"upper-arm-"+side,[(0,0),(0,.068),(.109,.063),(.12,.06),(.12,0)],"mustard-flat","cotton-clothing",rank+.15)
        if s<=100:
            f.turned("sweatband-"+side,"forearm-"+side,[(.18,0),(.18,.042),(.222,.039),(.222,0)],red,"cotton-clothing",rank+.15)
        z=.086*sign
        f.run("court-shoe-"+side,"foot-"+side,[(-.06,-.867,.05,.046,4),(.012,-.86,.057,.054,4),(.135,-.888,.03,.052,3)],"cream","leather-shoe",rank,zc=z,role="detail")
        f.run("sole-cap-"+side,"toe-"+side,[(.124,-.892,.027,.05,4),(.215,-.901,.018,.036,3)],"teal-flat","leather-shoe",rank+.15,zc=z)
    def court(u,v,radius):
        return (.9962*u-.0872*v,-.143+.0872*u+.9962*v,-.167,radius)
    ring=[court(.45+.164*cos(2*pi*i/vertices),.123*sin(2*pi*i/vertices),.009) for i in range(vertices+1)]
    f.path("oval-frame","racket",ring,red,"racket-composite",7,slender=True)
    for i,k in enumerate(mesh):
        half=sqrt(1-k*k)
        f.path("main-"+str(i),"racket",[court(.45-.16*half,.12*k,.0027),court(.45+.16*half,.12*k,.0027)],"mustard-flat","string-polyamide",7.1,slender=True)
        f.path("cross-"+str(i),"racket",[court(.45+.16*k,-.12*half,.0027),court(.45+.16*k,.12*half,.0027)],"mustard-flat","string-polyamide",7.1,slender=True)
    for i,side in enumerate((-1,1)):
        f.path("throat-"+str(i),"racket",[court(.108,0,.009),court(.218,.032*side,.008),court(.325,.081*side,.009)],"teal-flat","racket-composite",7,slender=True)
    f.turned("leather-grip","racket",[(-.065,0),(-.065,.016),(-.052,.019),(.092,.014),(.122,.012),(.122,0)],"brown-black","grip-tape",7)
    ch=decisions(("Club tennis player in a gold polo with a rust headband and oval racket.","Tennisspieler im goldenen Polo mit rostrotem Stirnband und ovalem Schläger."),("The open throat and string lattice follow the hand through the swing.","Offenes Schlägerherz und Saitengitter folgen der Hand durch den Schlag."),(f"{len(mesh)} mains and {len(mesh)} crosses remain.",f"{len(mesh)} Längs- und {len(mesh)} Quersaiten bleiben sichtbar."),("Individual grip stitches and shoe laces are omitted.","Einzelne Griffnähte und Schnürsenkel entfallen."))
    f.write(ch,ch,{"en":"Club tennis print with a vermilion hoop and gold strings.","de":"Tennisplakat mit zinnoberrotem Rahmen und goldenen Saiten."} if s==50 else None)


if __name__=="__main__":
    club(50,4,[-.8,-.6,-.4,-.2,0,.2,.4,.6,.8],32)
    club(100,3,[-.72,-.48,-.24,0,.24,.48,.72],24)
    club(200,2,[-.6,-.3,0,.3,.6],20)
    club(500,1,[-.45,0,.45],16)
