"""🥁 Watercolour touring kit with ochre cymbals and paired stacks of blue cases."""
from math import sin,cos,tau
from ra33_joinery import pages,pool,board
INK={"rug":("carpet","yellow-ochre-pale",.56),"deck":("plywood","burnt-sienna-pale",.82),"case":("pe-case","ultramarine-pale",.84),"seam":("pe-case","ultramarine",.80),"drum":("birch-ply","burnt-sienna-pale",.9),"head":("pet-head","paper",.96),"stand":("chrome-steel","ultramarine-pale",.83),"bronze":("bronze-b20","yellow-ochre-pale",.91),"bell":("bronze-b20","yellow-ochre",.81),"seat":("vinyl-seat","sepia",.82),"wheel":("tpr-wheel","sepia",.77)}
def paint(p,lugs,straps,bells):
    board(p,"rug","rug","rug",1,-.66,1.20,0,.006,-1.26,1.24)
    board(p,"rolling-deck","trolley","deck",2,-.65,.55,.176,.195,.56,1.26)
    for j,(end,x) in enumerate([("rear",-.53),("front",.43)]):
        for k,z in enumerate([.665,1.155]):p.dab("wheel"+str(j)+str(k),"trolley-wheels-"+end,"wheel",2,(x,.063,z),(.062,.063,.021))
    for k,z in enumerate([.605,1.215]):p.branch("trolley-rail"+str(k),"trolley","stand",2.4,(-.625,.190,z,.012),(-.665,.932,z,.012))
    p.branch("grip","trolley","seat",2.5,(-.665,.932,.605,.012),(-.665,.932,1.215,.012))
    drums=[("kick","kick",.215,.195,.325,.550,.279,.211,.668),("floor","floor-tom",-.385,.195,.255,.440,.202,.205,.611),("tom12","tom12",.215,.745,.210,.270,.152,.755,.984),("tom10","tom10",.215,1.015,.185,.250,.126,1.025,1.228),("snare","snare",-.385,.635,.220,.180,.177,.645,.785)]
    for tag,b,x,y,r,h,rad,lo,hi in drums:
        cb="case-"+tag;z=.91
        p.cloud(tag+"-case",cb,"case",4,(x,y,z,r-.009,r-.009),(x,y+.013,z,r,r),(x,y+h-.014,z,r,r),(x,y+h,z,r-.008,r-.008))
        for j,t in enumerate(straps):p.cloud(tag+"-strap"+str(j),cb,"seam",4.2,(x,y+h*t,z,r+.002,r+.002),(x,y+h*t+.009,z,r+.002,r+.002))
        p.cloud(b+"-lacquer",b,"drum",3,(x,lo,z,rad,rad),(x,hi,z,rad,rad))
        for j,q in enumerate([lo,hi-.005]):p.cloud(b+"-skin"+str(j),b,"head",3.3,(x,q,z,rad+.002,rad+.002),(x,q+.005,z,rad,rad))
        for j in range(lugs):
            a=tau*j/lugs;xx=x+(rad+.002)*cos(a);zz=z+(rad+.002)*sin(a)
            p.branch(b+"-rod"+str(j),b,"stand",3.4,(xx,lo+.018,zz,.004),(xx,hi-.018,zz,.004))
    for b,x,z,h,r in [("throne",0,-.34,.4,.22),("snare-stand",.30,-.22,.32,.19),("hihat-stand",.38,.12,.58,.21),("crash-stand",.95,.28,.55,.25),("ride-stand",.95,-1,.55,.25)]:
        for j,a in enumerate([.03,2.13,4.23]):p.branch(b+"-leg"+str(j),b,"stand",2.5,(x,.196,z,.011),(x+r*cos(a),.012,z+r*sin(a),.009))
        p.branch(b+"-post",b,"stand",2.7,(x,.130,z,.014),(x,h,z,.013))
    p.cloud("throne-pad","throne-seat","seat",3,(0,.398,-.34,.153,.153),(0,.43,-.34,.172,.172),(0,.482,-.34,.174,.174),(0,.501,-.34,.141,.141))
    for b,x,z,h,r in [("crash",.95,.28,1.10,.203),("ride",.95,-1,1.10,.254),("hihat",.38,.12,.729,.178)]:
        arm="hihat-rod" if b=="hihat" else b+"-cymbal"
        p.branch(b+"-upper",b+"-upper","stand",3,(x,.55,z,.01),(x,h-.04,z,.009))
        if b!="hihat":p.branch(b+"-boom",b+"-boom","stand",3.1,(x,.70,z,.008),(x,h,z,.007))
        p.cloud(b+"-disc",arm,"bronze",3.6,(x,h-.025,z,r,r),(x,h-.02,z,r,r),(x,h-.001,z,r*.28,r*.28),(x,h+.012,z,r*.10,r*.10))
        if bells:p.dab(b+"-bell",arm,"bell",3.8,(x,h+.011,z),(r*.13,.011,r*.13))
    p.cloud("lower-hat","hihat-upper","bronze",3.4,(.38,.696,.12,.178,.178),(.38,.701,.12,.173,.173))
    for k,(b,x,z) in enumerate([("kick-footboard",.30,-.34),("hihat-footboard",.15,.12)]):p.branch("pedal"+str(k),b,"stand",2.8,(x,.02,z,.020),(x+.177,.051,z,.026))
    p.branch("beater-stem","kick-beater","stand",3,(.555,.2,-.34,.005),(.562,.358,-.34,.005))
    p.dab("felt-beater","kick-beater","head",3.1,(.562,.363,-.34),(.02,.022,.023))
    p.branch("pedal-mount","kick-pedal","stand",2.8,(.555,.012,-.34,.011),(.555,.2,-.34,.013))
    for j,a in enumerate([0,2.095,4.189]):
        p.branch("snare-jaw"+str(j),"snare-basket","stand",3,(.30,.32,-.22,.007),(.30+.128*cos(a),.398,-.22+.128*sin(a),.006))
        p.branch("floor-leg"+str(j),"floor-tom-legs","stand",3,(-.385+.23*cos(a),.224,.91+.23*sin(a),.005),(-.385+.23*cos(a),.594,.91+.23*sin(a),.005))
    for b,z in [("l",1.128),("r",.692)]:p.branch("spur-"+b,"kick-spur-"+b,"stand",3,(-.002,.338,z,.007),(-.031,.235,z,.006))
    p.branch("holder","kick-holder","stand",3,(.345,.689,.910,.012),(.345,.738,.910,.011))

pages("🪑️objects/used-drum-kit","rug",INK,[["Two stacks of blue road cases carry a five-piece drum kit.","Zwei blaue Kofferstapel tragen ein fünfteiliges Schlagzeug."],["Independent bronze cymbals, chrome tripods and foot pedals stand on the broad rug.","Bronzebecken, Chromstative und Fußpedale stehen auf dem breiten Teppich."]],[0.24,-0.01,0.84,1.11,0],[
    (lambda p:paint(p,8,[.12,.73,.92],True),0.025,["Tension rods, case bands and cymbal bells","Spannschrauben, Kofferriemen und Beckenglocken"],["Bronze grooves","Bronzerillen"]),
    (lambda p:paint(p,6,[.14,.91],True),0.048,["Six rods per shell","Sechs Spannschrauben je Kessel"],["Middle case bands","Mittlere Kofferriemen"]),
    (lambda p:paint(p,4,[.90],False),0.09,["Four rods and one case band","Vier Spannschrauben und ein Kofferriemen"],["Cymbal bell dabs","Pinselstriche auf Beckenglocken"]),
    (lambda p:paint(p,3,[],False),0.165,["Three rod strokes per drum","Drei Schraubenstriche je Trommel"],["Separate case bands","Einzelne Kofferriemen"]),
])
