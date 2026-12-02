"""🦌 Summer roe buck in pale ochre, white rump, two ears and short branched antlers."""
from garden import draw
INK={"ochre":("summer-coat","yellow-ochre-pale",.79),"red":("summer-coat","burnt-sienna",.76),"deep":("summer-coat","burnt-sienna-pale",.81),"rump":("white-coat","paper",.92),"hoof":("hoof-horn","sepia",.84),"nose":("bare-skin","sepia",.85),"horn":("antler-bone","sepia",.76)}
def buck(p,legs,tines,marks):
    s=p.s.scale
    if s<500:
        p.dab("croup","pelvis","ochre",4,(.025,-.002,0),(.137,.121,.089))
        p.dab("waist","lumbar","ochre",4,(.21,-.034,0),(.147,.149,.092))
        p.dab("heart-girth","thorax","ochre",4,(.443,-.050,0),(.205,.159,.098))
    else:p.dab("body-wash","thorax","ochre",4,(.266,-.042,0),(.374,.165,.099))
    if marks:p.dab("white-rump","pelvis","rump",5,(-.072,.009,-.018),(.041,.078,.073))
    p.dab("brisket-pool","thorax","deep",5,(.470,-.092,-.041),(.139,.102,.059))
    p.blade("rising-neck","neck","ochre",4,(-.041,0,.088,.071),(.066,.007,.084,.064),(.188,.007,.068,.054),(.320,0,.050,.041))
    p.blade("tapered-face","head","ochre",5,(-.029,.004,.046,.039),(.044,.014,.052,.045),(.117,.010,.042,.034),(.209,0,.023,.024))
    p.dab("muzzle-leather","jaw","nose",6,(.930,.090,0),(.014,.014,.018))
    for side,sign in [("n",-1),("f",1)]:
        layer=6 if sign<0 else 2
        p.cloud("large-ear-"+side,"ear-"+side,"deep",layer,(.783,.230,sign*.028,.012,.014),(.775,.276,sign*.055,.022,.024),(.770,.321,sign*.073,.016,.018),(.755,.352,sign*.086,.003,.003))
        p.branch("antler-beam-"+side,"head","horn",layer,(.823,.233,sign*.031,.010),(.837,.292,sign*.042,.009),(.829,.357,sign*.055,.007),(.849,.417,sign*.065,.003))
        if tines:
            p.branch("brow-tine-"+side,"head","horn",layer,(.836,.303,sign*.043,.006),(.862,.330,sign*.053,.004),(.866,.353,sign*.052,.002))
            if s==50:p.branch("rear-tine-"+side,"head","horn",layer,(.830,.352,sign*.054,.006),(.814,.385,sign*.062,.004),(.820,.413,sign*.067,.002))
        if s<=100:p.dab("eye-"+side,"head","nose",7,(.811,.192,sign*.043),(.012,.009,.006))
        for seg,suffix,L,a,b in legs:
            bone=seg+"-"+suffix+side
            if seg=="hoof":L-=.008
            ink="hoof" if seg=="hoof" else "deep" if sign>0 else "ochre"
            p.blade("wash-"+bone,bone,ink,layer,(-.012,0,a*.75,a*.52),(.18*L,.002,a,a*.54),(.72*L,-.001,b*1.17,b*.70),(L,0,b,b*.66))
    for group in [p.solids,*p.s.views.values()]:
        for part in group:
            if part["id"] in ['brisket-pool', 'white-rump']:part["role"]="texture"
def fine(p):buck(p,[("thigh","h",.191,.068,.037),("shank","h",.232,.039,.023),("cannon","h",.235,.022,.015),("hoof","h",.090,.018,.016),("humerus","f",.159,.060,.038),("forearm","f",.204,.039,.023),("cannon","f",.173,.022,.015),("hoof","f",.092,.018,.016)],True,True)
def study(p):buck(p,[("thigh","h",.192,.066,.037),("shank","h",.231,.038,.023),("cannon","h",.233,.022,.016),("hoof","h",.090,.019,.016),("humerus","f",.160,.059,.038),("forearm","f",.202,.037,.023),("cannon","f",.174,.023,.016),("hoof","f",.091,.018,.016)],True,True)
def small(p):buck(p,[("thigh","h",.196,.063,.036),("shank","h",.232,.036,.023),("cannon","h",.236,.023,.016),("hoof","h",.090,.019,.016),("humerus","f",.163,.057,.036),("forearm","f",.204,.037,.024),("cannon","f",.174,.023,.016),("hoof","f",.092,.019,.016)],False,True)
def distant(p):buck(p,[("thigh","h",.196,.062,.035),("shank","h",.231,.036,.023),("cannon","h",.238,.023,.016),("hoof","h",.094,.019,.016),("humerus","f",.161,.055,.036),("forearm","f",.205,.036,.023),("cannon","f",.176,.024,.016),("hoof","f",.093,.019,.016)],False,False)
draw("🐕️animals/roe-deer","pelvis",INK,[("Alert summer roe buck in pale ochre.","Sichernder Rehbock im hellen Sommerocker."),("Long ears sit below paired short antlers, and fine cannons carry the barrel.","Lange Ohren sitzen unter den kurzen Geweihstangen, schlanke Läufe tragen den Rumpf.")],[(50,fine,[.37,0,.44,.08,.025,.66],["Two antler forks, a white rump patch and a dark muzzle.","Zwei Geweihgabeln, ein heller Spiegel und eine dunkle Schnauze."],["Individual coat hairs are omitted.","Einzelne Fellhaare entfallen."]),(100,study,[.37,0,.44,.08,.048,.66],["The brow tines remain above the ear tips.","Die Augsprossen bleiben über den Ohrspitzen sichtbar."],["The rear tines merge into the beams.","Die hinteren Sprossen gehen in den Stangen auf."]),(200,small,[.37,0,.44,.08,.090,.66],["One stroke per antler above the paper rump.","Je ein Geweihstrich über dem hellen Spiegel."],["Eyes and tines are omitted.","Augen und Geweihsprossen entfallen."]),(500,distant,[.37,0,.44,.08,.165,.66],["One barrel and one chest pool over moving legs.","Ein Rumpffleck und eine Brustlasur über beweglichen Läufen."],["The rump marking merges into the first wash.","Der Spiegel geht in der ersten Lasur auf."])])
