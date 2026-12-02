"""🖋️ A low spine dome tapers into a pale wedge face and small black nose above four short paws."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["spines","belly-fur","face-fur","bare-skin","bone"]
NOTES=text(*["A low spine dome tapers into a pale wedge face and small black nose above four short paws.","Eine niedrige Stachelkuppel geht über vier kurzen Pfoten in ein helles keilförmiges Gesicht mit schwarzer Nase über."])
DECISIONS=bilingual_decisions([["Overlapping spine rows with small ears, paws and face mask.","Überlappende Stachelreihen mit kleinen Ohren, Pfoten und Gesichtsmaske."],["Three serrated spine rows and pointed snout.","Drei gezackte Stachelreihen und spitze Schnauze."],["Two rows of broad spines on the dark coat.","Zwei Reihen breiter Stacheln am dunklen Mantel."],["Single dark dome and pale face wedge.","Eine dunkle Kuppel und ein heller Gesichtskeil."]],["A low spine dome tapers into a pale wedge face and small black nose above four short paws.","Eine niedrige Stachelkuppel geht über vier kurzen Pfoten in ein helles keilförmiges Gesicht mit schwarzer Nase über."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all belly trunk W x/1.82 1 -049,-016,0,016,029 -018,-019,0,024,053 056,-021,0,025,059 119,-021,0,021,048 144,-018,0,014,034
all dome trunk K x/1.83 0 -060,-006,0,009,018 -048,002,0,030,047 -012,008,0,048,068 048,009,0,052,075 092,006,0,048,070 129,-004,0,033,052 148,-009,0,018,031
all chest chest W x/1.74 1 083,-020,0,023,045 111,-015,0,026,050 143,-013,0,024,034
all cheek head W x/1.66 2 133,-009,0,022,032 153,-009,0,028,031 176,-014,0,023,024 196,-020,0,013,016 219,-024,0,005,006
all nose head K x/1.82 3 212,-024,0,006,008 221,-024,0,007,008 226,-024,0,004,005
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    L=k.lift[1]
    for tag,sg in (("n",-1),("f",1)):
        for branch,mid,end,x,z in [("fore","forearm","forepaw",.112,.031),("hind","shank","hindpaw",-.010,.038)]:
            p=tuple(k.frames[branch+"-"+tag]["o"]);q=tuple(k.frames[mid+"-"+tag]["o"]);e=tuple(k.frames[end+"-"+tag]["o"])
            pts=[tuple((v[0],v[1]+L,v[2])) for v in (p,q,e)]
            k.cone(branch+"-"+tag,branch+"-"+tag,"black",pts[0],pts[1],.011,.008,z=(z*sg,x,L),material=M[1])
            k.cone(mid+"-"+tag,mid+"-"+tag,"black",pts[1],pts[2],.009,.006,z=(z*sg,x,L),material=M[1])
            k.loft(end+"-"+tag,end+"-"+tag,"black","x",[(x-.007,L-.058,z*sg,.006,.007),(x+.003,L-.060,z*sg,.006,.010),(x+.018,L-.061,z*sg,.004,.009)],e=1.69,z=(z*sg+.008,x+.018,L-.05),material=M[3])
        if s!="500":
            k.cone("eye-"+tag,"head","black",(.172,L-.005,sg*.023),(.179,L-.005,sg*.024),.004,.003,z=(.082,.230,L+.07),material=M[3])
            k.loft("ear-"+tag,"head","black","y",[(.146,L+.002,.024*sg,.009,.006),(.147,L+.013,.026*sg,.010,.006),(.148,L+.020,.027*sg,.003,.003)],e=1.76,z=(.079,.229,L+.06),material=M[2])
    if s!="500":
        quills=[(-.046,.016,.027),(-.030,.028,.043),(-.012,.035,.052),(.007,.039,.060),(.026,.041,.065),(.046,.042,.067),(.064,.040,.066),(.080,.038,.061),(.098,.034,.054),(.114,.026,.046),(.130,.016,.035)]
        for j,(x,y,z) in enumerate(quills[::{"50":1,"100":2,"200":3}[s]]):
            for tag,sg in (("n",-1),("f",1)):
                b="coat-"+("r" if x<.05 else "f")+tag
                k.cone(f"quill-{tag}-{j}",b,"white",(x,L+y,z*sg),(x-.013,L+y+.010,(z+.009)*sg),.004,.001,z=(.079,.228,L+.062),material=M[0])
                if s=="50":k.cone(f"ruff-{tag}-{j}",b,"white",(x+.003,L+y*.44,(z+.005)*sg),(x-.010,L+y*.44+.006,(z+.011)*sg),.004,.001,z=(.080,.229,L+.063),material=M[0])
def draw(a,s):
    figure(Kit("hedgehog",a,None),s)
def model(m,s):
    figure(Kit("hedgehog",None,m),s)
