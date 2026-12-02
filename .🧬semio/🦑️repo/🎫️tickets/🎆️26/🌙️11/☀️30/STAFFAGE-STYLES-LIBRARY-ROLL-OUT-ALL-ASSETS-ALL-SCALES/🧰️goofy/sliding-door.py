"""🎨 A sky-blue sliding leaf hangs below a dark rail"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/sliding-door",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("track","track","shade","steel",1.50,2.101,0,1.55,.049,.05)
    box("pane","leaf","sky","glass",.76,1.035,0,.719,1.006,.023)
    for i,x in enumerate((.037,1.483)):
        box("stile-"+str(i),"leaf","cherry","steel",x,1.035,0,.031,1.034,.039)
    for i,y in enumerate((.032,2.018)):
        box("rail-"+str(i),"leaf","cherry","steel",.76,y,0,.723,.032,.04)
    bar("pull","leaf","shade","steel",(1.365,.877,.047),(1.365,1.17,.047),.02)
    n=pick(4,3,2,1)
    for j in range(n):
        bar("glint-"+str(j),"leaf","cream","glass",(.21+j*.16,1.54,.025),(.30+j*.16,1.72,.025),.010)
    k.publish("A sky-blue sliding leaf hangs below a dark rail","Ein himmelblauer Schiebeflügel hängt unter dunkler Schiene",[["4 glass highlights.","4 Glasreflexe."],["3 glass highlights.","3 Glasreflexe."],["2 glass highlights.","2 Glasreflexe."],["1 glass highlights.","1 Glasreflexe."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
