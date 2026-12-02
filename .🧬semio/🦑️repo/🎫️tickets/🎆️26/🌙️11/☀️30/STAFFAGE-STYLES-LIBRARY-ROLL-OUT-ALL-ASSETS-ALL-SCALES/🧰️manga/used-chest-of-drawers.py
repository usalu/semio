"""🖋️ Four inset pine drawers slide out of a waxed case; one pale porcelain knob marks a repair."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["pine-waxed-aged","pine-lacquered","hardboard","porcelain","moving-blanket"]
NOTES=text(*["Four inset pine drawers slide out of a waxed case; one pale porcelain knob marks a repair.","Vier eingelassene Kiefernschübe gleiten aus dem gewachsten Korpus. Ein heller Porzellanknopf zeigt die Reparatur."])
DECISIONS=bilingual_decisions([["Porcelain repair, label and chipped lid.","Porzellanersatz, Etikett und angeschlagene Deckplatte."],["Inset drawer fronts and individual knobs.","Eingelassene Fronten und einzelne Knöpfe."],["Reveal gaps divide the four drawers.","Schattenfugen trennen vier Schubladen."],["Each drawer keeps its handle and silhouette.","Jeder Schub behält Griff und Kontur."]],["Four inset pine drawers slide out of a waxed case; one pale porcelain knob marks a repair.","Vier eingelassene Kiefernschübe gleiten aus dem gewachsten Korpus. Ein heller Porzellanknopf zeigt die Reparatur."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket W y/14 4 200,0,0,250,450 200,016,0,250,450
all lid carcass W y/13 0 200,842,0,200,400 200,866,0,200,400
all back carcass K x/12 2 008,470,0,372,376 016,470,0,372,376
all plinth carcass W y/13 0 196,065,0,183,385 196,106,0,184,385
50/100 chip carcass K z/3 0 376,855,394,011,006 376,855,400,010,004
50/100/200 fold blanket K y/14 4 200,007,0,250,450 200,009,0,250,450
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for side,z in (("l",.388),("r",-.388)):
        k.loft("side-"+side,"carcass","white","y",[(.196,.08,z,.191,.012),(.196,.845,z,.191,.012)],e=13,z=(z+.014,.389,.846),material=M[0])
        for j,x in enumerate((.0365,.355)):
            k.loft(f"foot-{side}-{j}","carcass","white","y",[(x,.016,z*.982,.022,.018),(x,.08,z*.982,.025,.02)],e=7,z=(z*.982+.021,x+.027,.082),material=M[0])
    for j,y in enumerate((.104,.294,.484,.674),1):
        b=f"drawer-{j}"
        k.loft(f"front-{j}",b,"white","x",[(.368,y+.086,0,.082,.374),(.391,y+.086,0,.082,.374)],e=12,z=(.375,.392,y+.171),material=M[1])
        k.loft(f"tray-{j}",b,"white","y",[(.193,y,0,.176,.359),(.193,y+.009,0,.176,.359)],e=13,z=(.361,.371,y+.011),material=M[2])
        for side,z in (("l",-.354),("r",.354)):
            k.loft(f"tray-{j}-{side}",b,"white","y",[(.193,y+.008,z,.176,.007),(.193,y+.144,z,.176,.007)],e=11,z=(z+.009,.371,y+.146),material=M[0])
        for t,z in enumerate((-.20,.20)):
            pale=j==2 and t==1
            k.loft(f"pull-{j}-{t}",b,"white" if pale else "black","x",[(.390,y+.10,z,.008,.008),(.402,y+.10,z,.009,.009),(.417,y+.10,z,.020,.020),(.425,y+.10,z,.014,.014)],e=2,z=(z+.022,.427,y+.122),material=M[3 if pale else 0])
        if s=="50" and j==2:
            k.loft("label",b,"white","x",[(.391,y+.118,.276,.017,.031),(.393,y+.118,.276,.017,.031)],e=9,z=(.378,.394,y+.14),material=M[1])
def draw(a,s):
    figure(Kit("used-chest-of-drawers",a,None),s)
def model(m,s):
    figure(Kit("used-chest-of-drawers",None,m),s)
