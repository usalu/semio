"""🎨 Four hoop stands and an abandoned bicycle sit under a yellow roof with one bright blue replacement panel."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-bicycle-shelter",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import tau,cos,sin
    for j,z in enumerate([-2.4,0,2.4]):
        tag="abc"[j];f="post-"+tag
        box(f+"-shoe",f,"cherry","steel-rusted",-.80,.030,z,.113,.030,.111)
        box(f,f,"shade","galv-weathered",-.80,1.176,z,.052,1.14,.051)
        k.rope("beam-"+tag,"beam-"+tag,"shade","galv-weathered",(-1.04,2.278,z),(1.046,2.460,z),.059,.059)
        k.rope("brace-"+tag,"brace-"+tag,"grass","galv-worn",(-.75,1.705,z),(-.012,2.349,z),.037,.037)
    for j,z in enumerate([-1.875,-.625,.625,1.875]):
        f="panel-"+str(j+1);rot=k.rotation(f,(0,0,1),(0,1,0))
        sec=[{"at":k.point(f,(x,y,z)),"rx":.622,"ry":.013,"exponent":8,"rotation":rot} for x,y in [(-1.055,2.394),(1.055,2.590)]]
        k._both(f,f,"sky" if j==2 else "sunflower","pc-clear" if j==2 else "pc-yellowed","body",sec,(0,2.492,z),None)
    k.rope("gutter","gutter","grass","moss-litter",(-1.118,2.332,-2.485),(-1.118,2.332,2.485),.054,.054)
    k.rope("pipe","downpipe","shade","galv-sheet",(-1.116,.038,2.4),(-1.116,2.328,2.4),.034,.034)
    for j,z in enumerate([-1.8,-.6,.6,1.8]):
        f="stand-"+str(j+1)
        for h,x in enumerate([-.30,.40]):k.rope(f+"-leg-"+str(h),f,"sky","galv-worn",(x,.024,z),(x,.714,z),.024,.024)
        k.rope(f+"-rail",f,"sky","galv-worn",(-.300,.716,z),(.400,.773 if j==2 else .716,z),.024,.024)
    n=pick(16,12,10,8)
    for j,x in enumerate([-.550,.490]):
        for h in range(n):
            a=tau*h/n;b=tau*(h+1)/n
            k.rope("wheel-"+str(j)+"-"+str(h),"bike","ink","rubber-weathered",(x+.326*cos(a),.348+.323*sin(a),-.381),(x+.326*cos(b),.348+.323*sin(b),-.381),.021,.021)
    for i,(x,y,xx,yy) in enumerate([(-.55,.35,-.014,.338),(-.014,.338,-.217,.765),(-.217,.765,-.55,.35),(-.217,.765,.326,.765),(.326,.765,-.014,.338),(.326,.765,.49,.35)]):k.rope("frame-"+str(i),"bike","cherry","bike-steel",(x,y,-.38),(xx,yy,-.38),.025,.024)
    box("saddle","bike","shade","rubber-weathered",-.219,.798,-.38,.093,.017,.041)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Four hoop stands and an abandoned bicycle sit under a yellow roof with one bright blue replacement panel.","Vier Bügel und ein zurückgelassenes Fahrrad stehen unter einem gelben Dach mit einer blauen Ersatzplatte.")
    details=pick(text("Sixteen wheel facets.","Sechzehn Radfacetten."),text("Twelve wheel facets.","Zwölf Radfacetten."),text("Ten wheel facets.","Zehn Radfacetten."),text("Eight wheel facets.","Acht Radfacetten."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
