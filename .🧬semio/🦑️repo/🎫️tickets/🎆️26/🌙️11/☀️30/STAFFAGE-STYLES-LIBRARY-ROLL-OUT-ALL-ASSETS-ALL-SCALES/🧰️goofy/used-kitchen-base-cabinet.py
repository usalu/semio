"""🎨 A blue sink and arched tap sit over two mismatched cabinet pulls and a red drawer."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-kitchen-base-cabinet",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("blanket","blanket","sky","moving-blanket",.300,.006,0,.3,.006,.600)
    for j,z in enumerate([-.591,0,.591]):box("panel-"+str(j),"carcass","shade","melamine-chipboard-aged",.277,.463,z,.274,.388,.009)
    box("toe","carcass","shade","swollen-chipboard",.275,.090,0,.255,.077,.575)
    box("back","carcass","shade","hdf-back",.009,.483,0,.005,.385,.578)
    box("counter","worktop","sunflower","hpl-worktop",.30,.899,0,.30,.019,.60)
    box("sink-rim","sink","cream","stainless-steel-sink",.300,.922,.105,.244,.005,.426)
    box("basin","sink","sky","stainless-steel-sink",.332,.928,.296,.174,.003,.171)
    k.bead("drain","sink","shade","pp-plastic",(.331,.932,.290),(.020,.003,.020))
    for j,(p,q) in enumerate([((.102,.928,.34),(.101,1.026,.34)),((.101,1.026,.34),(.151,1.058,.34)),((.151,1.058,.34),(.209,1.050,.34)),((.209,1.050,.34),(.223,1.018,.34))]):
        k.rope("tap-"+str(j),"tap","sky","chrome-brass",p,q,.012,.012)
    for f,z,y,h in [("door-a",.30,.512,.347),("door-b",-.30,.447,.281),("drawer",-.30,.799,.068)]:
        box(f,f,"cherry" if f=="drawer" else "cream","foil-mdf-front",.570,y,z,.010,h,.290)
        box(f+"-pull",f,"sky" if f=="door-a" else "shade","stainless-bar-handle" if f=="door-a" else "aluminium-handle",.595,y+h-.061,z,.012,.012,.079)
    for j in range(pick(6,4,2,0)):
        box("rib-"+str(j),"sink","sky","stainless-steel-sink",.30,.929,-.253+j*.045,.164,.003,.006)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A blue sink and arched tap sit over two mismatched cabinet pulls and a red drawer.","Eine blaue Spüle mit gebogenem Hahn sitzt über zwei verschiedenen Türgriffen und einer roten Schublade.")
    details=pick(text("Six draining ribs.","Sechs Abtropfrippen."),text("Four ribs.","Vier Rippen."),text("Two ribs.","Zwei Rippen."),text("Plain draining board.","Glatte Abtropffläche."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
