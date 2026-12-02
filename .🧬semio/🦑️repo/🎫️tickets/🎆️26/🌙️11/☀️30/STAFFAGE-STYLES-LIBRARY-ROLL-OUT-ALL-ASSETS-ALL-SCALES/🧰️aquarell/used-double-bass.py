"""🎻 Honey-coloured orchestral bass lying on its rib alongside a worn seat."""
from math import cos,sin,tau
from ra41_spun import pages,pool,sidewash
INK={"rib":("varnished-maple","burnt-sienna",.83),"wood":("varnished-spruce","yellow-ochre-pale",.9),"board":("ebony","sepia",.82),"steel":("string-steel","ultramarine-pale",.82),"case":("padded-nylon","ultramarine-pale",.82),"binding":("webbing","ultramarine",.74),"leg":("chrome-steel","ultramarine-pale",.78),"seat":("worn-vinyl","burnt-sienna-pale",.82)}
def paint(p,strings,stitch,spokes):
    def xy(t,h):return (.99056*t+.1371*h,.40174-.1371*t+.99056*h)
    def plate(name,bone,ink,z,edge,lo,hi):
        pts=[xy(t,h) for t,h in edge]+[xy(t,-h) for t,h in reversed(edge)]
        sidewash(p,name,bone,ink,z,pts,lo,hi)
    belly=[(.005,.068),(.087,.245),(.204,.327),(.294,.339),(.365,.315),(.435,.265),(.471,.211),(.553,.189),(.62,.197),(.669,.227),(.692,.254),(.797,.252),(.902,.204),(1.003,.104),(1.088,.042)]
    outer=[(-.024,.105),(.075,.274),(.212,.352),(.309,.362),(.431,.297),(.564,.227),(.704,.263),(.814,.269),(.916,.221),(1.064,.095),(1.165,.059),(1.827,.054),(1.867,.018)]
    plate("blue-cover","cover","case",1,outer,.094,.123)
    for k,sign in enumerate([-1,1]):
        p.branch("piped-edge"+str(k),"cover","binding",1.3,*[(*xy(t,h*sign),.124,.007) for t,h in outer])
    p.cloud("unfolded-flap","cover-flap","case",1,(.54,.001,-.638,.577,.420,3),(.545,.027,-.636,.58,.415,3))
    for j,x in enumerate(stitch):p.branch("flap-stitch"+str(j),"cover-flap","binding",1.3,(x,.03,-.94,.003),(x+.065,.03,-.95,.002))
    plate("maple-ribs","bass","rib",2,belly,-.101,.101)
    plate("spruce-belly","bass","wood",2.3,belly,-.122,-.099)
    plate("neck-and-scroll","bass","rib",2.5,[(1.021,.042),(1.523,.026),(1.694,.039),(1.75,.047),(1.777,.017)],-.154,-.073)
    plate("fingerboard","bass","board",2.7,[(.62,.061),(1.521,.027)],-.196,-.143)
    plate("floating-bridge","bass","wood",2.8,[(.462,.087),(.485,.083)],-.280,-.120)
    plate("tailpiece","bass","board",2.7,[(.035,.02),(.29,.051),(.322,.045)],-.183,-.122)
    for j,v in enumerate(strings):p.branch("string"+str(j),"bass","steel",3,(*xy(.297,v*.7),-.184,.0015),(*xy(.475,v),-.281,.0015),(*xy(1.528,v*.41),-.196,.0015))
    for j,q in enumerate([1,-1]):p.branch("soundhole"+str(j),"bass","board",2.7,(*xy(.387,.147*q),-.124,.008),(*xy(.424,.140*q),-.124,.004),(*xy(.495,.176*q),-.124,.007))
    p.branch("endpin","endpin","leg",3,(.38,.349,0,.005),(-.052,.41,0,.005))
    p.dab("wheel","wheel","board",3,(-.038,.407,0),(.038,.037,.047))
    for j,a in enumerate([.76,2.38,3.90,5.51]):p.branch("stool-leg"+str(j),"stool","leg",2,(-1.15,.187,0,.017),(-1.15+.263*cos(a),.014,.263*sin(a),.013))
    p.branch("stool-spindle","stool","leg",2,(-1.15,.145,0,.023),(-1.15,.691,0,.019))
    p.branch("stool-ring","stool","leg",2,*[(-1.15+.182*cos(i*tau/spokes),.334,.182*sin(i*tau/spokes),.006) for i in range(spokes+1)])
    p.cloud("seat-pad","stool-seat","seat",3,(-1.15,.685,0,.163,.163),(-1.15,.714,0,.171,.171),(-1.15,.745,0,.136,.136))
    pool(p,{"flap-stitch"+str(j) for j in range(len(stitch))})

pages("🪑️objects/used-double-bass","floor",INK,[["A resting bass shows its ochre soundboard and the open blue fabric sleeve.","Der liegende Bass zeigt seine ockerfarbene Decke und die offene blaue Stoffhülle."],["A tall padded stool stands clear of the wheel and extended neck.","Ein hoher gepolsterter Hocker steht neben Rad und langem Hals."]],[0.18,-0.21,1.43,0.67,0],[
    (lambda p:paint(p,[-.06,-.02,.02,.06],[.24,.39,.66],20),0.025,["Four strings and stitched flap","Vier Saiten und genähte Klappe"],["Rosin dust","Kolophoniumstaub"]),
    (lambda p:paint(p,[-.057,-.019,.019,.057],[.31,.55],16),0.048,["Stool foot ring and piping","Hockerfußring und Paspel"],["Fine stitch marks","Feine Nähte"]),
    (lambda p:paint(p,[-.044,0,.044],[.38],12),0.09,["Three strings and one stitch","Drei Saiten und ein Stich"],["Machine head detail","Wirbeldetails"]),
    (lambda p:paint(p,[-.029,.029],[],8),0.165,["Two string strokes and open cover","Zwei Saitenstriche und offene Hülle"],["Separate stitches","Einzelne Stiche"]),
])
