"""🖋️ Five ascending stems support a dense evergreen shrub with broad pointed leaves and pale slashes of reflected light."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Five ascending stems support a dense evergreen shrub with broad pointed leaves and pale slashes of reflected light.","Fünf aufsteigende Triebe tragen einen dichten immergrünen Strauch mit breiten spitzen Blättern und hellen Lichtstreifen."])
DECISIONS=bilingual_decisions([["Glossy individual blades overlap the crown outline.","Glänzende Blattspreiten überlappen den Kronenumriss."],["Grouped pointed leaves retain a single white gleam.","Gruppierte spitze Blätter behalten einen hellen Reflex."],["Five masses overlap above short woody stems.","Fünf Blattmassen überlappen kurze verholzte Triebe."],["A low, dense asymmetric hedge form.","Eine niedrige dichte asymmetrische Heckenform."]],["Five ascending stems support a dense evergreen shrub with broad pointed leaves and pale slashes of reflected light.","Fünf aufsteigende Triebe tragen einen dichten immergrünen Strauch mit breiten spitzen Blättern und hellen Lichtstreifen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    pads=[(1,.70,1.56,.31,1.11,.87,1.09),(2,-.68,1.55,.47,1.14,1.01,1.13),(3,.13,1.67,-.72,.95,.97,1.12),(4,.01,2.14,.11,1.11,1.03,.88),(5,-.62,1.46,-.50,.97,.94,1.01)]
    for i,x,y,z,rx,rz,h in pads:
        bone=f"crown-{i}";stem=f"stem-{i}"
        ox,oy,oz=k.frames[stem]["o"]
        k.loft(stem,stem,"black","y",[(ox,0,oz,.064,.057),(.45*x,y*.45,.45*z,.046,.041),(x,y,z,.021,.022)],e=1.97,z=0,material="laurel-bark")
        k.loft("deep"+str(i),bone,"black","y",[(x,y-.62,z,.33*rx,.40*rz),(x,y,z,rx,rz),(x-.03,y+h*.23,z,rx*.72,rz*.70),(x-.07,y+(h if s=="500" and i not in (2,4) else h*.37),z-.03,rx*.17,rz*.19)],e=2.15,z=(z+rz,x+rx,y+h),material="laurel-leaf")
        if s=="500" and i not in (2,4): continue
        k.loft("gloss"+str(i),bone,"white","y",[(x-.13,y-.30,z-.09,.52*rx,.49*rz),(x-.11,y+.08,z-.06,.82*rx,.84*rz),(x-.12,y+h*.55,z-.09,.70*rx,.67*rz),(x-.07,y+h-.006,z-.03,.15*rx,.17*rz)],e=1.76,z=(z+rz+.02,x+rx+.02,y+h+.01),material="laurel-leaf")
        marks={"50":[(-.56,.32),(-.28,.65),(.20,.72),(.56,.42),(.66,-.09),(.32,-.61),(-.36,-.62),(-.62,-.25)],"100":[(-.56,.32),(.19,.71),(.59,.31),(.26,-.64)],"200":[(-.52,.40),(.50,.40)],"500":[]}
        for j,(u,v) in enumerate(marks[s]):
            xx=x+rx*u;zz=z+rz*v;yy=y+.26*h+(j%3)*.10
            k.loft(f"blade-{i}-{j}",bone,"tone-light" if j%3==0 else "white","y",[(xx-.13,yy-.12,zz,.025,.02),(xx+.02,yy+.065,zz+.05,.19,.09),(xx+.18,yy+.31,zz+.08,.008,.006)],e=1.45,z=(z+rz+.04,x+rx+.04,y+h+.02),material="laurel-leaf")
            if s=="50":
                k.loft(f"vein-{i}-{j}",bone,"black","y",[(xx-.08,yy-.057,zz+.055,.014,.006),(xx+.11,yy+.23,zz+.115,.002,.001)],e=1.4,z=(z+rz+.05,x+rx+.05,y+h+.03),material="laurel-leaf",role="texture")
def draw(a,s):
    figure(Kit("cherry-laurel",a,None),s)
def model(m,s):
    figure(Kit("cherry-laurel",None,m),s)
