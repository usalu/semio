"""🎨 Three red rails and a silver replacement turn above a blue disc set into a dark rubber apron."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-playground-roundabout",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import tau,cos,sin
    k.egg("footing","footing","shade","concrete","y",[(-.90,0,.53,.53),(-.74,0,.55,.55),(-.22,0,.55,.55)])
    k.egg("apron","ground","shade","epdm-surfacing","y",[(-.045,0,1.396,1.396),(-.012,0,1.4,1.4),(.001,0,1.391,1.391)])
    k.egg("pit-tray","ground","sky","steel-galv-weathered","y",[(-.201,0,.62,.62),(-.143,0,.881,.881),(-.060,0,.913,.913),(-.043,0,.913,.913)])
    k.egg("bearing","rotor","ink","cast-iron","y",[(-.242,0,.114,.114),(-.19,0,.149,.149),(-.080,0,.091,.091),(.014,0,.067,.067)])
    k.egg("plate","platform","sky","steel-galv-weathered","y",[(.002,0,.884,.884),(.016,0,.900,.900),(.035,0,.893,.893)])
    k.egg("hub","column","cherry","steel-powder-red","y",[(.035,0,.115,.115),(.09,0,.106,.106),(.59,0,.070,.070),(.64,0,.075,.075)])
    n=pick(20,16,12,10)
    for i in range(n):
        a,b=tau*i/n,tau*(i+1)/n
        k.rope("ring-"+str(i),"column","cherry","steel-powder-red",(.241*cos(a),.675,.241*sin(a)),(.241*cos(b),.675,.241*sin(b)),.024,.024)
    for j,key in enumerate("abcd"):
        a=tau*j/4;dx,dz=cos(a),sin(a);sw="cream" if j==2 else "cherry";mat="steel-galv-new" if j==2 else "steel-powder-red";bone="rail-"+key
        points=[(.72,.049),(.73,.489),(.686,.638),(.59,.704),(.30,.723),(.063,.628)]
        for i,((r,y),(s,h)) in enumerate(zip(points,points[1:])):
            k.rope(key+str(i),bone,sw,mat,(r*dx,y,r*dz),(s*dx,h,s*dz),.028,.027)
    for j in range(pick(12,9,6,3)):
        a=tau*j/pick(12,9,6,3)+.19
        k.bead("wear-"+str(j),"platform","cream","steel-galv-weathered",(.804*cos(a),.035,.804*sin(a)),(.039,.002,.023))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Three red rails and a silver replacement turn above a blue disc set into a dark rubber apron.","Drei rote Bügel und ein silberner Ersatz drehen sich über einer blauen Scheibe im dunklen Gummibelag.")
    details=pick(text("Twenty ring segments and twelve tread scars.","Zwanzig Ringsegmente und zwölf Trittspuren."),text("Sixteen segments and nine scars.","Sechzehn Segmente und neun Spuren."),text("Twelve segments and six tread scars.","Zwölf Segmente und sechs Trittspuren."),text("Ten ring segments and three pale marks.","Zehn Ringsegmente und drei helle Spuren."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
