"""🎨 A cutaway saucepan shows its bright water and bubbles between two little loop handles."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/cooking-pot",scale,pen={50:.028,100:.018,200:.011,500:.007}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import pi,cos,sin
    n=pick(16,12,10,8)
    for i in range(n):
        a=pi*i/n;b=pi*(i+1)/n;m=(a+b)/2
        rotation=k.rotation("pot",(cos(m),0,sin(m)),(0,1,0))
        v=[(.083*cos(t),.052,.083*sin(t)) for t in (a,b)]
        sec=[{"at":k.point("pot",p),"rx":.003,"ry":.048,"rotation":rotation,"exponent":8} for p in v]
        k._both("wall-"+str(i),"pot","cream","stainless","body",sec,tuple((v[0][j]+v[1][j])/2 for j in range(3)),None)
        k.rope("rim-"+str(i),"pot","shade","stainless",(.083*cos(a),.097,.083*sin(a)),(.083*cos(b),.097,.083*sin(b)),.003,.003)
    k.egg("floor","pot","shade","stainless","y",[(0,0,.077,.080),(.005,0,.083,.086)])
    k.egg("water","water","sky","water","y",[(.006,0,.079,.077),(.053,0,.080,.078)])
    k.bead("surface","surface","sky","water",(0,.055,0),(.080,.003,.077))
    for j,d in enumerate([-1,1]):
        p=lambda x,z:(d*x,.083,z)
        for h,(x,z,xx,zz) in enumerate([(.078,-.023,.113,-.026),(.113,-.026,.121,0),(.121,0,.113,.026),(.113,.026,.078,.023)]):
            k.rope("bow-"+str(j)+str(h),"handles","shade","stainless",p(x,z),p(xx,zz),.004,.004)
    for j,(x,z,y) in enumerate([(.032,-.043,.061),(-.023,-.049,.058),(.051,-.017,.063),(-.043,-.021,.062),(.006,-.030,.065)][:pick(5,4,3,2)]):
        k.bead("bubble-"+str(j),"bubbles","cream","water",(x,y,z),(.005,.006,.005))
    if scale<=200:
        k.carried()
        k.finish()
    story=text("A cutaway saucepan shows its bright water and bubbles between two little loop handles.","Ein aufgeschnittener Topf zeigt helles Wasser und Blasen zwischen zwei kleinen Bügelgriffen.")
    details=pick(text("Sixteen cutaway facets and five bubbles.","Sechzehn Schnittflächen und fünf Blasen."),text("Twelve facets and four bubbles.","Zwölf Flächen und vier Blasen."),text("Ten facets and three bubbles.","Zehn Flächen und drei Blasen."),text("Eight facets and two bubbles.","Acht Flächen und zwei Blasen."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
