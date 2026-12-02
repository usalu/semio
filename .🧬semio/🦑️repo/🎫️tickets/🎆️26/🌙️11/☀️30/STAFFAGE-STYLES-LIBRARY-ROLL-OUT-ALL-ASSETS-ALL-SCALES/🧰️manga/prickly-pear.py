"""🖋️ Flat ink-edged paddles fork repeatedly above a corked stem and carry dark fruit at their rims."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["opuntia-cladode","opuntia-wood","opuntia-fruit"]
NOTES=text(*["Flat ink-edged paddles fork repeatedly above a corked stem and carry dark fruit at their rims.","Flache schwarz gerandete Glieder gabeln sich über dem verkorkten Stamm und tragen dunkle Früchte am Saum."])
DECISIONS=bilingual_decisions([["Forty pad joints, areoles and marginal fruit.","Vierzig Gliedansätze, Areolen und randständige Früchte."],["Overlapping spatulate pads and grouped fruit.","Überlappende spatelförmige Glieder und Fruchtgruppen."],["Major pad chains and selected terminal fruit.","Große Gliederketten und einzelne endständige Früchte."],["Five principal pad fans.","Fünf wesentliche Gliederfächer."]],["Flat ink-edged paddles fork repeatedly above a corked stem and carry dark fruit at their rims.","Flache schwarz gerandete Glieder gabeln sich über dem verkorkten Stamm und tragen dunkle Früchte am Saum."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 1 0,0,0,170,150 10,200,0,130,120
all cork trunk W y/1.65 1 0,120,0,140,120 20,460,10,170,130 10,720,0,120,100
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    pads=[("a1",.48,.14),("a11",.42,.14),("a111",.36,.12),("a112",.36,.10),("a1121",.24,.085),("a12",.42,.12),("a121",.36,.11),("a2",.48,.145),("a21",.42,.14),("a211",.36,.115),("a22",.42,.115),("b1",.48,.15),("b11",.42,.14),("b111",.36,.11),("b112",.36,.115),("b1121",.24,.084),("b12",.42,.13),("b121",.36,.12),("b2",.48,.135),("b21",.42,.12),("b22",.42,.118),("c1",.48,.15),("c11",.42,.14),("c111",.36,.13),("c12",.42,.13),("c121",.36,.12),("c1211",.24,.083),("c2",.48,.14),("c21",.42,.127),("c22",.42,.118),("d1",.48,.16),("d11",.42,.145),("d111",.36,.12),("d1111",.24,.083),("d12",.42,.13),("d121",.36,.12),("d13",.42,.13),("d131",.36,.118),("e1",.48,.14),("e11",.42,.13)]
    skip={"50":[],"100":["e11","d131","c22","b22","a22"],"200":["e11","e1","d13","d131","c22","c21","b21","b22","a22","a12","a121"],"500":["e11","e1","d13","d131","c22","c21","c2","b21","b22","b2","a22","a12","a121","d12","d121","b12","b121","a1121"]}[s]
    for i,(tag,h,w) in enumerate([(f"stem-{j}",h,w) for j,h,w in [(1,.50,.14),(2,.50,.14),(3,.50,.15),(4,.55,.17)]]+pads):
        if tag in skip:continue
        b=tag if tag.startswith("stem") else "pad-"+tag;x,y,z=k.frames[b]["o"]
        wi=w*{"50":1,"100":1.04,"200":1.10,"500":1.17}[s];t=.040 if i<4 else .030
        k.limb("pad-"+str(i),b,"black" if i%5==1 else "white",[(0,0,0,.038,.024),(.24*h,0,0,.75*wi,t),(.61*h,0,0,wi,t*1.05),(.86*h,0,0,.78*wi,t),(.996*h,0,0,.035,.017)],e=1.79,z=(z+wi,x+wi,y+h),material=M[0])
        if s=="50":
            for j in (1,2,3):
                v=wi*(-.35 if j==2 else .21)
                k.cone(f"areole-{i}-{j}",b,"black",(h*(.17+.18*j),v,t),(h*(.17+.18*j)+.014,v+.012,t+.015),.009,.002,z=(z+wi+.018,x+wi+.018,y+h+.01),local=True,material=M[0])
    for tag in ("a111","a112","a121","b111","b121","c111","c121","d111"):
        keep={"50":(1,2,3),"100":(1,2,3),"200":(1,3),"500":(1,3)}[s]
        for j in keep:
            b=f"fruit-{tag}-{j}";x,y,z=k.frames[b]["o"];w=.033 if s in ("50","100") else .038
            k.limb("berry-"+tag+str(j),b,"black",[(0,0,0,.011,.011),(.032,0,0,w,w*.9),(.061,0,0,w*.89,w*.8),(.076,0,0,.015,.014)],e=2,z=(z+.09,x+.09,y+.09),material=M[2])
def draw(a,s):
    figure(Kit("prickly-pear",a,None),s)
def model(m,s):
    figure(Kit("prickly-pear",None,m),s)
