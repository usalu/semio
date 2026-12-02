"""🎨 A cherry timber sash tilts above a honey sill"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/tilt-window",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("ledge","sill","sunflower","timber",0,.049,0,.15,.049,.45)
    box("pane","sash","sky","glass",-.044,.706,0,.023,.544,.358)
    for j,z in enumerate((-.394,.394)):
        box("stile-"+str(j),"sash","cherry","timber",-.047,.695,z,.044,.626,.04)
    for j,y in enumerate((.113,1.273)):
        box("rail-"+str(j),"sash","cherry","timber",-.047,y,0,.044,.047,.397)
    n=pick(4,3,2,1)
    for j in range(n):
        bar("glint-"+str(j),"sash","cream","glass",(-.018,.85+.05*j,-.23+.085*j),(-.018,.98+.05*j,-.15+.085*j),.009)
    k.publish("A cherry timber sash tilts above a honey sill","Ein kirschroter Holzflügel kippt über einer honigfarbenen Sohlbank",[["4 glazing streaks.","4 Glasspiegelungen."],["3 glazing streaks.","3 Glasspiegelungen."],["2 glazing streaks.","2 Glasspiegelungen."],["1 glazing streaks.","1 Glasspiegelungen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
