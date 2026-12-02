"""🖋️ A granite chessboard and two stone stools rise from a single concrete footing."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["granite-grey","granite-dark","granite-light","concrete-weathered","bedding-mortar","stainless-a4","guano","chewing-gum"]
NOTES=text(*["A granite chessboard and two stone stools rise from a single concrete footing.","Ein Granitschachbrett und zwei Steinhocker stehen auf einem gemeinsamen Betonfundament."])
DECISIONS=bilingual_decisions([["Flush dark inlays and a chipped stone corner.","Bündige dunkle Felder und eine angeschlagene Steinkante."],["Eight ranks above the tapered stone pier.","Acht Reihen über dem steinernen Pfeiler."],["Alternating inlays preserve the playable board.","Wechselnde Einlagen erhalten das spielbare Feld."],["Board reduced to a four-by-four tonal suggestion.","Auf vier mal vier Tonfelder reduziertes Brett."]],["A granite chessboard and two stone stools rise from a single concrete footing.","Ein Granitschachbrett und zwei Steinhocker stehen auf einem gemeinsamen Betonfundament."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foundation footing W y/16 3 0,-160,0,1000,450 0,040,0,1000,450
all mortar column K y/9 4 0,040,0,152,152 0,052,0,152,152
all pier column W y/12 0 0,050,0,150,150 0,660,0,149,150
all slab top W y/16 0 0,660,0,347,347 0,667,0,350,350 0,736,0,350,350 0,740,0,346,346
all field top W y/18 2 0,740,0,200,200 0,742,0,200,200
50/100 chip top K z/3 1 330,724,345,010,005 330,724,350,010,005
50 stain top K y/2 6 -279,740,097,010,012 -280,744,098,007,009
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for tag,x in (("white",-.680),("black",.680)):
        b="stool-"+tag
        k.loft("shaft-"+tag,b,"white","y",[(x,.040,0,.120,.120),(x,.392,0,.119,.119)],e=9,z=(.121,x+.121,.393),material=M[0])
        k.loft("seat-"+tag,b,"white","y",[(x,.385,0,.174,.174),(x,.392,0,.180,.180),(x,.445,0,.180,.180),(x,.450,0,.176,.176)],e=10,z=(.182,x+.182,.452),material=M[0])
    count=4 if s=="500" else 8;pitch=.4/count
    for i in range(count):
        for j in range((i%2),count,2):
            x=-.2+pitch*(i+.5);z=-.2+pitch*(j+.5)
            k.loft(f"square-{i}-{j}","top","black","y",[(x,.741,z,pitch*.494,pitch*.494),(x,.743,z,pitch*.494,pitch*.494)],e=18,z=(.351,x+pitch*.5,.745),material=M[1])
    if s=="50":
        k.cone("weathering","column","black",(.149,.207,-.093),(.15,.239,.002),.004,.003,z=(.152,.152,.661),material=M[0])
def draw(a,s):
    figure(Kit("used-chess-table",a,None),s)
def model(m,s):
    figure(Kit("used-chess-table",None,m),s)
