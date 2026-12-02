"""🐑 Full-fleece ewe with a broken paper-white back and an ultramarine belly glaze."""
from garden import draw
INK={"fleece":("fleece","yellow-ochre-pale",.54),"light":("fleece","paper",.88),"blue":("fleece","shadow-blue",.59),"face":("short-hair","neutral-tint-pale",.72),"leg":("short-hair","burnt-sienna-pale",.72),"hoof":("hoof-horn","sepia",.82),"nose":("bare-skin","neutral-tint",.82)}
def ewe(p,locks,legs,eye):
    s=p.s.scale
    if s<=100:
        p.dab("hind-fleece","pelvis","fleece",4,(.099,-.044,0),(.263,.228,.217))
        p.dab("saddle","lumbar","fleece",4,(.32,-.047,.002),(.267,.230,.220))
        p.dab("shoulder-fleece","thorax","fleece",4,(.553,-.050,.001),(.238,.227,.216))
    else:p.dab("wool-barrel","lumbar","fleece",4,(.309,-.041,.001),(.474,.230,.222))
    p.blade("wool-neck","neck","fleece",4,(-.10,.002,.107,.099),(.055,.007,.118,.111),(.193,.012,.097,.083),(.314,0,.065,.060))
    p.blade("face","head","face",5,(-.036,.002,.055,.050),(.043,.004,.052,.061),(.147,-.008,.056,.045),(.228,-.001,.036,.034))
    if s<=200:p.dab("crown-curl","head","light",6,(.972,.210,0),(.039,.032,.048))
    p.dab("nose","jaw","nose",6,(1.067,.020,0),(.021,.017,.031))
    p.dab("belly-glaze","thorax","blue",5,(.475,-.153,-.086),(.242,.108,.122))
    for k,(x,y,z,rx,ry,rz) in enumerate(locks):
        p.dab("fleece-lock-"+str(k),"pelvis" if x<.19 else "lumbar" if x<.40 else "thorax","light",5,(x,y,z),(rx,ry,rz))
    for j,(b,L,r) in enumerate([("tail-1",.10,.047),("tail-2",.094,.036)]):
        p.blade("wool-"+b,b,"fleece",4,(-.03,0,r*.88,r),(L*.30,.004,r,r*1.04),(L*.83,0,r*.72,r*.78),(L+.008,0,r*.36,r*.43))
    p.dab("tail-lock","tail-2","fleece",4,(-.169 if s==500 else -.151,-.090,0),(.027,.032,.031))
    for side,sgn in [("n",-1),("f",1)]:
        layer=6 if sgn<0 else 2
        p.cloud("drooping-ear-"+side,"ear-"+side,"face",layer,(.944,.153,sgn*.121,.014,.017),(.941,.169,sgn*.109,.021,.033),(.944,.192,sgn*.075,.019,.036),(.948,.206,sgn*.045,.010,.009))
        if eye:p.dab("stock-eye-"+side,"head","nose",7,(.982,.143,sgn*.056),(.010,.008,.007))
        for seg,suffix,L,a,b in legs:
            bone=seg+"-"+suffix+side
            ink="hoof" if seg=="hoof" else "fleece" if seg in ["thigh","humerus"] else "leg" if sgn<0 else "face"
            if seg=="hoof":
                x=.020 if suffix=="h" else .671
                p.dab("wash-"+bone,bone,ink,layer,(x,-.573,sgn*.095),(.031,.017,.023))
                continue
            if s==500 and seg=="pastern":L-=.008
            p.blade("wash-"+bone,bone,ink,layer,(-.012,0,a*.69,a*.66),(.23*L,0,a,a*.81),(.77*L,.001,b*1.14,b),(L,0,b*.87,b*.85))
    for group in [p.solids,*p.s.views.values()]:
        for part in group:
            if part["id"]=="belly-glaze" or part["id"].startswith("fleece-lock-"):part["role"]="texture"
def fine(p):ewe(p,[(-.037,.091,-.084,.097,.083,.086),(.099,.125,-.072,.106,.064,.088),(.240,.127,-.048,.111,.059,.093),(.380,.130,-.060,.095,.058,.087),(.521,.126,-.035,.10,.060,.086),(.621,.105,-.051,.075,.069,.083)],[("thigh","h",.201,.098,.061),("shank","h",.216,.061,.032),("metatarsus","h",.18,.032,.024),("pastern","h",.070,.025,.023),("hoof","h",.040,.026,.025),("humerus","f",.152,.092,.057),("forearm","f",.185,.052,.028),("metacarpus","f",.138,.029,.024),("pastern","f",.068,.025,.023),("hoof","f",.039,.026,.024)],True)
def study(p):ewe(p,[(.022,.114,-.065,.128,.071,.089),(.249,.126,-.064,.138,.059,.097),(.519,.118,-.056,.128,.063,.094)],[("thigh","h",.202,.096,.060),("shank","h",.217,.059,.032),("metatarsus","h",.179,.033,.024),("pastern","h",.070,.025,.023),("hoof","h",.040,.026,.025),("humerus","f",.153,.09,.055),("forearm","f",.186,.05,.028),("metacarpus","f",.139,.029,.024),("pastern","f",.068,.025,.023),("hoof","f",.039,.026,.024)],True)
def small(p):ewe(p,[(.260,.108,-.07,.221,.073,.102)],[("thigh","h",.204,.095,.060),("shank","h",.219,.057,.032),("metatarsus","h",.18,.032,.024),("pastern","h",.072,.025,.023),("hoof","h",.040,.026,.024),("humerus","f",.153,.088,.054),("forearm","f",.186,.051,.030),("metacarpus","f",.14,.029,.024),("pastern","f",.069,.025,.023),("hoof","f",.040,.026,.024)],False)
def distant(p):ewe(p,[],[("thigh","h",.202,.093,.058),("shank","h",.217,.056,.031),("metatarsus","h",.18,.033,.024),("pastern","h",.10,.026,.023),("humerus","f",.155,.087,.054),("forearm","f",.186,.051,.030),("metacarpus","f",.14,.030,.025),("pastern","f",.10,.026,.023)],False)
draw("🐕️animals/sheep","pelvis",INK,[("Wool-breed ewe with a heavy ochre-white fleece.","Wollschaf mit schwerem ockerweißem Vlies."),("The hanging ears and short tail frame the wool barrel above thin legs.","Hängeohren und kurzer Schwanz fassen das Wollvlies über dünnen Beinen ein.")],[(50,fine,[.42,0,.5,.16,.025,.59],["Separate wool curls catch the upper-left light.","Einzelne Wolllocken fangen das Licht von links oben."],["Individual fibres are omitted.","Einzelne Wollfasern entfallen."]),(100,study,[.42,0,.50,.16,.048,.59],["Three highlights break the back silhouette.","Drei Lichtflecken gliedern die Rückenlinie."],["Curls merge into broad washes.","Locken verschmelzen zu breiten Lasuren."]),(200,small,[.42,0,.50,.16,.090,.59],["A single paper touch lies above the belly glaze.","Ein Papierlicht steht über der Bauchlasur."],["Eyes and small locks are omitted.","Augen und kleine Locken entfallen."]),(500,distant,[.42,0,.50,.16,.165,.59],["One wool barrel and a cool blue belly drop.","Ein Wollfleck mit einem kühlen blauen Tropfen am Bauch."],["Hooves merge with the pastern strokes.","Die Hufe gehen in den Fesselstrichen auf."])])
