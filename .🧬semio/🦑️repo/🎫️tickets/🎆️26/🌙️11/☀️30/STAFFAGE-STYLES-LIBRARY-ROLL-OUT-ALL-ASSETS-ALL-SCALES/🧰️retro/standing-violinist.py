"""🎻 Recital violinist in a short bolero with an amber concert violin."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-12-study"
SLUG="standing-violinist"


def recital(s,n,strings,pegs):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("concert-trousers","pelvis",[(.794,-.012,.107,.136,4),(.966,-.017,.109,.138,4)],"brown-black","denim",3)
    f.stack("waistcoat","torso",[(.928,-.023,.112,.132,3),(1.087,-.029,.11,.136,3),(1.318,-.024,.129,.166,3),(1.438,-.014,.089,.129,3)],"teal-flat","fleece-sweatshirt",3.3)
    f.stack("bolero","torso",[(1.114,-.033,.112,.138,3),(1.292,-.028,.13,.162,3),(1.385,-.022,.114,.163,3),(1.442,-.016,.087,.127,3)],red,"fleece-sweatshirt",3.5)
    if s<=200:
        f.slab("satin-lapel","torso",[(.06,1.411),(.079,1.407),(.107,1.33),(.096,1.235),(.069,1.348)],-.065,-.031,"mustard-flat","fleece-sweatshirt",3.7)
    f.turned("neck","neck",taper(.101,.044,.039,n=n),"cream","skin",3.8,role="detail")
    f.orb("face","head",(.021,1.598,0),(.096,.109,.075),"cream","skin",4,role="detail",steps=n+3)
    f.stack("waved-hair","head",[(1.608,-.022,.064,.074,3),(1.632,-.005,.09,.08,3),(1.682,.004,.094,.078,3),(1.719,-.018,.044,.045,2)],"brown-black","hair",4.4)
    for side,sign in (("l",1),("r",-1)):
        rank=2.7 if sign>0 else 6
        for part,end,base,finish,ink,mat in [("thigh",.414,.082,.061,"brown-black","denim"),("shank",.404,.06,.042,"brown-black","denim"),("arm",.315,.063,.051,red,"fleece-sweatshirt"),("forearm",.247,.05,.033,red,"fleece-sweatshirt"),("hand",.156,.038,.023,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,role="detail" if part=="hand" else "body",flat=.72 if part=="hand" else 1)
        z=.085*sign
        f.run("dress-shoe-"+side,"foot-"+side,[(-.054,.035,.034,.044,4),(.018,.049,.048,.051,4),(.151,.028,.027,.049,4)],"teal-flat","canvas-sneaker",rank,zc=z)
        f.run("almond-toe-"+side,"toe-"+side,[(.143,.029,.028,.048,4),(.205,.021,.02,.031,3)],"teal-flat","canvas-sneaker",rank+.15,zc=z)
    outline=[(.001,.025),(.013,.069),(.039,.095),(.081,.102),(.119,.095),(.137,.079),(.139,.063),(.164,.052),(.19,.052),(.208,.066),(.21,.081),(.235,.083),(.269,.075),(.303,.056),(.325,.024)]
    f.limb("maple-ribs","violin",[(u,0,.022,w,4) for u,w in outline],"burnt-orange-flat","violin-wood",6.2)
    if s<=200:
        f.limb("arched-soundboard","violin",[(u,.021,.009,w*.97,3) for u,w in outline],"mustard-flat","violin-wood",6.3)
    f.limb("fingerboard","violin",[(.171,.037,.008,.024,4),(.324,.035,.009,.018,4),(.507,.027,.011,.014,4)],"brown-black","ebony",6.5)
    f.limb("pegbox-scroll","violin",[(.49,.018,.014,.014,3),(.544,.021,.019,.018,4),(.565,.031,.023,.022,2),(.589,.029,.017,.016,2)],"burnt-orange-flat","violin-wood",6.4)
    f.limb("bridge","violin",[(.181,.037,.016,.027,4),(.187,.039,.018,.027,4)],"cream","violin-wood",6.6,role="detail")
    for i,w in enumerate(strings):
        f.limb("string-"+str(i),"violin",[(.057,.032,.0015,.0015,2,w),(.184,.057,.0015,.0015,2,w),(.504,.038,.0015,.0015,2,w*.68)],"cream","violin-wood",6.8,role="detail",slender=True)
    for i,(u,w) in enumerate(pegs):
        f.limb("peg-"+str(i),"violin",[(u,.024,.004,.015,2,w),(u+.009,.024,.006,.017,2,w)],"brown-black","ebony",6.6)
    f.limb("pernambuco-stick","bow",[(0,0,.006,.006,2),(.109,0,.005,.005,2),(.491,.002,.004,.004,2),(.75,0,.004,.004,2)],"burnt-orange-flat","pernambuco-horsehair",7,slender=True)
    f.limb("horsehair","bow",[(.039,.016,.003,.006,3),(.727,.015,.003,.006,3)],"cream","pernambuco-horsehair",7.1,role="detail",slender=True)
    f.limb("frog","bow",[(.001,.011,.013,.012,4),(.051,.011,.014,.012,4)],"brown-black","ebony",7.2)
    f.limb("bow-tip","bow",[(.721,.012,.007,.006,3),(.749,.005,.009,.006,3)],"mustard-flat","pernambuco-horsehair",7.2)
    ch=decisions(("Recital player in a rust bolero with a waisted amber violin.","Konzertmusiker mit rostfarbenem Bolero und taillierter bernsteinfarbener Violine."),("The instrument rests beneath the chin while the hair and stick travel with the bow hand.","Das Instrument ruht unter dem Kinn, während Bezug und Stange der Bogenhand folgen."),(f"{len(strings)} individual strings and {len(pegs)} tuning pegs remain.",f"{len(strings)} einzelne Saiten und {len(pegs)} Wirbel sind sichtbar."),("Rosin dust and seam stitching are omitted.","Kolophoniumstaub und Nahtstiche entfallen."))
    f.write(ch,ch,{"en":"A small recital poster in amber, petrol and rust.","de":"Kleines Konzertplakat in Bernstein, Petrol und Rost."} if s==50 else None)


if __name__=="__main__":
    recital(50,4,[-.01,-.003,.003,.01],[(.509,-.02),(.523,.02),(.539,-.02),(.552,.02)])
    recital(100,3,[-.007,.007],[(.515,-.02),(.539,.02)])
    recital(200,2,[],[(.529,-.021)])
    recital(500,1,[],[])
