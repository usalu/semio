"""🖋️ A potted fig bears broad violin-shaped leaves around a single upright stem."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["ficus-leaf","ficus-wood","terracotta","potting-compost"]
NOTES=text(*["A potted fig bears broad violin-shaped leaves around a single upright stem.","Eine Geigenfeige trägt breite geigenförmige Blätter um einen aufrechten Stamm im Topf."])
DECISIONS=bilingual_decisions([["Waisted blades with black midribs and a terracotta lip.","Taillierte Blätter mit schwarzen Mittelrippen und Terrakottarand."],["A pronounced waist remains in the pale leaf faces.","Die hellen Blattflächen behalten ihre deutliche Taille."],["Broad paddles and a flared pot.","Breite Blattpaddel und ein ausgestellter Topf."],["A compact digital model retains the full leaf spiral.","Ein kompaktes digitales Modell erhält die Blattspirale."]],["A potted fig bears broad violin-shaped leaves around a single upright stem.","Eine Geigenfeige trägt breite geigenförmige Blätter um einen aufrechten Stamm im Topf."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all pot pot W y/2 2 0,0,0,112,112 0,13,0,115,115 0,273,0,159,159
all lip pot K y/2 2 0,258,0,161,161 0,293,0,164,164
50/100 soil pot D y/2 3 0,291,0,146,146 0,295,0,146,146
all base trunk-1 K y/2 1 0,282,0,22,21 21,530,0,20,19 31,755,0,17,17
all middle trunk-2 K y/2 1 31,744,0,17,17 22,1255,0,14,14
all top trunk-3 K y/2 1 22,1246,0,15,14 -19,1677,0,10,9
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    leaves=[(.392,.106),(.412,.116),(.397,.114),(.393,.105),(.377,.108),(.364,.116),(.362,.109),(.355,.109),(.351,.107),(.34,.101),(.331,.103),(.319,.099),(.311,.096),(.306,.096),(.30,.091),(.289,.09),(.278,.088),(.270,.084),(.258,.08),(.248,.078),(.23,.075),(.205,.066)]
    for i,(l,w) in enumerate(leaves,1):
        bone=f"blade-{i:02}";pet=f"petiole-{i:02}"
        if s in ("50","100"):k.cone("stalk-"+str(i),pet,"black",k.frames[pet]["o"],k.frames[bone]["o"],.006,.004,z=0,material=M[1],role="body")
        shapes={"50":[(-.008,0,.010),(.17,.010,.58),(.33,.016,.79),(.47,.018,.57),(.66,.021,.93),(.78,.015,1),(.89,.008,.78),(1,-.005,.014)],"100":[(-.015,0,.012),(.29,.012,.74),(.46,.018,.55),(.72,.018,1),(.89,.009,.73),(1,-.004,.016)],"200":[(-.10,0,.016),(.28,.011,.70),(.46,.015,.58),(.74,.017,1),(1,-.003,.022)],"500":[(-.11,0,.018),(.25,.014,.69),(.46,.016,.55),(.75,.018,1),(1,-.003,.024)]}
        ink="black" if i in (2,5,8,13,17,20) else "tone-light" if i in (1,7,10,14,18) else "white"
        k.limb("leaf-"+str(i),bone,ink,[(l*u,v,0,.005 if u<.95 else .001,w*a) for u,v,a in shapes[s]],e=1.5,z=i*.08,material=M[0])
        if s=="50" and ink!="black":
            k.limb("vein-"+str(i),bone,"black",[(.025,.009,0,.002,.005),(.49*l,.025,0,.002,.004),(.88*l,.014,0,.001,.001)],e=1.3,z=4,material=M[0],role="texture")
def draw(a,s):
    figure(Kit("fiddle-leaf-fig",a,None),s)
def model(m,s):
    figure(Kit("fiddle-leaf-fig",None,m),s)
