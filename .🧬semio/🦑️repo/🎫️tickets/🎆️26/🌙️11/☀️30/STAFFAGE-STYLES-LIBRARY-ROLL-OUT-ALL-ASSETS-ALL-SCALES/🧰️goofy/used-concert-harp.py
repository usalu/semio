"""🎨 A blue padded cover follows the tipped shoulder of the gold harp on its squat carpet trolley."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-concert-harp",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("carpet-deck","trolley","grass","carpet-felt",.235,.071,0,.323,.021,.247)
    for i,(x,bone) in enumerate([(-.01,"castors-rear"),(.53,"castors-front")]):
        for j,z in enumerate([-.18,.18]):k.bead("roller-"+str(i)+str(j),bone,"ink","polyurethane-grey",(x,.025,z),(.026,.025,.02))
    k.egg("pedal-box","harp","shade","maple-lacquer","y",[(.094,.25,.247,.165),(.146,.24,.29,.198),(.22,.26,.23,.142)],exponent=4)
    k.rope("forepillar","column","sunflower","gold-leaf-worn",(.48,.205,0),(.48,1.81,0),.074,.064)
    k.bead("capital","neck","sunflower","gold-leaf-worn",(.475,1.824,0),(.11,.105,.094))
    k.rope("belly","soundbox","shade","spruce-varnished",(.33,.31,0),(-.467,1.70,0),.155,.068)
    points=[(-.481,1.735,0),(-.32,1.676,0),(-.07,1.60,0),(.18,1.655,0),(.46,1.82,0)]
    for j in range(len(points)-1):k.rope("swan-"+str(j),"neck","sunflower","maple-lacquer",points[j],points[j+1],.067,.064)
    count=pick(23,16,10,6)
    for j in range(count):
        f=j/(count-1)
        x=-.395+.797*f
        k.rope("string-"+str(j),"strings","cherry" if j%7==0 else "cream","gut-string",(x,1.61-1.355*f,0),(x,1.61+.62*(f-.4)**2,0),.0035,.0035)
    for j,(name,z) in enumerate([("d",.14),("c",.10),("b",.06),("e",-.06),("f",-.10),("g",-.14),("a",-.18)]):
        k.rope("toe-"+name,"pedal-"+name,"ink","pedal-rubber",(.20,.176,z),(.073,.124,z),.014,.016)
    hood_rows=[(.19,.26,.31,.215),(.36,.245,.324,.195),(.91,.077,.486,.166),(1.54,-.003,.54,.156),(1.755,-.001,.552,.147),(1.80,.05,.497,.13),(1.89,.38,.20,.107),(1.955,.468,.096,.076)]
    rot=k.rotation("cover",(1,0,0),(0,0,1))
    hood=[]
    for y,x,rx,rz in hood_rows:
        contact=.056+.112*((x-rx+.286)*.344-(y-1.815)*.939)
        top=min(rz,contact)
        hood.append({"at":k.point("cover",(x,y,(top-rz)/2)),"rx":rx,"ry":(top+rz)/2,"exponent":5,"rotation":rot})
    k._both("travel-hood","cover","sky","padded-nylon","body",hood,(.04,1.05,0),None)
    for j,(x,y) in enumerate([(.208,.559),(-.117,1.34)][:pick(2,2,1,1)]):
        k.bead("tape-"+str(j),"cover","cream","padded-nylon",(x,y,-.185 if j==0 else -.155),(.076,.019,.008))
    if scale<=500:
        k.carried()
        k.near["travel-hood"].update(e=4,f=4,p=4)
        for part in k.near:
            if part.startswith("tape-"):k.near[part].update(e=5,f=5,p=5)
        k.finish()
    story=text("A blue padded cover follows the tipped shoulder of the gold harp on its squat carpet trolley.","Eine blaue Polsterhaube folgt der schrägen Schulter der goldenen Harfe auf ihrem niedrigen Teppichwagen.")
    details=pick(text("Twenty-three grouped strings and paired tape repairs.","Dreiundzwanzig gruppierte Saiten und zwei Flicken."),text("Sixteen strings beneath the travel cover.","Sechzehn Saiten unter der Transporthaube."),text("Ten strings, one tape strip.","Zehn Saiten und ein Klebestreifen."),text("Six broad strings and a padded silhouette.","Sechs deutliche Saiten und eine gepolsterte Silhouette."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
