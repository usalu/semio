"""🖋️ Two concrete pads anchor weathered iron ends and a bright replacement seat plank."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["hardwood-greyed","robinia-fresh","cast-iron-painted","cast-iron-rusted","concrete-c20-25","steel-galvanised","spray-paint","sticker-residue","moss-algae","chewing-gum"]
NOTES=text(*["Two concrete pads anchor weathered iron ends and a bright replacement seat plank.","Zwei Betonfundamente verankern verwitterte Eisengestelle mit einer hellen Ersatzbohle."])
DECISIONS=bilingual_decisions([["Split grain, torn sticker and rusty foot sockets.","Holzrisse, Aufkleberrest und rostige Fußsockel."],["Contrasting replacement plank and backrest patch.","Ersatzbohle und Fleck an der Lehne."],["Two weathered back boards and curved ends.","Zwei verwitterte Lehnenbretter und gebogene Gestelle."],["Buried foundations and open seat silhouette.","Eingelassene Fundamente und offener Sitzumriss."]],["Two concrete pads anchor weathered iron ends and a bright replacement seat plank.","Zwei Betonfundamente verankern verwitterte Eisengestelle mit einer hellen Ersatzbohle."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all plank-front seat W x/12 1 0,442,-245,019,074 1800,442,-245,019,074
all plank-mid seat W x/12 0 0,438,-082,018,074 1800,438,-082,018,074
all plank-rear seat W x/12 0 0,434,081,018,074 1800,434,081,018,074
all back-lo back-lower W y/18 0 900,548,166,900,018 900,681,201,900,018
all back-hi back-upper W y/18 0 900,700,208,900,018 900,835,245,900,018
50/100 sticker back-upper K z/5 7 1109,784,210,043,026 1109,784,218,040,024
50 check back-lower K x/2 0 249,615,163,002,004 434,624,161,002,003 480,620,165,001,002
50/100/200 rust end-r K y/3 3 121,031,-234,029,034 121,095,-228,023,027
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for tag,x in (("r",.12),("l",1.68)):
        k.loft("pad-"+tag,"footing-"+tag,"white","y",[(x,-.4,-.006,.119,.368),(x,.025,-.006,.119,.368)],e=15,z=(.364,x+.121,.026),material=M[4])
        b="end-"+tag
        for j,z in enumerate((-.243,.170)):
            k.loft(f"cast-leg-{tag}-{j}",b,"black","y",[(x,.025,z,.029,.035),(x,.086,z,.020,.021),(x,.31,z*.62,.018,.021),(x,.42,z*.92,.023,.025)],e=3,z=(max(z,z*.62)+.036,x+.031,.422),material=M[2])
        k.loft("loop-"+tag,b,"black","z",[(x,.430,-.226,.016,.018),(x,.606,-.234,.017,.024),(x,.640,-.185,.020,.018),(x,.643,.090,.019,.018),(x,.627,.139,.018,.020),(x,.467,.121,.016,.018)],e=3,z=(.160,x+.022,.665),material=M[2])
        k.loft("back-arm-"+tag,b,"black","y",[(x,.366,.10,.018,.021),(x,.482,.149,.018,.022),(x,.789,.258,.017,.022)],e=3,z=(.282,x+.019,.790),material=M[2])
        k.loft("seat-support-"+tag,b,"black","z",[(x,.404,-.302,.023,.018),(x,.394,.156,.023,.018)],e=5,z=(.157,x+.024,.426),material=M[2])
def draw(a,s):
    figure(Kit("used-backrest-park-bench",a,None),s)
def model(m,s):
    figure(Kit("used-backrest-park-bench",None,m),s)
