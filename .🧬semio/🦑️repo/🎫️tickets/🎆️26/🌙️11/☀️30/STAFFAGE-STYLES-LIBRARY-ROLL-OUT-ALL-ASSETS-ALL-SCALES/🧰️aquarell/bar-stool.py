"""🍸 A pale cobalt swivel stool with an oxblood velvet seat and a looping foot rail."""
from math import cos,sin,pi
from ra33_joinery import pages,pool
INK={"metal":("chrome-steel","ultramarine-pale",.80),"dark":("chrome-steel","ultramarine",.74),"red":("pu-leatherette","burnt-sienna-pale",.92),"edge":("pu-leatherette","burnt-sienna",.85),"light":("pu-leatherette","paper",.86)}
def stool(p,leg,ring,arcs,glint,well):
    for name,i,j in [("front-left",1,-1),("front-right",1,1),("back-right",-1,1),("back-left",-1,-1)]:
        p.branch(name,"frame","metal" if i>0 else "dark",2,(i*.182,.002,j*.182,leg),(i*.146,.311,j*.147,leg*.87),(i*.100,.682,j*.100,leg))
    rr=.249-ring
    for i in range(arcs):
        pts=[(rr*cos(2*pi*(i+t/6)/arcs),.289,rr*sin(2*pi*(i+t/6)/arcs),ring) for t in range(7)]
        p.branch("rail-"+str(i),"frame","dark" if i>arcs/2 else "metal",3,*pts)
    p.cloud("swivel-pan","seat","dark",3,(0,.665,0,.098,.098),(0,.684,0,.156,.156),(0,.699,0,.143,.143))
    p.cloud("seat-pad","pad","red",4,(0,.695,0,.154,.156),(.003,.715,0,.180,.178),(0,.742,0,.172,.173),(-.003,.753,.003,.138,.141))
    p.branch("back-stay","backrest","metal",3,(-.119,.691,0,.019),(-.182,.733,0,.020),(-.185,.815,0,.014))
    p.dab("back-pad","backrest","red",4,(-.181,.821,0),(.031,.049,.147))
    p.dab("wet-cushion-edge","pad","edge",5,(.025,.714,-.069),(.151,.018,.112))
    if well:p.dab("back-pad-pool","backrest","edge",5,(-.169,.809,-.030),(.022,.031,.109))
    if glint:p.dab("dry-seat-light","pad","light",6,(-.050,.751,.022),(.056,.002,.025))
    pool(p,{"wet-cushion-edge","back-pad-pool","dry-seat-light"})
def fine(p):stool(p,.013,.012,8,True,True)
def study(p):stool(p,.017,.016,4,False,True)
def small(p):stool(p,.022,.021,3,False,False)
def distant(p):stool(p,.029,.028,2,False,False)
pages("bar-stool","ground",INK,[("Oxblood seat on a pale blue steel frame.","Ochsenblutroter Sitz auf hellblauem Stahlgestell."),("Four feet open around an airy circular foot rail.","Vier Füße spreizen sich um einen offenen Fußring.")],[0,0,.203,.145,0],[(fine,.025,("Eight wet strokes turn the rail.","Acht feuchte Striche bilden den Ring."),("Fasteners dissolve into the frame.","Schrauben gehen im Gestell auf.")),(study,.048,("Four longer strokes turn the rail.","Vier längere Striche bilden den Ring."),("The white cushion glint is absorbed.","Der weiße Sitzreflex entfällt.")),(small,.09,("A red seat pool anchors the blue cage.","Ein roter Sitzfleck verankert das blaue Gestell."),("Back pad shading is absorbed.","Der Lehnenhalbschatten entfällt.")),(distant,.165,("Two broad half loops keep the central opening.","Zwei breite Halbringe lassen die Mitte offen."),("Small reflections disappear.","Kleine Reflexe verschwinden."))])
