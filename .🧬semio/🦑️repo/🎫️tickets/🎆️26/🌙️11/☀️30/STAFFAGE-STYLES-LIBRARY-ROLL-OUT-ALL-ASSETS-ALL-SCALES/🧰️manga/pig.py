"""🖋️ A heavy pear-shaped pig has pricked ears, a round snout disc and curled tail."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["pig-skin","bristle","horn","bone"]
NOTES=text(*["A heavy pear-shaped pig has pricked ears, a round snout disc and curled tail.","Ein schweres birnenförmiges Schwein trägt Stehohren, einen runden Rüsselteller und einen Ringelschwanz."])
DECISIONS=bilingual_decisions([["Twin nostrils, split trotters and a curled tail.","Zwei Nasenlöcher, gespaltene Klauen und Ringelschwanz."],["Large snout disc and paired ear folds.","Großer Rüsselteller und gefaltete Ohren."],["Dark hooves and pointed ears.","Dunkle Klauen und spitze Ohren."],["Broad barrel and a single snout disc.","Breiter Rumpf und ein Rüsselteller."]],["A heavy pear-shaped pig has pricked ears, a round snout disc and curled tail.","Ein schweres birnenförmiges Schwein trägt Stehohren, einen runden Rüsselteller und einen Ringelschwanz."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rump pelvis W x/1.82 0 -115,013,0,081,086 -052,004,0,148,146 060,-010,0,177,158 191,-026,0,164,153
all belly lumbar W x/1.86 0 086,-020,0,156,151 252,-023,0,182,163 447,-020,0,196,166 601,-020,0,182,154
all chest thorax W x/1.74 0 487,-020,0,185,159 633,-016,0,164,148 729,-025,0,127,116 785,-022,0,089,093
all jowl neck W x/1.76 0 673,-008,0,127,121 766,-012,0,118,100 852,003,0,085,082 899,009,0,059,062
all face head W x/1.70 0 807,008,0,080,075 878,023,0,087,088 938,020,0,065,073 1004,-006,0,052,060 1075,-022,0,039,047
all chin jaw W x/1.7 0 855,-015,0,068,072 939,-030,0,058,068 1039,-038,0,031,045
all snout head W x/1.82 0 1056,-019,0,037,044 1084,-019,0,046,052 1113,-018,0,042,046
all ear ear-% B y/1.50 0 906,063,060,035,024 912,096,065,040,021 928,141,086,022,014 935,170,092,002,004
all thigh thigh-h% B y/1.70 0 097,-179,085,057,039 054,-112,084,080,058 002,-030,080,095,065 -004,016,079,071,058
all hind-shin shank-h% B y/1.73 0 -042,-303,085,028,023 020,-248,085,042,032 096,-170,085,060,040
all fetlock metatarsus-h% B y/1.76 0 -020,-435,085,028,023 -038,-369,085,026,021 -041,-296,085,031,026
all hind-claw hoof-h% K x/1.8 2 -043,-461,085,024,024 -019,-474,085,031,032 019,-479,085,025,029 041,-478,085,014,018
all shoulder scapula-f% B y/1.75 0 705,-065,095,051,044 647,013,077,075,058 602,094,050,084,062
all elbow humerus-f% B y/1.7 0 594,-204,095,043,035 652,-132,095,054,041 706,-059,095,055,043
all wrist forearm-f% B y/1.7 0 605,-342,095,025,022 601,-275,095,031,025 595,-197,095,044,033
all ankle metacarpus-f% B y/1.75 0 600,-438,095,026,021 605,-338,095,027,024
all fore-claw hoof-f% K x/1.8 2 575,-459,095,023,025 601,-476,095,029,032 641,-479,095,025,029 658,-478,095,014,018
all tail-root tail-1 K x/1.6 0 -149,113,0,008,007 -128,114,0,011,010 -101,104,0,016,013
all curl tail-2 W y/1.6 0 -143,111,0,006,007 -154,125,0,007,008 -146,140,0,006,008 -132,147,0,005,006
50/100/200 eye head@ K x/1.6 0 923,053,073,004,004 930,054,074,008,005 938,053,073,003,003
50/100 ear-fold ear-% K y/1.52 0 915,084,079,013,006 920,108,083,018,006 933,143,093,003,002
50/100/200 nostril head@ K x/1.7 0 1107,-013,021,009,006 1114,-013,021,008,005
50 jawline jaw K x/1.54 0 960,-044,055,002,004 1008,-041,055,005,004 1045,-047,042,002,002
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone or bone.endswith("@") else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix).removesuffix("@"),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    if s=="50":
        for j,(x,y) in enumerate([(.130,.141),(.21,.149),(.31,.156),(.43,.170),(.54,.154),(.62,.136)]):
            k.cone(f"bristle-{j}","lumbar","black",(x,k.lift[1]+y,.038),(x-.014,k.lift[1]+y+.013,.041),.004,.001,z=(.170,1.12,k.lift[1]+.20),material=M[1])
def draw(a,s):
    figure(Kit("pig",a,None),s)
def model(m,s):
    figure(Kit("pig",None,m),s)
