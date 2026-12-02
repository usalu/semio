"""🐖 Cream-spotted farm pig with a broad rooting disk, curl and cloven feet."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-31-study"

def swine(s,spots,dew,bristles):
    f=Fig("pig","🐕️animals/pig",s,pen={50:.023,100:.018,200:.014,500:.010}[s])
    f.run("oval-ham","pelvis",[(-.118,-.008,.034,.048,2),(-.082,-.006,.125,.129,2),(.023,-.010,.181,.159,2),(.158,-.017,.191,.165,2),(.282,-.023,.177,.155,2),(.418,-.031,.127,.123,2)],"cream","pig-skin",2)
    f.run("pig-barrel","lumbar",[(.176,-.020,.166,.150,2),(.312,-.026,.184,.165,2),(.464,-.033,.183,.165,2),(.612,-.035,.172,.151,2),(.735,-.045,.139,.125,2),(.803,-.054,.098,.097,2)],"cream","pig-skin",2.08)
    f.run("heavy-throat","neck",[(.660,-.044,.133,.122,2),(.733,-.036,.143,.117,2),(.811,-.022,.120,.103,2),(.899,-.015,.082,.080,2)],"cream","pig-skin",2.18)
    f.run("sloping-forehead","head",[(.797,.012,.074,.070,2),(.857,.017,.106,.084,2),(.914,.014,.101,.078,2),(.977,-.009,.070,.062,2),(1.034,-.043,.044,.044,2),(1.095,-.067,.033,.031,2)],"cream","pig-skin",2.32)
    f.run("snout-disc","head",[(1.075,-.071,.029,.028,3),(1.094,-.071,.032,.035,3),(1.108,-.070,.029,.034,3),(1.112,-.071,.023,.030,3)],"burnt-orange-flat","pig-skin",2.50)
    f.run("jaw","jaw",[(.856,-.041,.039,.061,2),(.914,-.056,.036,.059,2),(1.033,-.074,.020,.034,2),(1.086,-.080,.015,.022,2)],"burnt-orange-flat","pig-skin",2.29)
    for side,sign in [("n",-1),("f",1)]:
        for i,(tag,b,profile,inner,outer) in enumerate([("rump","pelvis",[(-.061,.012),(-.037,.092),(.020,.124),(.107,.108),(.132,.065),(.108,.010),(.050,-.023),(.012,-.077),(-.040,-.051)],.073,.148),("saddle","lumbar",[(.264,.081),(.298,.132),(.412,.145),(.489,.118),(.503,.074),(.458,.036),(.412,.041),(.374,-.005),(.322,.015)],.068,.147),("shoulder","thorax",[(.541,-.063),(.578,-.019),(.633,-.008),(.674,-.042),(.687,-.087),(.651,-.142),(.597,-.141),(.562,-.106)],.072,.151)]):
            if tag in spots:f.slab(tag+"-splash-"+side,b,profile,*sorted((sign*inner,sign*outer)),"burnt-orange-flat","pig-skin",2.31)
        f.path("flop-ear-"+side,"ear-"+side,[(.916,.091,sign*.050,.022),(.936,.085,sign*.075,.030),(.962,.059,sign*.102,.032),(.985,.012,sign*.121,.025),(1.015,-.052,sign*.131,.007)],"burnt-orange-flat","pig-skin",2.47,slender=True)
        f.orb("eye-"+side,"head",(.984,.024,sign*.057),(.009,.008,.006),"brown-black","pig-skin",2.51,steps=8)
        f.orb("nostril-"+side,"head",(1.111,-.067,sign*.015),(.002,.007,.004),"brown-black","pig-skin",2.61,steps=8)
        for leg,segments in [("h",[("thigh",.086,.059),("shank",.055,.035),("metatarsus",.031,.023)]),("f",[("humerus",.072,.052),("forearm",.052,.031),("metacarpus",.031,.023)])]:
            foot=leg+side
            for i,(tag,r,w) in enumerate(segments):
                b=tag+"-"+foot;L=f.rest[b]["length"]
                f.limb("leg-"+b,b,[(-.013,0,r*.91,r*.80,3),(.28*L,.004,r,r*.79,3),(.68*L,.005,w*1.24,w*1.10,3),(L+.011,0,w,w*.89,3)],"cream" if i<2 else "burnt-orange-flat","pig-skin",2.20 if sign<0 else 1.77)
            b="hoof-"+foot;x,y,z=f.rest[b]["o"]
            for i,off in enumerate([-.012,.012]):
                f.slab(f"claw-{foot}-{i}",b,[(x-.016,y+.003),(x+.012,y-.006),(x+.038,y-.041),(x+.047,y-.069),(x+.004,y-.074),(x-.016,y-.058)],z+off-.012,z+off+.012,"brown-black","horn",2.38)
                if dew:f.orb(f"dew-{foot}-{i}",b,(x-.020,y-.025,z+off),(.008,.010,.007),"mustard-flat","horn",2.41,steps=8)
    f.path("tail-stalk","tail-1",[(-.093,.100,0,.012),(-.117,.112,0,.010),(-.146,.118,.004,.009)],"burnt-orange-flat","pig-skin",2.23,slender=True)
    f.path("corkscrew","tail-2",[(-.145,.119,.003,.008),(-.156,.108,.014,.007),(-.152,.090,.019,.007),(-.137,.080,.012,.006),(-.124,.087,-.001,.005),(-.127,.106,-.009,.004),(-.139,.109,-.008,.002)],"burnt-orange-flat","pig-skin",2.28,slender=True)
    for j,x in enumerate(bristles):
        y=.160 if x<.45 else .144
        f.path("back-bristle-"+str(j),"lumbar",[(x,y-.009,0,.005),(x-.007,y+.012,.001,.002)],"mustard-flat","bristle",2.38,slender=True)
    ch=decisions(("Spotted domestic pig with drooping ears and a curled tail.","Geflecktes Hausschwein mit Hängeohren und Ringelschwanz."),("Rounded ham, low belly and a flat rooting disc keep the profile legible.","Runder Schinken, tiefer Bauch und flache Rüsselscheibe prägen die Silhouette."),(f"{len(spots)} russet patches per side and {len(bristles)} dorsal bristles.",f"{len(spots)} rostrote Flecken je Seite und {len(bristles)} Rückenborsten."),("Fine skin folds are omitted.","Feine Hautfalten entfallen."))
    f.write(ch,ch,{"en":"Cream and rust piebald pig.","de":"Cremefarben und rostrot geschecktes Schwein."} if s==50 else None)

if __name__=="__main__":
    swine(50,["rump","saddle","shoulder"],True,[.18,.23,.27,.31,.38,.44,.49,.56,.61])
    swine(100,["rump","saddle","shoulder"],False,[.23,.31,.40,.48,.56])
    swine(200,["rump","shoulder"],False,[.28,.44])
    swine(500,["saddle"],False,[])
