"""🎨 A strapped walnut upright stands on a blue dolly beside its red bench."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-upright-piano",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("dolly","dolly","sky","birch-plywood",.287,.081,0,.283,.029,.751)
    for j,x in enumerate([.069,.503]):
        for h,z in enumerate([-.641,.641]):bead("castor-"+str(j)+str(h),"dolly","ink","polyurethane-castor",(x,.037,z),(.041,.037,.023))
    box("cabinet","case","shade","walnut-veneer-aged",.146,.724,0,.144,.611,.731)
    for j,z in enumerate([-.719,.719]):
        box("cheek-"+str(j),"case","shade","walnut-veneer-aged",.304,.756,z,.295,.118,.032)
        bar("foot-"+str(j),"case","shade","beech-solid",(.493,.152,z),(.529,.691,z),.039,.044)
    box("lid","lid","sunflower","walnut-veneer-bleached",.166,1.349,0,.164,.014,.747)
    box("keys","case","cream","keytop-acrylic-yellowed",.455,.858,0,.122,.016,.686)
    count=pick(30,22,15,8)
    for j in range(count):
        if j%7!=2:box("sharp-"+str(j),"case","ink","ebonised-sharps",.411,.878,-.66+1.32*j/(count-1),.061,.012,.010)
    box("fall","fallboard","shade","walnut-veneer-aged",.479,.885,0,.116,.024,.691)
    for b,z in [("soft",-.118),("mute",0),("sustain",.118)]:bar("pedal-"+b,"pedal-"+b,"sunflower","brass-tarnished",(.25,.204,z),(.409,.178,z),.018,.027)
    box("bench-top","bench","cherry","vinyl-foam",.763,.475,0,.161,.040,.29)
    for j,x in enumerate([.641,.881]):
        for h,z in enumerate([-.242,.242]):bar("bench-leg-"+str(j)+str(h),"bench","shade","beech-stained",(x,.021,z),(x,.454,z),.021,.025)
    for j,z in enumerate([-.48,.48]):
        bar("web-"+str(j),"strap","cherry","polyester-webbing",(.297,.128,z),(.297,1.345,z),.012)
        bar("web-lid-"+str(j),"strap","cherry","polyester-webbing",(.015,1.348,z),(.297,1.348,z),.012)
    k.publish("A strapped walnut upright stands on a blue dolly beside its red bench.","Ein gegurtetes Nussbaumklavier steht neben rotem Hocker auf einem blauen Rollbrett.",[["Thirty grouped keyboard positions.","Dreißig gruppierte Tastenpositionen."],["Twenty-two positions.","Zweiundzwanzig Positionen."],["Fifteen positions.","Fünfzehn Positionen."],["Eight broad positions.","Acht breite Positionen."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
