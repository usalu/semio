"""🎒 Schoolchild in a sailor-collar blouse carrying a boxy two-tone school pack."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-11-study"
SLUG="schoolchild-with-backpack"


def school(s,buckles,edge,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    top="teal" if s==50 else "teal-flat"
    f.stack("school-satchel","pack",[(.721,-.145,.066,.117,4),(.772,-.148,.07,.131,4),(1.016,-.148,.069,.13,4),(1.054,-.138,.061,.116,3)],"burnt-orange-flat","polyester-pack",3)
    f.stack("outer-pocket","pack",[(.764,-.21,.023,.087,4),(.902,-.212,edge,.09,4)],"mustard-flat","polyester-pack",3.1)
    if s<=200:
        f.stack("flap","pack",[(.91,-.205,.019,.106,4),(1.029,-.201,.02,.127,4),(1.056,-.154,.06,.113,3)],"teal-flat","polyester-pack",3.2)
    for i,z in enumerate(buckles):
        f.stack("clasp-"+str(i),"pack",[(.89,-.218,.014,.013,4),(.935,-.218,.014,.013,4)],"cream","polyester-pack",3.3,zc=z,role="detail")
    f.stack("cuffed-shorts","pelvis",[(.597,-.011,.092,.102,3),(.762,-.007,.086,.102,3)],"brown-black","cotton-twill",3.5)
    f.stack("blouse","torso",[(.729,-.013,.09,.109,4),(.983,-.009,.095,.134,3),(1.059,-.012,.077,.103,3),(1.084,-.014,.042,.062,3)],top,"cotton-jersey",4)
    if s<=200:
        f.slab("sailor-collar","torso",[(.049,1.055),(.091,1.018),(.081,.973),(.048,1.023)],-.075,.075,"cream","cotton-jersey",4.4,role="detail")
    f.turned("neck","neck",taper(.079,.034,.031,n=n),"cream","skin",4,role="detail")
    f.orb("round-face","head",(.014,1.197,0),(.087,.096,.073),"cream","skin",5,role="detail",steps=n+3)
    f.stack("bowl-cut","head",[(1.174,-.046,.043,.071,3),(1.226,0,.094,.078,3),(1.28,-.001,.083,.073,3),(1.3,-.011,.036,.034,2)],"brown-black","hair",5.2)
    for side,sign in (("l",1),("r",-1)):
        z=.061*sign;rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.304,.059,.044,"cream","skin"),("shank",.311,.046,.029,"cream","skin"),
            ("arm",.215,.043,.032,top,"cotton-jersey"),("forearm",.17,.034,.024,"cream","skin"),("hand",.127,.029,.017,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),role="detail" if ink=="cream" else "body",flat=.74 if part=="hand" else 1)
        f.turned("short-leg-"+side,"thigh-"+side,taper(.16,.069,.057,n=n),"brown-black","cotton-twill",rank+.15)
        f.turned("stocking-"+side,"shank-"+side,[(.19,0),(.19,.039),(.312,.031),(.312,0)],"mustard-flat","cotton-sock",rank+.15)
        if s<=100:
            f.path("shoulder-strap-"+side,"torso",[(-.119,1.019,z,.015),(-.017,1.052,z,.016),(.064,1.002,z,.017),(.069,.821,z,.014)],"burnt-orange-flat","polyester-pack",4.5,slender=True)
            f.orb("eye-"+side,"head",(.092,1.206,.026*sign),(.007,.01,.007),"brown-black","skin",5.4,steps=3)
        f.run("shoe-"+side,"foot-"+side,[(-.06,.029,.029,.038,3),(.012,.036,.036,.043,3),(.101,.025,.025,.043,4)],"teal-flat","canvas-sneaker",rank,zc=z)
        f.run("toe-"+side,"toe-"+side,[(.09,.025,.025,.043,3),(.161,.015,.015,.029,3)],"cream","canvas-sneaker",rank+.1,zc=z,role="detail")
    ch=decisions(("Schoolchild with a square satchel, gold knee socks and a dark bowl cut.","Schulkind mit kantigem Ranzen, goldenen Kniestrümpfen und dunklem Topfschnitt."),("The pack sits high between the waist and shoulders; the short trousers leave the knees free.","Der Ranzen sitzt hoch zwischen Taille und Schultern, die kurze Hose lässt die Knie frei."),(f"{len(buckles)} light clasps remain on the bag.",f"{len(buckles)} helle Verschlüsse bleiben am Ranzen."),("Stitching, laces and separate fingers are omitted.","Nähte, Schnürsenkel und einzelne Finger entfallen."))
    f.write(ch,ch,{"en":"Back-to-school advertisement with a gold pocket and double buckles.","de":"Schulanfangsplakat mit goldener Aussentasche und Doppelschnalle."} if s==50 else None)


if __name__=="__main__":
    school(50,[-.068,.068],.024,4)
    school(100,[-.069,.069],.025,3)
    school(200,[0],.027,2)
    school(500,[],.03,1)
