"""🖋️ Dark drake head and white neck ring stand above the chestnut breast and broad webbed feet."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["plumage","wing-feathers","bill-keratin","scaled-skin","eye-tissue","bone"]
NOTES=text(*["Dark drake head and white neck ring stand above the chestnut breast and broad webbed feet.","Dunkler Erpelkopf und weißer Halsring stehen über Brust und breiten Schwimmfüßen."])
DECISIONS=bilingual_decisions([["Wing mirror, individual flight feathers and web toes.","Flügelspiegel, einzelne Schwungfedern und Schwimmzehen."],["Layered coverts and broad flat bill.","Geschichtete Deckfedern und breiter flacher Schnabel."],["Bold collar and three primary feathers.","Kräftiger Halsring und drei Handschwingen."],["Dark head and two feather blades.","Dunkler Kopf und zwei Federblätter."]],["Dark drake head and white neck ring stand above the chestnut breast and broad webbed feet.","Dunkler Erpelkopf und weißer Halsring stehen über Brust und breiten Schwimmfüßen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all boat trunk W x/1.82 0 -107,005,0,018,024 -072,-004,0,043,046 -008,-020,0,050,062 058,-021,0,053,068 105,-016,0,045,054 132,-010,0,027,032
all breast neck-1 K x/1.74 0 088,-016,0,037,043 119,-004,0,040,042 145,022,0,030,028
all neck neck-2 K y/1.83 0 143,017,0,029,028 145,044,0,024,024 140,083,0,021,021
all collar neck-2 W y/1.8 0 143,049,0,025,025 141,059,0,025,025
all nape neck-3 K y/1.75 0 139,072,0,023,021 141,103,0,024,025 146,129,0,029,027
all head head K x/1.76 0 120,125,0,020,022 140,129,0,031,031 159,129,0,031,032 177,118,0,022,024 186,114,0,013,019
all bill head W x/1.75 2 173,114,0,012,019 202,110,0,010,021 232,109,0,007,022 250,111,0,004,014
all tail tail K x/1.5 0 -168,019,0,002,016 -148,015,0,008,030 -109,010,0,014,038 -080,003,0,016,029
all mantle humerus-% W x/1.65 1 -094,012,034,008,009 -050,014,043,019,017 012,010,044,031,020 075,-004,044,027,021 108,-014,034,012,012
all wingbar forearm-% K x/1.66 1 -073,014,048,007,009 -042,012,052,012,013 005,002,055,015,011 037,-004,055,010,010
all thigh thigh-% B y/1.74 3 025,-045,038,010,009 013,-023,030,013,010 000,002,020,014,012
all shank shank-% K y/1.74 3 -004,-124,038,005,005 010,-093,039,006,006 025,-041,038,009,008
all ankle tarsus-% K y/1.67 3 011,-165,038,005,004 -004,-121,038,006,005
all web foot-% W x/1.54 3 004,-162,038,005,007 019,-164,039,007,012 045,-166,040,005,023 057,-165,041,003,021
50/100 eye head W x/1.63 4 160,137,028,003,002 164,137,029,005,003 169,136,029,002,002
50/100 nostril head K x/1.55 2 198,117,014,002,002 204,117,014,003,002 211,117,014,001,001
50 mirror forearm-% W x/1.6 1 -055,019,060,003,003 -026,017,064,005,003 001,010,064,003,003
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
        for i,tx,ty in [(1,-.101,.004),(2,-.114,.008),(3,-.129,.011),(4,-.14,.014),(5,-.153,.016)][::{"50":1,"100":1,"200":2,"500":3}[s]]:
            b=f"p{i}-{side}";x,y,z=k.frames[b]["o"];tz=(.043-.003*i)*sg
            k.loft(f"remex-{i}-{side}",b,"black" if i%2 else "white","x",[(tx,L+ty,tz,.002,.003),(tx+.030,L+ty+.002,tz,.006,.010),(x-.012,L+y+.005,z,.007,.010),(x,L+y,z,.003,.004)],e=1.55,z=(sg*.067,x+.01,L+.048),material=M[1])
        if s=="50":
            for j in range(3):
                k.cone(f"toe-{side}-{j}","foot-"+side,"black",(.017,L-.161,.038*sg),(.056,L-.167,(.019+.019*j)*sg),.0025,.001,z=(.072,.26,.02),material=M[3])
def draw(a,s):
    figure(Kit("mallard-duck",a,None),s)
def model(m,s):
    figure(Kit("mallard-duck",None,m),s)
