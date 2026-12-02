"""🎨 A cherry bass drum sits crosswise in its cradle beside a sky-blue marching snare, two padded carriers and crossed sticks."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-marching-snare-and-bass-drum",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import tau,cos,sin
    rot=k.rotation("bass",(1,0,0),(0,1,0))
    def disc(name,sw,mat,z0,z1,r):
        sec=[{"at":k.point("bass",(0,.555,z)),"rx":r,"ry":r,"rotation":rot,"exponent":2} for z in (z0,z1)]
        k._both(name,"bass",sw,mat,"body",sec,(0,.555,(z0+z1)/2),None)
    disc("bass-shell","cherry","birch-lacquer",-.177,.177,.307)
    for j,z in enumerate([-.19,.19]):
        disc("wood-rim-"+str(j),"shade","beech-lacquer",z-.010,z+.010,.315)
        disc("calfskin-"+str(j),"cream","calfskin",z-.012 if j==0 else z+.009,z-.009 if j==0 else z+.012,.289)
    for j in range(pick(12,10,8,6)):
        a=tau*j/pick(12,10,8,6);x=.310*cos(a);y=.555+.310*sin(a)
        k.rope("t-rod-"+str(j),"bass","sunflower","zinc-nickel",(x,y,-.177),(x,y,.177),.008,.008)
    for j,z in enumerate([-.143,.143]):
        k.rope("cradle-leg-a"+str(j),"stand","ink","steel-coated",(-.27,.011,z),(.202,.32,z),.012,.013)
        k.rope("cradle-leg-b"+str(j),"stand","ink","steel-coated",(.27,.011,z),(-.202,.32,z),.012,.013)
    k.egg("snare-shell","snare","sky","pvc-wrap","y",[(.002,.764,.188,.188),(.021,.764,.194,.194),(.305,.764,.194,.194),(.326,.764,.191,.191)])
    k.bead("snare-head","snare","cream","pet-coated",(.764,.325,0),(.191,.008,.191))
    for j,z in enumerate([-.046,.046]):
        k.rope("stick-"+str(j),"stick-"+("r" if j==0 else "l"),"sunflower","hickory",(.58,.345,z),(.952,.34,-z),.009,.006)
    for j,(b,x,y) in enumerate([("bass-carrier",-.357,.62),("snare-carrier",.502,.38)]):
        for h,z in enumerate([-.105,.105]):
            k.rope("lift-"+str(j)+str(h),b,"cream","aluminium",(x,y-.08,z),(x-.094,y+.356,z),.022,.025)
            k.rope("pad-"+str(j)+str(h),b,"ink","foam-pad",(x-.092,y+.354,z),(x-.18,y+.378,z),.031,.035)
        k.rope("bar-"+str(j),b,"cream","aluminium",(x,y,-.11),(x,y,.11),.024,.024)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A cherry bass drum sits crosswise in its cradle beside a sky-blue marching snare, two padded carriers and crossed sticks.","Eine rote Basstrommel liegt quer im Gestell neben einer blauen Marschtrommel, zwei Polsterträgern und gekreuzten Stöcken.")
    details=pick(text("Twelve bass tension rods, both carriers and sticks.","Zwölf Spannstäbe, beide Träger und Stöcke."),text("Ten tension rods along the barrel.","Zehn Spannstäbe am Kessel."),text("Eight rods, two distinct heads.","Acht Stäbe und zwei verschiedene Felle."),text("Six thick rods around the bass shell.","Sechs dicke Stäbe am Basskessel."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
