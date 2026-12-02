"""🎨 A cherry compressor shell carries a copper discharge neck"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🏗️machinery/scroll-compressor",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,z in enumerate((-.093,.093)):
        box("foot-"+str(i),"shell","shade","epdm-rubber",-.008,.018,z,.125,.018,.029)
    k.egg("can","shell","cherry","steel-shell","y",[(.034,0,.068,.071),(.064,0,.108,.108),(.298,0,.109,.109),(.327,0,.098,.098)])
    bead("crown","dome","cherry","steel-shell",(0,.322,0),(.100,.078,.100))
    box("terminal","terminal","shade","pa-plastic",.123,.222,0,.034,.054,.047)
    bar("outlet","shell","sunflower","copper",(-.052,.374,0),(-.052,.418,0),.012)
    bar("inlet","shell","sunflower","copper",(-.098,.177,-.019),(-.174,.202,-.022),.011)
    n=pick(4,3,2,1)
    for j in range(n):
        ang=2*pi*j/n
        bead("lug-"+str(j),"shell","cream","cast-aluminium",(.098*cos(ang),.32,.098*sin(ang)),(.014,.012,.014))
    k.publish("A cherry compressor shell carries a copper discharge neck","Eine kirschrote Verdichterkapsel trägt einen Kupferstutzen",[["4 shell lugs.","4 Gehäuselaschen."],["3 shell lugs.","3 Gehäuselaschen."],["2 shell lugs.","2 Gehäuselaschen."],["1 shell lugs.","1 Gehäuselaschen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
