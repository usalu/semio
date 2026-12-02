"""🪴 Split-leaf monstera over a ribbed stoneware pot and a coir climbing pole."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-24-study"
SLUG="potted-monstera"
BLADES=[(.50,.52,.176),(.55,.56,.191),(.52,.55,.18),(.50,.52,.167),(.46,.48,.156),(.42,.44,.144),(.38,.38,.123),(.32,.32,.102),(.30,.24,.080)]
SPLIT=[(0,-.045),(-.08,-.43),(-.032,-.69),(.18,-.97),(.29,-1),(.38,-.24),(.37,-.92),(.49,-.91),(.58,-.16),(.57,-.80),(.71,-.64),(.76,-.22),(.79,-.56),(.92,-.31),(1,0),(.88,.39),(.76,.55),(.78,.24),(.69,.75),(.57,.84),(.59,.19),(.47,.95),(.34,1),(.37,.32),(.25,.97),(.11,.87),(-.07,.59),(-.08,.32),(0,.045)]
SIMPLE=[(0,-.04),(-.07,-.48),(.06,-.83),(.25,-1),(.39,-.27),(.40,-.92),(.61,-.77),(.71,-.27),(.76,-.57),(1,0),(.79,.52),(.73,.26),(.62,.79),(.42,.94),(.43,.29),(.26,1),(.08,.85),(-.07,.53),(0,.04)]


def cheeseplant(s,show,ribs,bands):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.023,100:.018,200:.013,500:.009}[s])
    f.stack("pot-saucer","pot",[(0,0,.139,.139,2),(.013,0,.166,.166,2),(.023,0,.16,.16,2)],"brown-black","glazed-stoneware",1)
    f.stack("glazed-cylinder","pot",[(.018,0,.128,.128,2),(.253,0,.165,.165,2),(.281,0,.177,.177,2),(.309,0,.177,.177,2)],"burnt-orange-flat","glazed-stoneware",1.3)
    f.stack("compost","pot",[(.299,0,.156,.156,2),(.308,0,.157,.157,2)],"brown-black","potting-compost",1.44)
    for j,h in enumerate(bands):
        r=.132+h*.129
        f.stack("ochre-glaze-"+str(j),"pot",[(h,0,r,r,2),(h+.013,0,r+.002,r+.002,2)],"mustard-flat","glazed-stoneware",1.49)
    f.stack("coir-pole","moss-pole",[(.302,-.02,.024,.024,2),(1.4,-.02,.022,.022,2)],"brown-black","coir",1.54)
    for k,lo,hi in [("stem-1",.306,.827),("stem-2",.81,1.387)]:
        f.stack("vine-"+k,k,[(lo,.019,.019,.018,2),(hi,.022,.014,.013,2)],"mustard-flat","monstera-stem",1.65)
    for n in show:
        pet,length,width=BLADES[n-1];k=f"{n:02}";bn="blade-"+k
        f.limb("climbing-petiole-"+k,"petiole-"+k,[(0,0,.009,.009,3),(.48*pet,.003,.008,.008,3),(pet,0,.006,.007,3)],"mustard-flat","monstera-stem",2.0,slender=True)
        f.board("incised-blade-"+k,bn,[(u*length,w*width) for u,w in (SPLIT if s<=100 and n<=7 else SIMPLE)],-.002,.002,"teal-flat" if n%4 else "mustard-flat","monstera-leaf",2.1+n*.045)
        if n in ribs:
            f.board("cream-midrib-"+k,bn,[(.015,-.002),(length*.26,-.005),(length*.85,-.002),(length*.95,0),(length*.45,.004),(.015,.002)],.002,.003,"cream","monstera-leaf",2.11+n*.045,role="detail")
    if s!=500:
        for i,length in [(1,.326),(2,.50)]:
            f.limb("aerial-root-"+str(i),"aerial-root-"+str(i),[(0,0,.006,.006,2),(.44*length,-.014,.005,.005,2),(length,.013,.003,.002,2)],"burnt-orange-flat","monstera-stem",1.7,slender=True)
    ch=decisions(("Split-leaf monstera climbs a coir pole above a rust-glazed pot.","Fensterblatt klettert an einem Kokosstab über einem rostfarben glasierten Topf."),("Long petioles carry broad deeply incised heart leaves.","Lange Blattstiele tragen breite tief eingeschnittene Herzblätter."),(f"{len(show)} leaves, {len(ribs)} central ribs and {len(bands)} pot bands.",f"{len(show)} Blätter, {len(ribs)} Mittelrippen und {len(bands)} Topfringe."),("Fine vein networks are omitted.","Feine Adernetze entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Climbing monstera with deep leaf incisions and a striped ceramic pot.","de":"Kletterndes Fensterblatt mit tiefen Blatteinschnitten und gestreiftem Keramiktopf."} if s==50 else None)


if __name__=="__main__":
    cheeseplant(50,list(range(1,10)),list(range(1,10)),[.072,.098,.232,.252])
    cheeseplant(100,list(range(1,10)),[1,2,3,5,7,9],[.094,.239])
    cheeseplant(200,[1,2,3,4,5,6,7,8,9],[2,5,7],[.239])
    cheeseplant(500,[1,2,3,4,5,7,8,9],[],[])
