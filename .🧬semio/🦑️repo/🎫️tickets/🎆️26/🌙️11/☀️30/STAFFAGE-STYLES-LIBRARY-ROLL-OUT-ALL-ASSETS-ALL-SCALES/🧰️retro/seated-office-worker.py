"""⌨️ A typist at a kidney-cornered desk on a mustard swivel chair."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-11-study"
SLUG="seated-office-worker"


def office(s,rows,foot,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.16,100:.13,200:.1,500:.07}[s])
    top="teal" if s==50 else "teal-flat"
    f.stack("desk","desk-top",[(.691,.68,.399,.596,5),(.721,.68,.399,.596,5)],"burnt-orange-flat","desk-board",6)
    for i,(x,z) in enumerate([(.332,.55),(.332,-.55),(1.028,.55),(1.028,-.55)]):
        f.path("pencil-leg-"+str(i),"desk-leg",[(x,.015,z,foot),(x,.692,z,.032)],"brown-black","steel-painted",3,slender=True)
    f.stack("laptop-base","laptop",[(.723,.555,.118,.181,5),(.741,.555,.118,.181,5)],"cream","laptop-aluminium",7,role="detail")
    f.board("screen-frame","screen",[(.004,-.18),(.226,-.18),(.226,.18),(.004,.18)],-.009,.005,"brown-black","laptop-aluminium",7.3)
    f.board("screen-glass","screen",[(.019,-.164),(.211,-.164),(.211,.164),(.019,.164)],.005,.009,"teal-flat","laptop-aluminium",7.4)
    for i,x in enumerate(rows):
        f.stack("key-row-"+str(i),"laptop",[(.742,x,.009,.134,5),(.746,x,.009,.134,5)],"brown-black","laptop-aluminium",7.2)
    f.stack("cushion","chair-seat",[(.429,.043,.202,.221,3),(.457,.042,.222,.231,3),(.491,.042,.213,.221,3)],"mustard-flat","fabric-upholstery",2)
    f.stack("padded-back","chair-backrest",[(.572,-.166,.036,.171,3),(.702,-.167,.043,.219,3),(1.004,-.17,.039,.219,3),(1.021,-.17,.036,.19,3)],"mustard-flat","fabric-upholstery",2)
    f.path("spine","chair-backrest",[(-.17,.392,0,.026),(-.193,.778,0,.032)],"brown-black","steel-painted",1.9,slender=True)
    f.stack("spindle","chair-column",[(.094,.04,.043,.043,2),(.408,.04,.032,.032,2)],"brown-black","steel-painted",1.9)
    for i,tag in enumerate(["front","side-a","back-a","back-b","side-b"]):
        arm="chair-arm-"+tag;wheel="chair-castor-"+tag
        f.turned("spoke-"+tag,arm,taper(.299,.027,.02,n=n),"brown-black","pa-plastic",1.4)
        o=f.rest[wheel]["o"]
        f.orb("caster-"+tag,wheel,(o[0],.028,o[2]),(.038,.032,.026),"burnt-orange-flat","rubber",1.5,steps=n+2)
    f.limb("seat","pelvis",[(-.08,0,.116,.144,3),(.106,0,.11,.143,3)],"brown-black","wool-blend",3)
    f.limb("shirt-tail","lumbar",[(-.03,0,.113,.148,3),(.199,0,.118,.151,3)],top,"cotton-shirt",4)
    f.limb("shirt","torso",[(-.03,0,.121,.156,3),(.253,.002,.131,.178,3),(.324,0,.075,.105,3)],top,"cotton-shirt",4)
    if s<=200:
        f.slab("necktie","torso",[(.124,1.141),(.15,1.132),(.145,.931),(.121,.904),(.109,.947)],-.025,.025,"burnt-orange-flat","cotton-shirt",4.4)
    f.turned("neck","neck",taper(.121,.048,.04,n=n),"cream","skin",4,role="detail")
    f.orb("face","head",(.061,1.302,0),(.099,.116,.075),"cream","skin",5,role="detail",steps=n+3)
    f.stack("side-part","head",[(1.261,.009,.052,.075,3),(1.37,.057,.098,.084,3),(1.425,.046,.069,.061,3)],"brown-black","hair",5.2)
    for side,sign in (("l",1),("r",-1)):
        rank=2.8 if sign>0 else 6.2
        for part,end,base,finish,ink,mat in [
            ("thigh",.43,.083,.061,"brown-black","wool-blend"),("shank",.441,.062,.041,"brown-black","wool-blend"),("arm",.333,.065,.049,top,"cotton-shirt"),("forearm",.263,.047,.032,top,"cotton-shirt"),("hand",.168,.041,.023,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),role="detail" if part=="hand" else "body",flat=.7 if part=="hand" else 1)
        if s<=100:
            f.turned("shirt-cuff-"+side,"forearm-"+side,[(.221,0),(.221,.043),(.263,.04),(.263,0)],"cream","cotton-shirt",rank+.15,role="detail")
        f.run("shoe-"+side,"foot-"+side,[(.397,.037,.037,.05,3),(.475,.047,.047,.055,4),(.621,.031,.031,.051,3)],"burnt-orange-flat","leather-shoe",rank,zc=sign*.09)
        f.run("toe-"+side,"toe-"+side,[(.605,.032,.032,.052,3),(.683,.018,.018,.034,3)],"burnt-orange-flat","leather-shoe",rank+.1,zc=sign*.09)
    ch=decisions(("Typist in a teal shirt on a gold swivel chair behind a rust desk.","Tippende Person im petrolfarbenen Hemd auf einem goldenen Drehstuhl hinter rostrotem Tisch."),("The broad tabletop frames the hinged laptop and seated figure.","Die breite Tischplatte rahmt Klapprechner und sitzende Figur."),(f"{len(rows)} dark key rows remain.",f"{len(rows)} dunkle Tastenreihen sind sichtbar."),("Small fasteners, text, individual keys and finger joints are omitted.","Kleine Beschläge, Text, Einzeltasten und Fingergelenke entfallen."))
    f.write(ch,ch,{"en":"Office equipment as mid-century furniture in three inks.","de":"Büroausstattung als Möbel der Jahrhundertmitte in drei Druckfarben."} if s==50 else None)


if __name__=="__main__":
    office(50,[.515,.541,.567,.593],.019,4)
    office(100,[.526,.56,.594],.023,3)
    office(200,[.542,.587],.03,2)
    office(500,[],.037,1)
