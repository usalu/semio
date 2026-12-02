"""🖋️ A low, four-way fork bears a compact fruiting crown punctuated by small black crab apples."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["A low, four-way fork bears a compact fruiting crown punctuated by small black crab apples.","Eine niedrige vierteilige Astgabel trägt eine kompakte Krone mit kleinen schwarzen Zieräpfeln."])
DECISIONS=bilingual_decisions([["Crooked fruit spurs and little black apples with white pinlights.","Krumme Fruchtspieße und kleine schwarze Äpfel mit weißen Glanzpunkten."],["Clusters of fruit interrupt the leafy scallops.","Fruchtgruppen unterbrechen die gekerbte Blattkrone."],["Three solid fruit dots remain.","Drei dunkle Fruchtpunkte bleiben."],["A low white dome over a dark branching base.","Eine niedrige helle Kuppel über dunklem Astansatz."]],["A low, four-way fork bears a compact fruiting crown punctuated by small black crab apples.","Eine niedrige vierteilige Astgabel trägt eine kompakte Krone mit kleinen schwarzen Zieräpfeln."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    profile(k,"root","root-plate","K","y","crab-bark","0,0,0,250,226 14,290,0,144,141",exp=1.93)
    profile(k,"bole","trunk","W","y","crab-bark","12,275,0,146,141 59,874,-4,128,119 100,1420,-7,119,110",exp=2)
    if s!="500":
        profile(k,"furrow","trunk","K","y","crab-bark","81,285,58,68,64 127,865,47,51,60 159,1416,47,52,48",exp=1.6,role="texture")
    pads=[("1",2.55,3.98,1.10,1.47,1.53,1.55),("2",-.51,4.24,2.38,1.54,1.39,1.52),("3",-2.36,3.99,-.75,1.28,1.46,1.64),("4",.24,4.27,-2.36,1.62,1.33,1.49),("core",-.19,4.99,-.06,2.19,2.15,1.46),("top",-.64,6.12,-.12,1.38,1.31,.88)]
    for tag,x,y,z,rx,rz,h in pads:
        bone="fol-"+tag
        if tag.isdecimal():
            a=f"sc-{tag}a";b=f"sc-{tag}b";t=f"spur-{tag}"
            k.cone("arm-"+tag,a,"black",k.frames[a]["o"],k.frames[b]["o"],.135,.083,z=0,material="crab-wood",role="body")
            if s!="500":k.cone("spur-"+tag,b,"black",k.frames[b]["o"],k.frames[t]["o"],.085,.039,z=0,material="crab-twig",role="body")
        k.loft("bough-"+tag,bone,"black" if tag in ("2","4") or s!="500" else "white","y",[(x,y-h*.71,z,rx*.26,rz*.31),(x,y,z,rx,rz),(x-.08,y+(.47 if s=="500" else .18)*h,z-.06,.80*rx,.84*rz),(x-.12,y+(h if s=="500" else .35*h),z-.08,.15*rx,.18*rz)],e=2.06,z=(z+rz,x+rx,y+h),material="crab-leaf-shade")
        if s=="500":continue
        k.loft("sun-"+tag,bone,"white","y",[(x-.13,y-.30*h,z-.11,.47*rx,.51*rz),(x-.10,y+.12*h,z-.08,.87*rx,.86*rz),(x-.11,y+.55*h,z-.11,.70*rx,.69*rz),(x-.12,y+h,z-.08,.14*rx,.16*rz)],e=1.94,z=(z+rz+.02,x+rx+.02,y+h+.02),material="crab-leaf-sun")
        spots=((-0.44,.27),(.40,.34),(.25,-.40),(-.29,-.45)) if s=="50" else ((-.43,.26),(.38,.33)) if s=="100" else ((-.41,.27),)
        for j,(u,v) in enumerate(spots):
            k.loft(f"leaf-billow-{tag}-{j}",bone,"tone-light" if j==1 else "white","y",[(x+rx*u,y+.18*h,z+rz*v,.28*rx,.27*rz),(x+rx*u,y+.42*h,z+rz*v,.44*rx,.45*rz),(x+rx*u-.04,y+.71*h,z+rz*v,.12*rx,.14*rz)],e=1.78,z=(z+rz+.04,x+rx+.04,y+h+.04),material="crab-leaf-sun")
        fruits=((-0.4,.70),(.13,.82),(.64,.42)) if s=="50" else ((.13,.82),(.64,.42)) if s=="100" and tag in ("1","2","3","4") else ((.40,.63),) if s=="200" and tag in ("1","3","4") else ()
        for j,(u,v) in enumerate(fruits):
            xx=x+rx*u;zz=z+rz*v;yy=y-.18*h;rr=.063 if s=="50" else .087 if s=="100" else .126
            k.loft(f"apple-{tag}-{j}",bone,"black","y",[(xx,yy-rr,zz,rr*.36,rr*.39),(xx,yy,zz,rr,rr),(xx,yy+rr,zz,rr*.45,rr*.48)],e=2,z=(z+rz+.06,x+rx+.06,y+h+.06),material="crab-fruit")
            if s=="50":
                k.loft(f"glint-{tag}-{j}",bone,"white","y",[(xx-.018,yy+.016,zz+.05,.012,.008),(xx-.014,yy+.031,zz+.05,.005,.004)],z=(z+rz+.08,x+rx+.08,y+h+.08),material="crab-fruit",role="texture")
def draw(a,s):
    figure(Kit("crab-apple",a,None),s)
def model(m,s):
    figure(Kit("crab-apple",None,m),s)
