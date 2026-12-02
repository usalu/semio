"""📺 Low yellowed television cabinet with two drop fronts and an opening drawer."""
from ra33_joinery import pages,pool,board
INK={"white":("chipboard-white-foil","paper",.92),"aged":("chipboard-yellowed-foil","yellow-ochre-pale",.87),"pool":("hdf-back","burnt-sienna-pale",.80),"foot":("pp-feet","sepia",.73),"pull":("aluminium-handle","ultramarine",.74),"knob":("beech-knob","burnt-sienna",.76),"label":("paper-label","paper",.96)}
def paint(p,feet,paper,pulls):
    for j,z in enumerate(feet):
        for k,x in enumerate([.043,.344]):board(p,"foot"+str(j)+str(k),"carcass","foot",1,x-.020,x+.020,0,.026,z-.019,z+.019)
    board(p,"back","carcass","pool",2,0,.006,.025,.434,-.90,.90)
    for j,z in enumerate([-.891,-.297,.297,.891]):board(p,"gable"+str(j),"carcass","aged",2.5,.003,.384,.025,.434,z-.009,z+.009)
    for name,y,z0,z1,end in [("floor",.025,-.884,.884,.384),("centre-shelf",.184,-.29,.29,.384),("top",.434,-.9,.9,.400)]:board(p,name,"carcass","aged" if name=="top" else "white",3,0,end,y,y+.016,z0,z1)
    for b,z0,z1 in [("flap-l",.299,.896),("flap-r",-.896,-.299)]:
        board(p,b+"-front",b,"white",4,.384,.400,.041,.433,z0,z1)
        if pulls:p.branch(b+"-pull",b,"pull",4.4,(.421,.393,(z0+z1)/2-.071,.007),(.421,.393,(z0+z1)/2+.071,.007))
    board(p,"drawer-face","drawer","aged",4,.384,.40,.041,.183,-.298,.298)
    board(p,"drawer-tray","drawer","white",3,.032,.384,.048,.067,-.276,.276)
    p.dab("replacement-knob","drawer","knob",4.4,(.413,.119,0),(.016,.017,.017))
    if paper:board(p,"label","flap-r","label",4.6,.400,.403,.266,.314,-.782,-.671)
    pool(p,{"label"})
pages("used-tv-sideboard","ground",INK,[["Low white foil cabinet with a warmer yellowed top.","Niedriges weißes Folienmöbel mit wärmer vergilbtem Oberboden."],["Two drop fronts flank an opening above the central drawer.","Zwei Klappen fassen ein Fach über der mittleren Schublade."]],[0.21,0,0.18,0.81,0],[
    (lambda p:paint(p,[-.873,-.294,.294,.873],True,True),0.025,["Both handles, replacement knob and label.","Zwei Griffe, Ersatzknauf und Etikett."],["Tape creases dissolve.","Klebefalten entfallen."]),
    (lambda p:paint(p,[-.873,-.294,.294,.873],False,True),0.048,["Dark knob between blue pulls.","Dunkler Knauf zwischen blauen Griffen."],["Paper label disappears.","Papieretikett entfällt."]),
    (lambda p:paint(p,[-.873,.873],False,True),0.09,["Four corner feet carry the pale case.","Vier Eckfüße tragen den hellen Korpus."],["Inner feet merge.","Innere Füße gehen auf."]),
    (lambda p:paint(p,[-.873,.873],False,False),0.165,["A warm central drawer separates the pale wings.","Eine warme Mittelschublade trennt die hellen Flügel."],["Small pulls disappear.","Kleine Griffe entfallen."]),
])
