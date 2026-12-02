"""🪵 Repaired street bench with mismatched boards, graffiti and buried concrete pads."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-35-study"

def weathered(s,tagstrokes,moss,hardware,gum):
    f=Fig("used-backrest-park-bench","🛋️furniture/used-backrest-park-bench",s,pen={50:.035,100:.027,200:.020,500:.014}[s])
    pine="hardwood-greyed";iron="cast-iron-painted"
    for side,x in [("r",.12),("l",1.68)]:
        b="end-"+side;foot="footing-"+side
        f.slab("concrete-pad-"+side,foot,[(x-.111,-.389),(x-.104,-.400),(x+.104,-.400),(x+.111,-.390),(x+.111,.025),(x-.111,.025)],-.315,.362,"cream","concrete-c20-25",1.72)
        for tag,z in [("front",-.270),("rear",.257)]:
            f.stack("shoe-"+tag+"-"+side,b,[(.025,x,.061,.062,5),(.041,x,.054,.057,5),(.051,x,.037,.039,4)],"brown-black","cast-iron-rusted",2.01,zc=z)
        f.board("front-leg-"+side,b,[(.016,-.307),(.020,-.244),(.288,-.159),(.380,-.132),(.404,-.174),(.329,-.208),(.063,-.287)],-.013,.013,"teal-flat",iron,2.13)
        f.board("back-stay-"+side,b,[(.017,.214),(.014,.289),(.066,.293),(.308,.216),(.386,.217),(.796,.322),(.810,.299),(.808,.277),(.419,.161),(.354,.151),(.080,.218)],-.013,.013,"teal-flat",iron,2.14)
        f.board("seat-cradle-"+side,b,[(.355,-.282),(.383,-.289),(.407,-.274),(.397,-.187),(.381,-.049),(.382,.073),(.404,.182),(.379,.211),(.356,.162),(.347,.005)],-.013,.013,"teal-flat",iron,2.17)
        f.board("loop-arm-"+side,b,[(.378,-.215),(.421,-.231),(.512,-.290),(.548,-.346),(.564,-.369),(.603,-.368),(.617,-.336),(.597,-.260),(.589,.160),(.611,.230),(.590,.249),(.568,.217),(.557,.142),(.565,-.268),(.576,-.316),(.552,-.297),(.535,-.268),(.455,-.207),(.402,-.184)],-.022,.022,"brown-black","cast-iron-rusted",2.19)
    for j,(lo,hi,y0,y1,b,sw,mat) in enumerate([(-.295,-.162,.409,.463,"seat","mustard-flat","robinia-fresh"),(-.150,-.017,.396,.450,"seat","burnt-orange-flat",pine),(-.003,.131,.391,.447,"seat","teal-flat",pine),(.143,.212,.482,.615,"back-lower","burnt-orange-flat",pine),(.202,.271,.702,.835,"back-upper","mustard-flat",pine)]):
        f.slab("weathered-plank-"+str(j),b,[(0,y0+.007),(.013,y0),(1.785,y0),(1.8,y0+.006),(1.8,y1-.008),(1.789,y1),(.009,y1),(0,y1-.008)],lo,hi,sw,mat,2.32+j*.01)
        if hardware:
            for k,x in enumerate([.120,1.680]):
                surface=(x,y1,(lo+hi)*.5) if j<3 else (x,(y0+y1)*.5,lo)
                f.orb(f"bolt-{j}-{k}",b,surface,(.007,.004,.004),"brown-black","steel-galvanised",2.49,steps=8)
    for j,profile in enumerate(tagstrokes):
        f.path("paint-tag-"+str(j),"back-upper",[(x,y,.201,r) for x,y,r in profile],"teal-flat","spray-paint",2.55,slender=True)
    for j,x in enumerate(moss):f.slab("moss-edge-"+str(j),"back-upper",[(x,.832),(x+.011,.825),(x+.039,.830),(x+.060,.827),(x+.083,.833),(x+.074,.837),(x+.009,.837)],.207,.235,"teal-flat","moss-algae",2.48)
    if s<=100:f.slab("peeling-sticker","back-lower",[(1.165,.526),(1.207,.524),(1.211,.543),(1.206,.552),(1.168,.554)],.142,.145,"cream","sticker-residue",2.52)
    for j,(x,z) in enumerate(gum):
        f.orb("gum-"+str(j),"seat",(x,.450,z),(.009,.002,.006),"cream","chewing-gum",2.46,steps=8)
    ch=decisions(("Repaired public bench with a fresh front board, rusted arms and a painted tag.","Instand gesetzte öffentliche Bank mit neuer Vorderbohle, rostigen Armlehnen und Graffiti."),("Two buried concrete footings carry the worn cast ends and mismatched boards.","Zwei eingelassene Betonfundamente tragen die abgenutzten Gusswangen und unterschiedlichen Bohlen."),(f"{len(tagstrokes)} graffiti strokes and {len(moss)} moss patches.",f"{len(tagstrokes)} Graffitistriche und {len(moss)} Moosstellen."),("Hairline checks in the wood are omitted.","Haarfeine Holzrisse entfallen."))
    f.write(ch,ch,{"en":"Weathered bench with a fresh replacement plank.","de":"Verwitterte Bank mit neuer Ersatzbohle."} if s==50 else None)

if __name__=="__main__":
    weathered(50,[[(.704,.737,.005),(.732,.804,.006),(.748,.746,.005),(.776,.803,.004)],[(.779,.751,.005),(.815,.795,.006),(.828,.749,.005),(.854,.804,.004)],[(.854,.748,.005),(.893,.782,.005),(.919,.796,.004)],[(.699,.732,.004),(.838,.739,.005),(.958,.751,.004),(1.052,.749,.003)]],[.109,.236,.524,.932,1.304,1.507],True,[(.518,-.108),(.907,-.071),(1.214,-.089)])
    weathered(100,[[(.705,.742,.006),(.743,.799,.006),(.764,.748,.005)],[(.781,.745,.006),(.823,.796,.006),(.852,.751,.005)],[(.699,.733,.004),(.852,.741,.005),(1.032,.754,.003)]],[.136,.525,.928,1.472],True,[(.518,-.108)])
    weathered(200,[[(.704,.739,.006),(.747,.802,.007),(.770,.747,.005)],[(.798,.744,.005),(.897,.780,.005),(1.024,.754,.004)]],[.198,.930],False,[])
    weathered(500,[[(.713,.741,.008),(.758,.799,.008),(.790,.748,.007),(.924,.776,.006)]],[.922],False,[])
