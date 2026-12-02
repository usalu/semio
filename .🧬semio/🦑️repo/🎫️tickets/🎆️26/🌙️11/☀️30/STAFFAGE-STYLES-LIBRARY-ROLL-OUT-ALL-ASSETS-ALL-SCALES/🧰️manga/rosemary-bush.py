"""🖋️ Upright woody rosemary sprigs carry paired narrow leaves and tiny pale blossoms."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["rosemary-leaf","rosemary-flower","rosemary-bark","rosemary-wood"]
NOTES=text(*["Upright woody rosemary sprigs carry paired narrow leaves and tiny pale blossoms.","Aufrechte holzige Rosmarintriebe tragen gepaarte schmale Blätter und kleine helle Blüten."])
DECISIONS=bilingual_decisions([["Opposed needle leaves line eight woody stems.","Gegenständige Nadelblätter säumen acht holzige Stängel."],["Six levels of paired blades and pale blossoms.","Sechs Ebenen gepaarter Blattspreiten mit hellen Blüten."],["Four whorls on each main shoot.","Vier Quirle an jedem Haupttrieb."],["Five strong shoots and graphic leaves.","Fünf kräftige Triebe und deutliche Blätter."]],["Upright woody rosemary sprigs carry paired narrow leaves and tiny pale blossoms.","Aufrechte holzige Rosmarintriebe tragen gepaarte schmale Blätter und kleine helle Blüten."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all stool root-crown K y/1.7 2 0,0,0,85,81 0,145,0,61,61 16,330,0,23,21
all top shoot-c W y/1.6 0 22,390,0,46,48 36,840,25,62,60 41,1100,33,49,43 51,1223,38,3,3
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    shoots=[(1,.31,1.07,.15),(2,.13,1.12,.33),(3,-.17,1.01,.31),(4,-.33,1.08,.12),(5,-.31,1.02,-.16),(6,-.13,1.11,-.33),(7,.15,1.07,-.32),(8,.32,1.02,-.13)]
    levels={"50":[.25,.35,.46,.56,.67,.77,.87,.96],"100":[.28,.42,.55,.69,.83,.94],"200":[.32,.52,.71,.92],"500":[.38,.66,.90]}[s]
    for i,x,y,z in shoots:
        if s=="500" and i not in (2,4,5,6,8):continue
        b=f"shoot-{i}";bx,by,bz=k.frames[b]["o"]
        k.cone(f"wood-{i}",f"stem-{i}","black",(.07*x,.015,.07*z),(bx,by,bz),.026,.018,z=(bz,bx,by),material=M[2])
        k.cone(f"twig-{i}",b,"black",(bx,by,bz),(x,y,z),.019,.005,z=(max(bz,z),max(bx,x),y),material=M[3])
        for j,t in enumerate(levels):
            cx=bx+(x-bx)*t;cy=by+(y-by)*t;cz=bz+(z-bz)*t
            for sign in (-1,1):
                spread=.122 if s in ("50","100") else .135
                ex=cx+sign*spread*(1.55 if s=="200" else 1)*(.88 if j%2==0 else .44);ez=cz+sign*spread*(1.5 if s=="500" else 1)*(.40 if j%2==0 else -.87);ey=cy+.086
                w=.014 if s=="50" else .019 if s=="100" else .027 if s=="200" else .034
                k.loft(f"needle-{i}-{j}-{(sign+1)//2}",b,"white" if sign>0 else "black","y",[(cx,cy,cz,.005,.005),((cx+ex)*.5,cy+.042,(cz+ez)*.5,w,w*.8),(ex,ey,ez,.002,.003)],e=1.45,z=(max(cz,ez)+w,max(cx,ex)+w,ey),material=M[0])
            if s in ("50","100") and j%2==0:
                k.loft(f"bloom-{i}-{j}",b,"white","y",[(cx,cy+.006,cz,.011,.010),(cx+.019,cy+.028,cz+.01,.026,.023),(cx+.024,cy+.046,cz+.013,.021,.019)],e=1.64,z=(max(z,cz)+.13,max(x,cx)+.13,y+.1),material=M[1])
def draw(a,s):
    figure(Kit("rosemary-bush",a,None),s)
def model(m,s):
    figure(Kit("rosemary-bush",None,m),s)
