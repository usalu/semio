"""🧹 Street-cleaning poster with a fan brush, cuffed dungarees and a cloth cap."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-08-study"
SLUG="person-sweeping"


def sweep(s,radius,teeth,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.10,500:.07}[s])
    teal="teal" if s==50 else "teal-flat"
    f.path("painted-stick","broom",[(-1.063,.747,-.122,radius),(.404,.747,-.122,radius)],"burnt-orange-flat","beech-handle",6.5,slender=True)
    f.run("ferrule","broom-head",[(-1.088,.747,.032,.201,4),(-1.043,.747,.030,.181,4)],"mustard-flat","beech-block",6.6,zc=-.122)
    f.run("fan","broom-head",[(-1.161,.747,.022,.194,4),(-1.084,.747,.027,.175,4)],"brown-black","pp-bristle",6.4,zc=-.122)
    for i,z in enumerate(teeth):
        f.path("bristle-stripe-"+str(i),"broom-head",[(-1.153,.768,z,.008),(-1.094,.77,z,.007)],"mustard-flat","pp-bristle",6.45,slender=True)
    if s<=100:
        f.path("peg-cap","broom",[(.367,.747,-.122,.023),(.404,.747,-.122,.023)],"teal-flat","pp-cap",6.7,slender=True)
    f.stack("overall-seat","pelvis",[(.817,-.018,.113,.139,3),(.992,-.023,.106,.147,3)],teal,"denim",3)
    f.stack("waist","lumbar",[(.959,-.019,.113,.15,3),(1.182,-.018,.113,.153,3)],teal,"denim",4)
    f.stack("work-shirt","torso",[(1.142,-.013,.11,.152,3),(1.362,-.012,.121,.189,3),(1.455,-.019,.079,.119,3)],"mustard-flat","fleece-sweatshirt",4)
    f.stack("bib","torso",[(1.15,.077,.034,.113,4),(1.33,.092,.03,.105,4),(1.363,.089,.028,.088,4)],teal,"denim",4.4)
    if s<=200:
        for i,z in enumerate([-.094,.094]):
            f.path("bib-strap-"+str(i),"torso",[(.095,1.336,z,.018),(.064,1.42,z,.018),(-.019,1.46,z,.019),(-.095,1.394,z,.017)],teal,"denim",4.5,slender=True)
    f.turned("neck","neck",taper(.104,.045,.042,n=n),"cream","skin",4)
    f.orb("round-face","head",(.021,1.612,0),(.085,.094,.075),"cream","skin",5,steps=n+3)
    f.stack("cloth-cap","head",[(1.658,.014,.101,.081,3),(1.682,-.001,.107,.089,3),(1.717,-.021,.067,.057,3)],"burnt-orange-flat","denim",5.5)
    f.stack("cap-bill","head",[(1.651,.055,.091,.077,3),(1.668,.055,.089,.077,3)],"brown-black","denim",5.4)
    for side,sign in (("l",1),("r",-1)):
        z=.085*sign;rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.414,.082,.058,teal,"denim"),("shank",.403,.062,.047,teal,"denim"),
            ("arm",.318,.066,.048,"mustard-flat","fleece-sweatshirt"),("forearm",.248,.047,.03,"cream","skin"),
            ("hand",.146,.041,.025,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),flat=.77 if part=="hand" else 1)
        if s<=100:
            f.turned("rolled-sleeve-"+side,"arm-"+side,[(.253,0),(.253,.054),(.315,.05),(.315,0)],"cream","fleece-sweatshirt",(rank+.2,3.2,5.2))
            f.orb("eye-"+side,"head",(.098,1.63,.023*sign),(.007,.012,.008),"brown-black","skin",5.3,steps=3)
        f.run("galosh-"+side,"foot-"+side,[(-.059,.038,.038,.055,3),(.03,.049,.049,.056,4),(.154,.034,.034,.056,3)],"brown-black","canvas-sneaker",rank,zc=z)
        f.run("galosh-tip-"+side,"toe-"+side,[(.142,.034,.034,.055,3),(.21,.02,.02,.042,3)],"brown-black","canvas-sneaker",rank+.1,zc=z)
    ch=decisions(("Sweeper in a cloth cap and teal overalls works a broad fan brush.","Person mit Schirmmütze und petrolfarbener Latzhose schiebt einen breiten Fächerbesen."),("The square bib balances the horizontal broom head.","Der viereckige Latz nimmt die Form des querliegenden Besenkopfs auf."),(f"{len(teeth)} gold bristle marks cross the dark brush.",f"{len(teeth)} goldene Borstenmarken kreuzen die dunkle Bürste."),("Stitching and separate broom filaments are omitted.","Nähte und einzelne Besenfasern entfallen."))
    f.write(ch,ch,{"en":"Street service in the graphic language of a municipal poster.","de":"Strassenreinigung in der Bildsprache eines Stadtplakats."} if s==50 else None)


if __name__=="__main__":
    sweep(50,.014,[-.27,-.19,-.11,-.03,.04],4)
    sweep(100,.019,[-.24,-.12,.01],3)
    sweep(200,.025,[-.19,-.05],2)
    sweep(500,.035,[],1)
