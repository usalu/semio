"""☕ A sleepy morning walker wraps her mitts around a flared paper cup."""
import sys

from e_kit import Carry, text


def build(scale):
    slot = (50,100,200,500).index(scale)
    def pick(*values):
        return values[slot]

    k=Carry("👤️humans/person-drinking-coffee",scale,pen=.04 if scale==500 else None)
    for side,sign in (("l",1),("r",-1)):
        for bone,end,radius,m in (("arm",.318,.032,"wool-jacket"),("forearm",.25,.027,"wool-jacket"),("thigh",.418,.034,"corduroy"),("shank",.41,.03,"corduroy")):
            name=bone+"-"+side
            k.noodle(name,name,"ink",m,0,end,radius*pick(1,1.06,1.22,1.48))
        k.bead("loafer-"+side,"foot-"+side,"cherry","suede-sneaker",(.013,.066,sign*.091),(.111,.066,.074))
        k.bead("toe-"+side,"toe-"+side,"cherry","suede-sneaker",(.162,.057,sign*.091),(.105,.057,.083))
        k.own_bead("palm-"+side,"hand-"+side,"cream","skin",(.051,0,0),(.07,.052,.044))
        for digit,span in (("index",.040),("middle",.043),("ring",.04),("little",.035)):
            if scale <=100 or digit in ("index","little"):
                for joint,end in (("proximal",span),("middle",.026),("distal",.021)):
                    bone=digit+"-"+joint+"-"+side
                    k.noodle(bone,bone,"cream","skin",0,end,pick(.016,.017,.021,.023))
        for joint,end in (("metacarpal",.037),("proximal",.033),("distal",.031)):
            bone="thumb-"+joint+"-"+side
            k.noodle(bone,bone,"cream","skin",0,end,pick(.02,.022,.023,.025))
        if scale<=100:
            k.bead("sock-"+side,"shank-"+side,"sunflower","cotton-sock",(.001,.158,sign*.091),(.047,.064,.045))
            k.own_bead("cuff-"+side,"forearm-"+side,"cherry","wool-jacket",(.228,0,0),(.035,.05,.05))
        if scale<=200:
            k.bead("sleepy-eye-"+side,"head","ink","skin",(.161,1.528,sign*.073),(.018,.021,.034))
    k.bead("trousers","pelvis","grass","corduroy",(-.018,.85,0),(.137,.157,.171))
    if scale<=100:
        rows=[(.818,.003,.121,.159),(.85,-.003,.153,.187),(.924,-.012,.161,.192),(1.04,-.026,.156,.18),(1.151,-.039,.137,.16),(1.272,-.045,.139,.164),(1.365,-.041,.124,.143),(1.415,-.035,.088,.109)]
        if scale==100:
            rows=[(.82,.001,.12,.16),(.88,-.003,.162,.188),(1.003,-.024,.155,.184),(1.16,-.036,.138,.161),(1.33,-.043,.133,.154),(1.418,-.034,.088,.109)]
        k.egg("jacket","lumbar","cherry","wool-jacket","y",rows)
    else:
        k.bead("jacket","lumbar","cherry","wool-jacket",(-.024,1.116,0),(.16,.303,.19))
    k.bead("hood","torso","cherry","wool-jacket",(-.108,1.365,0),(.072,.099,.156))
    k.bead("face","head","cream","skin",(.003,1.51,0),(.169,.192,.191))
    k.bead("swoop","head","shade","hair",(-.028,1.656,.022),(.17,.088,.178))
    k.bead("forelock","head","shade","hair",(.088,1.612,.091),(.084,.082,.084))
    k.bead("nose","head","cherry","skin",(.173,1.488,0),(.051,.045,.054))
    if scale<=100:
        k.bead("collar","torso","sunflower","wool-jacket",(-.005,1.362,0),(.124,.043,.15))
    if scale==50:
        for i,y in enumerate((.992,1.121,1.246)):
            k.bead("toggle-"+str(i),"lumbar","sunflower","wool-jacket",(.123,y,0),(.017,.017,.046))
        k.bead("mouth","head","ink","skin",(.151,1.422,0),(.017,.018,.036))
    cuprows=pick([(-.045,0,.039,.039),(-.035,0,.046,.046),(-.01,0,.048,.048),(.024,0,.055,.055),(.06,0,.061,.061),(.085,0,.067,.067),(.095,0,.065,.065)],[(-.045,0,.043,.043),(-.018,0,.052,.052),(.046,0,.061,.061),(.094,0,.069,.069)],[(-.049,0,.045,.045),(-.028,0,.052,.052),(.047,0,.064,.064),(.096,0,.074,.074)],[(-.056,0,.05,.05),(-.009,0,.059,.059),(.098,0,.077,.077)])
    k.own("cup","cup","cream","paper-cup",cuprows)
    k.own_bead("coffee","cup","shade","coffee",(.091,0,0),(.012,.06,.06))
    if scale<=200:
        k.own("sleeve","cup","sunflower","cardboard-sleeve",[(-.019,0,.053,.053),(-.009,0,.056,.056),(.038,0,.063,.063),(.045,0,.061,.061)])
    if scale<=100:
        k.own_bead("rolled-lip","cup","cream","paper-cup",(.087,0,0),(.012,.072,.072))
        k.own_bead("surface","cup","shade","coffee",(.097,0,0),(.005,.059,.059))
    k.carried()
    k.finish()
    detail=pick(text("Half-shut eyes, three toggles and a rolled cup rim.","Halb geschlossene Augen, drei Knebel und ein gerollter Becherrand."),text("Cream hands keep separate digits around the sleeve.","Cremefarbene Hände umgreifen mit einzelnen Fingern die Manschette."),text("The sleeve broadens and the eye marks remain.","Die Manschette wird breiter, die Augenstriche bleiben."),text("A flared cream cup with a dark surface sits above red boots.","Über den roten Schuhen steht ein heller konischer Becher mit dunkler Oberfläche."))
    decisions=dict(essence=text("A sleepy coffee drinker in a cherry-red coat.","Eine verschlafene Kaffeetrinkerin im kirschroten Mantel."),proportions=text("Full cheeks and swooping hair lean over a deliberately broad cup.","Volle Wangen und geschwungenes Haar über einem bewusst breiten Becher."),simplified=detail,omitted=text("Fabric ribs, labels and paper seams.","Stoffrippen, Etiketten und Papiernähte."))
    k.write(decisions,decisions,text("Handcrafted for the cupped hands and sip cycle.","Von Hand für die hohlen Hände und die Trinkbewegung modelliert."),created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
