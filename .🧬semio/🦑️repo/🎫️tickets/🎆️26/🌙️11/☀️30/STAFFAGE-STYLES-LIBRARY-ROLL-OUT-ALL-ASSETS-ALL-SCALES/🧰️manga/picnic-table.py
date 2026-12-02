"""🖋️ A pair of bolted timber trestles carries a plank top and hinged benches."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["pine-timber","steel-galvanised"]
NOTES=text(*["A pair of bolted timber trestles carries a plank top and hinged benches.","Zwei verschraubte Holzböcke tragen die Bohlenplatte und die klappbaren Bänke."])
DECISIONS=bilingual_decisions([["Five top planks, split seats and bolt heads.","Fünf Tischbohlen, geteilte Sitze und Schraubenköpfe."],["Four top planks and steel hinge straps.","Vier Tischbohlen und stählerne Scharnierbänder."],["Three top planks and two broad folding benches.","Drei Tischbohlen und zwei breite Klappbänke."],["Two top boards and the negative space under each seat.","Zwei Tischbohlen und der Freiraum unter jeder Bank."]],["A pair of bolted timber trestles carries a plank top and hinged benches.","Zwei verschraubte Holzböcke tragen die Bohlenplatte und die klappbaren Bänke."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all tie frame W z/12 0 0,325,-682,027,042 0,325,682,027,042
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for iz,z in enumerate((-.66,.66)):
        for tag,sg in (("l",-1),("r",1)):
            k.loft(f"leg-{iz}-{tag}","frame","white","y",[(sg*.515,0,z,.049,.036),(sg*.168,.705,z,.048,.036)],e=12,z=(z+.037,max(sg*.515,sg*.168)+.049,.706),material=M[0])
            b="bench-"+tag
            k.loft(f"bracket-{iz}-{tag}",b,"black","x",sorted([(sg*.448,.350,z,.019,.032),(sg*.529,.340,z,.035,.032),(sg*.737,.365,z,.011,.032)]),e=7,z=(z+.034,max(sg*.448,sg*.737)+.001,.378),material=M[1])
            if s=="50":
                k.loft(f"pin-{iz}-{tag}","frame","black","z",[(sg*.345,.349,z+.038,.012,.012),(sg*.345,.349,z+.054,.013,.013)],e=2,z=(z+.055,sg*.345+.014,.366),material=M[1])
        k.loft(f"beam-{iz}","frame","white","x",[(-.47,.349,z+.051,.031,.026),(.47,.349,z+.051,.031,.026)],e=10,z=(z+.079,.471,.381),material=M[0])
        k.loft(f"cap-{iz}","frame","white","x",[(-.332,.688,z,.020,.051),(.332,.688,z,.020,.051)],e=11,z=(z+.052,.333,.710),material=M[0])
    nt={"50":5,"100":4,"200":3,"500":2}[s];pitch=.70/nt
    for j in range(nt):
        x=-.35+(j+.5)*pitch
        k.loft(f"plank-{j}","top","white","y",[(x,.709,0,pitch*.487,.899),(x,.744,0,pitch*.487,.900),(x,.750,0,pitch*.46,.898)],e=18,z=(.901,x+pitch*.49,.751),material=M[0])
    for tag,sg in (("l",-1),("r",1)):
        seats=[(.525,.072),(.683,.077)] if s in ("50","100") else [(.605,.155)]
        for j,(cx,w) in enumerate(seats):
            k.loft(f"seat-{tag}-{j}","bench-"+tag,"white","y",[(sg*cx,.375,0,w,.899),(sg*cx,.410,0,w,.900),(sg*cx,.415,0,w-.003,.898)],e=18,z=(.901,sg*cx+w,.416),material=M[0])
def draw(a,s):
    figure(Kit("picnic-table",a,None),s)
def model(m,s):
    figure(Kit("picnic-table",None,m),s)
