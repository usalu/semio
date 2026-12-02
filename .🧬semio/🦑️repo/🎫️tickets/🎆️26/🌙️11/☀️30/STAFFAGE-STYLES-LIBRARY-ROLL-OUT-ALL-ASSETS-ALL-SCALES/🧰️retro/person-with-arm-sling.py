"""🩹 Patient in a dark tailored coat with a gold sling and a cream plaster cast."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-08-study"
SLUG="person-with-arm-sling"


def tailor(s,strap,wrap,buttons,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.07}[s])
    teal="teal" if s==50 else "teal-flat"
    f.stack("coat-tail","pelvis",[(.805,-.012,.133,.178,4),(.966,-.008,.122,.16,3),(1.084,-.009,.12,.157,3)],teal,"wool-coat",3)
    f.stack("coat-waist","lumbar",[(1.038,-.012,.124,.159,3),(1.264,-.007,.127,.165,3)],teal,"wool-coat",4)
    f.stack("coat-chest","torso",[(1.219,-.007,.129,.166,3),(1.453,-.004,.145,.2,3),(1.53,-.006,.116,.172,3),(1.566,-.006,.073,.092,2)],teal,"wool-coat",4)
    if s<=200:
        f.slab("lapel","torso",[(.101,1.535),(.145,1.481),(.135,1.309),(.092,1.475)],.015,.083,"burnt-orange-flat","wool-scarf",4.4)
    for i,y in enumerate(buttons):
        f.orb("coat-button-"+str(i),"lumbar",(.115,y,.043),(.012,.017,.017),"brown-black","wool-coat",4.5,steps=4)
    f.turned("neck","neck",taper(.119,.049,.043,n=n),"cream","skin",4)
    f.orb("face","head",(.021,1.676,0),(.096,.117,.075),"cream","skin",5,steps=n+3)
    f.stack("brushed-hair","head",[(1.637,-.052,.042,.076,3),(1.738,-.008,.094,.084,3),(1.786,.014,.087,.07,3),(1.806,.018,.05,.05,2)],"brown-black","hair",5.2)
    for side,sign in (("l",1),("r",-1)):
        z=.09*sign;rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.437,.082,.059,"brown-black","wool-trouser"),("shank",.422,.06,.04,"brown-black","wool-trouser"),
            ("arm",.333,.073,.052,teal,"wool-coat"),("forearm",.264,.056,.038,teal,"wool-coat"),("hand",.165,.04,.021,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),flat=.72 if part=="hand" else 1)
        if s<=100:
            f.orb("eye-"+side,"head",(.103,1.693,sign*.028),(.008,.011,.008),"brown-black","skin",5.5,steps=3)
        f.run("oxford-"+side,"foot-"+side,[(-.07,.037,.037,.053,3),(.018,.051,.051,.056,3),(.171,.034,.034,.057,4)],"burnt-orange-flat","leather-shoe",rank,zc=z)
        f.run("cap-toe-"+side,"toe-"+side,[(.157,.034,.034,.056,4),(.236,.02,.02,.035,3)],"burnt-orange-flat","leather-shoe",rank+.1,zc=z)
    f.turned("sling-pouch","forearm-r",[(-.038,0),(-.038,.052),(.024,.068),(.216,.061),(.257,.044),(.257,0)],"mustard-flat","sling-fabric",6.4,flat=.92)
    f.turned("plaster-cuff","forearm-r",[(.203,0),(.203,wrap),(.271,wrap),(.271,0)],"cream","fibreglass-cast",6.6)
    f.turned("plaster-palm","hand-r",[(-.013,0),(-.013,.044),(.055,.049),(.095,.041),(.095,0)],"cream","fibreglass-cast",6.7,flat=.78)
    f.path("neck-loop","torso",[(.176,1.223,-.018,strap),(.047,1.41,.054,strap),(.005,1.565,.081,strap),(.075,1.58,.045,strap),(.079,1.579,-.045,strap),(.003,1.564,-.08,strap),(.001,1.392,-.165,strap),(.082,1.193,-.233,strap)],"mustard-flat","sling-fabric",6.5,slender=True)
    if s<=100:
        f.turned("pouch-edge","forearm-r",[(.048,0),(.048,.069),(.068,.068),(.068,0)],"burnt-orange-flat","sling-fabric",6.55)
    ch=decisions(("Gold arm sling across a tailored petrol coat; cream cast protrudes at the wrist.","Goldene Armschlinge über einem taillierten petrolfarbenen Mantel, cremefarbener Gips am Handgelenk."),("The neck strap follows the upper body and the sling bowl follows the right forearm.","Der Halsgurt folgt dem Oberkörper, die Schale der Schlinge dem rechten Unterarm."),(f"{len(buttons)} dark buttons accent the coat.",f"{len(buttons)} dunkle Knöpfe akzentuieren den Mantel."),("Textile weave, plaster texture and individual fingers are omitted.","Gewebe, Gipsstruktur und einzelne Finger entfallen."))
    f.write(ch,ch,{"en":"Patient in tailored winter clothing with a bright triangular support.","de":"Patient in taillierter Winterkleidung mit heller dreieckiger Stütze."} if s==50 else None)


if __name__=="__main__":
    tailor(50,.014,.046,[1.11,1.19],4)
    tailor(100,.018,.048,[1.14],3)
    tailor(200,.024,.051,[],2)
    tailor(500,.024,.053,[],1)
