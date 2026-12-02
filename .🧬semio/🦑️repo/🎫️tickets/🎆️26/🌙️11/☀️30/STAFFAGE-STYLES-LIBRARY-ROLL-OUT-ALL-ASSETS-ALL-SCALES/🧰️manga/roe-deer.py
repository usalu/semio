"""🖋️ A roe buck carries forked antlers above broad ears, a white rump patch and long narrow cannon bones."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["summer-coat","white-coat","bare-skin","hoof-horn","antler-bone","bone"]
NOTES=text(*["A roe buck carries forked antlers above broad ears, a white rump patch and long narrow cannon bones.","Ein Rehbock trägt gegabelte Stangen über großen Lauschern, weißem Spiegel und langen schmalen Läufen."])
DECISIONS=bilingual_decisions([["Three tines per side, ear lining and split hoof.","Drei Enden je Stange, Ohrmuschel und gespaltener Huf."],["Forked antlers and white rump.","Gegabelte Stangen und weißer Spiegel."],["Strong main beams and paired hooves.","Kräftige Hauptstangen und paarige Hufe."],["Dark antler forks on a slender buck.","Dunkle Geweihgabeln am schlanken Bock."]],["A roe buck carries forked antlers above broad ears, a white rump patch and long narrow cannon bones.","Ein Rehbock trägt gegabelte Stangen über großen Lauschern, weißem Spiegel und langen schmalen Läufen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rump pelvis W x/1.76 0 -113,001,0,049,048 -065,-009,0,095,076 032,-021,0,108,089 126,-022,0,096,087
all back lumbar W x/1.79 0 063,-023,0,096,085 176,-024,0,096,088 297,-028,0,108,100 430,-031,0,102,094 536,-029,0,079,078
all breast thorax W x/1.68 0 404,-035,0,097,093 501,-032,0,107,092 559,-044,0,081,067 602,-058,0,045,050
all neck neck W x/1.66 0 521,-029,0,074,063 585,012,0,071,056 659,106,0,054,045 751,194,0,039,034
all skull head W x/1.69 0 717,189,0,035,036 762,202,0,052,045 807,180,0,046,039 855,145,0,037,033 916,100,0,026,022
all chin jaw W x/1.66 1 761,169,0,037,039 824,144,0,031,032 899,090,0,024,024
all nose head K x/1.65 2 907,104,0,022,026 930,089,0,022,025 946,083,0,012,017
all ears ear-% W y/1.5 0 781,225,029,021,016 777,264,037,027,020 767,313,037,029,018 759,355,032,012,010 759,366,030,002,003
all thigh thigh-h% B y/1.72 0 092,-164,068,030,024 063,-099,064,048,035 016,-034,054,060,043 000,008,050,052,038
all shin shank-h% B y/1.73 0 -021,-359,068,016,013 034,-263,068,022,018 092,-157,068,030,024
all hind-cannon cannon-h% B y/1.76 0 000,-588,068,013,011 -012,-480,068,011,010 -020,-350,068,017,013
all hind-hoof hoof-h% K x/1.78 3 -013,-590,068,018,014 008,-615,068,026,017 037,-638,068,022,018 058,-647,068,012,013
all shoulder scapula-f% B y/1.73 0 605,-086,068,033,029 551,-013,055,051,037 506,046,045,055,038
all upper humerus-f% B y/1.73 0 535,-224,068,024,019 566,-158,068,027,020 605,-081,068,033,027
all fore-cannon forearm-f% B y/1.74 0 545,-419,068,014,012 540,-326,068,017,014 535,-216,068,024,018
all ankle cannon-f% B y/1.74 0 548,-587,068,012,010 544,-495,068,010,009 545,-411,068,015,012
all fore-hoof hoof-f% K x/1.76 3 536,-590,068,018,015 557,-616,068,026,017 581,-639,068,021,018 602,-648,068,012,013
all mirror pelvis W x/1.60 1 -115,011,0,034,040 -091,021,0,061,068 -070,028,0,045,064
50/100/200 inner-ear ear-% K y/1.48 2 780,254,050,011,004 774,293,053,017,005 761,339,046,003,002
50 cleft hoof-f% W x/1.52 3 569,-638,076,002,002 585,-647,078,003,002 597,-650,077,001,001
50 cleft-hind hoof-h% W x/1.52 3 026,-635,076,002,002 040,-646,077,003,002 053,-650,076,001,001
50/100 brow head K x/1.53 2 795,193,037,003,004 806,193,039,008,005 817,186,037,003,004
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    L=k.lift[1]
    for side,sg in (("n",-1),("f",1)):
        pts=[(.773,L+.237,.028*sg),(.765,L+.292,.044*sg),(.739,L+.355,.060*sg),(.722,L+.416,.069*sg)]
        for j,(r,t) in enumerate(((.016,.013),(.013,.009),(.010,.002))):
            k.cone(f"beam-{side}-{j}","head","black",pts[j],pts[j+1],r,t,z=(.102,.96,L+.42),material=M[4])
        k.cone("brow-tine-"+side,"head","black",pts[1],(.811,L+.365,.047*sg),.009,.002,z=(.104,.96,L+.42),material=M[4])
        if s in ("50","100"):k.cone("back-tine-"+side,"head","black",pts[2],(.689,L+.385,.077*sg),.008,.0015,z=(.104,.96,L+.42),material=M[4])
def draw(a,s):
    figure(Kit("roe-deer",a,None),s)
def model(m,s):
    figure(Kit("roe-deer",None,m),s)
