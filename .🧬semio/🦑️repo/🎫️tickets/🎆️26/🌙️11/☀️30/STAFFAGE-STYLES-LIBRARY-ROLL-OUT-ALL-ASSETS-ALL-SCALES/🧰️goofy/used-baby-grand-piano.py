"""🎨 A dark baby grand lies on its side on a padded skid, with yellowed keys and two bright moving straps."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-baby-grand-piano",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("skid","skid","shade","plywood",0,.025,0,.205,.025,.848)
    box("padding","skid","grass","carpet",0,.052,0,.207,.005,.842)
    for f,x,rx in [("case",.003,.155),("lid",-.173,.010)]:
        rot=k.rotation(f,(1,0,0),(0,1,0));sections=[]
        for z,low,high in [(-.712,.065,1.496),(-.535,.064,1.500),(-.340,.066,1.486),(-.128,.074,1.320),(.097,.080,1.045),(.300,.093,.891),(.550,.107,.743),(.716,.166,.623),(.771,.260,.485)]:
            sections.append({"at":k.point(f,(x,(low+high)/2,z)),"rx":rx,"ry":(high-low)/2,"exponent":8,"rotation":rot})
        k._both(f,f,"ink" if f=="case" else "shade","case-lacquer" if f=="case" else "lid-lacquer","body",sections,(x,.680,0),None)
    box("keyboard","case","cream","key-ivorine",.058,.768,-.732,.064,.651,.036)
    n=pick(22,16,11,7)
    for j in range(n):
        box("sharp-"+str(j),"case","ink","key-ebonite",.105,.161+j*1.225/(n-1),-.753,.026,.186/n,.021)
    for f in ["leg-bass","leg-treble","leg-tail"]:
        k.rope(f,f,"shade","case-lacquer",k.world(f,(.014,0,0)),k.world(f,(.598,0,0)),.048,.030)
        k.bead(f+"-roller",f,"sunflower","brass",k.world(f,(.608,0,0)),(.019,.024,.021))
    for j,z in enumerate([-.15,.30]):
        tag="strap-"+("a" if j==0 else "b")
        for end,length in [("up",1.501),("top",.323),("down",1.499)]:
            f=tag+"-"+end;rot=k.rotation(f,k.frame(f)[2],k.frame(f)[3])
            sections=[{"at":[u,0,0],"rx":.0013,"ry":.035,"exponent":8,"rotation":rot} for u in [.002,length]]
            k._both(f,f,"cherry","webbing","body",sections,k.world(f,(length/2,0,0)),None)
    for f,length in [("prop-long",.627),("prop-short",.318)]:
        k.rope(f,f,"sunflower","beech-raw",k.world(f,(.011,0,0)),k.world(f,(length,0,0)),.011,.010)
    box("pedal-block","lyre","shade","beech-raw",.325,.129,-.469,.091,.052,.039)
    for i,f in enumerate(["pedal-soft","pedal-sostenuto","pedal-sustain"]):k.bead(f,f,"sunflower","brass",(.263+i*.06,.047,-.481),(.016,.017,.041))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A dark baby grand lies on its side on a padded skid, with yellowed keys and two bright moving straps.","Ein dunkler Stutzflügel liegt auf der Seite auf einem gepolsterten Schlitten, mit vergilbten Tasten und zwei hellen Transportgurten.")
    details=pick(text("Twenty-two grouped black keys.","Zweiundzwanzig schwarze Tastengruppen."),text("Sixteen black keys.","Sechzehn schwarze Tasten."),text("Eleven black keys.","Elf schwarze Tasten."),text("Seven broad black keys.","Sieben breite schwarze Tasten."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
