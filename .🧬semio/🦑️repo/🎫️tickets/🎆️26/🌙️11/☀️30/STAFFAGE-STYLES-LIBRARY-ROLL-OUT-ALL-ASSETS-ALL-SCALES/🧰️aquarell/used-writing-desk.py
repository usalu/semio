"""✍️ Mid-century teak writing desk with one panel leg and an uneven drawer pedestal."""
from ra33_joinery import pages,pool,board
INK={"teak":("teak-veneered-chipboard","burnt-sienna-pale",.87),"pool":("solid-teak","burnt-sienna",.80),"inside":("chipboard-p2","yellow-ochre-pale",.84),"back":("hardboard","sepia",.73),"chrome":("chrome-steel","ultramarine-pale",.75),"label":("paper-label","paper",.95),"felt":("moving-blanket","ultramarine-pale",.68)}
def paint(p,streaks,inner,label):
    board(p,"removal-felt","blanket","felt",1,-.62,.62,0,.020,-.32,.32)
    board(p,"writing-surface","top","teak",4,-.60,.60,.735,.760,-.30,.30)
    for name,b,lo,hi in [("panel-foot","leg-panel",-.570,-.544),("pedestal-in","carcass",.170,.190),("pedestal-out","carcass",.550,.570)]:board(p,name,b,"teak",2.5,lo,hi,.020,.735,-.280,.280)
    board(p,"modesty-screen","carcass","teak",2,-.545,.170,.30,.735,.252,.272)
    board(p,"pedestal-back","carcass","back",2,.189,.551,.064,.735,.272,.280)
    board(p,"recessed-plinth","carcass","pool",2.7,.189,.551,.020,.068,-.24,-.223)
    for tag,a,b in [("bottom",.083,.403),("middle",.406,.589),("top",.592,.732)]:
        bone="drawer-"+tag
        board(p,tag+"-front",bone,"teak" if tag!="middle" else "inside",3.4,.190,.55,a,b,-.281,-.261)
        board(p,tag+"-tray",bone,"inside",3,.201,.539,a+.016,a+.027,-.26,.245)
        if inner:
            for j,x in enumerate([.203,.537]):board(p,tag+"-wall"+str(j),bone,"inside",3,x-.007,x+.007,a+.027,b-.016,-.259,.245)
        if tag=="middle":p.branch("chrome-replacement",bone,"chrome",4.2,(.305,.56,-.298,.007),(.435,.56,-.298,.007))
        else:board(p,tag+"-lip",bone,"pool",4,.218,.521,b-.029,b-.010,-.298,-.279)
    for j,z in enumerate(streaks):p.branch("teak-grain"+str(j),"top","pool",4.4,(-.454,.761,z,.002),(-.156,.761,z+.008,.004),(.026,.761,z+.004,.002))
    if label:board(p,"auction-label","carcass","label",3.7,.570,.572,.500,.542,.019,.082)
    pool(p,{"auction-label",*["teak-grain"+str(j) for j in range(len(streaks))]})
pages("used-writing-desk","ground",INK,[["Teak writing desk on a blue pad.","Teakschreibtisch auf blauer Unterlage."],["A single panel leg balances a three-drawer pedestal.","Ein Wangenbein steht dem dreischübigen Unterschrank gegenüber."]],[0,0,0.58,0.28,0],[
    (lambda p:paint(p,[-.15,.074,.164],True,True),0.025,["Three grain lines and an auction label.","Drei Maserlinien und ein Auktionsetikett."],["Fine veneer checks disappear.","Feine Furnierrisse entfallen."]),
    (lambda p:paint(p,[.089],True,False),0.048,["One dark line across the top.","Eine dunkle Linie über der Platte."],["The label disappears.","Das Etikett entfällt."]),
    (lambda p:paint(p,[],True,False),0.09,["Three distinct drawer trays remain.","Drei einzelne Schubkästen bleiben."],["Fine grain disappears.","Feine Maserung entfällt."]),
    (lambda p:paint(p,[],False,False),0.165,["Three warm fronts under one writing surface.","Drei warme Fronten unter einer Schreibfläche."],["The drawer side walls merge.","Schubkastenseiten gehen auf."]),
])
