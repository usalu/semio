"""🖋️ A tall slender larch lifts eleven airy whorls above a clear bole, with short, pendulous needle sprays."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["larch-bark","larch-bark-young","larch-needles-sun","larch-needles-shade","larch-wood"]
NOTES=text(*["A tall slender larch lifts eleven airy whorls above a clear bole, with short, pendulous needle sprays.","Eine hohe schlanke Lärche trägt elf luftige Quirle über dem freien Stamm und kurze hängende Nadeltriebe."])
DECISIONS=bilingual_decisions([["Individual hanging sprays and bark cuts.","Einzelne hängende Triebe und Rindenkerben."],["Paired dipping sprays at each whorl.","Paarige hängende Triebe an jedem Quirl."],["Grouped tiered sprays.","Zu Etagen gruppierte Triebe."],["Five drooping tiers and a sharp leader.","Fünf hängende Etagen und ein spitzer Wipfel."]],["A tall slender larch lifts eleven airy whorls above a clear bole, with short, pendulous needle sprays.","Eine hohe schlanke Lärche trägt elf luftige Quirle über dem freien Stamm und kurze hängende Nadeltriebe."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,620,560 0,720,0,390,380
all bole trunk-1 W y/2 0 0,670,0,400,380 10,8650,0,300,290
all shaft trunk-2 K y/2 0 10,8550,0,310,290 0,15460,0,230,220
all shaft-high trunk-3 W y/2 0 0,15370,0,240,220 0,21280,0,160,150
all stem-top trunk-4 K y/2 1 0,21140,0,170,160 0,26060,0,90,80
all leader leader W y/2 2 0,25930,0,210,230 0,28100,0,410,380 30,30000,0,10,10
50/100 furrow trunk-1 K y/1.5 0 190,700,160,180,170 140,8600,140,120,120
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    tiers=[(1,6.1,4.46,4.76,3.81,3.96),(2,8.55,4.29,4.41,3.75,3.80),(3,10.98,4.02,4.26,3.50,3.65),(4,13.37,3.81,3.96,3.30,3.39),(5,15.73,3.48,3.58,2.95,3.03),(6,18.05,3.09,3.26,2.61,2.75),(7,20.32,2.71,2.79,2.28,2.37),(8,22.54,2.23,2.41,1.91,2.03),(9,24.69,1.75,1.88,1.49,1.59),(10,26.72,1.23,1.33,1.02,1.10),(11,28.50,.70,.74,.58,.64)]
    keep={"50":range(1,12),"100":range(1,12),"200":(1,2,4,5,7,9,10,11),"500":(1,3,5,8,10)}
    for i,y,w,e,so,n in tiers:
        if i not in keep[s]:continue
        if s=="500":
            k.loft(f"eave-{i}",f"whorl-{i:02}","black" if i in (1,5,10) else "white","y",[((e-w)*.5,y-.53,(n-so)*.5,(e+w)*.5,(so+n)*.5),(.04,y+.32,0,w*.76,n*.76),(.01,y+(2.2 if i==10 else 4.1),0,.1,.11)],e=1.77,z=y,material=M[2])
            continue
        for tag,extent,sign in (("w",w,-1),("e",e,1)):
            bone=f"spray-{tag}-{i:02}";x=sign*extent*.51;z=(n-so)*.5;rz=(so+n)*.5
            k.loft("skirt-"+bone,bone,"black","y",[(x*.99,y-.49,z,extent*.49,rz),(x*.88,y+.14,z,extent*.46,rz*.82),(x*.51,y+.83,z,extent*.19,rz*.28)],e=1.68,z=(z+rz,x+extent*.49,y+.85),material=M[3])
            k.loft("sun-"+bone,bone,"white","y",[(x*.99,y-.28,z-.04,extent*.43,rz*.87),(x*.88,y+.21,z-.04,extent*.43,rz*.79),(x*.37,y+1.15,z-.03,extent*.15,rz*.24)],e=1.56,z=(z+rz+.02,x+extent*.49+.02,y+1.16),material=M[2])
            if s=="50":
                for j,u in enumerate((-.38,.34)):
                    k.loft(f"tassel-{bone}-{j}",bone,"tone-light","y",[(x*1.35,y-.63,z+u*rz,.035,.045),(x*1.25,y-.23,z+u*rz,extent*.20,rz*.21),(x*.91,y+.37,z+u*rz,extent*.13,rz*.16)],e=1.4,z=(z+rz+.04,x+extent*.49+.04,y+1.19),material=M[3])
def draw(a,s):
    figure(Kit("european-larch",a,None),s)
def model(m,s):
    figure(Kit("european-larch",None,m),s)
