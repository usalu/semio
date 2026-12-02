"""🎻 Flat-backed orchestral bass lying on its rib in an open, patched gig cover."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-46-study"
def bass(s,bouts,strings,stitches,rings):
    f=Fig("used-double-bass","🪑️objects/used-double-bass",s,pen={50:.014,100:.011,200:.008,500:.006}[s])
    def symmetric(edge):return [(x,-w) for x,w in edge]+[(x,w) for x,w in reversed(edge)]
    def cut(tag,b,outline,z0,z1,c,m,order):
        f.slab(tag,b,outline,z0,z1,c,m,order,world=False)
    body=symmetric(bouts)
    cut("flatback-and-ribs","bass",body,-.100,.100,"burnt-orange-flat","varnished-maple",1.24)
    cut("carved-spruce-top","bass",body,-.121,-.100,"mustard-flat","varnished-spruce",1.29)
    cut("maple-neck","bass",[(1.03,-.051),(1.49,-.029),(1.54,-.024),(1.54,.024),(1.49,.029),(1.03,.051)],-.154,-.073,"burnt-orange-flat","varnished-maple",1.31)
    cut("long-fingerboard","bass",[(.62,-.062),(1.53,-.027),(1.53,.027),(.62,.062)],-.197,-.143,"brown-black","ebony",1.35)
    cut("pegbox","bass",[(1.51,-.029),(1.72,-.039),(1.76,-.028),(1.76,.028),(1.72,.039),(1.51,.029)],-.171,-.079,"burnt-orange-flat","varnished-maple",1.36)
    f.orb("scroll","bass",(1.735,.164,-.127),(.055,.042,.049),"mustard-flat","varnished-maple",1.38)
    for i,(x,y) in enumerate([(1.556,.191),(1.602,.182),(1.651,.175),(1.687,.171)]):
        sign=1 if i%2 else -1
        f.path("machine-key-"+str(i),"bass",[(x,y,-.132,.005),(x,y+.058*sign,-.132,.007)],"mustard-flat","brass",1.40)
        f.orb("wing-"+str(i),"bass",(x,y+.060*sign,-.132),(.012,.008,.015),"mustard-flat","brass",1.41)
    cut("tailpiece","bass",[(.033,-.020),(.298,-.055),(.32,-.048),(.32,.048),(.298,.055),(.033,.020)],-.185,-.114,"brown-black","ebony",1.43)
    cut("bridge","bass",[(.463,-.087),(.486,-.089),(.487,.089),(.464,.087)],-.282,-.121,"cream","bridge-maple",1.45)
    def world(u,v,w):return (u*.99056+v*.1371,.40174-u*.1371+v*.99056,w)
    for i,v in enumerate(strings):
        f.path("string-"+str(i),"bass",[(*world(.293,v*.72,-.185),.0014),(*world(.475,v,-.282),.0014),(*world(1.528,v*.38,-.197),.0014)],"cream","string-steel",1.47,slender=True)
    for i,sign in enumerate([-1,1]):
        f.path("f-hole-"+str(i),"bass",[(*world(.377,sign*.15,-.123),.010),(*world(.397,sign*.14,-.123),.004),(*world(.489,sign*.18,-.123),.006),(*world(.515,sign*.165,-.123),.009)],"brown-black","fhole-shadow",1.39)
    f.path("telescopic-endpin","endpin",[(.384,.349,0,.005),(-.052,.411,0,.005)],"mustard-flat","steel",1.39)
    for i,z in enumerate([-.035,.035]):
        f.orb("bass-wheel-"+str(i),"wheel",(-.038,.407,z),(.037,.037,.011),"brown-black","rubber",1.46)
    cov=symmetric([(-.028,.105),(.046,.248),(.19,.349),(.32,.364),(.48,.279),(.63,.233),(.78,.28),(.91,.234),(1.05,.112),(1.135,.059)])
    cut("cover-back","cover",cov,.10,.125,"teal-flat","padded-nylon",1.11)
    for i,((x,y),(xx,yy)) in enumerate(zip(cov,cov[1:]+cov[:1])):
        cut("zippered-band-"+str(i),"cover",[(x,y),(xx,yy),(.55+(xx-.55)*.986,yy*.966),(.55+(x-.55)*.986,y*.966)],-.320,.123,"teal-flat","padded-nylon",1.21)
    cut("neck-sleeve","cover",[(1.10,-.060),(1.85,-.055),(1.87,-.022),(1.87,.022),(1.84,.055),(1.10,.060)],.08,.12,"teal-flat","padded-nylon",1.15)
    flap=[(-.033,.14),(.05,.037),(.23,0),(.39,.012),(.58,.13),(.70,.114),(.84,.055),(.98,.095),(1.13,.229),(1.13,.428),(.97,.564),(.83,.605),(.67,.598),(.56,.537),(.40,.687),(.24,.733),(.076,.65),(-.033,.52)]
    f.shape(kit.VIEWS,{**f.base("open-cover-flap","cover-flap","teal-flat",1.08),"kind":"poly","points":kit.pts(flap),"closed":True,"solid":{"kind":"extruded","sweep":"w","z0":0,"z1":.025}})
    f.solid("open-cover-flap","extrude","cover-flap","teal-flat","padded-nylon","body",{"profile":kit.pts(flap),"plane":"xy","from":0,"to":.025})
    for i,h in enumerate(stitches):
        f.path("case-stitch-"+str(i),"cover",[(.25+h,.46,.126,.003),(.35+h,.415,.126,.003)],"mustard-flat","webbing",1.22)
    for i,a in enumerate([.25*math.pi,.75*math.pi,1.25*math.pi,1.75*math.pi]):
        x,z=-1.15+.263*math.cos(a),.263*math.sin(a)
        f.path("stool-leg-"+str(i),"stool",[(-1.15,.167,0,.015),(x,.016,z,.014)],"teal-flat","chrome-steel",1.51)
        f.orb("stool-glide-"+str(i),"stool",(x,.012,z),(.015,.012,.015),"brown-black","rubber",1.52)
    f.stack("stool-post","stool",[(.12,-1.15,.023,.023,2),(.68,-1.15,.018,.018,2)],"mustard-flat","chrome-steel",1.54)
    f.path("footring","stool",[(-1.15+.181*math.cos(j*math.tau/rings),.33,.181*math.sin(j*math.tau/rings),.007) for j in range(rings+1)],"mustard-flat","chrome-steel",1.57)
    f.stack("torn-seat","stool-seat",[(.684,-1.15,.168,.168,2),(.704,-1.15,.17,.17,2),(.736,-1.15,.163,.163,2),(.745,-1.15,.127,.127,2)],"burnt-orange-flat","worn-vinyl",1.60)
    ch=decisions(("Double bass resting on its side in its open cover, with the tall adjustable stool beside it.","Kontrabass in Seitenlage in seiner offenen Hülle, daneben der hohe verstellbare Hocker."),("The flat-back outline has broad lower bouts, projecting bridge and a pair of clamped bass wheels.","Der flachbodige Korpus hat ausladende Unterbügel, einen vorspringenden Steg und ein angeklemmtes Doppelrad."),(f"{len(strings)} string lines across the bridge.",f"{len(strings)} Saitenlinien über dem Steg."),("Fine rosin dust is omitted.","Feiner Kolophoniumstaub entfällt."))
    f.write(ch,ch,{"en":"Used three-quarter orchestral double bass.","de":"Gebrauchter Dreiviertel-Orchesterkontrabass."} if s==50 else None)
if __name__=="__main__":
    bass(50,[(0,.066),(.033,.181),(.111,.284),(.211,.334),(.301,.340),(.381,.309),(.425,.266),(.442,.237),(.506,.193),(.599,.190),(.674,.223),(.691,.251),(.758,.255),(.843,.234),(.94,.173),(1.034,.077),(1.10,.037)],[-.061,-.021,.021,.061],[0,.14,.27],24)
    bass(100,[(0,.066),(.057,.227),(.16,.315),(.29,.34),(.39,.302),(.51,.19),(.60,.19),(.70,.254),(.81,.248),(.94,.173),(1.10,.037)],[-.061,-.021,.021,.061],[0,.21],20)
    bass(200,[(0,.066),(.08,.255),(.25,.34),(.39,.302),(.52,.19),(.61,.19),(.71,.255),(.83,.241),(1.10,.037)],[-.050,0,.050],[0],16)
    bass(500,[(0,.066),(.12,.29),(.26,.34),(.53,.19),(.61,.19),(.72,.255),(.85,.225),(1.10,.037)],[-.042,.042],[],12)
