"""🖋️ Ten stems hold rounded mopheads over a ring of broad toothed leaves."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["hydrangea-bark","hydrangea-wood","hydrangea-leaf-sun","hydrangea-leaf-shade","hydrangea-sepal"]
NOTES=text(*["Ten stems hold rounded mopheads over a ring of broad toothed leaves.","Zehn Triebe tragen runde Blütenbälle über einem Ring breiter gezähnter Blätter."])
DECISIONS=bilingual_decisions([["Four-lobed floret marks and folded leaves.","Vierlappige Blütenzeichen und gefaltete Blätter."],["Bright blossom clusters stand out over the leaves.","Helle Blütenbälle heben sich vom Laub ab."],["The mopheads gather into larger rounded forms.","Die Blütenbälle schließen sich zu größeren Rundungen."],["Dark foliage and a crown of white pompons.","Dunkles Laub und ein Kranz heller Bälle."]],["Ten stems hold rounded mopheads over a ring of broad toothed leaves.","Zehn Triebe tragen runde Blütenbälle über einem Ring breiter gezähnter Blätter."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all stool root-plate K y/2 0 0,0,0,98,86 25,320,14,150,130
all base f-core K y/2 3 20,210,10,210,230 25,480,10,630,660 0,800,10,730,720 -20,1050,0,520,520
500 belt f-core K y/1.94 3 0,560,10,490,500 -10,860,0,930,950 -20,1120,-10,750,730
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    heads=[(0,.077,1.38,.05,.22,.21,.22),(1,.58,1.22,.15,.26,.23,.23),(2,.31,1.28,.49,.25,.25,.21),(3,-.06,1.23,.62,.24,.25,.22),(4,-.41,1.27,.41,.26,.24,.22),(5,-.60,1.24,.04,.26,.23,.21),(6,-.46,1.27,-.32,.24,.24,.22),(7,-.14,1.23,-.60,.23,.26,.24),(8,.25,1.26,-.53,.24,.25,.21),(9,.55,1.28,-.24,.25,.24,.22)]
    for i,x,y,z,rx,rz,h in heads:
        a=f"c{i}-a";b=f"c{i}-b";bone=f"f-c{i}-top"
        if s!="500":
            k.cone("cane-"+str(i),a,"black",k.frames[a]["o"],k.frames[b]["o"],.026,.018,z=0,material=M[1],role="body")
            k.cone("tip-"+str(i),b,"black",k.frames[b]["o"],(x,y+.01,z),.018,.010,z=0,material=M[1],role="body")
        if i and s!="500":
            xx=x*.99;zz=z*.99;w=(.37 if i in (1,5) else .34);d=(.35 if i in (3,7) else .32)
            k.loft("leaf-"+str(i),bone,"white" if i%2 else "tone-light","y",[(x*.79,.58,z*.79,.045,.053),(xx,.86,zz,w,d),(xx*.96,1.03,zz*.96,w*.80,d*.83),(xx*.87,1.20,zz*.87,.049,.043)],e=1.48,z=(zz+d,xx+w,1.2),material=M[2])
        if s=="500" and i in (2,4,6,8):continue
        k.loft("bloom-"+str(i),bone,"white","y",[(x,y-h*.78,z,rx*.47,rz*.45),(x,y-h*.19,z,rx,rz),(x,y+h*.39,z,rx*.91,rz*.89),(x+.009,y+h*.80,z-.010,rx*.59,rz*.61),(x+.014,y+h,z-.012,rx*.22,rz*.21)],e=1.93,z=(z+rz+.2,x+rx+.2,y+h+.02),material=M[4])
        flecks=((-0.57,.14),(-.28,.58),(.31,.53),(.54,.13),(.19,-.48)) if s=="50" else ((-.43,.31),(.36,.40)) if s=="100" else ((.19,.47),) if s=="200" and i%2==0 else ()
        for j,(u,v) in enumerate(flecks):
            xx=x+rx*u;zz=z+rz*v
            k.loft(f"sepal-{i}-{j}",bone,"white","y",[(xx,y+.28*h,zz,.037,.036),(xx,y+.55*h,zz,.075,.069),(xx+.008,y+.78*h,zz-.003,.031,.034)],e=1.5,z=(z+rz+.22,x+rx+.22,y+h+.04),material=M[4])
def draw(a,s):
    figure(Kit("hydrangea",a,None),s)
def model(m,s):
    figure(Kit("hydrangea",None,m),s)
