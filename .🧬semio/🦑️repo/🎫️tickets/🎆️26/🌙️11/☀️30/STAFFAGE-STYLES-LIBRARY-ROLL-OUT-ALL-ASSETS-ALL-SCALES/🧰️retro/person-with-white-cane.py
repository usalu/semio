"""🦯 White-cane traveller in a gold chore jacket and ink-dark slacks."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-09-study"
SLUG="person-with-white-cane"


def street(s,radius,bands,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    top="mustard" if s==50 else "mustard-flat"
    def shaft(name,start,end,r0,r1,ink,material,role="body"):
        f.turned(name,"cane",[(start,0),(start,r0),(end,r1),(end,0)],ink,material,6.8,role=role)
    shaft("lacquered-shaft",.12,.931,radius,radius,"cream","cane-alu-white","detail")
    shaft("red-terminal",.927,1.187,radius+.002,radius+.002,"burnt-orange-flat","cane-alu-white")
    shaft("foam-grip",-.073,.149,.023,.019,"brown-black","grip-eva")
    for i,x in enumerate(bands):
        shaft("folding-collar-"+str(i),x,x+.027,radius+.005,radius+.005,"teal-flat","cane-alu-white")
    f.turned("roller","cane",[(1.176,0),(1.182,.018),(1.194,.024),(1.213,.022),(1.223,.01),(1.223,0)],"cream","nylon-roller",6.9,role="detail")
    f.stack("slacks","pelvis",[(.822,-.015,.104,.141,3),(.992,-.023,.108,.142,3)],"brown-black","denim-jeans",3)
    f.stack("work-jacket","torso",[(.946,-.009,.12,.157,4),(1.329,-.009,.124,.173,4),(1.423,-.01,.102,.164,3),(1.48,-.012,.063,.078,2)],top,"denim-jacket",4)
    if s<=100:
        f.stack("breast-pocket","torso",[(1.235,.108,.018,.036,4),(1.317,.105,.018,.045,4)],"teal-flat","denim-jacket",4.4,zc=.073)
    f.stack("dispatch-bag","pelvis",[(.798,-.024,.11,.041,4),(.85,-.019,.126,.041,4),(1.01,-.018,.12,.043,4)],"teal-flat","bag-leather",5.2,zc=-.229)
    if s<=200:
        f.stack("satchel-flap","pelvis",[(.892,-.018,.11,.011,4),(.995,-.018,.122,.012,4)],"burnt-orange-flat","bag-leather",5.5,zc=-.267)
    f.path("satchel-strap","torso",[(.065,1.003,-.22,.017),(.105,1.191,-.084,.019),(.086,1.398,.086,.02),(-.012,1.456,.104,.018)],"teal-flat","bag-leather",4.6,slender=True)
    f.turned("neck","neck",taper(.094,.045,.04,n=n),"cream","skin-medium",4,role="detail")
    f.orb("face","head",(.007,1.592,0),(.096,.115,.074),"cream","skin-medium",5,role="detail",steps=n+3)
    f.stack("slicked-hair","head",[(1.511,-.069,.043,.073,3),(1.628,-.023,.09,.089,3),(1.695,.002,.095,.081,3),(1.716,-.029,.056,.054,3)],"brown-black","hair-brown",5.2)
    for side,sign in (("l",1),("r",-1)):
        z=.085*sign;rank=2 if sign>0 else 6
        f.orb("smoked-glass-"+side,"head",(.089,1.62,sign*.041),(.025,.025,.039),"brown-black","sunglass-polymer",5.5,steps=n+2)
        for part,end,base,finish,ink,mat in [
            ("thigh",.414,.08,.056,"brown-black","denim-jeans"),("shank",.414,.057,.039,"brown-black","denim-jeans"),
            ("arm",.314,.066,.049,top,"denim-jacket"),("forearm",.248,.049,.034,top,"denim-jacket"),("hand",.161,.04,.021,"cream","skin-medium")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),role="detail" if part=="hand" else "body",flat=.73 if part=="hand" else 1)
        f.run("shoe-"+side,"foot-"+side,[(-.062,.037,.037,.049,3),(.033,.048,.048,.054,3),(.149,.031,.031,.052,4)],"burnt-orange-flat","leather-boot",rank,zc=z)
        f.run("wingtip-"+side,"toe-"+side,[(.136,.032,.032,.052,3),(.203,.018,.018,.034,3)],"burnt-orange-flat","leather-boot",rank+.1,zc=z)
    ch=decisions(("White cane with a red terminal and roller, smoked lenses and a teal dispatch bag.","Weisser Langstock mit rotem Endstück und Rollspitze, dunkle Brille und petrolfarbene Umhängetasche."),("The white shaft runs from the right hand to the feeler at ground level.","Der weisse Schaft läuft von der rechten Hand zur tastenden Spitze am Boden."),(f"{len(bands)} sleeve joints interrupt the white shaft.",f"{len(bands)} Verbindungshülsen unterteilen den weissen Schaft."),("Finger joints, bag stitching and the wrist loop are omitted.","Fingergelenke, Taschennähte und Handschlaufe entfallen."))
    f.write(ch,ch,{"en":"Gold-jacketed figure following a white and red cane across the page.","de":"Figur in Goldjacke folgt einem weiss-roten Langstock über das Blatt."} if s==50 else None)


if __name__=="__main__":
    street(50,.012,[.387,.646,.903],4)
    street(100,.016,[.43,.88],3)
    street(200,.022,[.642],2)
    street(500,.03,[],1)
