"""🪘 Ochre snare box and rope-bound goblet drum."""
from math import sin,cos,tau
from ra33_joinery import pages,pool,board
INK={"box":("birch-ply","yellow-ochre-pale",.85),"face":("birch-tapa","burnt-sienna-pale",.83),"wood":("lenke","burnt-sienna",.83),"head":("goatskin","paper",.96),"lacing":("polyester-rope","ultramarine",.80),"dark":("birch-ply","sepia",.82)}
def paint(p,n,grain,bolts):
    board(p,"birch-cabinet","cajon","box",2,-.15,.146,0,.48,-.15,.15)
    board(p,"tapa","cajon","face",2.3,.145,.150,.002,.479,-.148,.148)
    p.dab("sound-hole","cajon","dark",2.3,(-.15,.32,0),(.002,.047,.049))
    for j,z in enumerate(grain):p.branch("tapa-grain"+str(j),"cajon","box",2.4,(.151,.055,z,.002),(.151,.238,z+.011,.002),(.151,.441,z+.006,.001))
    for j,z in enumerate(bolts):
        for k,y in enumerate([.019,.460]):p.dab("tack"+str(j)+str(k),"cajon","dark",2.7,(.151,y,z),(.001,.003,.003))
    x=.441
    p.cloud("hollowed-goblet","djembe","wood",3,(x,0,0,.107,.107),(x,.022,0,.114,.114),(x,.173,0,.077,.077),(x,.241,0,.068,.068),(x,.310,0,.1,.1),(x,.453,0,.149,.149),(x,.548,0,.156,.156),(x,.58,0,.154,.154))
    p.cloud("hide-rim","djembe-head","head",3.3,(x,.568,0,.165,.165),(x,.584,0,.170,.170),(x,.5995,0,.149,.149))
    for j in range(n):
        a,b,c=[tau*(j+i)/n for i in [0,.5,1]]
        p.branch("blue-cord"+str(j),"djembe","lacing",3.5,(x+.166*cos(a),.578,.166*sin(a),.0025),(x+.104*cos(b),.308,.104*sin(b),.003),(x+.166*cos(c),.578,.166*sin(c),.0025))
    pool(p,{"tapa-grain"+str(j) for j in range(len(grain))})

pages("🪑️objects/used-djembe-and-cajon","floor",INK,[["A blue-laced goblet drum sits beside a warm birch cajón.","Eine blau bespannte Kelchtrommel steht neben einem warmen Birkencajón."],["The lifted hide reaches beyond the top of the square cabinet.","Das gespannte Fell überragt den eckigen Korpus."]],[0.19,0,0.34,0.14,0],[
    (lambda p:paint(p,16,[-.096,-.026,.061],[-.126,-.063,.063,.126]),0.025,["Fine lacing and tapa tacks","Feine Schnürung und Schlagplattenschrauben"],["Hidden snare wires","Innere Snaredrähte"]),
    (lambda p:paint(p,12,[-.05,.057],[-.124,.124]),0.048,["Twelve cords","Zwölf Seile"],["Intermediate tacks","Mittlere Schrauben"]),
    (lambda p:paint(p,8,[.035],[]),0.09,["Eight cords and one wood line","Acht Seile und eine Holzlinie"],["Face tacks","Plattenschrauben"]),
    (lambda p:paint(p,5,[],[]),0.165,["Five cord loops","Fünf Seilschlaufen"],["Wood grain","Maserung"]),
])
