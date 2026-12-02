"""🛁 End-stored enamel bath with a paper-white rolled rim and a faded blue shell."""
from board import ALL,soft
from ra41_spun import pages,pool,board,panel
INK={"shell":("enamelled-steel","ultramarine-pale",.81),"rim":("enamel-white-aged","paper",.96),"shadow":("galvanised-steel","ultramarine",.74),"foot":("pe-hd-black","sepia",.83),"rust":("rust-chip","burnt-sienna",.77),"felt":("moving-blanket","burnt-sienna-pale",.79)}
def paint(p,levels,chips,quilts):
    board(p,"removal-quilt","blanket","felt",1,-.43,.07,0,.018,-.50,.50)
    for j,z in enumerate(quilts):p.branch("quilt-seam"+str(j),"blanket","rust",1.3,(-.40,.018,z,.003),(.043,.018,z+.019,.003))
    a=[(.014,-.344),(.046,-.375),(1.653,-.375),(1.70,-.34),(1.70,.34),(1.654,.375),(.046,.375),(.014,.344)]
    b=[(.067,-.295),(.102,-.326),(1.592,-.326),(1.637,-.290),(1.637,.290),(1.592,.326),(.102,.326),(.067,.295)]
    for j in range(8):
        k=(j+1)%8
        panel(p,"rolled-rim"+str(j),"tub","rim",4,[a[j],a[k],b[k],b[j]],-.019,.004)
    q=[.70710678,0,0,.70710678]
    for name,i,end in [("near",-1,False),("far",1,False),("head",1,True),("toe",-1,True)]:
        sections=[(mid+i*length,dep,0,.008,wide,14) if end else (mid,dep,i*wide,length,.008,14) for dep,mid,length,wide in levels]
        mat,sw,tone=INK["rim" if end else "shell"]
        p._loft("wall-"+name,"tub",sections,q,sw,tone,3.8,"body",ALL)
        p.add(soft("wall-"+name,"tub",mat,sw,sections,rot=q,tone=tone))
    panel(p,"enamel-pan","tub","rim",3,[(.201,-.22),(.234,-.265),(1.420,-.265),(1.477,-.216),(1.477,.216),(1.42,.265),(.234,.265),(.201,.22)],.393,.402)
    world=lambda q:p.world("tub",q)
    for j,x in enumerate([.445,1.235]):
        p.branch("support"+str(j),"feet","shadow",4.4,(*world((x,.405,-.278)),.013),(*world((x,.405,.278)),.013))
        for k,z in enumerate([-.235,.235]):
            p.branch("level-foot"+str(j)+str(k),"feet","shadow",4.6,(*world((x,.406,z)),.010),(*world((x,.557,z)),.010))
            p.dab("pad"+str(j)+str(k),"feet","foot",4.7,world((x,.56,z)),(.017,.014,.017))
    p.dab("waste","tub","shadow",4,world((.288,.388,0)),(.014,.028,.03))
    for j,(x,z) in enumerate(chips):p.dab("enamel-chip"+str(j),"tub","rust",4.4,world((x,-.021,z)),(.005,.014,.009))
    pool(p,{"enamel-chip"+str(j) for j in range(len(chips))})
pages("🪑️objects/used-bathtub","ground",INK,[["Paper-white bath rim over a faded blue steel shell.","Papierweißer Wannenrand über verblasster blauer Stahlschale."],["The bath stands end-up with four adjustable feet behind its tapered pan.","Die Wanne steht stirnseitig mit vier Stellfüßen hinter der verjüngten Mulde."]],[-0.31,0,0.36,0.44,0],[
    (lambda p:paint(p,[(0,.850,.786,.328),(.06,.851,.765,.321),(.235,.852,.706,.298),(.362,.842,.659,.276),(.398,.840,.638,.266)],[(.11,-.35),(.38,.35),(1.54,-.35)],[-.34,-.13,.08,.29]),0.025,["Three oxide chips and four quilt seams.","Drei Roststellen und vier Steppnähte."],["Fine silicone beads disappear.","Feine Silikonraupen entfallen."]),
    (lambda p:paint(p,[(0,.850,.786,.328),(.15,.852,.737,.307),(.35,.841,.663,.279),(.398,.840,.638,.266)],[(.11,-.35),(1.54,-.35)],[-.24,.19]),0.048,["Two chips interrupt the pale rim.","Zwei Schäden unterbrechen den hellen Rand."],["Fine creases disappear.","Feine Falten entfallen."]),
    (lambda p:paint(p,[(0,.850,.786,.328),(.23,.850,.704,.296),(.398,.840,.638,.266)],[(.11,-.35)],[]),0.09,["One rust mark and a hollow blue bowl.","Ein Rostfleck und eine hohle blaue Schale."],["Quilt seams disappear.","Steppnähte entfallen."]),
    (lambda p:paint(p,[(0,.850,.786,.328),(.398,.840,.638,.266)],[],[]),0.165,["Two tapered wall sections define the hollow pan.","Zwei verjüngte Wandabschnitte zeichnen die Hohlform."],["Separate rust spots disappear.","Einzelne Roststellen entfallen."]),
])
