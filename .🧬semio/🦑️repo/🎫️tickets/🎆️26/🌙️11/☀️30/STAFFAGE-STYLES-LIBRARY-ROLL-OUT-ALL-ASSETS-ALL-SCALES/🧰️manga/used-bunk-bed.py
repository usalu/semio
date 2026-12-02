"""🖋️ Two mattress decks, plank guards and a rung ladder fold into a strapped depot bundle."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["beech-lacquered","beech-raw","spruce-raw","pu-foam","mattress-cover","felt-blanket","pes-webbing","pp-webbing","steel-zinc"]
NOTES=text(*["Two mattress decks, plank guards and a rung ladder fold into a strapped depot bundle.","Zwei Liegeflächen, Schutzbretter und eine Sprossenleiter werden zum verzurrten Lagerbündel."])
DECISIONS=bilingual_decisions([["Individual roll slats, ladder treads and buckle faces.","Einzelne Rostlatten, Leitertritte und Schnallen."],["Separate mattress layers, boards and straps.","Getrennte Matratzenlagen, Bretter und Gurte."],["Paired side rails and a five-rung ladder.","Doppelte Seitenzargen und eine Leiter mit fünf Sprossen."],["Six structural frame pieces read in the stack.","Sechs Rahmenteile bleiben im Stapel lesbar."]],["Two mattress decks, plank guards and a rung ladder fold into a strapped depot bundle.","Zwei Liegeflächen, Schutzbretter und eine Sprossenleiter werden zum verzurrten Lagerbündel."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all mat-pad blanket W y/13 5 487,0,0,575,600 487,008,0,575,600
all mat-fold blanket-fold W y/13 5 1637,0,0,575,600 1637,008,0,575,600
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for tier,y in (("low",.223),("up",1.143)):
        k.loft("mattress-"+tier,"mattress-"+tier,"white","x",[(.062,y+.049,0,.048,.436),(.11,y+.050,0,.050,.45),(.78,y+.045,0,.045,.45),(1.8,y+.050,0,.050,.45),(2.062,y+.048,0,.048,.439)],e=9,z=(.451,2.063,y+.102),material=M[4])
        count={"50":12,"100":9,"200":6,"500":4}[s]
        for j in range(count):
            x=.10+1.92*j/(count-1)
            k.loft(f"slat-{tier}-{j}","slats-"+tier,"white","z",[(x,y-.012,-.449,.026,.008),(x,y-.012,.449,.026,.008)],e=8,z=(.45,x+.027,y-.003),material=M[0])
        for side,sg in (("l",1),("r",-1)):
            b=f"rail-{side}-{tier}"
            k.loft(b,b,"white","y",[(1.062,y-.103,sg*.484,1.005,.014),(1.062,y+.014,sg*.484,1.005,.014)],e=15,z=(sg*.484+.015,2.068,y+.015),material=M[0])
    for end,x in (("head",.0285),("foot",2.0955)):
        for side,sg in (("l",1),("r",-1)):
            k.loft("post-"+end+side,end+"-frame","white","y",[(x,0,sg*.4855,.0285,.0285),(x,1.60,sg*.4855,.0285,.0285)],e=10,z=(sg*.4855+.03,x+.03,1.601),material=M[0])
        for i,y in enumerate((.184,1.108,1.43)):
            k.loft(f"end-{end}-{i}",end+"-frame","white","z",[(x,y,-.485,.020,.059),(x,y,.485,.020,.059)],e=11,z=(.487,x+.021,y+.060),material=M[0])
    for side,sg,x,w in (("l",1,1.062,1.005),("r",-1,.862,.805)):
        for j,y in enumerate((1.245,1.407)):
            k.loft(f"guard-{side}-{j}","guard-"+side,"white","y",[(x,y-.032,sg*.488,w,.012),(x,y+.032,sg*.488,w,.012)],e=15,z=(sg*.488+.014,x+w+.001,y+.034),material=M[2 if side=="r" and j==1 else 0])
    for j,x in enumerate((1.648,2.048)):
        k.loft(f"ladder-rail-{j}","ladder","white","y",[(x,0,-.5265,.019,.019),(x,1.47,-.5265,.019,.019)],e=9,z=(-.505,x+.020,1.471),material=M[0])
    for j,y in enumerate((.245,.480,.715,.950,1.185,1.420)):
        k.loft(f"rung-{j}","ladder","white","x",[(1.648,y,-.5265,.017,.021),(2.048,y,-.5265,.017,.021)],e=4,z=(-.503,2.05,y+.018),material=M[0])
    for tag,x in (("a",.532),("b",1.552)):
        b="strap-"+tag
        for side,z in (("l",-.51),("r",.51)):
            k.loft("strap-"+tag+side,b,"black","y",[(x,.248,z,.017,.002),(x,.805,z,.017,.002)],e=9,z=(z+.003,x+.018,.806),material=M[6])
        k.loft("strap-crown-"+tag,b,"black","z",[(x,.806,-.51,.017,.003),(x,.806,.51,.017,.003)],e=9,z=(.512,x+.018,.810),material=M[6])
        if s=="50":
            k.loft("buckle-"+tag,b,"white","z",[(x,.712,.510,.022,.021),(x,.712,.515,.022,.021)],e=5,z=(.516,x+.023,.736),material=M[8])
def draw(a,s):
    figure(Kit("used-bunk-bed",a,None),s)
def model(m,s):
    figure(Kit("used-bunk-bed",None,m),s)
