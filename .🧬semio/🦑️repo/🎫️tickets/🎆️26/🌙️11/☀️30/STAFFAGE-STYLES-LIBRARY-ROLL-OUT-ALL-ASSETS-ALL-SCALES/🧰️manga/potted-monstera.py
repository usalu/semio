"""🖋️ Split heart leaves climb a coir pole above a glazed taper pot."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["monstera-leaf","monstera-stem","coir","glazed-stoneware","potting-compost"]
NOTES=text(*["Split heart leaves climb a coir pole above a glazed taper pot.","Geschlitzte Herzblätter klettern über einem glasierten konischen Topf am Kokosstab."])
DECISIONS=bilingual_decisions([["Open leaf sinuses and raised central vein.","Offene Blattbuchten und erhabene Mittelrippe."],["Three pairs of lobes on each blade.","Drei Lappenpaare an jeder Spreite."],["Eight blades with two broad splits.","Acht Spreiten mit zwei breiten Schlitzen."],["Six large blades climb the pole.","Sechs große Spreiten klettern am Stab."]],["Split heart leaves climb a coir pole above a glazed taper pot.","Geschlitzte Herzblätter klettern über einem glasierten konischen Topf am Kokosstab."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all dish pot K y/2 3 0,0,0,172,172 0,25,0,195,195 0,43,0,194,194
all glazed pot W y/2 3 0,36,0,143,143 0,270,0,181,181 0,304,0,189,189
all lip pot K y/2 3 0,286,0,195,195 0,311,0,194,194
all compost pot D y/2 4 0,311,0,183,183 0,317,0,182,182
all stake moss-pole L y/2 2 -25,309,0,26,26 -25,1411,0,24,24
50/100 root-a aerial-root-1 K y/2 1 -80,303,50,8,8 -90,450,60,8,8 20,602,0,12,12
50 root-b aerial-root-2 K y/2 1 110,470,-25,6,6 90,760,-65,9,9 20,940,0,11,11
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    leaves=[(1,-.25,.74,-.29,-.53,.34,-.53,.17),(2,.33,.89,.28,.59,.48,.56,.18),(3,-.29,1.01,-.21,-.58,.62,-.45,.19),(4,.23,1.12,.27,.50,.77,.55,.18),(5,-.17,1.23,-.23,-.35,.93,-.55,.16),(6,.22,1.33,.14,.53,1.08,.32,.15),(7,-.17,1.42,-.09,-.46,1.24,-.26,.14),(8,.10,1.48,.13,.28,1.36,.37,.11),(9,-.06,1.58,.07,-.22,1.45,.20,.095)]
    keep={"50":(1,2,3,4,5,6,7,8,9),"100":(1,2,3,4,5,6,7,8,9),"200":(1,2,3,4,5,6,8,9),"500":(1,2,3,5,8,9)}[s]
    pairs={"50":[(.12,.22,.85),(.24,.39,1.0),(.38,.57,.97),(.53,.73,.75),(.68,.85,.53)],"100":[(.13,.31,.96),(.33,.56,1.0),(.55,.79,.78)],"200":[(.15,.43,1.05),(.48,.78,.85)],"500":[(.16,.51,1.1),(.48,.83,.88)]}[s]
    for i,x,y,z,tx,ty,tz,w in leaves:
        if i not in keep:continue
        b=f"blade-{i:02}";pet=f"petiole-{i:02}";base=tuple(k.frames[pet]["o"])
        k.cone(f"petiole-{i}",pet,"black",base,(x,y,z),.014,.009,z=(max(z,0),max(x,0),y),material=M[1])
        dx,dy,dz=tx-x,ty-y,tz-z;l=(dx*dx+dz*dz)**.5;ux,uz=-dz/l,dx/l
        k.loft(f"spine-{i}",b,"white","y",[(tx,ty,tz,.004,.004),(x+.54*dx,y+.54*dy,z+.54*dz,.030,.028),(x+.2*dx,y+.20*dy,z+.20*dz,.044,.040),(x,y+.025,z,.014,.014)],e=1.6,z=(max(z,tz)+w,max(x,tx)+w,y+.025),material=M[0])
        for j,(a,t,f) in enumerate(pairs):
            for side in (-1,1):
                ww=w*f*side;ox=x+t*dx+ux*ww;oz=z+t*dz+uz*ww;oy=y+t*dy+.02
                line=[(ox,oy,oz,.006,.007),(ox*.70+(x+a*dx)*.30,oy+.022,oz*.70+(z+a*dz)*.30,.043,.039),(x+a*dx,y+a*dy,z+a*dz,.038,.036)]
                if i==9 and j==4 and side<0:
                    line=[line[0],(*line[-1][:3],.019,.016)]
                axis="x" if abs(ox-line[-1][0])>abs(oz-line[-1][2]) else "z";idx=0 if axis=="x" else 2
                k.loft(f"lobe-{i}-{j}-{(side+1)//2}",b,"black" if side<0 and j%2==0 else "white",axis,sorted(line,key=lambda v:v[idx]),e=1.55,z=(max(v[2] for v in line)+.04,max(v[0] for v in line)+.04,y+.02),material=M[0])
def draw(a,s):
    figure(Kit("potted-monstera",a,None),s)
def model(m,s):
    figure(Kit("potted-monstera",None,m),s)
