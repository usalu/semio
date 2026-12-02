"""🖋️ A white-tipped brush balances pointed ears and a wedge-shaped muzzle over dark stockings."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["red-fur","dark-fur","bone"]
NOTES=text(*["A white-tipped brush balances pointed ears and a wedge-shaped muzzle over dark stockings.","Die weißspitzige Lunte balanciert spitze Ohren und einen keilförmigen Fang über dunklen Läufen."])
DECISIONS=bilingual_decisions([["Cheek tufts, eye stripes and a long white tail tip.","Wangenbüschel, Augenstreifen und lange weiße Schwanzspitze."],["Dark stockings and sharp cheek tufts.","Dunkle Beine und scharfe Wangenbüschel."],["Black ear backs and clear tail division.","Schwarze Ohrrücken und deutlich geteilte Lunte."],["Pointed ears, white tail tip and dark paws.","Spitze Ohren, weiße Schwanzspitze und dunkle Pfoten."]],["A white-tipped brush balances pointed ears and a wedge-shaped muzzle over dark stockings.","Die weißspitzige Lunte balanciert spitze Ohren und einen keilförmigen Fang über dunklen Läufen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rump pelvis W x/1.76 0 -048,-009,0,049,042 002,-012,0,069,064 095,-017,0,071,064
all barrel lumbar W x/1.76 0 046,-017,0,065,059 134,-018,0,069,069 247,-014,0,081,076 353,-014,0,078,067 414,-015,0,052,047
all bib thorax W x/1.56 0 304,-017,0,074,069 371,-017,0,078,066 422,-022,0,052,044 438,-038,0,032,035
all neck neck W x/1.7 0 373,-005,0,067,057 422,023,0,057,047 472,066,0,041,036 510,099,0,034,033
all face head W x/1.58 0 471,092,0,026,032 509,100,0,043,046 546,097,0,037,041 579,075,0,027,032 635,051,0,012,016
all muzzle jaw W x/1.58 0 542,071,0,023,032 581,061,0,021,026 637,047,0,012,013
all nose head K x/1.7 1 632,053,0,012,016 648,051,0,012,014 659,049,0,005,006
all ears ear-% K y/1.40 1 520,115,031,031,021 529,151,035,028,018 534,183,038,016,011 537,209,040,002,002
all tail-root tail-1 W x/1.67 0 -181,-020,0,047,034 -110,009,0,050,037 -031,047,0,034,028
all brush tail-2 K x/1.58 1 -312,-061,0,038,035 -258,-044,0,053,041 -164,-015,0,048,036
all tip tail-3 W x/1.55 0 -430,-080,0,002,003 -394,-082,0,021,021 -343,-075,0,034,030 -291,-061,0,041,034
all hip thigh-h% B y/1.65 0 055,-121,042,026,019 034,-066,039,043,028 000,002,036,053,034
all hock shank-h% B y/1.72 0 012,-254,037,013,012 031,-199,039,020,014 055,-116,042,025,019
all stocking metatarsus-h% K y/1.72 1 024,-340,036,014,012 016,-294,037,012,011 012,-250,037,014,013
all rear-foot paw-h% K x/1.66 1 011,-351,036,012,014 028,-359,036,017,017 058,-363,037,012,016 070,-362,037,007,011
all scapula scapula-f% B y/1.76 0 424,-051,044,025,020 403,-006,035,034,023 371,033,025,042,031
all elbow humerus-f% B y/1.7 0 378,-160,037,018,015 399,-108,041,021,017 424,-047,044,026,020
all fore-cannon forearm-f% K y/1.72 1 380,-277,033,011,010 377,-207,035,013,011 378,-157,037,018,015
all wrist metacarpus-f% K y/1.70 1 391,-343,032,012,010 380,-274,033,012,010
all fore-foot paw-f% K x/1.66 1 379,-352,032,011,014 396,-360,032,017,017 422,-364,033,012,016 437,-362,033,007,011
50/100/200 inner-ear ear-% W y/1.4 0 524,136,050,013,004 529,155,050,013,004 537,184,045,003,002
50/100 cheek head K x/1.5 1 487,077,035,006,007 506,075,042,008,007 529,080,042,003,004
50/100/200 brow head K x/1.55 1 542,102,038,002,003 552,103,036,006,005 567,100,031,002,003
50 bib-tip neck K y/1.5 1 399,-077,040,002,004 404,-054,048,012,009 418,-044,049,015,009
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))

def draw(a,s):
    figure(Kit("red-fox",a,None),s)
def model(m,s):
    figure(Kit("red-fox",None,m),s)
