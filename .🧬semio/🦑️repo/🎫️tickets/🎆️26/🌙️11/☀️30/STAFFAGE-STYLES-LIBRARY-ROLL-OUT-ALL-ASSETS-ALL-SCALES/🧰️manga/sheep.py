"""🖋️ A full fleece hangs in scallops above thin legs, a short dock and a narrow dark face."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["fleece","short-hair","bare-skin","hoof-horn","bone"]
NOTES=text(*["A full fleece hangs in scallops above thin legs, a short dock and a narrow dark face.","Ein volles Vlies hängt in Bögen über dünnen Beinen, kurzer Rute und schmalem dunklem Gesicht."])
DECISIONS=bilingual_decisions([["Individual fleece locks, horizontal ears and split hooves.","Einzelne Wollflocken, waagerechte Ohren und gespaltene Hufe."],["Six large fleece scallops.","Sechs große Wollbögen."],["Three broad fleece rolls and slim legs.","Drei breite Wollrollen und schlanke Beine."],["Single fleece barrel and dark head.","Geschlossener Vliesrumpf und dunkler Kopf."]],["A full fleece hangs in scallops above thin legs, a short dock and a narrow dark face.","Ein volles Vlies hängt in Bögen über dünnen Beinen, kurzer Rute und schmalem dunklem Gesicht."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rump pelvis W x/1.82 0 -169,-012,0,095,124 -111,-023,0,181,171 008,-024,0,216,195 129,-029,0,211,197 230,-030,0,183,181
all fleece lumbar W x/1.94 0 128,-024,0,192,185 244,-020,0,216,209 398,-016,0,226,217 551,-013,0,208,206 655,-006,0,169,172
all collar thorax W x/1.84 0 514,-009,0,197,195 615,009,0,199,177 703,020,0,169,147 770,039,0,109,099
all neck neck W x/1.72 1 660,005,0,111,099 739,045,0,093,078 828,123,0,069,064 921,181,0,050,046
all face head K x/1.72 1 865,171,0,048,045 917,186,0,061,058 963,164,0,057,047 1010,123,0,043,040 1063,090,0,028,031
all chin jaw W x/1.70 1 935,142,0,042,046 988,113,0,034,040 1048,081,0,020,029
all nose head K x/1.70 2 1037,106,0,028,034 1070,084,0,028,033 1088,077,0,014,021
all tail tail-1 W y/1.72 0 -121,-029,0,055,051 -108,016,0,061,055 -080,078,0,051,044
all dock tail-2 K y/1.55 0 -158,-115,0,015,016 -148,-077,0,029,030 -117,-017,0,039,038
all thigh thigh-h% B y/1.73 1 100,-169,095,044,033 067,-100,095,061,043 000,-020,095,078,060
all shin shank-h% B y/1.75 1 -040,-332,095,022,019 022,-253,095,029,022 100,-164,095,044,034
all rear-cannon metatarsus-h% B y/1.75 1 -030,-509,095,017,015 -037,-414,095,018,014 -040,-324,095,023,020
all rear-heel pastern-h% B y/1.72 1 015,-563,095,018,015 -008,-540,095,021,016 -030,-503,095,017,015
all rear-hoof hoof-h% K x/1.78 3 005,-561,095,014,014 021,-573,095,017,019 052,-576,095,013,017
all shoulder scapula-f% B y/1.75 1 690,-064,095,046,039 649,019,077,060,046 600,093,050,080,058
all elbow humerus-f% B y/1.72 1 610,-191,095,029,026 649,-128,095,035,030 690,-057,095,048,039
all shin-front forearm-f% B y/1.73 1 625,-371,095,021,017 618,-285,095,024,019 610,-184,095,031,026
all cannon-front metacarpus-f% B y/1.73 1 625,-507,095,016,014 625,-367,095,021,018
all forward-heel pastern-f% B y/1.7 1 666,-562,095,018,016 645,-536,095,019,015 625,-502,095,016,014
all forward-hoof hoof-f% K x/1.77 3 657,-562,095,014,014 675,-573,095,017,019 701,-576,095,013,017
all ear ear-% W z/1.58 1 943,191,023,027,020 937,188,060,031,022 923,178,105,015,014 912,170,127,004,004
50/100 eye head W x/1.65 2 955,181,050,003,004 965,181,050,008,005 976,177,045,003,003
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    L=k.lift[1]
    locks=[(-.092,.043,.15,.062),(-.022,-.081,.162,.065),(.074,.042,.171,.075),(.156,-.113,.161,.064),(.232,.072,.178,.070),(.306,-.095,.185,.066),(.389,.058,.187,.075),(.461,-.102,.182,.065),(.546,.059,.178,.071),(.606,-.072,.166,.064),(.656,.054,.148,.057),(.702,-.046,.129,.054)]
    for j,(x,y,z,r) in enumerate(locks[::{"50":1,"100":2,"200":4,"500":13}[s]]):
        if s=="500":continue
        for tag,sg in (("n",-1),("f",1)):
            b="pelvis" if x<.11 else "lumbar" if x<.54 else "thorax"
            k.loft(f"lock-{tag}-{j}",b,"white","y",[(x,L+y-r,z*sg,r*.32,r*.30),(x,L+y-r*.20,z*sg,r,r*.49),(x+.01,L+y+r*.74,z*sg,r*.76,r*.42),(x+.012,L+y+r,z*sg,r*.29,r*.22)],e=1.66,z=(z*sg+r,x+r,L+y+r),material=M[0])
def draw(a,s):
    figure(Kit("sheep",a,None),s)
def model(m,s):
    figure(Kit("sheep",None,m),s)
