"""🎻 Sixteen-inch viola with a repaired lower bout in an open dart-shaped case."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-50-study"
def viola(s,caseEdge,bodyEdge,strings,repairs):
    f=Fig("used-viola","🪑️objects/used-viola",s,pen={50:.009,100:.007,200:.005,500:.004}[s])
    def symmetric(edge):return [(x,-z) for x,z in edge]+[(x,z) for x,z in reversed(edge)]
    def plate(tag,b,outline,lo,hi,c,m,order):
        p=[f.loc(b,(x,lo,z)) for x,z in outline]
        v1=f.loc(b,(outline[0][0],hi,outline[0][1]))[1]
        f.board(tag,b,[(q[0],q[2]) for q in p],min(p[0][1],v1),max(p[0][1],v1),c,m,order)
    edge=symmetric(caseEdge)
    plate("dart-case-floor","case",edge,0,.012,"burnt-orange-flat","case-shell",1.01)
    plate("velour-bed","case",[(.40+(x-.40)*.977,z*.944) for x,z in edge],.012,.018,"teal-flat","velour",1.06)
    plate("lid-fabric","lid",edge,.140,.150,"teal-flat","case-fabric",1.19)
    plate("lid-lining","lid",[(.40+(x-.40)*.977,z*.944) for x,z in edge],.137,.140,"mustard-flat","velour",1.17)
    for i,((x,z),(xx,zz)) in enumerate(zip(edge,edge[1:]+edge[:1])):
        wall=[(x,z),(xx,zz),(.40+(xx-.40)*.980,zz*.947),(.40+(x-.40)*.980,z*.947)]
        plate("case-wall-"+str(i),"case",wall,.012,.092,"burnt-orange-flat","case-fabric",1.11)
        plate("lid-wall-"+str(i),"lid",wall,.092,.140,"teal-flat","case-shell",1.22)
    f.path("handle","case",[(.270,.054,.112,.006),(.296,.055,.139,.007),(.395,.055,.139,.007),(.426,.054,.105,.006)],"brown-black","leather",1.24)
    outline=symmetric(bodyEdge)
    plate("maple-back","viola",outline,.019,.038,"burnt-orange-flat","maple",1.31)
    plate("ribs","viola",outline,.037,.076,"burnt-orange-flat","maple",1.32)
    plate("spruce-belly","viola",outline,.075,.092,"mustard-flat","spruce",1.34)
    neck=[(.416,-.024),(.457,-.017),(.60,-.012),(.610,-.011),(.610,.011),(.60,.012),(.457,.017),(.416,.024)]
    plate("maple-neck","viola",neck,.054,.083,"burnt-orange-flat","maple",1.36)
    plate("fingerboard","viola",[(.289,-.023),(.605,-.012),(.605,.012),(.289,.023)],.085,.102,"brown-black","ebony",1.39)
    plate("pegbox","viola",[(.597,-.011),(.682,-.017),(.702,-.012),(.702,.012),(.682,.017),(.597,.011)],.046,.072,"burnt-orange-flat","maple",1.41)
    f.orb("scroll","viola",(.698,.050,0),(.019,.022,.0135),"mustard-flat","maple",1.43)
    for j,x in enumerate([.623,.642,.659,.676]):
        sign=-1 if j%2 else 1
        f.path("peg-"+str(j),"viola",[(x,.061,0,.003),(x,.061,sign*.028,.003)],"brown-black","ebony",1.45)
        f.orb("peg-button-"+str(j),"viola",(x,.061,sign*.030),(.007,.008,.003),"brown-black","ebony",1.46)
    plate("tailpiece","viola",[(.068,-.007),(.168,-.020),(.170,.020),(.068,.007)],.094,.109,"brown-black","ebony",1.41)
    f.orb("chin-cup","viola",(.082,.092,.064),(.045,.013,.040),"brown-black","ebony",1.44)
    plate("bridge","viola",[(.236,-.024),(.240,-.024),(.240,.024),(.236,.024)],.092,.1315,"cream","maple",1.46)
    for j,z in enumerate(strings):
        f.path("string-"+str(j),"viola",[(.157,.110,z*.81,.0006),(.238,.1315,z,.0006),(.604,.102,z*.49,.0006)],"cream","string-steel",1.48,slender=True)
    for j,sign in enumerate([-1,1]):
        f.path("soundhole-"+str(j),"viola",[(.197,.094,sign*.047,.003),(.211,.094,sign*.043,.0018),(.246,.094,sign*.061,.002),(.26,.094,sign*.058,.003)],"brown-black","spruce",1.45)
    f.path("bow-stick","bow-stroke",[(.046,.118,-.051,.004),(.257,.125,-.038,.003),(.521,.127,-.022,.003),(.761,.119,-.007,.003)],"burnt-orange-flat","pernambuco",1.54)
    f.path("bow-hair","bow-stroke",[(.077,.109,-.049,.002),(.758,.112,-.007,.002)],"cream","horsehair",1.55)
    f.orb("bow-frog","bow-stroke",(.082,.114,-.049),(.019,.007,.006),"brown-black","ebony",1.56)
    if repairs:
        f.path("retouched-crack","viola",[(.082,.094,-.054,.001),(.113,.094,-.056,.001),(.158,.094,-.051,.001)],"burnt-orange-flat","spruce",1.43)
    ch=decisions(("Sixteen-inch viola and a full-length bow in a fitted dart case.","Sechzehnzoll-Bratsche und langer Bogen in einem spitz zulaufenden Etui."),("The instrument has distinct C-bouts, an offset chinrest and a maple scroll beneath the hinged bow compartment.","Das Instrument hat deutliche C-Bügel, einen seitlichen Kinnhalter und eine Ahornschnecke unter dem klappbaren Bogenfach."),(f"{len(strings)} string lines across the bridge.",f"{len(strings)} Saitenlinien über dem Steg."),("Fine rosin dust is omitted.","Feiner Kolophoniumstaub entfällt."))
    f.write(ch if s!=500 else None,ch,{"en":"Used orchestral viola in a dart-shaped case.","de":"Gebrauchte Orchesterbratsche im Formetui."} if s==50 else None)
if __name__=="__main__":
    viola(50,[(0,.046),(.019,.091),(.055,.122),(.102,.135),(.174,.134),(.286,.123),(.405,.105),(.565,.079),(.744,.049),(.784,.040),(.80,.021)],[(.046,.025),(.061,.067),(.087,.096),(.124,.114),(.166,.118),(.193,.107),(.210,.096),(.219,.085),(.237,.070),(.267,.069),(.287,.083),(.297,.097),(.327,.100),(.367,.092),(.404,.069),(.433,.032),(.452,.015)],[-.017,-.006,.006,.017],True)
    viola(100,[(0,.046),(.032,.107),(.102,.135),(.174,.134),(.405,.105),(.744,.049),(.80,.021)],[(.046,.025),(.072,.081),(.124,.114),(.166,.118),(.212,.093),(.24,.07),(.267,.069),(.299,.098),(.347,.099),(.407,.065),(.452,.015)],[-.017,-.006,.006,.017],True)
    viola(200,[(0,.046),(.047,.119),(.122,.135),(.405,.105),(.744,.049),(.80,.021)],[(.046,.025),(.09,.097),(.151,.118),(.211,.094),(.244,.069),(.267,.069),(.31,.10),(.365,.092),(.452,.015)],[-.014,0,.014],False)
    viola(500,[(0,.046),(.054,.122),(.142,.135),(.405,.105),(.80,.021)],[(.046,.025),(.10,.104),(.157,.118),(.249,.069),(.269,.069),(.324,.10),(.369,.09),(.452,.015)],[-.012,.012],False)
