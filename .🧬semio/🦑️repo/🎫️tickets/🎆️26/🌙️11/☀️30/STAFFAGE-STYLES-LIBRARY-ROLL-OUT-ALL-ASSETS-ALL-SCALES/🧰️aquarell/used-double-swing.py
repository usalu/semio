"""🛝 Timber A frames straddle a gravel wash, a plank seat and a toddler cradle."""
from ra33_joinery import pages,pool,board
INK={"wood":("pine-weathered","burnt-sienna-pale",.85),"shoe":("steel-galvanised-weathered","ultramarine-pale",.79),"chain":("steel-chain-worn","sepia",.75),"flat":("epdm-seat-black","sepia",.83),"cradle":("epdm-cradle-faded","yellow-ochre-pale",.87),"gravel":("gravel-round-2-8","yellow-ochre-pale",.55)}
def paint(p,stones,links,collar):
    board(p,"raked-gravel","surfacing","gravel",1,-1.05,1.05,-.15,.023,-1.67,1.67)
    for j,(x,z) in enumerate(stones):p.dab("stone"+str(j),"surfacing","wood",1.3,(x,.024,z),(.042,.006,.029))
    for j,z in enumerate([-1.47,1.47]):
        for k,(b,x) in enumerate([("leg-front",.85),("leg-back",-.85)]):
            p.branch("pine"+str(j)+str(k),b,"wood",2,(x,.012,z,.055),(x*.55,1.15,z,.059),(0,2.38,z,.056))
            if collar:p.branch("shoe"+str(j)+str(k),b,"shoe",2.3,(x,.018,z,.063),(x*.934,.183,z,.060))
        p.branch("cross-tie"+str(j),"tie","wood",2.2,(-.615,1.01,z,.044),(.615,1.01,z,.045))
    p.branch("crossbeam","beam","wood",2.6,(0,2.416,-1.647,.072),(0,2.416,1.647,.072))
    for j,(b,z,h,shift) in enumerate([("chain-flat-l",.83,.439,-.041),("chain-flat-r",.33,.439,.041),("chain-cradle-l",-.33,.946,-.040),("chain-cradle-r",-.83,.946,.040)]):
        p.branch("hanging-chain"+str(j),b,"chain",3,(0,2.30,z,.007),(0,h,z+shift,.007))
        for k,t in enumerate(links):p.dab("link"+str(j)+"-"+str(k),b,"shoe",3.1,(0,2.30+(h-2.30)*t,z+shift*t),(.010,.018,.009))
    board(p,"rubber-seat","seat-flat","flat",3,-.086,.086,.402,.435,.354,.806)
    p.cloud("cradle-pan","seat-cradle","cradle",3,(0,.42,-.58,.129,.211,8),(.002,.452,-.58,.14,.221,8))
    board(p,"high-back","seat-cradle","cradle",3.2,-.151,-.132,.443,.696,-.798,-.362)
    for j,z in enumerate([-.79,-.37]):
        p.branch("guard"+str(j),"seat-cradle","cradle",3.3,(-.143,.674,z,.014),(.135,.645,z,.015),(.134,.447,z,.012))
        for k,x in enumerate([-.125,.116]):p.branch("bridle"+str(j)+str(k),"seat-cradle","chain",3.4,(x,.663,z,.007),(0,.95,z,.007))
    p.branch("crossbar","seat-cradle","cradle",3.5,(.138,.64,-.791,.017),(.138,.64,-.369,.017))
    p.branch("cradle-strap","seat-cradle","flat",3.5,(.132,.432,-.58,.016),(.14,.64,-.58,.014))
    pool(p,{"stone"+str(j) for j in range(len(stones))})

pages("🪑️objects/used-double-swing","ground",INK,[["Two hanging seats cast slender shadows across a gravel bed.","Zwei Hängesitze werfen schmale Schatten über das Kiesbett."],["A flat rubber seat hangs beside a high-sided ochre toddler cradle.","Ein flacher Gummisitz hängt neben dem ockerfarbenen Kleinkindkorb."]],[0,0,0.98,1.46,0],[
    (lambda p:paint(p,[(-.73,-1.1),(.48,.99),(.58,-.54),(-.21,.84)], [.12,.29,.45,.63,.81],True),0.025,["Gravel strokes and chain catches","Kiesstriche und Kettenglieder"],["Splintered fibres","Gesplitterte Fasern"]),
    (lambda p:paint(p,[(-.65,-1),(.52,.9)], [.25,.52,.78],True),0.048,["Upright shoes and high cradle","Pfostenschuhe und hoher Korb"],["Intermediate links","Mittlere Glieder"]),
    (lambda p:paint(p,[(.54,-.54)], [.45],False),0.09,["Single chain glints","Einzelne Kettenglanzpunkte"],["Foot sleeves","Fußhülsen"]),
    (lambda p:paint(p,[],[],False),0.165,["Two seat contours","Zwei Sitzkonturen"],["Gravel strokes","Kiesstriche"]),
])
