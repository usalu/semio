"""🏐 Beach ball painted in eighteen individually bound panels."""
from math import sqrt
from ball_patch import patch
from garden import draw

PALETTE={"sun":("cover-yellow","yellow-ochre-pale",.80),"ochre":("cover-yellow","yellow-ochre",.80),"sea":("cover-blue","ultramarine",.80)}

def cover(page, divisions, borders):
    r=.1065
    mids=(0,r,0)
    faces=(("bottom",1),("top",4),("left",7),("right",10),("back",13),("front",16))
    for side,first in faces:
        for i,(lo,hi) in enumerate(zip(borders,borders[1:])):
            rows=[]
            for j in range(divisions+1):
                u=-1+2*j/divisions
                row=[]
                for k in range(4):
                    v=lo+(hi-lo)*k/3
                    a,b,c={"bottom":(u,-1,v),"top":(u,1,v),"left":(v,u,1),"right":(v,u,-1),"back":(-1,v,u),"front":(1,v,u)}[side]
                    f=r/sqrt(a*a+b*b+c*c)
                    row.append((a*f,r+b*f,c*f))
                rows.append(row)
            patch(page,"panel-"+str(first+i),"sea" if i==1 else ("sun" if i==0 else "ochre"),rows,mids)

def scale50(p):
    cover(p,14,(-1,-.28,.28,1))

def scale100(p):
    cover(p,10,(-1,-.30,.30,1))

def scale200(p):
    cover(p,7,(-1,-.32,.32,1))

def scale500(p):
    cover(p,5,(-1,-.35,.35,1))

draw("🪑️objects/beach-volleyball", "floor", PALETTE, [["Yellow and blue beach ball with six stitched crowns","Gelbblauer Beachball mit sechs vernähten Feldern"],["Eighteen curved panels around a round air core","Achtzehn geschwungene Bahnen um den Luftkern"]], [
    (50, scale50, [0,0,0.108,0.107,0.002], ["Alternating curved panel bands","Wechselnde geschwungene Bahnen"], ["Fine seam stitching","Feine Nahtstiche"]),
    (100, scale100, [0,0,0.108,0.107,0.002], ["Blue crosses on pale yellow","Blaue Bänder auf hellem Gelb"], ["Fine seam stitching","Feine Nahtstiche"]),
    (200, scale200, [0,0,0.108,0.107,0.002], ["Broad two-colour patches","Breite zweifarbige Felder"], ["Fine seam stitching","Feine Nahtstiche"]),
    (500, scale500, [0,0,0.108,0.107,0.002], ["Small striped ball","Kleiner gestreifter Ball"], ["Fine seam stitching","Feine Nahtstiche"]),
])
