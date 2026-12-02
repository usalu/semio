"""🏀 A weathered basketball goal with a russet rim and free hanging chain net."""
from math import cos,sin,pi
from ra33_joinery import pages,pool,board
INK={"foot":("concrete-weathered","ultramarine-pale",.68),"pole":("steel-powder-coated","ultramarine-pale",.84),"brace":("steel-galvanised-rusty","burnt-sienna-pale",.76),"paper":("steel-perforated","paper",.94),"ring":("steel-ring-painted","burnt-sienna",.85),"chain":("chain-galvanised","ultramarine",.69)}
def paint(p,n,holes,aim):
    board(p,"plinth","footing","foot",1,-.20,.20,0,.06,-.2,.2)
    board(p,"foot-plate","footing","brace",2,-.15,.15,.06,.080,-.145,.145)
    p.branch("hinge-pin","hinge","brace",2.5,(.12,.094,-.10,.011),(.12,.094,.10,.011))
    p.cloud("column","pole","pole",2.4,(0,.082,0,.074,.074),(0,.14,0,.06,.06),(0,3.644,0,.057,.057))
    p.branch("outreach","arm","pole",2.6,(.045,3.55,0,.041),(1.22,3.55,0,.041))
    p.branch("back-brace","arm","brace",2.6,(.035,2.75,0,.024),(.915,3.53,0,.024))
    board(p,"perforated-board","board","paper",3,1.251,1.262,2.90,3.80,-.60,.60)
    if aim:
        for j,(y,z) in enumerate([(3.06,0),(3.484,0)]):board(p,"target-horizontal"+str(j),"board","ring",3.4,1.262,1.27,y,y+.018,-.277,.277)
        for j,z in enumerate([-.271,.271]):board(p,"target-side"+str(j),"board","ring",3.4,1.262,1.27,3.06,3.50,z-.009,z+.009)
    for j,z in enumerate(holes):p.dab("board-hole"+str(j),"board","chain",3.2,(1.264,3.67,z),(.002,.011,.011))
    p.branch("spring-bracket","ring","ring",3.8,(1.256,3.044,0,.036),(1.411,3.035,0,.025))
    for j in range(8):
        p.branch("ring-arc"+str(j),"ring","ring",4,*[(1.633+.233*cos(t),3.028-.009*cos(t),.233*sin(t),.0095) for t in [(j+k/4)*pi/4 for k in range(5)]])
    for j in range(n):
        t=2*pi*j/n
        p.branch("chain-net"+str(j),"net","chain",3.8,*[(1.633+r*cos(t+a),y,r*sin(t+a),.006) for r,y,a in [(.227,3.017,0),(.206,2.928,.12),(.168,2.783,0),(.117,2.634,-.13)]])
    pool(p,{"board-hole"+str(i) for i in range(len(holes))})
pages("🪑️objects/used-basketball-hoop","footing",INK,[["A russet basketball rim with an open blue chain net.","Rostroter Basketballring mit offenem blauem Kettennetz."],["A long cantilever separates the pale board from the pole.","Ein langer Ausleger trennt die helle Rückwand vom Mast."]],[0.64,0,1,0.47,0],[
    (lambda p:paint(p,14,[-.48,-.29,-.10,.10,.29,.48],True),0.025,["Fourteen hanging strands and six board perforations.","Vierzehn Hängestränge und sechs Brettlochungen."],["Individual chain links merge.","Einzelne Kettenglieder gehen auf."]),
    (lambda p:paint(p,10,[-.39,-.13,.13,.39],True),0.048,["Ten strands below a russet target.","Zehn Stränge unter rostfarbenem Ziel."],["Fine board holes merge.","Feine Brettlöcher gehen auf."]),
    (lambda p:paint(p,8,[],True),0.09,["Eight blue strands retain an open net.","Acht blaue Stränge halten das Netz offen."],["Perforations disappear.","Lochungen entfallen."]),
    (lambda p:paint(p,6,[],False),0.165,["Six strokes hang from the russet ring.","Sechs Striche hängen vom rostfarbenen Ring."],["The target outline disappears.","Die Zielmarkierung entfällt."]),
])
