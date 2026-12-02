"""🗄️ A waxed pine dresser with four removable drawers and worn white porcelain knobs."""
from ra33_joinery import pages,pool,board
INK={"pine":("pine-waxed-aged","yellow-ochre-pale",.87),"rail":("pine-waxed-aged","burnt-sienna",.76),"face":("pine-lacquered","burnt-sienna-pale",.83),"knob":("porcelain","paper",.97),"back":("hardboard","sepia",.73),"felt":("moving-blanket","ultramarine-pale",.78)}
def paint(p,r,groove,inside):
    board(p,"removal-blanket","blanket","felt",1,-.05,.45,0,.016,-.45,.45)
    for tag,z in [("near",-.380),("far",.380)]:board(p,tag+"-gable","carcass","pine",3,.004,.39,.016,.845,z-.011,z+.011)
    board(p,"back-panel","carcass","back",2,.005,.017,.079,.849,-.375,.375)
    board(p,"plinth","carcass","rail",3,.011,.390,.016,.088,-.377,.377)
    board(p,"top","carcass","pine",4,0,.40,.842,.866,-.400,.400)
    for j,y in enumerate([.102,.292,.482,.672],1):
        b="drawer-"+str(j)
        board(p,b+"-front",b,"face" if j%2 else "pine",4.2,.371,.392,y,y+.168,-.371,.371)
        board(p,b+"-floor",b,"pine",3,.034,.379,y+.003,y+.018,-.36,.36)
        if inside:
            for tag,z in [("near",-.351),("far",.351)]:board(p,b+tag,b,"pine",3,.034,.373,y+.015,y+.135,z-.008,z+.008)
        for tag,z in [("left",-.192),("right",.192)]:p.dab(b+"-knob-"+tag,b,"knob",5,(.405,y+.088,z),(.021,r,r))
        if j in groove:board(p,b+"-edge",b,"rail",4.6,.391,.394,y+.005,y+.019,-.360,.360)
    pool(p,{"drawer-"+str(j)+"-edge" for j in groove})
pages("used-chest-of-drawers","floor",INK,[["Waxed pine drawers on a blue moving blanket.","Gewachste Kiefernschubladen auf einer blauen Umzugsdecke."],["Four warm fronts carry paired white ceramic knobs.","Vier warme Fronten tragen paarweise weiße Keramikknäufe."]],[0.2,0,0.23,0.4,0],[
    (lambda p:paint(p,.018,[1,2,3,4],True),0.025,["Four lower edges catch pigment.","Vier Unterkanten sammeln Pigment."],["Fine scratches disappear.","Kleine Kratzer entfallen."]),
    (lambda p:paint(p,.022,[2,4],True),0.048,["Two dark edges divide the fronts.","Zwei dunkle Kanten teilen die Fronten."],["Shallow grain lines disappear.","Flache Maserung entfällt."]),
    (lambda p:paint(p,.027,[1],False),0.09,["A single lower edge grounds the fronts.","Eine Unterkante fasst die Fronten zusammen."],["Drawer inner walls disappear.","Innere Schubkastenwände entfallen."]),
    (lambda p:paint(p,.035,[],False),0.165,["White touches mark the four warm fields.","Weiße Tupfer bezeichnen die vier warmen Felder."],["The thin edges merge.","Die feinen Kanten gehen auf."]),
])
