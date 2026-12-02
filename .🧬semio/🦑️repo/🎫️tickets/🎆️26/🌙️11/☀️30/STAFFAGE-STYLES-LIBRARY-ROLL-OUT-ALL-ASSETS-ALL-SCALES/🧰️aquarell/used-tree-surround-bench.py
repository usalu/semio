"""🌳 Six mitred sectors of weathered wood with one pale replacement around an open tree well."""
from math import cos,sin,pi
from garden import orient,soft,ALL
from ra33_joinery import pages,pool,board
INK={"wood":("robinia-weathered","yellow-ochre-pale",.85),"worn":("robinia-weathered","burnt-sienna-pale",.80),"new":("robinia-fresh","paper",.93),"metal":("steel-powder-coated","ultramarine",.74),"pad":("concrete-weathered","ultramarine-pale",.68),"root":("bark","burnt-sienna",.78)}
def paint(p,lanes,shoes):
    for j in range(6):
        a=j*pi/3;c=cos(a);s=sin(a);b="seg-"+str(j)
        f=p.s.bones[b]["frame"]
        q=orient([[-s*f[t][0]+c*f[t][2],f[t][1],-c*f[t][0]-s*f[t][2]] for t in "uvw"])
        for k,(lo,hi) in enumerate(lanes):
            name="mitred-seat-"+str(j)+"-"+str(k)
            mat,sw,tone=INK["new" if j==4 and k==1 else ("worn" if k==0 else "wood")]
            sections=[(*p.local(b,(r*c,.430,r*s)),r*.577-.004,.02,16) for r in [lo,hi]]
            p._loft(name,b,sections,q,sw,tone,4,"body",ALL)
            p.add(soft(name,b,mat,sw,sections,rot=q,tone=tone))
        t=a+pi/6;u=cos(t);v=sin(t)
        p.branch("underarm"+str(j),"bearer-"+str(j),"metal",3,(.682*u,.376,.682*v,.035),(1.173*u,.376,1.173*v,.035))
        for tag,r in [("i",.740),("o",1.10)]:
            x,z=r*u,r*v;rise=.03 if j==0 and tag=="i" else 0
            b="pad-"+str(j)+"-"+tag
            board(p,b+"-slab",b,"pad",1,x-.15,x+.15,rise-.080,rise,z-.15,z+.15)
            b="leg-"+str(j)+"-"+tag
            board(p,b+"-tube",b,"metal",2,x-.030,x+.030,rise,.36,z-.03,z+.03)
            if shoes:board(p,b+"-base",b,"worn",2.4,x-.045,x+.045,rise,rise+.016,z-.045,z+.045)
    p.branch("lifted-root","root","root",1.5,(.247,-.068,.146,.087),(.351,-.055,.204,.095),(.523,-.087,.310,.075),(.635,-.133,.377,.045),(.77,-.124,.45,.026))
pages("used-tree-surround-bench","ground",INK,[["Six timber sectors encircle an open tree well.","Sechs Holzsegmente fassen eine offene Baumscheibe."],["A pale replacement board and lifted support interrupt the weathered ring.","Eine helle Ersatzbohle und eine gehobene Stütze unterbrechen den verwitterten Ring."]],[0,0,1.08,1.11,0],[
    (lambda p:paint(p,[(.590,.675),(.686,.771),(.782,.865),(.876,.957),(.968,1.04)],True),0.025,["Five mitred boards per sector.","Fünf Gehrungsbohlen je Sektor."],["Fine checks disappear.","Feine Holzrisse entfallen."]),
    (lambda p:paint(p,[(.59,.70),(.714,.820),(.834,.929),(.942,1.04)],True),0.048,["Four weathered bands form the ring.","Vier verwitterte Bänder bilden den Ring."],["Fine growth marks disappear.","Feine Jahrringe entfallen."]),
    (lambda p:paint(p,[(.59,.733),(.747,.882),(.896,1.04)],False),0.09,["Three radial bands remain.","Drei radiale Bänder bleiben."],["Steel shoes disappear.","Stahlfüße entfallen."]),
    (lambda p:paint(p,[(.590,.800),(.814,1.04)],False),0.165,["Two broad bands frame the open well.","Zwei breite Bänder fassen die offene Scheibe."],["Narrow gaps dissolve.","Schmale Fugen gehen auf."]),
])
