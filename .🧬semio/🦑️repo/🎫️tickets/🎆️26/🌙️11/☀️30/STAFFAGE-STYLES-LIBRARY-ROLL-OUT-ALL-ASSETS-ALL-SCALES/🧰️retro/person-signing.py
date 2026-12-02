"""👐 Signing figure with individually articulated cream paper fingers."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-08-study"
SLUG="person-signing"


def signing(s,fingers,stages,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    top="teal" if s==50 else "teal-flat"
    f.stack("box-jerkin","torso",[(1.14,-.012,.12,.153,4),(1.376,-.01,.119,.191,3),(1.458,-.018,.081,.121,3)],top,"fleece-sweatshirt",4)
    f.stack("ribbed-welt","lumbar",[(.954,-.018,.107,.144,3),(1.176,-.02,.113,.154,4)],top,"fleece-sweatshirt",4)
    f.stack("trouser-waist","pelvis",[(.81,-.02,.105,.133,3),(.987,-.024,.107,.142,3)],"burnt-orange-flat","denim",3)
    f.orb("hood-fold","torso",(-.105,1.392,0),(.049,.074,.112),"teal-flat","fleece-sweatshirt",3.9,steps=n+3)
    f.turned("neck","neck",taper(.103,.045,.04,n=n),"cream","skin",4)
    f.orb("face","head",(.015,1.62,0),(.088,.094,.075),"cream","skin",5,steps=n+4)
    f.stack("pageboy","head",[(1.546,-.052,.032,.072,3),(1.627,-.042,.048,.083,3),(1.682,0,.094,.082,3),(1.72,-.015,.057,.058,3)],"brown-black","hair",5.2)
    for side,sign in (("l",1),("r",-1)):
        rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.414,.078,.058,"burnt-orange-flat","denim"),("shank",.403,.059,.038,"burnt-orange-flat","denim"),
            ("arm",.316,.064,.045,top,"fleece-sweatshirt"),("forearm",.244,.045,.032,top,"fleece-sweatshirt")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,4))
        bone="hand-"+side
        f.turned("palm-"+side,bone,[(-.01,0),(0,.03),(.064,.041),(.099,.032),(.099,0)],"cream","skin",(rank+.2,6,6),flat=.53)
        for digit,lengths in fingers:
            for step,length in zip((["proximal","distal"] if digit=="thumb" else stages),lengths):
                bone=digit+"-"+step+"-"+side
                width=(.012 if digit=="thumb" else .0095) if s<=100 else .015
                f.turned(bone,bone,taper(length,width,width*.77,n=n,tail=True),"cream","skin",(rank+.25,6,6),flat=.82)
        if s<=100:
            f.turned("cream-cuff-"+side,"forearm-"+side,[(.207,0),(.207,.04),(.246,.037),(.246,0)],"mustard-flat","fleece-sweatshirt",(rank+.1,4,5))
            f.orb("eye-"+side,"head",(.094,1.635,.028*sign),(.009,.013,.008),"brown-black","hair",5.4,steps=3)
        f.run("slipper-"+side,"foot-"+side,[(-.06,.033,.033,.045,3),(.052,.045,.045,.051,3),(.155,.028,.028,.049,3)],"mustard-flat","canvas-sneaker",rank,zc=sign*.085)
        f.run("pointed-toe-"+side,"toe-"+side,[(.143,.029,.029,.05,3),(.213,.017,.017,.031,3)],"brown-black","canvas-sneaker",rank+.1,zc=sign*.085)
    choice=decisions(("Two cream signing hands stand clear against a dark petrol jersey.","Zwei cremefarbene gebärdende Hände heben sich vom dunklen petrolfarbenen Pullover ab."),("The sleeves taper into broad palms; a low fringe frames the eyes.","Die Ärmel verjüngen sich zu breiten Handflächen, ein tiefer Pony rahmt die Augen."),(f"{len(fingers)} finger groups are articulated per hand.",f"Je Hand sind {len(fingers)} Fingergruppen beweglich."),("Fabric stitching, nails and shoelaces are omitted.","Stoffnähte, Fingernägel und Schnürsenkel entfallen."))
    f.write(choice,choice,{"en":"Two hands in motion against large poster-colour fields.","de":"Zwei bewegte Hände vor grossen Plakatfarbflächen."} if s==50 else None)


if __name__=="__main__":
    signing(50,[("index",[.037,.022,.018]),("middle",[.04,.025,.02]),("ring",[.038,.024,.018]),("little",[.03,.019,.016]),("thumb",[.033,.024])],["proximal","middle","distal"],4)
    signing(100,[("index",[.037,.041]),("middle",[.04,.044]),("ring",[.038,.041]),("little",[.03,.035]),("thumb",[.061])],["proximal","middle"],3)
    signing(200,[("index",[.075]),("middle",[.081]),("thumb",[.059])],["proximal"],2)
    signing(500,[("index",[.076]),("thumb",[.06])],["proximal"],1)
