"""🐑 Fleece-backed ewe with a black mask, paired cloven hooves and wool topknot."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-32-study"

def ewe(s,curls,wooltips,dew):
    f=Fig("sheep","🐕️animals/sheep",s,pen={50:.026,100:.020,200:.015,500:.011}[s])
    f.run("fleece-rump","pelvis",[(-.166,-.041,.085,.092,2),(-.116,-.042,.173,.173,2),(-.033,-.049,.229,.208,2),(.091,-.047,.232,.220,2),(.227,-.055,.217,.213,2),(.375,-.070,.180,.187,2)],"cream","fleece",2)
    f.run("barrel-fleece","lumbar",[(.133,-.049,.201,.198,2),(.251,-.054,.225,.213,2),(.385,-.064,.215,.213,2),(.528,-.073,.203,.201,2),(.656,-.078,.179,.172,2),(.745,-.066,.130,.123,2),(.780,-.046,.080,.086,2)],"cream","fleece",2.08)
    f.run("woolly-neck","neck",[(.585,-.024,.137,.111,2),(.657,.022,.129,.107,2),(.736,.074,.117,.099,2),(.812,.122,.094,.084,2),(.903,.156,.065,.060,2),(.941,.175,.038,.045,2)],"cream","fleece",2.21)
    f.run("dark-mask","head",[(.892,.178,.044,.049,3),(.937,.174,.065,.064,3),(.976,.144,.082,.062,3),(1.019,.096,.073,.051,3),(1.060,.047,.052,.041,3),(1.085,.020,.030,.030,3)],"brown-black","short-hair",2.43)
    f.run("muzzle","jaw",[(.950,.125,.043,.052,3),(.988,.093,.041,.045,3),(1.044,.037,.030,.034,3),(1.080,.011,.018,.024,3)],"burnt-orange-flat","bare-skin",2.39)
    f.orb("wool-topknot","head",(.965,.205,0),(.045,.042,.054),"cream","fleece",2.49,steps=12 if s<=100 else 8)
    for side,sign in [("n",-1),("f",1)]:
        f.path("paddled-ear-"+side,"ear-"+side,[(.947,.194,sign*.044,.014),(.943,.188,sign*.080,.023),(.937,.173,sign*.112,.023),(.928,.158,sign*.136,.008)],"brown-black","short-hair",2.53,slender=True)
        f.orb("amber-eye-"+side,"head",(1.008,.161,sign*.051),(.010,.008,.006),"mustard-flat","bare-skin",2.57,steps=8)
        f.orb("pupil-"+side,"head",(1.009,.162,sign*.055),(.005,.003,.003),"brown-black","bare-skin",2.61,steps=8)
        for j,(x,y,z,rx,ry) in enumerate(curls):
            b="lumbar" if x>.10 else "pelvis"
            f.path(f"fleece-curl-{side}-{j}",b,[(x-rx*.63,y-ry*.25,sign*(z-.009),.004),(x-rx*.53,y+ry*.58,sign*z,.006),(x+.10*rx,y+ry*.84,sign*(z+.002),.006),(x+.68*rx,y+.26*ry,sign*z,.005),(x+.32*rx,y-.22*ry,sign*z,.003)],"mustard-flat","fleece",2.42,slender=True)
        for leg,segments in [("h",[("thigh",.086,.059),("shank",.055,.032),("metatarsus",.029,.021),("pastern",.024,.019)]),("f",[("humerus",.072,.053),("forearm",.052,.032),("metacarpus",.029,.021),("pastern",.024,.019)])]:
            foot=leg+side
            for j,(tag,r,w) in enumerate(segments):
                b=tag+"-"+foot;L=f.rest[b]["length"]
                f.limb("coat-"+b,b,[(-.013,0,r*.91,r*.80,2),(.31*L,.003,r,r*.79,2),(.72*L,.002,w*1.17,w,2),(L+.009,0,w,w*.88,2)],"cream" if j<2 else "brown-black","fleece" if j<2 else "short-hair",2.19 if sign<0 else 1.77)
            b="hoof-"+foot;x,y,z=f.rest[b]["o"]
            for j,off in enumerate([-.012,.012]):
                f.slab(f"claw-{foot}-{j}",b,[(x-.020,y+.012),(x+.009,y+.009),(x+.032,y-.006),(x+.042,y-.027),(x+.007,y-.031),(x-.019,y-.023)],z+off-.012,z+off+.012,"brown-black","hoof-horn",2.37)
                if dew:f.orb(f"dew-{foot}-{j}",b,(x-.026,y+.015,z+off),(.008,.009,.006),"mustard-flat","hoof-horn",2.43,steps=8)
    for j,(x,y,r) in enumerate(wooltips):
        f.orb("crest-lock-"+str(j),"lumbar" if x>.12 else "pelvis",(x,y,0),(r,r*.55,r*.82),"cream","fleece",2.14,steps=8)
    f.path("tail-root","tail-1",[(-.080,.072,0,.044),(-.099,.028,0,.049),(-.117,-.022,0,.042)],"cream","fleece",1.94,slender=True)
    f.path("tail-end","tail-2",[(-.116,-.015,0,.043),(-.139,-.062,0,.039),(-.164,-.108,0,.016)],"cream","fleece",1.97,slender=True)
    ch=decisions(("Heavy-fleeced ewe with a black face and dark stockings.","Dicht bewolltes Mutterschaf mit schwarzem Gesicht und dunklen Läufen."),("Rounded fleece, wool cap, paddle ears and cloven hooves remain clear.","Rundes Vlies, Wollhaube, waagerechte Ohren und gespaltene Klauen bleiben klar erkennbar."),(f"{len(curls)} ochre fleece curls per side.",f"{len(curls)} ockerfarbene Wolllocken je Seite."),("Separate wool fibres are omitted.","Einzelne Wollfasern entfallen."))
    f.write(ch,ch,{"en":"Dark-faced sheep with ochre wool curls.","de":"Schwarzköpfiges Schaf mit ockerfarbenen Wolllocken."} if s==50 else None)

if __name__=="__main__":
    ewe(50,[(-.071,.031,.173,.031,.026),(.018,.070,.183,.034,.023),(.073,-.052,.217,.032,.031),(.164,.054,.190,.034,.023),(.243,-.108,.206,.037,.024),(.322,.046,.190,.033,.026),(.410,-.049,.214,.035,.030),(.510,.016,.184,.037,.026),(.606,-.063,.181,.036,.027)],[(.010,.149,.055),(.097,.154,.055),(.174,.150,.057),(.266,.145,.058),(.353,.132,.058),(.470,.117,.055)],True)
    ewe(100,[(.001,.062,.182,.036,.025),(.111,-.051,.216,.038,.031),(.262,.040,.192,.036,.027),(.407,-.056,.214,.037,.031),(.577,-.030,.187,.037,.028)],[(.050,.152,.057),(.158,.150,.058),(.277,.142,.061),(.405,.124,.058)],False)
    ewe(200,[(.020,.051,.192,.041,.030),(.270,-.085,.211,.041,.031),(.501,.008,.187,.044,.032)],[(.077,.150,.065),(.246,.140,.069)],False)
    ewe(500,[(.153,.016,.211,.049,.036)],[],False)
