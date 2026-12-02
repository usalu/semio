"""🧣 A-line swing parka, contrasting rolled collar and knitted tam."""
import retro_c_kit as kit
from retro_c_kit import Fig, decisions, taper
kit.STUDY = kit.TICKET / "🗑️generated/retro/retro-f"
SLUG="person-in-winter-coat"


def draw(s, flare, collar, folds, n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.10,500:.07}[s])
    coat="burnt-orange" if s==50 else "burnt-orange-flat"
    def stack(name,bone,sections,ink,mat,z=4,zc=0):
        f.stack(name,bone,sections,ink,mat,z,zc=zc)
    stack("skating-coat-hem","pelvis",[(.748,-.017,.148,flare,3),(.77,-.017,.153,flare,3),(.98,-.015,.145,.182,3),(1.095,-.014,.131,.174,3)],coat,"down-parka")
    stack("coat-middle","lumbar",[(1.038,-.014,.142,.181,3),(1.265,-.009,.143,.193,3)],coat,"down-parka")
    stack("parka-yoke","torso",[(1.218,-.007,.149,.19,3),(1.40,-.008,.158,.22,3),(1.492,-.006,.147,.228,3),(1.55,0,.094,.117,2)],coat,"down-parka")
    stack("rolled-collar","neck",[(1.53,0,.113,.118,3),(1.558,-.006,collar,.124,3),(1.617,-.004,.095,.105,3)],"mustard-flat","wool-scarf",5)
    if s<=200:
        f.slab("swept-scarf","torso",[(.1,1.56),(.152,1.52),(.119,1.26),(.092,1.289)],.035,.10,"mustard-flat","wool-scarf",5.2)
    for idx,y in enumerate(folds):
        stack("horn-toggle-"+str(idx),"torso",[(y,.136,.021,.036,4),(y+.016,.136,.022,.037,4)],"brown-black","down-parka",5.3)
    for side,sign in (("l",1),("r",-1)):
        zc=sign*.089;rank=2 if sign>0 else 6
        for part,end,base,tip,ink,mat in [
            ("arm",.332,.083,.061,coat,"down-parka"),("forearm",.266,.072,.054,coat,"down-parka"),
            ("hand",.165,.046,.023,"teal-flat","knit-glove"),
            ("thigh",.437,.087,.063,"teal-flat","wool-trouser"),("shank",.425,.063,.042,"teal-flat","wool-trouser")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,tip,n=n),ink,mat,(rank,3,4),flat=.78 if part=="hand" else 1)
        if s<=100:
            f.turned("fur-cuff-"+side,"forearm-"+side,[(.216,0),(.216,.061),(.267,.059),(.267,0)],"cream","down-parka",(rank+.2,4,5))
        stack("boot-shaft-"+side,"foot-"+side,[(.047,-.012,.063,.061,4),(.205,-.015,.055,.057,4)],"brown-black","nubuck-boot",rank,zc)
        f.run("ski-boot-"+side,"foot-"+side,[(-.07,.037,.037,.057,3),(.015,.055,.055,.061,4),(.16,.035,.035,.059,3)],"brown-black","nubuck-boot",rank+.1,zc=zc)
        f.run("duck-toe-"+side,"toe-"+side,[(.145,.037,.037,.06,3),(.235,.024,.024,.041,3)],"brown-black","nubuck-boot",rank+.2,zc=zc)
    f.orb("oval-face","head",(.021,1.671,0),(.098,.114,.079),"cream","skin",6,steps=n+3)
    if s<=100:
        f.orb("fringe","head",(-.049,1.687,0),(.052,.073,.083),"brown-black","hair",6.1,steps=n+2)
        for side,sign in (("l",1),("r",-1)):
            f.orb("eye-"+side,"head",(.107,1.688,sign*.028),(.009,.013,.008),"brown-black","skin",6.4,steps=3)
    stack("knitted-tam","head",[(1.697,.002,.102,.083,3),(1.749,-.011,.108,.107,2),(1.804,-.03,.060,.064,2),(1.815,-.041,.019,.02,2)],"teal-flat","knit-wool",6.6)
    if s<=200:
        stack("hat-band","head",[(1.689,.006,.105,.087,3),(1.722,.006,.107,.090,3)],"mustard-flat","knit-wool",6.7)
    choice=decisions(("Swing coat, knitted tam and rolled scarf frame the pocketed hands.","Schwingender Mantel, Strickmütze und gerollter Schal rahmen die Hände in den Taschen."),("The broad hem balances the beret and narrow boots.","Der breite Saum balanciert Barett und schmale Stiefel."),(f"{len(folds)} horn toggles remain.",f"{len(folds)} Hornknebel bleiben sichtbar."),("The lining, individual knits and fingers are omitted.","Futter, einzelne Maschen und Finger entfallen."))
    f.write(choice,choice,{"en":"Winter fashion cut-out in vermilion, teal and mustard.","de":"Wintermode-Scherenschnitt in Zinnober, Petrol und Senf."} if s==50 else None)


if __name__=="__main__":
    draw(50,.204,.122,[1.32,1.405,1.482],4)
    draw(100,.207,.123,[1.36,1.46],3)
    draw(200,.212,.126,[],2)
    draw(500,.216,.13,[],1)
