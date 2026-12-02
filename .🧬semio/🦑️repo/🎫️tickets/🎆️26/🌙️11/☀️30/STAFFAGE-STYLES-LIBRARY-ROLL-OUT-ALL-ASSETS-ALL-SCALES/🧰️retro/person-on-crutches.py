"""🩼 Rehabilitation poster in cream, deep teal and safety orange."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-f"
SLUG="person-on-crutches"


def walk(s, tube, tip, straps, n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.07}[s])
    jersey="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("shorts-yoke","pelvis",[(.823,-.005,.112,.166,3),(1.052,-.007,.105,.15,3)],"teal-flat","polyester-short",3)
    f.stack("sweatshirt-waist","lumbar",[(.927,-.004,.126,.159,3),(1.267,-.006,.124,.168,3)],jersey,"fleece-hoodie",4)
    f.stack("raglan-jersey","torso",[(1.225,-.004,.123,.167,3),(1.484,.002,.138,.194,3),(1.581,-.006,.074,.101,3)],jersey,"fleece-hoodie",4)
    f.orb("folded-hood","torso",(-.11,1.505,0),(.083,.103,.119),"mustard-flat","fleece-hoodie",3.9,steps=n+3)
    if s<=100:
        f.stack("chest-stripe","torso",[(1.372,.001,.137,.187,3),(1.414,.001,.141,.19,3)],"mustard-flat","fleece-hoodie",4.1)
    f.turned("neck","neck",taper(.112,.05,.04,n=n),"cream","skin-light",4)
    f.orb("face","head",(.005,1.697,0),(.1,.113,.08),"cream","skin-light",5,steps=n+3)
    f.stack("flat-top","head",[(1.695,-.04,.063,.078,3),(1.773,-.009,.095,.082,3),(1.831,-.031,.066,.072,4)],"brown-black","hair-dark",5.2)
    for side,sign in (("l",1),("r",-1)):
        z=sign*.089;rank=2 if sign>0 else 6
        if s<=100:
            f.orb("brow-"+side,"head",(.092,1.723,sign*.028),(.011,.01,.015),"brown-black","hair-dark",5.4,steps=3)
        for part,end,base,finish,ink,mat in [
            ("thigh",.453,.081,.063,"cream","skin-light"),("shank",.437,.059,.038,"cream","skin-light"),("arm",.341,.069,.052,jersey,"fleece-hoodie"),("forearm",.275,.055,.041,jersey,"fleece-hoodie")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,4))
        f.turned("short-leg-"+side,"thigh-"+side,taper(.227,.092,.084,n=n),"teal-flat","polyester-short",(rank+.2,3.2,4.2))
        f.orb("grasp-"+side,"hand-"+side,(-.012,.854,sign*.237),(.052,.049,.043),"cream","skin-light",(rank+.2,5,5),steps=n+2)
        f.run("shoe-"+side,"foot-"+side,[(-.095,.049,.049,.056,3),(.009,.058,.058,.063,4),(.154,.038,.038,.061,4)],"brown-black","boot-shell" if side=="l" else "sneaker-mesh",rank,zc=z)
        f.run("rocker-toe-"+side,"toe-"+side,[(.143,.038,.038,.063,3),(.222,.022,.02,.046,3)],"brown-black","boot-shell" if side=="l" else "sneaker-mesh",rank+.1,zc=z)
        if side=="l":
            f.stack("walking-brace","shank-l",[(.082,-.012,.071,.072,3),(.426,-.008,.076,.073,4)],"teal-flat","boot-shell",rank+.2,zc=z)
            for i,y in enumerate(straps):
                f.stack("brace-fastener-"+str(i),"shank-l",[(y,-.009,.079,.077,4),(y+.027,-.009,.079,.077,4)],"mustard-flat","boot-shell",rank+.3,zc=z)
        bone="crutch-"+side
        def rail(name,p,ink,mat):
            f.path(name+"-"+side,bone,[(x,y,sign*l,r) for x,y,l,r in p],ink,mat,(rank+.1,6,6),slender=True)
        rail("enamel-stem",[(-.716,.373,.31,tube),(-.388,.626,.279,tube),(-.049,.898,.237,tube)],"teal-flat","alu-anodised")
        rail("rubber-foot",[(-.749,.338,.314,tip),(-.71,.37,.31,tip*.85)],"brown-black","rubber-black")
        rail("handgrip",[(-.052,.895,.237,.024),(.019,.806,.237,.024)],"brown-black","rubber-black")
        rail("elbow-upright",[(-.052,.892,.237,tube),(.016,1.056,.22,tube)],"teal-flat","alu-anodised")
        rail("cuff",[(-.029,1.041,.19,.026),(-.023,1.073,.241,.026),(.035,1.07,.253,.026),(.052,1.037,.211,.024)],"mustard-flat","cuff-polymer")
        if s==50:
            rail("adjuster",[(-.413,.607,.281,.022),(-.383,.631,.278,.022)],"mustard-flat","detent-stainless")
    choice=decisions(("Pair of enamel forearm crutches, orange raglan pullover and a single rigid walking boot.","Zwei emaillierte Unterarmstützen, orangefarbener Raglanpullover und ein einzelner steifer Gehschuh."),("The cuffs embrace the forearms and the grips follow the hands.","Die Schalen umfassen die Unterarme, die Griffe folgen den Händen."),(f"The left brace carries {len(straps)} contrast straps.",f"Die linke Orthese trägt {len(straps)} Kontrastriemen."),("Individual fingers, fleece seams and adjustment holes are omitted.","Einzelne Finger, Fleecenähte und Einstelllöcher entfallen."))
    f.write(choice,choice,{"en":"A rehabilitation poster with enamel-blue supports and gold cuffs.","de":"Rehabilitationsplakat mit petrolfarbenen Stützen und goldenen Schalen."} if s==50 else None)


if __name__=="__main__":
    walk(50,.014,.025,[.154,.258,.355],4)
    walk(100,.018,.028,[.19,.33],3)
    walk(200,.024,.032,[.264],2)
    walk(500,.031,.039,[],1)
