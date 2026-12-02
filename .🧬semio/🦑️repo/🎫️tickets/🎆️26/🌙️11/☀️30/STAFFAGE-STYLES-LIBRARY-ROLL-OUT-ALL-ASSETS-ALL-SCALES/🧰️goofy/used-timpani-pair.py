"""🎨 Two copper kettledrums rest on their three-wheeled stands beneath blue padded caps."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-timpani-pair",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for s,z,r in [("a",.46,.451),("b",-.50,.405)]:
        b="drum-"+s
        k.egg("kettle-"+s,b,"shade","copper","y",[(.193,0,.074,.074),(.245,0,r*.46,r*.46),(.411,0,r*.76,r*.76),(.615,0,r*.92,r*.92),(.796,0,r,r)],cz=z)
        k.egg("hoop-"+s,"hoop-"+s,"cream","chrome-steel","y",[(.794,0,r,r),(.824,0,r*1.01,r*1.01),(.845,0,r*.98,r*.98)],cz=z)
        bead("skin-"+s,"hoop-"+s,"cream","pet-film",(0,.843,z),(r*.96,.009,r*.96))
        k.egg("cover-"+s,"cover-"+s,"sky","padded-nylon","y",[(.792,0,r*1.016,r*1.016),(.851,0,r*1.017,r*1.017),(.880,0,r*.938,r*.938)],cz=z)
        for j in range(3):
            ang=2*pi*j/3; x=r*cos(ang);zz=z+r*sin(ang)
            bar("base-"+s+str(j),b,"ink","cast-iron",(0,.19,z),(x*.92,.082,zz*.92+z*.08),.035,.023)
            bead("wheel-"+s+str(j),"wheel-"+s+"-"+str(j+1),"ink","rubber",(x*.92-.022,.04,zz*.92+z*.08),(.041,.040,.026))
        box("pedal-"+s,"pedal-"+s,"cherry","aluminium",-.231,.115,z,.159,.024,.051)
        for j in range(pick(8,6,4,3)):
            ang=2*pi*j/pick(8,6,4,3);bead("lug-"+s+str(j),b,"cream","chrome-steel",(r*.985*cos(ang),.758,z+r*.985*sin(ang)),(.018,.034,.018))
        bar("mallet-"+s,"mallet-"+s,"sunflower","hickory",(-.20,.900,z+.1),(.191,.899,z+.040),.007)
        bead("felt-"+s,"mallet-"+s,"cream","felt",(.188,.901,z+.04),(.028,.026,.029))
        k.layers["cover-"+s]=dict(p=2)
        k.layers["felt-"+s]=k.layers["mallet-"+s]=dict(p=3)
    k.publish("Two copper kettledrums rest on their three-wheeled stands beneath blue padded caps.","Zwei Kupferpauken ruhen auf dreirädrigen Gestellen unter blauen Schutzhauben.",[["Eight lugs per bowl.","Acht Spannböcke je Kessel."],["Six lugs.","Sechs Spannböcke."],["Four lugs.","Vier Spannböcke."],["Three bold lugs.","Drei kräftige Spannböcke."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
