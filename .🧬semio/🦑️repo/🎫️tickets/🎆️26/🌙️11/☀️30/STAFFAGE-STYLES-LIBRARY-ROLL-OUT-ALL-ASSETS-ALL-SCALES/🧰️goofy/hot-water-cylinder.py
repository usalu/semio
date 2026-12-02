"""🎨 A tall insulated cylinder has four blue jacket courses, a cream dome and a red thermometer needle."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/hot-water-cylinder",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("plinth","base","shade","cap-plastic","y",[(0,0,.251,.251),(.018,0,.281,.281),(.06,0,.288,.288)])
    for tag,bottom,top in [("4",.060,.391),("3",.39,.721),("2",.72,1.051),("1",1.05,1.385)]:
        k.egg("jacket-"+tag,"zone-"+tag,"sky","foam-jacket","y",[(bottom,0,.289,.289),(bottom+.014,0,.299,.299),(top-.015,0,.299,.299),(top,0,.293,.293)])
    k.egg("dome","cap","cream","cap-plastic","y",[(1.38,0,.297,.297),(1.412,0,.285,.285),(1.449,0,.21,.21),(1.477,0,.072,.072)])
    for j,(x,y) in enumerate([(-.322,.23),(.319,.37),(-.32,1.24),(.321,1.35)]):
        bar("port-"+str(j),"connections","sunflower","brass",(x*.88,y,0),(x,y,0),.019)
    bead("gauge","zone-2","cream","window-glass",(0,.896,-.294),(.066,.065,.016))
    bar("needle","needle","cherry","powder-steel",(0,.896,-.309),(.034,.931,-.309),pick(.006,.008,.01,.014))
    k.publish("A tall insulated cylinder has four blue jacket courses, a cream dome and a red thermometer needle.","Ein hoher Speicher hat vier blaue Mantelzonen, eine helle Kuppel und einen roten Thermometerzeiger.",[["Fine gauge pointer and jacket seams.","Feiner Zeiger und Mantelnähte."],["Broader pointer.","Breiterer Zeiger."],["Thickened pointer.","Verstärkter Zeiger."],["Four jacket zones and one bold dial.","Vier Mantelzonen und ein kräftiges Zifferblatt."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
