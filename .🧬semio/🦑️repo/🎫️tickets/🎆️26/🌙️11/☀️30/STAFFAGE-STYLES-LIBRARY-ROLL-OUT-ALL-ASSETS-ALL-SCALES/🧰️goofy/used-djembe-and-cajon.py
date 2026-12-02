"""🎨 A laced cherry goblet drum stands beside a blocky yellow cajón with rubbed playing corners."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-djembe-and-cajon",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import tau,cos,sin
    box("birch-box","cajon","sunflower","birch-ply",0,.24,0,.149,.24,.15)
    box("tapa","cajon","cream","birch-tapa",.148,.237,0,.002,.232,.145)
    k.bead("port","cajon","ink","birch-ply",(-.15,.318,0),(.002,.056,.055))
    for j,z in enumerate([-.116,.11]):k.bead("thumb-"+str(j),"cajon","shade","beech",(.15,.428,z),(.002,.029,.022))
    k.egg("goblet","djembe","cherry","lenke","y",[(.001,.441,.093,.092),(.040,.441,.10,.10),(.19,.439,.061,.061),(.257,.44,.063,.063),(.357,.44,.132,.132),(.51,.442,.161,.161),(.582,.441,.156,.156)])
    k.egg("hide","djembe-head","cream","goatskin","y",[(.578,.441,.162,.162),(.593,.441,.168,.168),(.599,.441,.158,.158)])
    count=pick(16,12,8,6)
    for j in range(count):
        a=tau*j/count;b=a+.45*tau/count
        k.rope("lace-"+str(j),"djembe","sunflower","polyester-rope",(.441+.076*cos(a),.253,.076*sin(a)),(.441+.165*cos(b),.579,.165*sin(b)),pick(.004,.006,.008,.009),.004)
    for j,z in enumerate([-.052,.059][:pick(2,2,1,1)]):k.bead("patina-"+str(j),"djembe-head","shade","goatskin",(.452,.599,z),(.032,.0006,.024))
    if scale<=200:
        k.carried()
        k.finish()
    story=text("A laced cherry goblet drum stands beside a blocky yellow cajón with rubbed playing corners.","Eine rot verschnürte Kelchtrommel steht neben einem kantigen gelben Cajón mit abgeriebenen Spielecken.")
    details=pick(text("Sixteen slanting laces and two thumb marks.","Sechzehn schräge Schnüre und zwei Daumenspuren."),text("Twelve laces across the cherry bowl.","Zwölf Schnüre über der roten Schale."),text("Eight laces and a hide mark.","Acht Schnüre und ein Fellfleck."),text("Six thick laces survive in the body.","Sechs dicke Schnüre bleiben im Körper."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
