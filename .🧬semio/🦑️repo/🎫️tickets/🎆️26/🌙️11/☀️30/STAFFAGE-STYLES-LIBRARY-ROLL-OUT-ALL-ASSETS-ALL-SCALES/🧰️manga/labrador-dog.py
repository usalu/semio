"""🖋️ A broad-headed retriever has pendant ears, sturdy feet and a thick otter tail."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["short-fur","bare-skin","tongue-mucosa","claw-horn","bone","cornea"]
NOTES=text(*["A broad-headed retriever has pendant ears, sturdy feet and a thick otter tail.","Ein breitköpfiger Retriever trägt Hängeohren, kräftige Pfoten und eine dicke Otterrute."])
DECISIONS=bilingual_decisions([["Eyes, jowls, toes and ear creases.","Augen, Lefzen, Zehen und Ohrfalten."],["Floppy ears and a clear muzzle seam.","Hängeohren und deutliche Lefzennaht."],["Dark nose, ears and tail markings.","Dunkle Nase, Ohren und Rutenzeichnung."],["Broad skull and tapered tail silhouette.","Breiter Schädel und verjüngte Rutenkontur."]],["A broad-headed retriever has pendant ears, sturdy feet and a thick otter tail.","Ein breitköpfiger Retriever trägt Hängeohren, kräftige Pfoten und eine dicke Otterrute."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rump pelvis W x/1.82 0 -95,-18,0,49,56 -57,-25,0,95,89 30,-30,0,109,99 115,-33,0,092,094
all ribcage lumbar W x/1.85 0 52,-32,0,089,091 160,-30,0,101,110 291,-36,0,120,128 411,-43,0,109,113
all chest thorax W x/1.75 0 307,-39,0,115,119 414,-036,0,113,116 477,-48,0,081,086 501,-60,0,049,060
all neck neck W x/1.7 0 413,004,0,104,097 495,058,0,084,074 564,117,0,068,062 624,151,0,057,055
all skull head W x/1.82 0 571,144,0,050,046 625,162,0,061,068 683,161,0,058,068 724,145,0,046,052 764,134,0,031,042
all jowl jaw W x/1.75 0 691,124,0,039,045 751,120,0,035,042 824,111,0,026,032
all muzzle head W x/1.8 0 704,146,0,037,049 763,144,0,029,044 825,133,0,025,034 849,134,0,018,028
all nose head K x/1.8 1 824,139,0,021,034 847,140,0,020,032 859,138,0,013,024
all ear ear-% K y/1.65 0 646,086,080,016,008 645,112,078,033,016 645,163,067,041,018 659,195,060,021,014
all tail-root tail-1 W x/1.78 0 -198,-026,0,034,031 -145,-003,0,046,039 -074,037,0,048,043
all tail-mid tail-2 W x/1.74 0 -304,-074,0,024,024 -254,-055,0,033,029 -186,-024,0,036,032
all tail-tip tail-3 K x/1.62 0 -402,-096,0,004,004 -370,-092,0,016,014 -298,-075,0,025,024
all hip thigh-h% B y/1.8 0 039,-201,079,034,029 014,-113,074,063,043 000,-040,061,080,060 -004,018,057,059,050
all hock shank-h% B y/1.8 0 -110,-334,068,021,019 -050,-286,072,033,027 039,-193,080,037,029
all hind-cannon metatarsus-h% B y/1.8 0 -100,-451,068,022,020 -115,-378,068,018,019 -110,-328,068,023,021
all hind-pad paw-h% K x/1.8 0 -120,-456,068,018,023 -097,-461,068,024,028 -057,-466,068,018,027 -040,-465,068,013,018
all shoulder scapula-f% B y/1.85 0 498,-066,075,039,036 459,-020,063,054,045 407,067,044,060,042
all elbow humerus-f% B y/1.8 0 390,-207,080,033,026 446,-133,079,040,035 498,-059,075,041,036
all forearm forearm-f% B y/1.78 0 395,-383,075,020,018 389,-293,078,024,021 390,-198,080,033,026
all wrist metacarpus-f% B y/1.72 0 409,-455,075,021,018 395,-383,075,021,018
all front-pad paw-f% K x/1.8 0 392,-455,075,018,022 416,-462,075,023,027 453,-467,075,017,025 472,-464,075,012,018
50/100/200 eye head@ K x/1.7 5 689,171,058,005,006 698,172,059,010,008 711,170,058,004,004
50/100 mouth jaw K x/1.5 1 748,116,039,002,003 786,116,039,004,003 825,119,029,002,002
50 ear-fold ear-% W y/1.55 0 638,109,092,004,003 635,146,087,009,004 649,177,082,004,003
50/100/200 bib neck K y/1.55 0 470,-057,047,013,015 498,-006,051,019,023 510,021,053,012,014
50/100 claw paw-f% W x/1.5 3 447,-473,089,005,005 464,-476,089,003,003 473,-475,089,001,001
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone or bone.endswith("@") else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix).removesuffix("@"),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))

def draw(a,s):
    figure(Kit("labrador-dog",a,None),s)
def model(m,s):
    figure(Kit("labrador-dog",None,m),s)
