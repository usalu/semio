"""🎨 A cream panel van has a sloping blue windscreen, an orange sliding door and split rear doors."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🚜️vehicles/delivery-van",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("floor","chassis","shade","cast-iron",-.004,.456,0,2.60,.101,.826)
    box("cargo-roof","chassis","cream","paint",-.79,1.886,0,1.845,.102,.876)
    box("left-wall","chassis","cream","paint",-.79,1.245,.853,1.826,.601,.039)
    box("aft-side","chassis","cream","paint",-1.765,1.246,-.851,.844,.597,.04)
    box("van-slider","slider","sunflower","paint",-.05,1.145,-.883,.872,.696,.047)
    box("slider-grip","slider","ink","plastic-trim",.682,1.276,-.934,.105,.023,.019)
    for name,z in [("r",-.433),("l",.433)]:
        b="rear-door-"+name
        box("rear-"+name,b,"cream","paint",-2.617,1.187,z,.049,.714,.425)
        box("rear-pane-"+name,b,"sky","glass",-2.666,1.498,z,.009,.265,.338)
        box("tail-lamp-"+name,"chassis","cherry","plastic-trim",-2.606,.929,z*1.93,.035,.126,.055)
    k.egg("hood","chassis","cream","paint","x",[(.852,.976,.268,.852),(1.60,.956,.247,.894),(2.32,.904,.208,.87),(2.626,.849,.182,.787)],exponent=5)
    k.egg("windscreen","chassis","sky","glass","x",[(.895,1.78,.086,.820),(1.03,1.742,.138,.848),(1.32,1.466,.156,.85),(1.70,1.215,.041,.826)],exponent=6)
    for s in (-1,1):
        box("cab-"+("right" if s<0 else "left"),"chassis","cream","paint",1.226,1.018,s*.849,.40,.274,.039)
        bar("pillar-"+("right" if s<0 else "left"),"chassis","cream","paint",(.972,1.824,s*.841),(1.669,1.191,s*.838),.042)
        bar("mirror-arm-"+("right" if s<0 else "left"),"chassis","shade","plastic-trim",(1.459,1.30,s*.835),(1.435,1.336,s*1.055),.026)
        bead("mirror-"+("right" if s<0 else "left"),"chassis","ink","plastic-trim",(1.427,1.355,s*1.064),(.105,.091,.069))
        bead("eye-"+("right" if s<0 else "left"),"chassis","sunflower","glass",(2.596,.972,s*.642),(.066,.082,.141))
        if scale<=100:bead("pupil-"+("right" if s<0 else "left"),"chassis","ink","plastic-trim",(2.647,.968,s*.630),(.021,.028,.044))
    box("grille","chassis","shade","plastic-trim",2.63,.786,0,.039,.110,.619)
    for j in range(pick(5,4,3,2)):box("slot-"+str(j),"chassis","ink","plastic-trim",2.664,.701+.17*j/(pick(5,4,3,2)-1),0,.012,.011,.451)
    for name,x in [("r",-1.60),("f",1.70)]:
        bar("shaft-"+name,"axle-"+name,"shade","cast-iron",(x,.356,-.77),(x,.356,.77),.08)
        for side in (-1,1):
            b="wheel-"+name
            k.own_wheel("tire-"+name+("right" if side<0 else "left"),b,"ink","rubber",(0,0,.807*side),.356,.106)
            k.own_wheel("hub-"+name+("right" if side<0 else "left"),b,"cream","steel-rim",(0,0,.90*side),.193,.023)
    k.publish("A cream panel van has a sloping blue windscreen, an orange sliding door and split rear doors.","Ein heller Kastenwagen hat eine schräge blaue Windschutzscheibe, eine orange Schiebetür und geteilte Hecktüren.",[["Five grille slats and pupils.","Fünf Grillrippen und Pupillen."],["Four grille slats.","Vier Grillrippen."],["Three bold grille slats.","Drei kräftige Grillrippen."],["Two grille slats and plain headlights.","Zwei Grillrippen und schlichte Scheinwerfer."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
