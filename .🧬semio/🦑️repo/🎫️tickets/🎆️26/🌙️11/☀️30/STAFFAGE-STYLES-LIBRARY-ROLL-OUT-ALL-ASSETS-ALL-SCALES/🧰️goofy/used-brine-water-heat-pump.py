"""🎨 Two copper necks rise from a blue brine cabinet"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-brine-water-heat-pump",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("plinth","pallet","sunflower","softwood",0,.065,0,.4,.065,.30)
    box("cabinet","unit","sky","casing-panel",0,.723,0,.31,.581,.265)
    box("door","unit","cream","painted-steel",.314,.73,0,.012,.51,.223)
    box("display","unit","shade","polymer",.331,.996,0,.009,.055,.11)
    for i,z in enumerate((-.161,.161)):
        bar("neck-"+str(i),"unit","cherry","copper",(-.13,1.30,z),(-.13,1.399,z),.021)
    n=pick(6,5,4,3)
    for j in range(n):
        box("louvre-"+str(j),"unit","shade","aluminium",.332,.323+.043*j,0,.006,.010,.13)
    k.publish("Two copper necks rise from a blue brine cabinet","Zwei Kupferstutzen ragen aus einem blauen Solegehäuse",[["6 lower louvres.","6 untere Schlitze."],["5 lower louvres.","5 untere Schlitze."],["4 lower louvres.","4 untere Schlitze."],["3 lower louvres.","3 untere Schlitze."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
