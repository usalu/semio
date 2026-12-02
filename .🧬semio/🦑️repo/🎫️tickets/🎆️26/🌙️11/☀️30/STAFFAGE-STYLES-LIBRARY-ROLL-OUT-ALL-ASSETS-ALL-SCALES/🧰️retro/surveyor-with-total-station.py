"""📐 Surveyor sights through an enamel total station on telescoping legs."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-13-study"
SLUG="surveyor-with-total-station"


def transit(s,n,stripes,readouts):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    for label in "abc":
        leg="tripod-leg-"+label
        f.limb("upper-strut-"+label,leg,[(.021,0,.022,.025,4),(.563,0,.022,.025,4)],"mustard-flat","anodised-aluminium",1.9)
        f.limb("inner-strut-"+label,leg,[(.54,0,.015,.017,4),(1.369,0,.012,.014,4)],"teal-flat","anodised-aluminium",2)
        f.turned("spike-"+label,leg,[(1.341,.017),(1.366,.026),(1.411,.004)],"brown-black","tripod-steel",2.05)
        if s<=100:
            f.turned("clamp-"+label,leg,[(.527,0),(.527,.027),(.564,.027),(.564,0)],red,"instrument-housing",2.2)
    f.stack("level-head","tripod",[(.378,.4,.059,.059,3),(.407,.4,.08,.08,4),(.432,.4,.069,.069,3)],"brown-black","tripod-steel",2.2,zc=-.03)
    f.stack("alidade","instrument",[(.426,.4,.063,.071,3),(.468,.395,.072,.077,3),(.476,.39,.083,.086,4),(.548,.39,.082,.086,4)],"teal-flat","instrument-housing",2.4,zc=-.03)
    f.slab("display","instrument",[(.297,.483),(.307,.482),(.307,.539),(.299,.539)],-.084,.025,"brown-black","display-glass",2.6)
    for i,y in enumerate(readouts):
        f.slab("reading-"+str(i),"instrument",[(.295,y),(.298,y),(.298,y+.005),(.295,y+.005)],-.071,.003,"cream","display-glass",2.7,role="detail")
    for side,z in (("l",.041),("r",-.1)):
        f.stack("yoke-"+side,"instrument",[(.541,.399,.051,.014,4),(.667,.403,.043,.014,4),(.697,.402,.025,.014,3)],red,"instrument-housing",2.7,zc=z)
    f.run("sight-tube","instrument",[(.275,.613,.015,.017,3),(.312,.613,.017,.017,3),(.324,.613,.031,.034,3),(.487,.613,.037,.039,3),(.501,.613,.035,.038,3)],"mustard-flat","instrument-housing",2.8,zc=-.03)
    if s<=200:
        f.orb("objective","instrument",(.502,.613,-.03),(.004,.027,.031),"teal-flat","display-glass",2.9)
        f.path("carry-handle","instrument",[(.4,.686,-.1,.009),(.4,.718,-.082,.011),(.4,.718,.025,.011),(.4,.686,.041,.009)],"brown-black","instrument-housing",2.9,slender=True)
    f.stack("cargo-seat","pelvis",[(-.127,-.017,.104,.135,4),(.072,-.02,.108,.146,4)],"teal-flat","cotton-clothing",3)
    f.stack("workshirt","torso",[(.052,-.023,.113,.144,3),(.313,-.034,.137,.161,3),(.494,-.026,.117,.172,3),(.551,-.024,.085,.139,3)],"brown-black","cotton-clothing",3.1)
    f.stack("survey-vest","torso",[(.09,-.028,.116,.147,4),(.297,-.029,.138,.167,4),(.499,-.026,.11,.165,3)],red,"hi-vis-polyester",3.3)
    for i,y in enumerate(stripes):
        f.stack("reflective-belt-"+str(i),"torso",[(y,-.028,.135,.164,4),(y+.021,-.028,.135,.164,4)],"mustard-flat","retroreflective",3.5)
    f.turned("neck","neck",taper(.106,.045,.039,n=n),"cream","skin",3.5,role="detail")
    f.orb("face","head",(.001,.68,0),(.098,.108,.074),"cream","skin",4,role="detail",steps=n+3)
    f.stack("hardhat","head",[(.717,-.005,.121,.106,4),(.733,-.006,.125,.105,4),(.748,-.014,.104,.092,3),(.799,-.017,.092,.084,3),(.835,-.017,.047,.046,2)],"mustard-flat","hdpe-shell",4.4)
    for side,sign in (("l",1),("r",-1)):
        rank=2.8 if sign>0 else 6
        for part,end,base,finish,ink,mat in [("thigh",.401,.082,.061,"teal-flat","cotton-clothing"),("shank",.407,.062,.043,"teal-flat","cotton-clothing"),("upper-arm",.3,.063,.052,"brown-black","cotton-clothing"),("forearm",.262,.053,.036,"brown-black","cotton-clothing"),("hand",.168,.041,.024,"mustard-flat","glove")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,flat=.74 if part=="hand" else 1)
        z=.085*sign
        f.run("boot-"+side,"foot-"+side,[(-.059,-.841,.055,.049,4),(.017,-.825,.071,.055,4),(.139,-.861,.035,.051,3)],"brown-black","leather-shoe",rank,zc=z)
        f.run("toe-cap-"+side,"toe-"+side,[(.127,-.863,.034,.05,4),(.211,-.872,.025,.038,3)],"mustard-flat","leather-shoe",rank+.15,zc=z)
    ch=decisions(("Surveyor in a gold hardhat beside a tripod-mounted total station.","Vermessungsfachkraft mit goldenem Helm am Tachymeter auf Stativ."),("The instrument housing, eyepiece and three telescoping struts keep their distinct outlines.","Instrumentengehäuse, Okular und drei Teleskopstreben behalten ihre eigenen Umrisse."),(f"{len(stripes)} reflective bands and {len(readouts)} display lines remain.",f"{len(stripes)} Reflexstreifen und {len(readouts)} Anzeigezeilen bleiben sichtbar."),("Leg graduations and instrument lettering are omitted.","Beinskalen und Gerätebeschriftungen entfallen."))
    f.write(ch,ch,{"en":"Survey equipment rendered in enamel, rust and gold.","de":"Vermessungsgeräte in Emaille, Rost und Gold."} if s==50 else None)


if __name__=="__main__":
    transit(50,4,[.234,.284],[.5,.515,.526])
    transit(100,3,[.245,.288],[.51])
    transit(200,2,[.263],[])
    transit(500,1,[],[])
