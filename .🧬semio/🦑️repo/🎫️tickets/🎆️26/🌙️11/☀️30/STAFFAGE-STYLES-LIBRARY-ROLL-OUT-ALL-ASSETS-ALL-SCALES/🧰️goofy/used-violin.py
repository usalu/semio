"""🎨 A student violin lies in its green velvet case beside a looping shoulder strap."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-violin",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("shell","case","shade","covered-plywood",0,.039,0,.399,.039,.123)
    box("velvet","case","grass","velvet-lining",0,.079,0,.382,.004,.110)
    box("open-lid","lid","shade","covered-plywood",0,.205,.152,.398,.125,.024)
    box("lid-velvet","lid","grass","velvet-lining",0,.204,.128,.378,.111,.008)
    pts=[(-.37,.069,-.125),(-.389,.034,-.308),(-.284,.017,-.549),(-.069,.012,-.674),(.176,.015,-.593),(.347,.035,-.353),(.368,.068,-.125)]
    for j,(p,q) in enumerate(zip(pts,pts[1:])):bar("sling-"+str(j),"strap","ink","pp-webbing",p,q,.010)
    k.egg("violin","violin","sunflower","spruce-top-aged","x",[(-.29,.108,.021,.047),(-.241,.108,.027,.097),(-.180,.109,.029,.105),(-.142,.110,.026,.072),(-.092,.110,.024,.054),(-.037,.111,.028,.086),(.023,.111,.026,.078),(.065,.112,.018,.024)])
    bar("fingerboard","violin","ink","ebony",(-.082,.139,0),(.242,.146,0),.022,.013)
    bead("scroll","violin","sunflower","maple-flamed",(.278,.145,0),(.027,.024,.021))
    bead("bridge","violin","cream","maple-bridge",(-.136,.14,0),(.012,.012,.042))
    for j in range(pick(4,3,2,1)):
        z=(j-(pick(4,3,2,1)-1)/2)*.005
        bar("string-"+str(j),"violin","cream","string-steel",(-.189,.150,z),(.249,.154,z*.60),.0014)
    bar("bow","bow","shade","brazilwood",(-.374,.273,.114),(.374,.273,.112),pick(.005,.007,.010,.013))
    bar("hair","bow","cream","horsehair",(-.366,.259,.112),(.369,.264,.111),pick(.0025,.0035,.0045,.006))
    bead("rosin","case","cherry","rosin",(.314,.095,.058),(.028,.014,.025))
    k.publish("A student violin lies in its green velvet case beside a looping shoulder strap.","Eine Schulgeige liegt im grünen Samtkoffer neben einem geschwungenen Schulterriemen.",[["Four strings over the bridge.","Vier Saiten über dem Steg."],["Three grouped strings.","Drei gruppierte Saiten."],["Two strings.","Zwei Saiten."],["A single string.","Eine Saite."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
