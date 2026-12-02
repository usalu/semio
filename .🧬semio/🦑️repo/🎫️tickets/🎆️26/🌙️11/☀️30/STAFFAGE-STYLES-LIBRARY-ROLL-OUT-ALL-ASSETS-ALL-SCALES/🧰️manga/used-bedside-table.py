"""🖋️ A shallow teak drawer sits over an open shelf on tapered legs and a folded moving blanket."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["teak-veneer-chipboard","teak-top-faded","beech-stained","pine-drawer","hardboard","teak-solid","moving-blanket"]
NOTES=text(*["A shallow teak drawer sits over an open shelf on tapered legs and a folded moving blanket.","Eine flache Teakschublade sitzt über einem offenen Fach auf verjüngten Beinen und einer gefalteten Möbeldecke."])
DECISIONS=bilingual_decisions([["Scorch, glass-ring arc and slim wood pull.","Brandfleck, Glasrand und schmaler Holzgriff."],["Drawer, shelf lip and edge wear.","Schublade, Fachkante und Kantenschaden."],["Faded top above the dark open shelf.","Verblichene Platte über dem offenen Fach."],["Blanket and four legs retain their silhouettes.","Decke und vier Beine bleiben als Konturen lesbar."]],["A shallow teak drawer sits over an open shelf on tapered legs and a folded moving blanket.","Eine flache Teakschublade sitzt über einem offenen Fach auf verjüngten Beinen und einer gefalteten Möbeldecke."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket W y/11 6 0,0,0,333,375 0,015,0,333,375 001,018,001,327,369
all top carcass W y/13 1 0,548,0,175,215 0,568,0,175,215
all shelf carcass W y/12 0 0,195,0,163,203 0,209,0,163,203
all back carcass K x/14 4 -160,378,0,169,193 -154,378,0,169,193
all drawer-front drawer W x/12 0 149,480,0,057,191 165,480,0,057,191
all pull drawer K x/7 5 165,483,0,009,060 178,483,0,009,058
all drawer-bottom drawer W y/12 3 0,423,0,148,185 0,430,0,148,185
50 burn carcass K y/2 1 -094,568,120,012,004 -093,568.4,120,012,004
50/100 scuff carcass K x/2 0 118,561,213,002,002 164,564,214,001,001
50/100/200 fold blanket K y/11 6 0,008,0,333,375 0,010,0,333,375
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for tag,z in (("l",-.201),("r",.201)):
        k.loft("side-"+tag,"carcass","white","y",[(0,.195,z,.164,.009),(0,.550,z,.164,.009)],e=13,z=(z+.010,.166,.551),material=M[0])
        for iz,x in enumerate((-.130,.130)):
            k.loft(f"leg-{tag}-{iz}","carcass","white","y",[(x*1.10,.018,z*.94,.013,.013),(x,.119,z*.90,.019,.019),(x,.201,z*.90,.023,.023)],e=2.3,z=(z*.92+.024,x+.025,.203),material=M[2])
    if s=="50":
        dots=[(-.053,.023),(-.040,.038),(-.018,.041),(.002,.033),(.012,.017)]
        for j,((x,z),(u,v)) in enumerate(zip(dots,dots[1:])):
            k.cone(f"ring-{j}","carcass","black",(x,.568,z),(u,.568,v),.0014,.0014,z=(.376,.334,.569),material=M[1])
def draw(a,s):
    figure(Kit("used-bedside-table",a,None),s)
def model(m,s):
    figure(Kit("used-bedside-table",None,m),s)
