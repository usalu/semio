"""🎹 Weighted 88-key stage piano, open soft case, folded single-brace stand, sustain pedal and adapter."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-62-study"
def piano(s,whiteGroup,blackStep,buttons,cornerWear):
    f=Fig("used-stage-piano","🔌️appliances/used-stage-piano",s,pen={50:.0044,100:.0035,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for tag,b,lo,hi in [("tray","case",-.780,-.400),("lid","case-lid",-1.160,-.780)]:
        box(tag+"-panel",b,lo+.012,hi-.012,0,.013,-.686,.686,"brown-black","case-nylon",1.01)
        for i,z in enumerate([-.700,.685]):box(tag+"-end-"+str(i),b,lo,hi,0,.090,z,z+.015,"teal-flat","case-nylon",1.13)
        for i,x in enumerate([lo,hi-.014]):box(tag+"-zip-"+str(i),b,x,x+.014,0,.090,-.685,.685,"teal-flat","case-nylon",1.13)
    f.path("case-grip","case",[(-.400,.050,-.081,.008),(-.367,.050,-.063,.009),(-.366,.050,.064,.009),(-.400,.050,.080,.008)],"burnt-orange-flat","webbing",1.14)
    for i,z in enumerate([-.665,.611]):
        f.slab("piano-cheek-"+str(i),"piano",[(-.755,.022),(-.425,.022),(-.425,.115),(-.564,.123),(-.583,.162),(-.746,.162),(-.755,.153)],z,z+.054,"burnt-orange-flat","abs-black",1.21)
    box("control-deck","piano",-.755,-.583,.022,.162,-.611,.611,"teal-flat","housing-steel",1.16)
    box("keybed","piano",-.585,-.432,.022,.084,-.611,.611,"brown-black","housing-steel",1.15)
    for key in range(0,52,whiteGroup):
        z=-.6105+key*.0235
        hi=min(.6105,z+whiteGroup*.0235-.001)
        box("ivory-"+str(key),"piano",-.583,-.429,.084,.117,z,hi,"mustard-flat" if cornerWear and key in [26,28] else "cream","key-acrylic",1.19)
    for idx in range(51):
        if idx%7 in (0,2,3,5,6) and idx%blackStep==0:
            z=-.6105+(idx+1)*.0235
            box("ebony-"+str(idx),"piano",-.583,-.488,.117,.137,z-.006,z+.006,"brown-black","key-black",1.20)
    box("lcd","piano",-.685,-.655,.162,.163,-.075,.035,"brown-black","lcd-glass",1.23)
    for j,z in enumerate(buttons):box("voice-key-"+str(j),"piano",-.654,-.637,.162,.169,z,z+.014,"mustard-flat","abs-black",1.24)
    box("volume-fader","piano",-.695,-.665,.162,.170,-.468,-.449,"burnt-orange-flat","abs-black",1.24)
    if cornerWear:box("price-sticker","piano",-.744,-.702,.162,.163,.424,.501,"cream","paper-label",1.23)
    for tag,x,sign in [("a",-.013,1),("b",.013,-1)]:
        b="stand-leg-"+tag
        f.path("folding-tube-"+tag,b,[(x,.015,-.450*sign,.0125),(x,.049,.450*sign,.0125)],"brown-black","stand-steel",1.10)
        for side,y,z in [("foot",.015,-.45*sign),("arm",.049,.45*sign)]:
            f.path(tag+"-"+side,b,[(-.199,y,z,.0125),(.199,y,z,.0125)],"burnt-orange-flat","stand-steel",1.13)
            for k,xx in enumerate([-.189,.189]):
                f.orb(tag+"-"+side+"-pad-"+str(k),b,(xx,y,z),(.021,.015,.015),"brown-black","foam-sleeve",1.14)
    f.orb("stand-pivot","stand-hub",(0,.032,0),(.022,.023,.023),"mustard-flat","zinc-steel",1.15)
    box("pedal-base","pedal",-1.060,-.880,.015,.023,.100,.200,"brown-black","rubber",1.13)
    box("pedal-heel","pedal",-1.060,-1.000,.019,.063,.100,.200,"teal-flat","abs-black",1.14)
    f.slab("sustain-lever","pedal-plate",[(-1.043,.044),(-.887,.065),(-.880,.079),(-.934,.076),(-1.036,.059)],.115,.185,"mustard-flat","chrome-steel",1.15)
    box("adapter-brick","psu",-1.040,-.985,.015,.050,-.510,-.390,"brown-black","abs-black",1.13)
    for half in [0,1]:
        pts=[(-1.012+.043*math.cos(math.pi*(half+k/8)),.018,-.345+.043*math.sin(math.pi*(half+k/8)),.003) for k in range(9)]
        f.path("power-coil-"+str(half),"psu",pts,"teal-flat","copper-cord",1.14)
    ch=decisions(("Used stage piano, fitted soft case and folding X-stand.","Gebrauchtes Stagepiano mit passender Softtasche und klappbarem X-Ständer."),("Separate sustain pedal and adapter sit beside the opened case.","Separates Haltepedal und Netzteil liegen neben der geöffneten Tasche."),(f"Naturals are grouped in spans of {whiteGroup}.",f"Untertasten werden in Gruppen zu {whiteGroup} gezeichnet."),("Individual textile fibres are omitted.","Einzelne Gewebefasern entfallen."))
    f.write(ch,ch,{"en":"Used 88-key stage piano.","de":"Gebrauchtes Stagepiano mit 88 Tasten."} if s==50 else None)
if __name__=="__main__":
    piano(50,1,1,[.082,.106,.130,.154,.178,.202,.226,.250,.274,.298,.322,.346],True)
    piano(100,2,1,[.084,.119,.154,.189,.224,.259,.294,.329],True)
    piano(200,3,2,[.088,.137,.186,.235,.284,.333],False)
    piano(500,5,3,[.095,.171,.247,.323],False)
