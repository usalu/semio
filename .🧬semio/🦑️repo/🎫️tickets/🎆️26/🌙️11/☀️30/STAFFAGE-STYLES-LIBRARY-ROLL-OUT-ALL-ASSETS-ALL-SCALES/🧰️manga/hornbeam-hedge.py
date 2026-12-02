"""🖋️ A tightly clipped hornbeam hedge keeps six visible trunks under its flat-topped block of crinkled leaves."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["hornbeam-bark","hornbeam-leaf","hornbeam-wood","bark-mulch"]
NOTES=text(*["A tightly clipped hornbeam hedge keeps six visible trunks under its flat-topped block of crinkled leaves.","Eine dicht geschnittene Hainbuchenhecke zeigt sechs Stämme unter dem flach geschorenen Block aus gefältelten Blättern."])
DECISIONS=bilingual_decisions([["Six trimmed bays and pointed leaf facets.","Sechs Schnittfelder und spitze Blattfacetten."],["Individual bays retain their clipped shoulders.","Die einzelnen Felder behalten geschnittene Schultern."],["Dark underside below the flat crown.","Dunkle Unterkante unter dem flachen Dach."],["Six trunks punctuate the hedge sign.","Sechs Stämme gliedern die Heckenform."]],["A tightly clipped hornbeam hedge keeps six visible trunks under its flat-topped block of crinkled leaves.","Eine dicht geschnittene Hainbuchenhecke zeigt sechs Stämme unter dem flach geschorenen Block aus gefältelten Blättern."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all ground root-plate K y/8 3 0,0,0,1490,200 0,41,0,1490,200
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    bays=[(-1.25,-1.596,-.967,1.842),(-.75,-1.05,-.434,1.864),(-.25,-.53,.036,1.849),(.25,-.044,.536,1.854),(.75,.431,1.05,1.865),(1.25,.961,1.596,1.846)]
    for i,(x,left,right,h) in enumerate(bays,1):
        bone=f"block-{i}";cx=(left+right)*.5;w=(right-left)*.5
        k.loft("stem-"+str(i),f"stem-{i}","black","y",[(x,0,0,.042,.037),(x+.014,.32,0,.030,.029),(x-.025,.57,.018,.023,.021)],e=1.87,z=0,material=M[0])
        k.loft("skirt-"+str(i),bone,"black","y",[(cx,.32,.01,w*.63,.21),(cx,.48,0,w,.345),(cx,.71,0,w*.97,.33)],e=5.1,z=(.35,right,.72),material=M[1])
        roof={"50":[(.54,.89,.29),(.71,1,.344),(1.42,.97,.333),(h-.12,.90,.30),(h,.84,.276)],"100":[(.54,.89,.29),(.74,1,.344),(1.46,.97,.333),(h,.85,.278)],"200":[(.55,.90,.29),(.81,1,.34),(1.53,.96,.32),(h,.85,.279)],"500":[(.55,.91,.29),(.84,1,.337),(h,.86,.28)]}
        k.loft("crown-"+str(i),bone,"white" if i!=6 or s=="50" else "tone-light","y",[(cx,y,-.002,w*frac,rz) for y,frac,rz in roof[s]],e=5.5,z=(.36,right+.02,h),material=M[1])
        for j,(u,y) in enumerate(((-.66,.68),(.11,.82),(.61,1.0),(-.41,1.19),(.17,1.4),(.67,1.61),(-.60,1.66)) if s=="50" else ((-.59,.68),(.40,1.05),(-.33,1.48)) if s=="100" else ((.37,.78),) if s=="200" and i%2 else ()):
            xx=cx+u*w
            k.loft(f"fold-{i}-{j}",bone,"black" if j%3==0 else "tone-light","y",[(xx-.025,y,.335,.011,.006),(xx,y+.044,.34,.044,.013),(xx+.035,y+.106,.327,.005,.004)],e=1.4,z=(.39,right+.03,h+.01),role="texture",material=M[1])
def draw(a,s):
    figure(Kit("hornbeam-hedge",a,None),s)
def model(m,s):
    figure(Kit("hornbeam-hedge",None,m),s)
