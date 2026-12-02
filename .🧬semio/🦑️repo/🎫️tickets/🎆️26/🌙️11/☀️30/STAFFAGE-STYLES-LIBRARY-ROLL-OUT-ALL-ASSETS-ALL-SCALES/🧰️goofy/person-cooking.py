"""🍲 A cherry casserole on a bulbous butter-yellow cooker, stirred by a cook in a blue hoodie."""
import sys

from e_kit import Carry, text


def build(scale):
    index = (50,100,200,500).index(scale)
    def pick(*values):
        return values[index]

    k = Carry("👤️humans/person-cooking",scale,pen=.04 if scale == 500 else None)
    for side, sign in (("l",1),("r",-1)):
        for bone, length, radius, material in (
            ("arm",.311,pick(.027,.03,.035,.041),"fleece-sweatshirt"),
            ("forearm",.247,pick(.025,.027,.031,.038),"fleece-sweatshirt"),
            ("thigh",.411,pick(.034,.035,.04,.05),"denim"),
            ("shank",.403,pick(.028,.03,.036,.042),"denim"),
        ):
            name=bone+"-"+side
            k.noodle(name,name,"ink",material,0,length,radius)
        k.bead("heel-"+side,"foot-"+side,"grass","canvas-sneaker",(.021,.071,.089*sign),(.108,.071,.077))
        k.bead("toe-"+side,"toe-"+side,"grass","canvas-sneaker",(.158,.055,.089*sign),(.106,.055,.083))
        hand="hand-"+side
        k.own_bead("grip-"+side,hand,"cream","skin",(.064,0,0),(.081,.055,.052))
        if scale <= 100:
            k.own_rope("thumb-"+side,hand,"cream","skin",(.023,.037,0),(.069,.093,0),.029)
            k.own_bead("sleeve-"+side,"forearm-"+side,"sky","fleece-sweatshirt",(.214,0,0),(.044,.045,.045))
        if scale == 50:
            for digit,spread in (("first",.036),("middle",0),("last",-.036)):
                k.own_rope(digit+"-"+side,hand,"cream","skin",(.088,spread,.004),(.147,spread,.018),.02)
            k.bead("shoe-patch-"+side,"foot-"+side,"cream","canvas-sneaker",(.071,.117,.09*sign),(.048,.019,.052))
        if scale <= 200:
            k.bead("eye-"+side,"head","ink","skin",(.157,1.523,sign*.074),(.02,.036,.025))
    k.bead("jeans","pelvis","shade","denim",(-.016,.873,0),(.145,.189,.174))
    if scale <= 100:
        rows=[(.938,-.024,.112,.129),(.969,-.019,.145,.164),(1.028,-.02,.16,.185),(1.096,-.034,.169,.189),(1.189,-.046,.151,.172),(1.284,-.055,.128,.15),(1.395,-.045,.109,.137),(1.43,-.039,.078,.099)]
        if scale==100:
            rows=[(.94,-.02,.117,.139),(.984,-.026,.156,.178),(1.09,-.038,.169,.191),(1.225,-.05,.142,.163),(1.367,-.046,.124,.145),(1.43,-.04,.078,.097)]
        k.egg("sweatshirt","torso","sky","fleece-sweatshirt","y",rows)
    else:
        k.bead("sweatshirt","torso","sky","fleece-sweatshirt",(-.033,1.182,0),(.166,.255,.181))
    k.bead("cheeks","head","cream","skin",(-.004,1.495,0),(.176,.197,.191))
    k.bead("fringe","head","shade","hair",(-.041,1.635,0),(.17,.083,.194))
    k.bead("topknot","head","shade","hair",(-.136,1.711,0),(.083,.075,.09))
    k.bead("nose","head","cherry","skin",(.173,1.472,0),(.05,.049,.054))
    if scale<=100:
        k.bead("hood","torso","sky","fleece-sweatshirt",(-.118,1.341,0),(.076,.097,.132))
    if scale==50:
        k.own_rope("smile","head","ink","skin",(-.133,-.15,-.045),(-.138,-.148,.045),.012)
    rows=pick(
        [(0,.555,.178,.217),(.025,.55,.219,.254),(.082,.55,.25,.278),(.219,.548,.276,.29),(.472,.55,.28,.293),(.72,.55,.277,.292),(.813,.55,.261,.282),(.864,.55,.231,.25)],
        [(0,.55,.198,.238),(.045,.55,.244,.268),(.162,.55,.273,.29),(.58,.55,.28,.294),(.79,.55,.266,.284),(.866,.55,.238,.253)],
        [(0,.55,.2,.24),(.08,.55,.257,.28),(.44,.55,.282,.294),(.78,.55,.273,.285),(.872,.55,.239,.251)],
        [(0,.55,.21,.253),(.10,.55,.267,.282),(.53,.55,.282,.294),(.828,.55,.255,.272),(.88,.55,.224,.251)])
    k.egg("stove","counter","sunflower","laminate-chipboard","y",rows,exponent=2.9)
    k.bead("hob","counter","ink","glass-ceramic",(.55,.875,0),(.297,.035,.302))
    k.bead("casserole","pot","cherry","stainless-steel-pot",(.44,.982,-.14),(.139,.102,.136))
    k.bead("stock","pot","sky","water",(.44,1.056,-.14),(.106,.025,.102))
    k.own_rope("stirrer","spoon","shade","beech-wood",(-.105,0,0),(.162,0,0),pick(.016,.022,.028,.034))
    k.own_bead("spoon-bowl","spoon","shade","beech-wood",(.178,0,0),(.056,.026,.037))
    for side,sign in (("l",1),("r",-1)):
        k.bead("grip-pot-"+side,"pot","cherry","stainless-steel-pot",(.44,1.004,-.14+sign*.136),(.051,.033,.06))
    if scale <= 200:
        k.bead("drawer","counter","cream","laminate-chipboard",(.277,.661,0),(.048,.122,.229))
        k.bead("handle","counter","shade","laminate-chipboard",(.232,.683,0),(.026,.029,.116))
    if scale <= 100:
        k.bead("oven","counter","shade","laminate-chipboard",(.274,.364,0),(.036,.194,.228))
        for zone,z in (("front",.135),("rear",-.142)):
            k.bead("back-ring-"+zone,"counter","shade","glass-ceramic",(.686,.902,z),(.079,.014,.078))
    if scale==50:
        k.bead("oven-glass","counter","ink","glass-ceramic",(.245,.36,0),(.02,.13,.177))
        for i,z in enumerate((-.173,-.055,.055,.173)):
            k.bead("dial-"+str(i),"counter","cherry","laminate-chipboard",(.268,.797,z),(.038,.037,.037))
    k.carried()
    k.finish()
    detail=pick(text("Red cooker dials, a glass oven window, individual fingertips and two spare rings.","Rote Herdknöpfe, Ofenscheibe, einzelne Fingerspitzen und zwei freie Kochzonen."),text("The mitten keeps its thumb and the oven keeps a single door.","Der Fäustling behält den Daumen, der Ofen eine einzelne Tür."),text("A single drawer handle and two eyes remain.","Ein Schubladengriff und zwei Augen bleiben."),text("Cabinet, hob and bubbling casserole read as three coloured masses.","Schrank, Kochfeld und blubbernder Topf bilden drei Farbflächen."))
    decisions=dict(essence=text("A cook with a high bun stirs a little red pot on a butter-yellow cooker.","Eine Köchin mit hohem Dutt rührt im roten Topf auf einem buttergelben Herd."),proportions=text("Tiny red nose, full cheeks, long hose arms and a rounded stove.","Kleine rote Nase, volle Wangen, lange Gummiarme und ein gerundeter Herd."),simplified=detail,omitted=text("Fabric grain, lettering and reflections.","Stoffstruktur, Beschriftungen und Spiegelungen."))
    k.write(decisions,decisions,text("Hand-modelled kitchen scene with an independently rigged spoon and pot.","Von Hand modellierte Küchenszene mit getrennt beweglichem Löffel und Topf."),created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
