"""💡 Weathered aluminium path light with an opal window, louvres and a buried anchor cage."""
from math import cos,sin,pi
from ra41_spun import pages,pool,spin
INK={"base":("concrete","ultramarine-pale",.68),"sand":("sand-fill","yellow-ochre-pale",.75),"tube":("alu-tube","ultramarine-pale",.86),"bezel":("alu-cast","ultramarine",.74),"lens":("pmma-opal","paper",.96),"bolt":("steel-galv","burnt-sienna-pale",.77)}
def paint(p,n,slats,bolts):
    spin(p,"buried-socket","footing","base",1,[(-.60,.195),(-.60,.25),(-.006,.25),(0,.243),(0,.196)])
    spin(p,"sand-fill","footing","sand",1.3,[(-.60,0),(-.60,.194),(-.026,.194),(-.026,0)])
    for j in range(n):
        t=2*pi*j/n;x=.089*cos(t);z=.089*sin(t)
        p.branch("cage-rod"+str(j),"cage","bolt",2,(x,-.419,z,.005),(x,.034,z,.005))
    for j,y in enumerate([-.414,-.017]):spin(p,"cage-hoop"+str(j),"cage","bezel",2.3,[(y,.085),(y,.096),(y+.010,.096),(y+.010,.085)])
    spin(p,"foot-flange","bollard","bezel",2.6,[(0,0),(0,.15),(.013,.15),(.019,.104),(.034,.1),(.034,0)])
    p.cloud("dented-column","bollard","tube",3,(0,.022,0,.098,.098),(-.006,.122,0,.092,.096),(-.002,.180,0,.097,.097),(0,.212,0,.10,.10),(0,.699,0,.10,.10))
    spin(p,"lift-bezel","head","bezel",3.4,[(.700,0),(.700,.106),(.712,.108),(.718,.083),(.718,0)])
    spin(p,"opal-window","head","lens",3.6,[(.713,0),(.713,.081),(.728,.084),(.848,.083),(.861,.079),(.861,0)])
    for j,y in enumerate(slats):spin(p,"louvre"+str(j),"head","bezel",3.8,[(y,.080),(y,.095),(y+.007,.108),(y+.012,.108),(y+.010,.080)])
    spin(p,"rain-cap","head","tube",4,[(.853,0),(.853,.091),(.860,.110),(.878,.110),(.892,.082),(.900,.017),(.900,0)])
    for j in range(bolts):
        t=pi/4+2*pi*j/bolts;p.dab("bolt"+str(j),"bollard","bolt",3,(.125*cos(t),.017,.125*sin(t)),(.011,.009,.011))
pages("🪑️objects/used-bollard-light","footing",INK,[["A weathered blue aluminium bollard with an opal light window.","Eine verwitterte blaue Aluminiumleuchte mit opalem Lichtfenster."],["The head rises above the dented column and buried anchor cage.","Der Kopf hebt sich über verbeultem Rohr und eingelassenem Ankerkorb."]],[0,0,0.2,0.18,0],[
    (lambda p:paint(p,6,[.727,.761,.795,.829],4),0.025,["Four louvres and four flange bolts.","Vier Lamellen und vier Flanschbolzen."],["Corrosion freckles disappear.","Kleine Korrosionspunkte entfallen."]),
    (lambda p:paint(p,4,[.734,.775,.820],2),0.048,["Three louvres surround the window.","Drei Lamellen fassen das Fenster."],["Two flange bolts merge.","Zwei Flanschbolzen gehen auf."]),
    (lambda p:paint(p,3,[.742,.810],0),0.09,["Two broad dark louvres.","Zwei breite dunkle Lamellen."],["Flange bolts disappear.","Flanschbolzen entfallen."]),
    (lambda p:paint(p,2,[.781],0),0.165,["One dark band divides the opal window.","Ein dunkles Band gliedert das opale Fenster."],["Individual louvres merge.","Einzellamellen gehen auf."]),
])
