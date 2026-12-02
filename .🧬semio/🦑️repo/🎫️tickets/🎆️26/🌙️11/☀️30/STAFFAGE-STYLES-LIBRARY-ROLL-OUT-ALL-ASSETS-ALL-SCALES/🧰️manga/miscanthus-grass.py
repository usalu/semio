"""🖋️ A fountain of arching miscanthus blades surrounds four airy plumes on fine bent culms."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["miscanthus-blade","miscanthus-culm-mat","miscanthus-plume","miscanthus-culm"]
NOTES=text(*["A fountain of arching miscanthus blades surrounds four airy plumes on fine bent culms.","Ein Springbrunnen bogiger Chinaschilfblätter umgibt vier luftige Rispen an feinen geknickten Halmen."])
DECISIONS=bilingual_decisions([["Spreading blades, midribs and feathered plume tips.","Ausladende Blätter, Mittelrippen und federige Rispenspitzen."],["Long blades curve below paired plume branches.","Lange Blätter biegen sich unter paarigen Rispenzweigen."],["Reduced blade fans and broad plumes.","Reduzierte Blattfächer und breite Rispen."],["Four flowerheads above a low blade fountain.","Vier Blütenstände über einem niedrigen Blattfächer."]],["A fountain of arching miscanthus blades surrounds four airy plumes on fine bent culms.","Ein Springbrunnen bogiger Chinaschilfblätter umgibt vier luftige Rispen an feinen geknickten Halmen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all base root-plate K y/1.76 1 0,4,0,115,118 0,75,0,160,150 0,170,0,96,90
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    plumes=[(.92,1.58,.36),(.33,1.75,-.65),(-.34,1.749,.69),(-.93,1.57,-.36)]
    for i,(xx,yy,zz) in enumerate(plumes,1):
        a=f"culm-{i}a";b=f"culm-{i}b";p=f"plume-{i}";j=k.frames[b]["o"];f=k.frames[p]["o"]
        k.cone("shaft-"+str(i),a,"black",k.frames[a]["o"],j,.016,.010,z=0,material=M[3],role="body")
        k.cone("neck-"+str(i),b,"black",j,f,.010,.007,z=0,material=M[3],role="body")
        x,y,z=f
        k.loft("plume-"+str(i),p,"tone-light" if i%2 else "white","y",[(x,y,z,.014,.017),((x+xx)*.5,(y+yy)*.5,(z+zz)*.5,.075,.062),(xx-.012,yy-.055,zz-.007,.049,.043),(xx,yy,zz,.005,.006)],e=1.63,z=(max(z,zz)+.08,max(x,xx)+.08,yy),material=M[2])
        for j,(u,v) in enumerate(((-.074,.039),(.075,.018),(.037,-.063),(-.039,-.049)) if s=="50" else ((-.068,.032),(.064,.021)) if s=="100" else ()):
            k.cone(f"awn-{i}-{j}",p,"black",(x+(xx-x)*.24,y+(yy-y)*.24,z+(zz-z)*.24),(xx+u,yy-.068,zz+v),.007,.001,z=(zz+.13,xx+.13,yy),material=M[2])
    leaves=[("l1",-1.061,.12,.17),("l2",-.84,.27,-.78),("l3",-.49,.46,.891),("r1",1.059,.12,-.17),("r2",.84,.27,.78),("r3",.49,.46,-.892)]
    for tag,tx,ty,tz in leaves:
        a="bl-"+tag+"a";b="bl-"+tag+"b";o=k.frames[a]["o"];j=k.frames[b]["o"];ax="x" if abs(tx-j[0])>=abs(tz-j[2]) else "z";w={"50":.063,"100":.070,"200":.080,"500":.091}[s]
        def st(x,y,z,f):
            return (x,y,z,.013*f,w*f) if ax=="x" else (x,y,z,w*f,.013*f)
        k.loft("strap-"+tag,a,"black" if tag in ("l2","r3") else "white",ax,[st(*o,.19),st((o[0]+j[0])*.5,(o[1]+j[1])*.5+.039,(o[2]+j[2])*.5,.94),st(*j,1)],e=1.28,z=(max(o[2],j[2])+w,max(o[0],j[0])+w,j[1]),material=M[0])
        k.loft("fall-"+tag,b,"black" if tag in ("l2","r3") else "white",ax,[st(*j,1),st((j[0]+tx)*.5,(j[1]+ty)*.5+.09,(j[2]+tz)*.5,.72),st(tx,ty,tz,.018)],e=1.28,z=(max(j[2],tz)+w,max(j[0],tx)+w,j[1]+.09),material=M[0])
        if s in ("50","100"):
            for i,zz in enumerate((-.14,.13) if s=="50" else (.11,)):
                k.loft(f"blade-{tag}-{i}",a,"white",ax,[st(o[0],o[1],o[2],.17),st(j[0]*.85,j[1]+.13,j[2]+zz,.67),st(tx*.76,ty+.18,tz*.81+zz,.026)],e=1.23,z=(max(j[2],tz)+w+.02,max(j[0],tx)+w+.02,j[1]+.16),material=M[0])
def draw(a,s):
    figure(Kit("miscanthus-grass",a,None),s)
def model(m,s):
    figure(Kit("miscanthus-grass",None,m),s)
