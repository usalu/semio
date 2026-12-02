"""🎨 A low blue cargo bicycle carries a flared timber box between two unequal wheels."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🚜️vehicles/cargo-bike",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for s,x,h,r in [("r",0,.330,.330),("f",2,.255,.255)]:
        b="wheel-"+s
        count=pick(20,16,12,10)
        rubber=pick(.021,.022,.025,.030)
        for j in range(count):
            a=2*pi*j/count-pi/2;c=a+2*pi/count
            bar("tire-"+s+str(j),b,"ink","rubber",(x+(r-rubber)*cos(a),h+(r-rubber)*sin(a),0),(x+(r-rubber)*cos(c),h+(r-rubber)*sin(c),0),rubber)
        for j in range(pick(8,6,4,3)):
            a=2*pi*j/pick(8,6,4,3)
            bar("spoke-"+s+str(j),b,"cream","alloy-rim",(x,h,0),(x+(r-rubber)*cos(a),h+(r-rubber)*sin(a),0),pick(.006,.008,.012,.017))
        bead("hub-"+s,b,"shade","steel-disc",(x,h,0),(.059,.059,.059))
    for j,(p,q) in enumerate([((0,.33,0),(.47,.30,0)),((.47,.30,0),(.365,.838,0)),((.365,.838,0),(0,.33,0)),((.47,.30,0),(.825,.209,0)),((.825,.209,0),(1.72,.208,0)),((1.72,.208,0),(1.802,.712,0))]):
        bar("spar-"+str(j),"frame","sky","aluminium",p,q,pick(.031,.035,.038,.045))
    bar("seatpost","frame","ink","aluminium",(.365,.82,0),(.331,.938,0),.023)
    bead("saddle","frame","shade","rubber",(.319,.946,0),(.131,.041,.087))
    bar("mast","bar","sky","aluminium",(.819,.282,0),(.722,1.10,0),.029)
    bar("handlebar","bar","cream","aluminium",(.72,1.099,-.289),(.72,1.099,.289),.022)
    for side in (-1,1):
        z=.295*side
        bar("grip-"+("right" if side<0 else "left"),"bar","ink","rubber",(.72,1.099,z),(.645,1.124,z),.027)
        bar("fork-"+("right" if side<0 else "left"),"fork","sky","aluminium",(1.800,.707,.041*side),(2,.256,.051*side),.026)
    box("carrier","box","shade","plywood",1.313,.304,0,.435,.032,.277)
    for j,z in enumerate([-.286,.286]):
        k.egg("box-wall-"+str(j),"box","sunflower","plywood","y",[(.312,1.312,.433,.017),(.62,1.33,.447,.020),(.70,1.34,.417,.019)],exponent=7,cz=z)
    for j,x in enumerate([.884,1.746]):box("end-"+str(j),"box","sunflower","plywood",x,.487,0,.022,.17,.285)
    box("crate","crate","cherry","plastic",1.28,.431,0,.182,.101,.148)
    box("battery","battery","shade","battery-case",.553,.483,0,.065,.127,.056)
    bead("motor","motor","ink","motor-case",(.47,.30,0),(.093,.084,.085))
    bar("crank","crank","cream","aluminium",(.47,.30,-.084),(.59,.22,-.088),.018)
    box("pedal","crank","ink","rubber",.59,.22,-.133,.045,.02,.055)
    bar("stand","stand","shade","aluminium",(1.55,.205,0),(1.47,.023,.163),.018)
    k.publish("A low blue cargo bicycle carries a flared timber box between two unequal wheels.","Ein tiefes blaues Lastenrad trägt eine ausgestellte Holzkiste zwischen zwei ungleichen Rädern.",[["Twenty tyre sections and eight spokes.","Zwanzig Reifensegmente und acht Speichen."],["Six spokes per wheel.","Sechs Speichen je Rad."],["Four thickened spokes.","Vier verstärkte Speichen."],["Three bold spokes.","Drei kräftige Speichen."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
