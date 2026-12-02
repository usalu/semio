"""🖋️ Five pale adjustable boards span between slim uprights, with black inner shelf edges against a recessed back."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["melamine-chipboard","hardboard-back","zinc-plated-steel"]
NOTES=text(*["Five pale adjustable boards span between slim uprights, with black inner shelf edges against a recessed back.","Fünf helle verstellbare Böden liegen zwischen schlanken Wangen vor einer zurückgesetzten Rückwand."])
DECISIONS=bilingual_decisions([["Shelf pins and the front lip of each board.","Bodenträger und Vorderkante jedes Bretts."],["Shelf pin pairs and five shadow lines.","Bodenträgerpaare und fünf Schattenlinien."],["Five open bays with dark board edges.","Fünf offene Fächer mit dunklen Brettkanten."],["Thin uprights frame the five shelves.","Schmale Wangen rahmen die fünf Böden."]],["Five pale adjustable boards span between slim uprights, with black inner shelf edges against a recessed back.","Fünf helle verstellbare Böden liegen zwischen schlanken Wangen vor einer zurückgesetzten Rückwand."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all cheek-left frame W y/20 0 009,0,0,009,150 009,1800,0,009,150
all cheek-right frame W y/20 0 791,0,0,009,150 791,1800,0,009,150
all cap frame W y/20 0 400,1782,0,382,150 400,1800,0,382,150
all plinth frame K y/18 0 400,0,-015,382,125 400,043,-015,382,125
all base frame W y/18 0 400,043,0,382,150 400,061,0,382,150
all back frame W z/20 1 400,921,-150,382,858 400,921,-146,382,858
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    boards=[(1,.352),(2,.640),(3,.928),(4,1.216),(5,1.504)]
    for i,y in boards:
        for side,lo,hi in (("l",.018,.400),("r",.400,.782)):
            b=f"shelf-{i}-{side}";cx=(lo+hi)*.5;w=(hi-lo)*.5
            k.loft(f"board-{i}-{side}",b,"white","y",[(cx,y-.009,.001,w,.146),(cx,y+.009,.001,w,.146)],e=18,z=(.147,hi,y+.009),material=M[0])
            if s!="500":
                k.loft(f"lip-{i}-{side}",b,"black","y",[(cx,y-.009,.146,w,.002),(cx,y-.003,.146,w,.002)],e=16,z=(.150,hi+.001,y+.009),material=M[0])
            if s in ("50","100"):
                x=.022 if side=="l" else .778
                for j,z in enumerate((-.084,.079)):
                    k.cone(f"pin-{i}-{side}-{j}",b,"black",(x,y-.014,z),(x+(.012 if side=="l" else -.012),y-.014,z),.004,.004,z=(z+.005,x+.015,y-.010),material=M[2])
    if s=="50":
        for i,y in boards:
            for j in (-2,-1,1,2):
                k.cone(f"hole-{i}-{j+2}","frame","black",(.019,y+j*.032,.090),(.022,y+j*.032,.090),.003,.003,z=(.151,.025,y+.09),material=M[2])
    if s=="200":
        k.loft("base-shadow","frame","black","y",[(.40,.058,.142,.38,.005),(.40,.062,.142,.38,.005)],e=16,z=(.152,.782,.063),material=M[0])
def draw(a,s):
    figure(Kit("bookshelf",a,None),s)
def model(m,s):
    figure(Kit("bookshelf",None,m),s)
