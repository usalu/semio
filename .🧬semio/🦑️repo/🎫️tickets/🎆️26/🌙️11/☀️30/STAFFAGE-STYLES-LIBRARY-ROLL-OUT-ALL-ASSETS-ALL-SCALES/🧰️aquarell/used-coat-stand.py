"""🧥 A scratched bentwood coat tree with a ring for umbrellas and a paper tag."""
from math import sin,cos,pi
from ra33_joinery import pages,pool,board
INK={"wood":("beech-stained","burnt-sienna-pale",.88),"dark":("beech-stained","burnt-sienna",.80),"worn":("beech-worn","yellow-ochre-pale",.86),"blanket":("blanket-polyester","ultramarine-pale",.75),"paper":("paper-label","paper",.95)}
def paint(p,r,small,ring,tag):
    b="stand"
    board(p,"folded-felt","blanket","blanket",1,-.350,.350,0,.043,-.283,.283)
    p.cloud("turned-mast",b,"wood",2,(0,.116,0,.033,.033),(0,.22,0,.041,.041),(0,.41,0,.028,.028),(0,1.43,0,.024,.024),(0,1.76,0,.032,.032),(0,1.89,0,.015,.015))
    for j in range(4):
        t=pi*(j+.5)/2
        p.branch("swept-foot-"+str(j),b,"dark" if j>1 else "wood",2.4,*[(cos(t)*x,y,sin(t)*x,r*w) for x,y,w in [(.020,.70,.90),(.061,.48,1.00),(.143,.24,1.05),(.251,.099,1.0),(.333,.059,.80)]])
    if ring:
        for j in range(4):
            p.branch("umbrella-ring-"+str(j),b,"worn",2.6,*[(.186*cos((j+t/6)*pi/2),.441,.186*sin((j+t/6)*pi/2),r*.57) for t in range(7)])
    for j in range(4):
        t=pi*j/2
        p.branch("hook-"+str(j),b,"dark" if j in [0,3] else "wood",3,*[(cos(t)*x,y,sin(t)*x,r*w) for x,y,w in [(.021,1.72,.80),(.092,1.586,.79),(.172,1.516,.78),(.237,1.511,.78),(.283,1.566,.73),(.284,1.689,.67)]])
        if j in small:p.branch("inner-hook-"+str(j),b,"worn",3.1,*[(cos(t+.67)*x,y,sin(t+.67)*x,r*.72) for x,y in [(.018,1.56),(.084,1.463),(.149,1.417),(.170,1.481)]])
    if tag:board(p,"paper-tag",b,"paper",3.5,.022,.031,1.015,1.104,-.041,.034)
pages("used-coat-stand","ground",INK,[["A worn bentwood hat stand on a folded blanket.","Ein gebrauchter Bugholzständer auf einer gefalteten Decke."],["Four long hooks curl over four spreading feet.","Vier hohe Haken krümmen sich über vier ausgestellten Füßen."]],[0,0,0.32,0.26,0],[
    (lambda p:paint(p,.018,[0,1,3],True,True),0.025,["A paper tag sits below the two sets of hooks.","Ein Papieretikett sitzt unter den beiden Hakenkränzen."],["Fine scratches join the stain.","Feine Kratzer gehen in der Beize auf."]),
    (lambda p:paint(p,.021,[0,3],True,False),0.048,["Two smaller hooks remain visible.","Zwei kleinere Haken bleiben sichtbar."],["The paper tag disappears.","Das Papieretikett entfällt."]),
    (lambda p:paint(p,.026,[0],True,False),0.09,["One short hook breaks the crown silhouette.","Ein kurzer Haken gliedert die Krone."],["Minor wear pools disappear.","Kleine Abriebstellen entfallen."]),
    (lambda p:paint(p,.032,[],False,False),0.165,["Four hooked strokes form the head.","Vier Hakenstriche bilden den Kopf."],["The umbrella ring and short hooks disappear.","Schirmring und kurze Haken entfallen."]),
])
