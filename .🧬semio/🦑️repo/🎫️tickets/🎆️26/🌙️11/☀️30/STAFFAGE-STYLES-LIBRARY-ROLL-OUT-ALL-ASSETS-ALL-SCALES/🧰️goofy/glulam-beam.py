"""🎨 Honey laminations carry a long smile of grain"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/glulam-beam",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    n=pick(7,5,4,3)
    h=.62/n
    for j in range(n):
        box("lamella-"+str(j),"beam","sunflower" if j%2==0 else "cream","glulam",4,(j+.5)*h,0,4,.5*h,.079)
    if scale<=200:
        for side in (-1,1):
            bar("grain-"+("left" if side<0 else "right"),"beam","shade","glulam",(2,.34,side*.08),(3.4,.355,side*.08),.009)
    if scale<=100:
        bead("knot","beam","cherry","glulam",(5.67,.205,.08),(.11,.028,.004))
    k.publish("Honey laminations carry a long smile of grain","Honigfarbene Lamellen tragen eine lange Holzmaserung",[["7 laminations.","7 Lamellen."],["5 laminations.","5 Lamellen."],["4 laminations.","4 Lamellen."],["3 laminations.","3 Lamellen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
