"""🖋️ A tuft-eared squirrel balances on long hind feet beneath a six-jointed brush."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["fur-red","fur-white","tail-fur","bare-skin","bone","cornea"]
NOTES=text(*["A tuft-eared squirrel balances on long hind feet beneath a six-jointed brush.","Ein Eichhörnchen mit Ohrpinseln balanciert unter einer sechsgliedrigen Lunte auf langen Hinterfüßen."])
DECISIONS=bilingual_decisions([["Six tail sections, pale belly and fine claws.","Sechs Schwanzglieder, heller Bauch und feine Krallen."],["Layered brush, ear tufts and pale bib.","Gestufte Lunte, Ohrpinsel und heller Brustfleck."],["Broad brush with dark guard hairs.","Breite Lunte mit dunklen Grannen."],["Dark bushy tail and small pale muzzle.","Dunkler buschiger Schwanz und helle Schnauze."]],["A tuft-eared squirrel balances on long hind feet beneath a six-jointed brush.","Ein Eichhörnchen mit Ohrpinseln balanciert unter einer sechsgliedrigen Lunte auf langen Hinterfüßen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rump spine-r W x/1.76 0 -019,000,0,016,017 -001,-003,0,030,028 026,-002,0,029,028 047,004,0,024,024
all waist lumbar W x/1.76 0 030,004,0,023,024 054,001,0,024,026 081,-001,0,021,025
all chest spine-f W x/1.73 0 067,-002,0,021,024 094,-004,0,023,026 121,-003,0,020,022 140,003,0,014,018
all throat neck W x/1.64 1 124,-003,0,017,019 143,004,0,016,016 160,011,0,011,013
all head head W x/1.68 0 148,012,0,013,014 161,015,0,021,019 176,012,0,018,018 192,006,0,012,013 208,001,0,006,006
all nose head K x/1.66 3 202,003,0,006,007 209,002,0,005,006 214,001,0,003,004
all ear-near head K y/1.45 0 157,021,-013,008,005 155,036,-016,009,004 152,051,-018,005,003 149,061,-018,001,001
all ear-far head W y/1.45 0 161,022,012,008,005 159,035,015,008,004 154,054,017,002,002
all root tail-1 W x/1.59 2 -030,022,0,018,017 -017,018,0,015,015 -003,012,0,009,011
all plume-a tail-2 K x/1.57 2 -061,033,-001,022,024 -046,029,-001,025,025 -026,021,0,017,017
all plume-b tail-3 K x/1.58 2 -089,041,-001,023,026 -075,041,0,027,028 -057,032,0,022,024
50 plume-c tail-4 K x/1.60 2 -122,054,-001,023,026 -106,050,-001,027,031 -086,042,-001,024,026
200 plume-c tail-4 K x/1.60 2 -122,054,1,023,024 -106,050,1,027,030 -086,042,1,024,024
500 plume-c tail-4 K x/1.60 2 -122,054,-2,023,024 -106,050,-2,026,031 -086,042,-2,024,024
100 plume-c tail-4 K x/1.60 2 -122,054,0,023,024 -106,050,0,027,028 -086,042,0,024,024
all plume-d tail-5 K x/1.59 2 -149,065,-001,016,020 -134,061,-001,021,027 -117,055,-001,024,026
all tip tail-6 W x/1.55 2 -182,078,-001,002,003 -162,073,-001,011,013 -145,063,-001,017,021
all haunch thigh-% B y/1.78 0 041,-043,013,013,011 030,-023,013,021,014 016,002,012,021,014
all hock shank-% B y/1.72 0 012,-095,013,007,006 025,-068,013,010,008 041,-040,013,014,011
all heel foot-% W x/1.59 1 008,-094,013,006,006 019,-103,013,008,007 036,-115,013,007,007 052,-125,013,004,006
all arm arm-% B y/1.63 0 124,-053,015,008,007 123,-029,015,010,009 124,-011,015,011,010
all wrist forearm-% B y/1.61 0 138,-092,015,006,005 130,-072,015,006,006 124,-051,015,008,007
all fingers hand-% K x/1.59 3 135,-089,015,005,005 147,-096,015,006,005 163,-105,015,003,006
50/100 eye head K x/1.6 5 174,018,016,003,002 179,019,016,005,003 183,018,016,002,002
50/100/200 bib spine-f W x/1.66 1 083,-021,0,005,014 099,-024,0,008,016 119,-019,0,006,013
50/100 guard-a tail-3 W x/1.44 2 -083,054,019,002,002 -067,046,022,004,003 -060,039,020,001,002
50 guard-b tail-4 W x/1.44 2 -116,068,016,002,002 -098,057,025,004,003 -092,048,024,001,002
50/100 claw foot-% K x/1.43 3 047,-121,016,004,003 054,-127,016,003,002 057,-130,016,001,001
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))

def draw(a,s):
    figure(Kit("red-squirrel",a,None),s)
def model(m,s):
    figure(Kit("red-squirrel",None,m),s)
