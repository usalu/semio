"""📊 Mid-century teaching chart with three spot-colour bars and an aluminium easel."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-10-study"
SLUG="presenter-at-flipchart"


def lecture(s,tube,bars,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.16,100:.13,200:.1,500:.07}[s])
    coat="teal" if s==50 else "teal-flat"
    for i,z in enumerate([-.513,-1.238]):
        f.path("frame-rail-"+str(i),"easel",[(.163,-.948,z,tube),(-.116,1.043,z,tube)],"burnt-orange-flat","aluminium-anodised",3,slender=True)
        if s<=100:
            f.path("rubber-foot-"+str(i),"easel",[(.162,-.944,z,.024),(.155,-.903,z,.023)],"brown-black","glide-rubber",3.1,slender=True)
    f.path("tripod-prop","rear-leg",[(-.445,-.947,-.875,tube),(-.105,1.042,-.875,tube)],"brown-black","aluminium-anodised",2.5,slender=True)
    f.board("backing","easel",[(1.006,-.702),(2.003,-.702),(2.003,0),(1.006,0)],-.004,.018,"mustard-flat","board-melamine",3.3)
    f.board("flipchart-paper","easel",[(1.022,-.674),(1.986,-.674),(1.986,-.028),(1.022,-.028)],-.016,-.004,"cream","paper",3.4,role="detail")
    f.board("hinged-clamp","easel",[(1.963,-.696),(2.001,-.696),(2.001,-.006),(1.963,-.006)],-.029,-.014,"brown-black","aluminium-anodised",3.5)
    for i,(z,height) in enumerate(bars):
        f.board("graph-bar-"+str(i),"easel",[(1.282,z),(1.282+height,z),(1.282+height,z+.089),(1.282,z+.089)],-.021,-.016,["teal-flat","mustard-flat","burnt-orange-flat"][i],"paper",3.6)
    if s<=200:
        f.board("baseline","easel",[(1.253,-.589),(1.272,-.589),(1.272,-.113),(1.253,-.113)],-.021,-.016,"brown-black","paper",3.6)
    f.turned("felt-marker","marker",[(0,0),(0,.017),(.105,.014),(.14,.009),(.14,0)],"burnt-orange-flat","marker-polymer",7,flat=.87)
    f.stack("jacket","torso",[(.067,-.022,.132,.169,3),(.427,-.015,.141,.184,3),(.539,-.012,.108,.174,3),(.584,-.019,.063,.078,3)],coat,"softshell",4)
    f.stack("trouser-waist","pelvis",[(-.093,-.012,.115,.149,3),(.11,-.016,.12,.143,3)],"brown-black","cotton-clothing",3)
    if s<=200:
        f.stack("bow-tie","torso",[(.503,.098,.018,.052,3),(.539,.084,.016,.054,3)],"mustard-flat","cotton-clothing",4.4)
    f.turned("neck","neck",taper(.119,.048,.042,n=n),"cream","skin",4,role="detail")
    f.orb("face","head",(.005,.746,0),(.099,.115,.079),"cream","skin",5,role="detail",steps=n+3)
    f.stack("parted-hair","head",[(.714,-.055,.052,.076,3),(.805,-.004,.098,.082,3),(.855,-.011,.078,.073,3),(.874,-.035,.035,.04,2)],"brown-black","hair",5.2)
    for side,sign in (("l",1),("r",-1)):
        z=.09*sign;rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.426,.083,.061,"brown-black","cotton-clothing"),("shank",.446,.062,.041,"brown-black","cotton-clothing"),
            ("upper-arm",.337,.068,.052,coat,"softshell"),("forearm",.266,.052,.036,coat,"softshell"),("hand",.176,.041,.023,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),role="detail" if part=="hand" else "body",flat=.73 if part=="hand" else 1)
        if s<=100:
            f.orb("eye-"+side,"head",(.094,.765,.029*sign),(.009,.013,.008),"brown-black","skin",5.4,steps=3)
            f.turned("shirt-cuff-"+side,"forearm-"+side,[(.227,0),(.227,.043),(.268,.041),(.268,0)],"cream","cotton-clothing",rank+.15,role="detail")
        f.run("oxford-"+side,"foot-"+side,[(-.07,-.916,.038,.053,3),(.021,-.904,.05,.056,3),(.155,-.921,.033,.054,4)],"burnt-orange-flat","leather-shoe",rank,zc=z)
        f.run("toe-"+side,"toe-"+side,[(.142,-.921,.033,.054,3),(.245,-.934,.02,.035,3)],"burnt-orange-flat","leather-shoe",rank+.1,zc=z)
    ch=decisions(("Lecturer at a cream pad with a three-colour column chart.","Vortragende Person vor einem cremefarbenen Block mit dreifarbigem Säulendiagramm."),("Two red uprights and a dark rear prop hold the inclined board.","Zwei rote Holme und eine dunkle hintere Stütze halten die geneigte Tafel."),(f"{len(bars)} columns remain readable on the pad.",f"{len(bars)} Säulen bleiben auf dem Block lesbar."),("Chart labels, page fibres, individual fingers and fastening screws are omitted.","Diagrammbeschriftungen, Papierfasern, Einzelfinger und Befestigungsschrauben entfallen."))
    f.write(ch,ch,{"en":"An illustrated lecture on a three-legged display easel.","de":"Illustrierter Vortrag an einer dreibeinigen Stelltafel."} if s==50 else None)


if __name__=="__main__":
    lecture(50,.017,[(-.557,.163),(-.394,.31),(-.229,.446)],4)
    lecture(100,.021,[(-.557,.166),(-.394,.312),(-.229,.449)],3)
    lecture(200,.029,[(-.553,.173),(-.392,.318),(-.227,.453)],2)
    lecture(500,.039,[(-.548,.177),(-.389,.321),(-.225,.458)],1)
