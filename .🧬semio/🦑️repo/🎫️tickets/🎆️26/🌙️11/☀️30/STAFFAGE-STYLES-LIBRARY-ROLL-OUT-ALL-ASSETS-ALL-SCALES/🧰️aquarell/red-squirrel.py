"""🐿️ Watercolour red squirrel with a copper brush tail, upright ears and a paper bib."""
from garden import draw
PIGMENT={"red":("fur-red","burnt-sienna-pale",.77),"copper":("fur-red","burnt-sienna",.83),"tail":("tail-fur","burnt-sienna-pale",.80),"rust":("tail-fur","burnt-sienna",.83),"paper":("fur-white","paper",.90),"eye":("cornea","sepia",.93),"nose":("bare-skin","sepia",.79)}
def squirrel(p,plume,legs,light):
    s=p.s.scale
    p.dab("haunch","spine-r","red",4,(.015,.001,0),(.030,.031,.026))
    p.dab("saddle","lumbar","red",4,(.057,.006,0),(.036,.024,.022))
    p.dab("breast","spine-f","red",4,(.101,-.001,0),(.053,.028,.025))
    p.blade("throat","neck","red",4,(-.008,0,.020,.019),(.017,.002,.018,.017),(.036,0,.013,.012))
    p.dab("forehead","head","red",5,(.174,.015,0),(.034,.020,.020))
    p.dab("muzzle","head","red",5,(.200,.006,0),(.014,.011,.014))
    for k,(b,w,hue) in enumerate(plume):
        length=[.026,.032,.030,.034,.030,.023][b-1]
        p.blade("brush-"+str(b),"tail-"+str(b),hue,3,(-.011,0,w*.64,w*.78),(length*.32,.002,w*.86,w),(length*.83,.001,w*.78,w*.9),(length+.011,0,w*.33,w*.48))
    if s==50:
        p.dab("tail-pool","tail-4","rust",4,(-.113,.047,-.021),(.030,.012,.010))
        p.dab("white-bib","spine-f","paper",5,(.115,-.019,-.008),(.032,.009,.017))
    elif light:p.dab("light-bib","spine-f","paper",5,(.116,-.021,-.006),(.029,.008,.015))
    for side,sgn in [("n",-1),("f",1)]:
        layer=6 if sgn<0 else 2
        hue="copper" if sgn<0 else "red"
        p.cloud("ear-tuft-"+side,"head",hue,layer,(.169,.025,sgn*.013,.008,.006),(.170,.047,sgn*.015,.005,.004),(.164,.058,sgn*.017,.001,.001))
        if s<=100:p.dab("eye-"+side,"head","eye",7,(.186,.020,sgn*.018),(.004,.004,.002))
        for b,length,r0,r1 in legs:
            bone=b+"-"+side
            p.blade("paw-"+bone,bone,hue,layer,(-.004,0,r0*.65,r0*.69),(length*.23,0,r0,r0*.86),(length*.72,.001,r1*1.12,r1),(length+.002,0,r1*.65,r1*.62))
    p.dab("nose-tip","head","nose",6,(.210,.007,0),(.0038,.003,.006))
    for group in [p.solids,*p.s.views.values()]:
        for part in group:
            if part["id"] in ['tail-pool', 'white-bib', 'light-bib']:part["role"]="texture"
def fine(p):squirrel(p,[(1,.014,"tail"),(2,.021,"tail"),(3,.026,"tail"),(4,.030,"tail"),(5,.028,"rust"),(6,.019,"tail")],[("arm",.040,.010,.007),("forearm",.040,.008,.005),("hand",.033,.007,.004),("thigh",.050,.019,.012),("shank",.058,.012,.007),("foot",.061,.008,.005)],True)
def middle(p):squirrel(p,[(1,.014,"tail"),(2,.019,"tail"),(3,.026,"tail"),(4,.028,"tail"),(5,.026,"rust"),(6,.019,"tail")],[("arm",.040,.010,.007),("forearm",.040,.008,.005),("hand",.033,.007,.004),("thigh",.050,.018,.012),("shank",.058,.011,.007),("foot",.061,.008,.005)],True)
def small(p):squirrel(p,[(1,.016,"tail"),(2,.021,"tail"),(3,.027,"tail"),(4,.029,"tail"),(5,.027,"rust"),(6,.019,"tail")],[("arm",.043,.010,.007),("forearm",.042,.009,.006),("hand",.030,.007,.004),("thigh",.052,.019,.013),("shank",.060,.013,.007),("foot",.062,.009,.005)],False)
def distant(p):squirrel(p,[(1,.016,"tail"),(2,.022,"tail"),(3,.027,"tail"),(4,.030,"rust"),(5,.027,"tail"),(6,.018,"tail")],[("arm",.044,.011,.007),("forearm",.042,.009,.006),("hand",.030,.007,.004),("thigh",.052,.019,.013),("shank",.060,.013,.007),("foot",.062,.009,.005)],False)
draw("🐕️animals/red-squirrel","spine-r",PIGMENT,[("Red squirrel with an arched copper brush and a pale breast.","Eichhörnchen mit kupferfarbenem Schweif und heller Brust."),("Long hind feet counterbalance the compact head and upright ear tufts.","Lange Hinterfüße bilden das Gegengewicht zum kleinen Kopf mit spitzen Ohrpinseln.")],[(50,fine,[.039,0,.058,.022,.021,.021],["Six tail washes curl above the seated body.","Sechs Schweiflasuren rollen sich über dem sitzenden Körper."],["Claw grooves merge into pointed toes.","Krallenrillen gehen in spitze Zehen über."]),(100,middle,[.039,0,.060,.022,.040,.021],["One copper tail tip and a paper bib.","Eine kupferfarbene Schweifspitze und ein heller Brustlatz."],["Individual fur locks merge.","Einzelne Felllocken verschmelzen."]),(200,small,[0,0,.05,.02,.001],["Coarse plume volumes follow the curl.","Grobe Schweifvolumen folgen der Krümmung."],["Whiskers and bib are omitted.","Schnurrhaare und Brustlatz entfallen."]),(500,distant,[0,0,.05,.02,.001],["The tail turns at six joints.","Der Schweif dreht sich an sechs Gelenken."],["Individual hairs and eye accents are omitted.","Einzelhaare und Augenakzente entfallen."])])
