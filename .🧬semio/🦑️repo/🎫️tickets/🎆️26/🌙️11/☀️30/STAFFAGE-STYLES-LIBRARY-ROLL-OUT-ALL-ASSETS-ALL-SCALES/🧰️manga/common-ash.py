"""🖋️ Three ascending leaders form an open high crown above a long pale trunk."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Three ascending leaders form an open high crown above a long pale trunk.","Drei aufsteigende Leittriebe bilden eine hohe offene Krone über langem hellem Stamm."])
DECISIONS=bilingual_decisions([["Forked limbs, scalloped foliage and dark inner branchwork.","Gabeläste, gekerbtes Laub und dunkles inneres Astwerk."],["A pale trunk splits into three crowns.","Der helle Stamm teilt sich in drei Kronen."],["Open spaces separate the main canopy tiers.","Lücken trennen die wichtigsten Kronenetagen."],["Three broad lobes retain the tall forked habit.","Drei breite Lappen erhalten den hohen Gabelwuchs."]],["Three ascending leaders form an open high crown above a long pale trunk.","Drei aufsteigende Leittriebe bilden eine hohe offene Krone über langem hellem Stamm."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    for bone,y,t,r,d in (("root-plate",0,.45,.71,.40),("trunk",.40,5.55,.40,.32),("s1",5.45,9.60,.32,.25)):
        k.loft(bone,bone,"black" if s=="500" else "white","y",[(0,y,0,r,r*.91),(.03,t,.05,d,d*.97)],e=2.2,z=0,material="ash-bark")
        if s!="500":
            k.loft("slash-"+bone,bone,"black","y",[(r*.44,y,r*.44,r*.50,r*.47),(.03+d*.48,t,.05+d*.48,d*.46,d*.48)],e=1.5,z=.5,material="ash-bark",role="texture")
    for tag,tip in (("lead-a",(3.43,23.98,1.58)),("lead-b",(-3.78,22.69,2.25)),("lead-c",(-.43,21.64,-4.64))):
        k.cone(tag,tag,"black",k.frames[tag]["o"],k.frames[tag+"-b"]["o"],.233,.13,z=0,material="ash-bark-young",role="body")
        k.cone(tag+"-top",tag+"-b","black",k.frames[tag+"-b"]["o"],tip,.14,.037,z=0,material="ash-wood",role="body")
    if s=="500":
        pads=[("lead-b-1",-3.61,14.61,1.38,4.69,5.64,8.52),("lead-c-2",.33,15.23,-3.19,5.14,4.20,7.77),("lead-a-2",2.14,17.90,.39,5.31,5.60,7.70)]
    else:
        pads=[("t1-1-b",2.46,10.52,3.98,3.20,3.05,3.41),("t1-2-b",-4.79,11.02,-.64,3.52,2.91,3.25),("t1-3-b",2.94,11.1,-3.53,3.24,2.97,3.30),("t2-1-b",-2.43,13.47,3.49,3.19,3.11,3.14),("t2-2-b",-2.14,13.66,-3.67,3.23,3.73,3.22),("t2-3-b",4.17,13.77,.24,3.28,3.16,3.31),("lead-a-1",3.10,16.3,1.36,3.50,3.73,3.55),("lead-b-1",-4.12,16.7,1.92,3.65,3.46,3.62),("lead-c-1",-.34,16.33,-3.34,3.61,3.50,3.55),("lead-a-2",3.86,19.86,2.31,3.28,3.11,3.62),("lead-b-2",-4.12,19.40,2.45,3.27,3.17,3.34),("lead-c-2",-.27,18.75,-4.01,2.91,3.08,3.22),("lead-a-3",3.00,22.76,1.90,2.82,2.71,2.84),("lead-b-3",-3.37,21.53,2.37,2.78,2.62,2.74),("lead-c-3",-.31,20.80,-3.92,2.65,2.57,2.77)]
    for i,(bone,x,y,z,rx,rz,h) in enumerate(pads):
        if bone.startswith("t"):
            a=bone[:-2];k.cone("branch-"+a,a,"black",k.frames[a]["o"],k.frames[bone]["o"],.18,.11,z=0,material="ash-wood",role="body");k.cone("twig-"+a,bone,"black",k.frames[bone]["o"],(x,y+.2,z),.11,.035,z=0,material="ash-wood",role="body")
        k.loft("cluster-"+bone,bone,"black" if s!="500" or i==0 else "white","y",[(x,y-h*.61,z,.37*rx,.36*rz),(x,y,z,rx,rz),(x-.12,y+(.48 if s=="500" else .18)*h,z-.11,.82*rx,.81*rz),(x-.13,y+(h if s=="500" else .32*h),z-.13,.15*rx,.18*rz)],e=1.88,z=(z+rz,x+rx,y+h),material="ash-leaf-shade")
        if s=="500":continue
        k.loft("sun-"+bone,bone,"white","y",[(x-.24,y-.28*h,z-.12,.53*rx,.57*rz),(x-.19,y+.14*h,z-.12,.86*rx,.87*rz),(x-.16,y+.58*h,z-.14,.75*rx,.69*rz),(x-.13,y+h,z-.13,.13*rx,.16*rz)],e=1.85,z=(z+rz+.02,x+rx+.02,y+h+.02),material="ash-leaf-sun")
        for j,(u,v) in enumerate(((-.48,.29),(.34,.44),(.38,-.38),(-.32,-.44)) if s=="50" else ((-.44,.30),(.36,.40)) if s=="100" else ((.37,.39),)):
            k.loft(f"pinna-{bone}-{j}",bone,"tone-light" if j==1 else "white","y",[(x+rx*u,y+.18*h,z+rz*v,.30*rx,.30*rz),(x+rx*u,y+.40*h,z+rz*v,.42*rx,.41*rz),(x+rx*u-.12,y+.71*h,z+rz*v,.12*rx,.13*rz)],e=1.73,z=(z+rz+.04,x+rx+.04,y+h+.04),material="ash-leaf-sun")
def draw(a,s):
    figure(Kit("common-ash",a,None),s)
def model(m,s):
    figure(Kit("common-ash",None,m),s)
