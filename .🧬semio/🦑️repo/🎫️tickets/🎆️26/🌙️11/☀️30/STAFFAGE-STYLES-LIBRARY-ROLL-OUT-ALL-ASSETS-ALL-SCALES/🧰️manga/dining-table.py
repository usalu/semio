"""🖋️ Two chamfered oak top halves slide apart above a stowed middle leaf and a four-legged apron."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["oak-timber","steel-slides"]
NOTES=text(*["Two chamfered oak top halves slide apart above a stowed middle leaf and a four-legged apron.","Zwei gefaste Eichenplatten gleiten über einer verstauten Mittelplatte und einer vierbeinigen Zarge auseinander."])
DECISIONS=bilingual_decisions([["Oak grain, slide grooves and edge chamfers.","Eichenmaserung, Schienennuten und Kantenfasen."],["Long grain strokes and revealed leaf edge.","Lange Maserstriche und sichtbare Einlegekante."],["Clear top seam with twin black rails.","Klare Plattenfuge mit zwei schwarzen Schienen."],["Four tapered legs and a split top.","Vier konische Beine und eine geteilte Platte."]],["Two chamfered oak top halves slide apart above a stowed middle leaf and a four-legged apron.","Zwei gefaste Eichenplatten gleiten über einer verstauten Mittelplatte und einer vierbeinigen Zarge auseinander."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all half-left top-left W y/24 0 400,720,0,394,444 400,726,0,400,450 400,747,0,400,450 400,750,0,397,447
all half-right top-right W y/24 0 1200,720,0,394,444 1200,726,0,400,450 1200,747,0,400,450 1200,750,0,397,447
all extra leaf W y/22 0 800,677,0,296,442 800,682,0,300,448 800,703,0,300,448
all end-left frame W x/18 0 095,673,0,040,369 122,673,0,040,369
all end-right frame W x/18 0 1478,673,0,040,369 1505,673,0,040,369
all apron-near frame W z/18 0 800,674,350,687,041 800,674,377,687,041
all apron-far frame K z/18 0 800,674,-377,687,041 800,674,-350,687,041
all rail-near frame K y/12 1 800,695,188,492,014 800,713,188,492,014
all rail-far frame K y/12 1 800,695,-188,492,014 800,713,-188,492,014
50/100/200 seam top-left K x/12 0 797,744,0,006,445 800,744,0,006,445
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for tag,x,z,sx,sz in [("fl",.111,.360,1,1),("fr",.111,-.360,1,-1),("bl",1.489,.360,-1,1),("br",1.489,-.360,-1,-1)]:
        k.loft("leg-"+tag,"frame","white","y",[(x+.010*sx,0,z-.009*sz,.021,.022),(x,.57,z,.037,.036),(x,.696,z,.039,.037)],e=9,z=(z+.04,x+.04,.696),material=M[0])
    if s in ("50","100"):
        for j,(b,x,tx,z,dz) in enumerate([("top-left",.07,.62,.18,.014),("top-left",.19,.73,-.22,.012),("top-right",.89,1.46,.21,-.019),("top-right",.99,1.53,-.11,.032),("top-right",.89,1.38,-.29,.018)][::1 if s=="50" else 2]):
            k.loft(f"grain-{j}",b,"black","x",[(x,.749,z,.001,.001),((x+tx)*.5,.750,z+dz,.001,.006),(tx,.749,z+.01,.001,.001)],e=1.48,z=(.451,1.601,.752),material=M[0])
    if s=="50":
        for tag,z in (("l",.188),("r",-.188)):
            k.cone("slide-"+tag,"frame","white",(.33,.705,z+.012),(1.28,.705,z+.012),.003,.003,z=(z+.02,1.29,.715),material=M[1])
def draw(a,s):
    figure(Kit("dining-table",a,None),s)
def model(m,s):
    figure(Kit("dining-table",None,m),s)
