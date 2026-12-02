"""🛝 Timber A-frame with a flat swing and a bridled toddler cradle."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-46-study"
def playset(s,links,stones,bolts):
    f=Fig("used-double-swing","🪑️objects/used-double-swing",s,pen={50:.018,100:.015,200:.011,500:.008}[s])
    f.stack("gravel-bed","surfacing",[(-.15,0,1.05,1.67,22),(.025,0,1.05,1.67,22)],"cream","gravel-round-2-8",1.01)
    for i,(x,z) in enumerate(stones):
        f.orb("pebble-"+str(i),"surfacing",(x,.024,z),(.032,.009,.021),"mustard-flat","gravel-round-2-8",1.03)
    for tag,z in [("left",1.47),("right",-1.47)]:
        for direction,sign in [("back",-1),("front",1)]:
            b="leg-"+direction
            f.path(direction+"-shoe-"+tag,b,[(sign*.85,.005,z,.045),(sign*.798,.176,z,.047)],"teal-flat","steel-galvanised-weathered",1.10)
            f.path(direction+"-pine-"+tag,b,[(sign*.819,.119,z,.058),(sign*.067,2.185,z,.059),(sign*.015,2.363,z,.055)],"burnt-orange-flat","pine-weathered",1.13)
            f.path(direction+"-socket-"+tag,"beam",[(sign*.106,2.12,z,.065),(sign*.016,2.38,z,.069)],"teal-flat","steel-galvanised-weathered",1.18)
            if bolts:f.orb(direction+"-bolt-"+tag,"beam",(sign*.073,2.22,z+.057),(.015,.015,.013),"mustard-flat","steel-galvanised-weathered",1.20)
        f.run("cross-tie-"+tag,"tie",[(-.62,1,.060,.030,10),(.62,1,.060,.030,10)],"mustard-flat","pine-weathered",1.15,zc=z*1.060)
        f.path("cap-sleeve-"+tag,"beam",[(0,2.41,z-.075,.079),(0,2.41,z+.075,.079)],"teal-flat","steel-galvanised-weathered",1.19)
    f.path("top-beam","beam",[(0,2.410,-1.65,.070),(0,2.410,1.65,.070)],"burnt-orange-flat","pine-weathered",1.17)
    for b,z,low,inset in [("chain-flat-l",.83,.444,-.041),("chain-flat-r",.33,.444,.041),("chain-cradle-l",-.33,.95,-.038),("chain-cradle-r",-.83,.95,.038)]:
        f.orb(b+"-bearing","beam",(0,2.35,z),(.031,.050,.023),"mustard-flat","steel-galvanised-weathered",1.24)
        f.path(b,b,[(0,2.30,z,.007),(0,low,z+inset,.007)],"brown-black","steel-chain-worn",1.25)
        for k in range(links):
            t=(k+.5)/links
            f.orb(b+"-link-"+str(k),b,(0,2.30+(low-2.30)*t,z+inset*t),(.010,.012,.008),"mustard-flat","steel-chain-worn",1.26)
    f.stack("flat-seat","seat-flat",[(.400,0,.082,.222,6),(.435,0,.085,.225,7)],"brown-black","epdm-seat-black",1.33,zc=.58)
    f.stack("bucket-pan","seat-cradle",[(.420,0,.134,.217,7),(.444,.006,.140,.220,7)],"burnt-orange-flat","epdm-cradle-faded",1.33,zc=-.58)
    f.stack("high-back","seat-cradle",[(.438,-.142,.008,.220,12),(.677,-.142,.008,.216,12),(.70,-.142,.007,.191,8)],"burnt-orange-flat","epdm-cradle-faded",1.36,zc=-.58)
    for tag,z in [("left",-.368),("right",-.792)]:
        for side,x in [("front",.104),("back",-.116)]:
            f.path("bridle-"+tag+side,"seat-cradle",[(x,.666,z,.007),(0,.95,z,.007)],"brown-black","steel-chain-worn",1.41)
        f.path("side-guard-"+tag,"seat-cradle",[(-.137,.681,z,.012),(.136,.647,z,.013),(.136,.442,z,.013)],"mustard-flat","epdm-cradle-faded",1.39)
    f.path("cradle-crossbar","seat-cradle",[(.142,.633,-.788,.018),(.142,.633,-.372,.018)],"burnt-orange-flat","epdm-cradle-faded",1.41)
    f.path("crotch-strap","seat-cradle",[(.132,.431,-.58,.018),(.142,.631,-.58,.016)],"mustard-flat","epdm-cradle-faded",1.42)
    ch=decisions(("Two-bay swing with one flat rubber seat and one enclosed toddler cradle.","Doppelschaukel mit flachem Gummisitz und geschlossenem Kleinkindsitz."),("Two timber A-frames and gold ties carry four chains above the pale gravel bed.","Zwei A-Rahmen aus Holz und goldene Querhölzer tragen vier Ketten über hellem Kies."),(f"{links} highlighted links per chain.",f"{links} betonte Glieder pro Kette."),("Individual gravel grains are omitted.","Einzelne Kieskörner entfallen."))
    f.write(ch,ch,{"en":"Used double playground swing.","de":"Gebrauchte Doppelschaukel."} if s==50 else None)
if __name__=="__main__":
    playset(50,14,[(-.86,-1.3),(-.77,.57),(.89,1.21),(.68,-.70),(-.54,.18),(.22,.82),(.51,-1.48)],True)
    playset(100,8,[(-.86,-1.3),(.89,1.21),(.68,-.70),(.22,.82)],True)
    playset(200,4,[(-.86,-1.3),(.89,1.21)],False)
    playset(500,0,[],False)
