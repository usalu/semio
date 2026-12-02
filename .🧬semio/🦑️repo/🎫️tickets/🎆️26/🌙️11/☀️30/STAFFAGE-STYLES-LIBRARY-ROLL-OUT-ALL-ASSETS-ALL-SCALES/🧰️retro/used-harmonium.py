"""🎹 Walnut suction organ with paired carpeted treadles and ten ivory stop knobs."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-47-study"
def organ(s,seams,blacks,stops,carving):
    f=Fig("used-harmonium","🪑️objects/used-harmonium",s,pen={50:.013,100:.010,200:.007,500:.005}[s])
    def box(tag,bone,x0,x1,y0,y1,z0,z1,c,m,order):
        f.slab(tag,bone,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,c,m,order)
    side=[(0,0),(.465,0),(.472,.039),(.406,.058),(.408,.572),(.457,.604),(.530,.632),(.53,.734),(.435,.755),(.425,.971),(.372,.98),(0,.98)]
    for i,z in enumerate([-.6,.578]):
        f.slab("veneered-cheek-"+str(i),"case",side,z,z+.022,"burnt-orange-flat","veneered-softwood",1.24)
    box("back","case",0,.015,.03,.98,-.578,.578,"burnt-orange-flat","veneered-softwood",1.07)
    box("bottom-board","case",.014,.413,.023,.042,-.578,.578,"mustard-flat","pine",1.09)
    box("air-reservoir","case",.018,.370,.336,.466,-.55,.55,"teal-flat","rubber-cloth",1.13)
    box("action-chest","case",.024,.373,.485,.666,-.548,.548,"mustard-flat","action",1.16)
    box("kneeboard","case",.386,.410,.434,.636,-.568,.568,"burnt-orange-flat","veneered-softwood",1.28)
    box("keybed","case",.340,.505,.655,.690,-.578,.578,"brown-black","beech",1.31)
    box("white-keys","case",.340,.505,.690,.720,-.4235,.4235,"cream","celluloid",1.36)
    for k in seams:
        z=-.4235+k*.847/36
        box("key-line-"+str(k),"case",.343,.505,.718,.721,z-.0007,z+.0007,"brown-black","action",1.39)
    for k in blacks:
        z=-.4235+k*.847/36
        box("sharp-"+str(k),"case",.343,.439,.720,.735,z-.0065,z+.0065,"brown-black","ebonised-wood",1.40)
    for j,z in enumerate([-.502,.502]):
        box("end-block-"+str(j),"case",.338,.502,.688,.73,z-.065,z+.065,"burnt-orange-flat","beech",1.41)
    box("fallboard","fall",.362,.527,.735,.747,-.577,.577,"burnt-orange-flat","veneered-softwood",1.46)
    box("stoprail","case",.383,.420,.889,.969,-.565,.565,"teal-flat","veneered-softwood",1.43)
    for k in stops:
        z=-.315+.070*k
        f.run("register-stem-"+str(k),"stops",[(.418,.95,.006,.006,2),(.46 if 3<=k<=6 else .443,.95,.006,.006,2)],"brown-black","ebonised-wood",1.47,zc=z)
        f.orb("register-knob-"+str(k),"stops",(.462 if 3<=k<=6 else .447,.95,z),(.009,.013,.013),"cream","celluloid",1.49)
    box("top-lid","lid",.03,.43,.98,1,-.60,.60,"burnt-orange-flat","veneered-softwood",1.51)
    box("folding-music-desk","desk",.165,.385,1,1.015,-.35,.35,"teal-flat","veneered-softwood",1.52)
    crest=[(-.56,.98),(.56,.98),(.56,1.017),(.474,1.025),(.41,1.062),(.317,1.03),(.217,1.087),(.13,1.081),(.068,1.131),(0,1.15),(-.068,1.13),(-.14,1.082),(-.218,1.088),(-.318,1.030),(-.41,1.061),(-.477,1.025),(-.56,1.017)]
    f.stack("crest-plinth","case",[(.98,.015,.015,.560,18),(1.016,.015,.015,.560,18),(1.034,.015,.015,.406,16),(1.064,.015,.015,.259,14),(1.084,.015,.015,.166,12),(1.126,.015,.015,.065,10),(1.145,.015,.015,.018,8)],"burnt-orange-flat","veneered-softwood",1.56)
    for j,((z,y),(zz,yy)) in enumerate(zip(crest[2:],crest[3:])):
        if abs(zz-z)<.001:continue
        f.path("crest-carving-"+str(j),"case",[(.014,y,z,.007),(.014,yy,zz,.007)],"mustard-flat","veneered-softwood",1.58)
    for i,(tag,z) in enumerate([("l",.105),("r",-.105)]):
        tread="treadle-"+tag;ex="exhauster-"+tag
        f.slab("pedal-"+tag,tread,[(.153,.201),(.459,.060),(.469,.080),(.163,.224)],z-.080,z+.080,"burnt-orange-flat","beech",1.34)
        f.slab("worn-carpet-"+tag,tread,[(.172,.219),(.443,.092),(.444,.097),(.174,.225)],z-.064,z+.064,"teal-flat","wool-carpet",1.37)
        sign=1 if z>0 else -1
        box("exhauster-plank-"+tag,ex,.15,.36,.318,.330,min(.030*sign,.53*sign),max(.030*sign,.53*sign),"mustard-flat","pine",1.18)
        f.path("leather-strap-"+tag,"strap-"+tag,[(.15,.318,z,.009),(.172,.210,z,.008)],"brown-black","leather",1.38)
    for j,z in enumerate([-.605,.605]):
        f.orb("lift-handle-"+str(j),"case",(.213,.58,z),(.050,.012,.007),"mustard-flat","iron",1.58)
    if carving:box("dealer-label","case",.409,.411,.527,.566,-.213,-.131,"cream","paper-label",1.53)
    ch=decisions(("Five-octave suction harmonium with two carpeted pumping pedals.","Fünfoktaviges Saugwindharmonium mit zwei teppichbelegten Schöpfpedalen."),("The crested walnut cabinet houses a separate fallboard, folding music desk and a line of round stop knobs.","Das bekrönte Nussbaumgehäuse enthält einen eigenen Tastendeckel, ein Klappnotenpult und eine Reihe runder Registerknöpfe."),(f"{len(stops)} stop knobs and {len(blacks)} black keys remain individually visible.",f"{len(stops)} Registerknöpfe und {len(blacks)} Obertasten bleiben einzeln sichtbar."),("Fine shellac crazing is omitted.","Feine Schellackrisse entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used German pedal harmonium.","de":"Gebrauchtes deutsches Pedalharmonium."} if s==50 else None)
if __name__=="__main__":
    sharps=[k for k in range(1,36) if (k-1)%7 in [0,1,3,4,5]]
    organ(50,range(1,36),sharps,range(10),True)
    organ(100,range(2,36,2),sharps,range(10),True)
    organ(200,range(3,36,3),sharps[::2],range(0,10,2),False)
    organ(500,range(6,36,6),sharps[::3],[0,3,6,9],False)
