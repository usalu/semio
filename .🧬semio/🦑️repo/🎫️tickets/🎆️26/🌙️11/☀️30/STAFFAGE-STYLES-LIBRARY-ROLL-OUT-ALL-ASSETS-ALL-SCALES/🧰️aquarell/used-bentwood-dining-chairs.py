"""🪑 Two pairs of worn bentwood chairs packed seat to seat on a felt blanket."""
from math import sin,cos,pi
from ra33_joinery import pages,pool,board
INK={"cane":("rattan-cane","yellow-ochre-pale",.87),"beech":("bentwood-beech","burnt-sienna-pale",.89),"worn":("bentwood-beech","burnt-sienna",.80),"quilt":("moving-blanket","ultramarine-pale",.68)}
def paint(p,r,segments,weave):
    board(p,"folded-quilt","blanket","quilt",1,-.450,.450,0,.014,-.500,.500)
    for tag,h,k in [("a",.270,1),("b",.270,-1),("c",-.270,1),("d",-.270,-1)]:
        def pin(x,y,z,rr):return (x*k,y if k==1 else .952-y,h+z,rr)
        for tag2,i in [("sun",-1),("shade",1)]:
            p.branch("hind-"+tag+tag2,"rear-legs-"+tag,"worn",2,pin(-.211,.018,i*.165,r),pin(-.192,.254,i*.155,r*.92),pin(-.174,.458,i*.137,r))
            p.branch("fore-"+tag+tag2,"front-legs-"+tag,"beech",2.4,pin(.191,.018,i*.157,r),pin(.166,.226,i*.144,r*.88),pin(.135,.458,i*.136,r))
        for j in range(segments):
            path=[pin(-.016+.219*cos(2*pi*(j+i/5)/segments),.218,.216*sin(2*pi*(j+i/5)/segments),r*.78) for i in range(6)]
            p.branch("hoop-"+tag+str(j),"leg-ring-"+tag,"worn",2.5,*path)
        p.dab("cane-wash-"+tag,"seat-"+tag,"cane",3,pin(0,.465,0,0)[:3],(.210,.015,.201))
        p.branch("bow-"+tag,"back-"+tag,"beech",3.1,*[pin(x,y,z,r) for x,y,z in [(-.178,.454,-.150),(-.222,.659,-.181),(-.235,.808,-.125),(-.235,.860,0),(-.234,.808,.125),(-.221,.659,.181),(-.178,.454,.150)]])
        for j,pos in enumerate(weave):
            p.branch("cane-mark-"+tag+str(j),"seat-"+tag,"worn",3.4,pin(-.12,.480,pos,.002),pin(0,.481,pos+.012,.003),pin(.121,.480,pos+.018,.002))
    pool(p,{"cane-mark-"+t+str(j) for t in "abcd" for j in range(len(weave))})
pages("used-bentwood-dining-chairs","ground",INK,[["Four worn bentwood chairs packed in opposing pairs.","Vier benutzte Bugholzstühle, paarweise gegeneinander gepackt."],["Pale circular cane seats nest above sienna hoops.","Helle runde Geflechtsitze liegen über siennafarbenen Ringen."]],[0,0,0.43,0.45,0],[
    (lambda p:paint(p,.013,4,[-.072,0,.064]),0.025,["Three cane strokes define each seat.","Drei Flechtstriche zeichnen jeden Sitz."],["Individual wicker strands dissolve.","Einzelne Flechtfasern entfallen."]),
    (lambda p:paint(p,.016,4,[.025]),0.048,["One cane stroke remains.","Ein Flechtstrich bleibt."],["Seat glints disappear.","Sitzreflexe entfallen."]),
    (lambda p:paint(p,.020,2,[]),0.09,["Plain pale seats meet the paired hoops.","Helle Sitzflächen treffen auf die Ringpaare."],["The weave disappears.","Das Geflecht entfällt."]),
    (lambda p:paint(p,.025,2,[]),0.165,["Broad paired bows rise above the folded blanket.","Breite Bogenpaare stehen über der gefalteten Decke."],["Small wood marks disappear.","Kleine Holzspuren entfallen."]),
])
