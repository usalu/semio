"""🎨 A red articulated tram carries a sprung diamond pantograph above its cream roof and window ribbon."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🚜️vehicles/tram",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for s,b,l,r in [("cab","body-end",.31,9.443),("trailer","body-mid",-5.99,-.335)]:
        k.egg("sill-"+s,b,"cherry","paint","x",[(l,1.08,.46,.99),(l+.19,1.075,.598,1.173),(r-.47,1.087,.592,1.174),(r,1.10,.44,1.052)],exponent=6)
        k.egg("top-"+s,b,"cream","paint","x",[(l,3.151,.131,.976),(l+.18,3.17,.211,1.156),(r-.50,3.17,.212,1.169),(r-.06,3.065,.149,1.037)],exponent=6)
        count=pick(6,5,4,3) if s=="cab" else pick(4,3,3,2)
        for side,z in [("near",-1.141),("far",1.141)]:
            for j in range(count):
                lo=l+.14+(r-l-.45)*j/count;hi=l+.14+(r-l-.45)*(j+1)/count
                box("light-"+s+side+str(j),b,"sky","glass",(lo+hi)/2,2.319,z,(hi-lo)/2-.036,.658,.044)
                box("mullion-"+s+side+str(j),b,"cream","paint",lo,2.31,z,.042,.697,.048)
    box("cab-glass","body-end","sky","glass",9.341,2.306,0,.089,.656,1.025)
    box("trailer-end","body-mid","cream","paint",-5.94,2.32,0,.052,.682,1.10)
    for tag,z in [("n",-.79),("f",.79)]:
        bead("eye-"+tag,"body-end","sunflower","glass",(9.407,1.17,z),(.04,.126,.20))
    box("joint","gangway","ink","rubber",-.008,1.78,0,.353,1.22,1.07)
    for j in range(pick(5,4,3,2)):box("bellows-"+str(j),"gangway","shade","rubber",-.26+.52*j/(pick(5,4,3,2)-1),1.78,0,.033,1.23,1.099)
    for name,x in [("a1",3.50),("a2",4.15),("b1",-4.0),("b2",-3.35)]:
        b="door-"+name
        box("leaf-"+name,b,"cherry","paint",x+.297,1.633,-1.179,.298,1.31,.026)
        box("pane-"+name,b,"sky","glass",x+.297,2.133,-1.208,.227,.663,.009)
    for s,x in [("f",7.20),("r",1.90)]:box("truck-"+s,"bogie-"+s,"shade","motor-steel",x,.427,0,1.135,.173,.799)
    for s in ["f1","f2","r1","r2"]:
        for tag,z in [("n",-.76),("r",.76)]:k.own_wheel("wheel-"+s+tag,"ws-"+s,"ink","steel-wheel",(0,0,z),.31,.066)
    box("base","body-end","shade","resistor-steel",2.57,3.432,0,.614,.106,.581)
    for tag,z in [("n",-.33),("f",.33)]:
        bar("lower-"+tag,"pan-lower","shade","pan-alloy",(2.60,3.55,z),(4.36,4.26,z),.035)
        bar("upper-"+tag,"pan-upper","cream","pan-alloy",(4.36,4.26,z),(2.60,4.968,z),.029)
    bar("contact","pan-head","ink","carbon",(2.60,4.966,-.852),(2.60,4.966,.852),.034)
    k.publish("A red articulated tram carries a sprung diamond pantograph above its cream roof and window ribbon.","Eine rote Gelenkstraßenbahn trägt einen gefederten Scherenstromabnehmer über hellem Dach und Fensterband.",[["Six cab windows and five bellows ribs.","Sechs Führerwagenfenster und fünf Falten."],["Five cab windows and four ribs.","Fünf Fenster und vier Falten."],["Four cab windows and three ribs.","Vier Fenster und drei Falten."],["Three broad windows and two ribs.","Drei breite Fenster und zwei Falten."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
