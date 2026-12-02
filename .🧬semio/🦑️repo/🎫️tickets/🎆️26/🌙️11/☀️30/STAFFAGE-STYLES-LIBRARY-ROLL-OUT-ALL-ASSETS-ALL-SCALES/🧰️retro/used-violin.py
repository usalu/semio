"""🎻 Open oblong student case with a worn violin, brazilwood bow and shoulder sling."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-51-study"
def violin(s,edge,strap,strings,wear):
    f=Fig("used-violin","🪑️objects/used-violin",s,pen={50:.004,100:.0035,200:.003,500:.003}[s])
    def symmetric(edge):return [(x,-z) for x,z in edge]+[(x,z) for x,z in reversed(edge)]
    case=symmetric([(0,.108),(.014,.1225),(.786,.1225),(.80,.108)])
    f.board("plywood-base","case",case,-.08,-.067,"burnt-orange-flat","covered-plywood",1.01)
    f.board("velvet-bed","case",[(.4+(x-.4)*.97,z*.93) for x,z in case],-.067,-.058,"teal-flat","velvet-lining",1.04)
    for i,((x,z),(xx,zz)) in enumerate(zip(case,case[1:]+case[:1])):
        wall=[(x,z),(xx,zz),(.4+(xx-.4)*.974,zz*.936),(.4+(x-.4)*.974,z*.936)]
        f.board("case-rim-"+str(i),"case",wall,-.067,0,"burnt-orange-flat","leathercloth-scuffed",1.08)
    f.limb("lid-shell","lid",[(0,.1225,.109,.005,8,.040),(.013,.1225,.1225,.005,8,.040),(.787,.1225,.1225,.005,8,.040),(.80,.1225,.109,.005,8,.040)],"teal-flat","covered-plywood",1.12)
    f.limb("lid-velvet","lid",[(.014,.1225,.095,.002,8,.033),(.025,.1225,.111,.002,8,.033),(.775,.1225,.111,.002,8,.033),(.786,.1225,.095,.002,8,.033)],"mustard-flat","velvet-lining",1.13)
    f.path("webbing","strap",strap,"brown-black","pp-webbing",1.15)
    outline=symmetric(edge)
    f.board("maple-ribs","violin",outline,-.031,0,"burnt-orange-flat","maple-flamed",1.24)
    f.board("spruce-top","violin",outline,0,.0165,"mustard-flat","spruce-top-aged",1.26)
    f.board("rubbed-neck","violin",[(.346,-.018),(.398,-.014),(.497,-.01),(.500,.01),(.398,.014),(.346,.018)],-.010,.015,"cream","maple-bare-worn",1.28)
    f.board("ebony-board","violin",[(.239,-.019),(.504,-.01),(.504,.01),(.239,.019)],.017,.030,"brown-black","ebony",1.30)
    f.board("pegbox","violin",[(.494,-.01),(.558,-.018),(.575,-.012),(.574,.012),(.558,.018),(.494,.01)],-.010,.010,"burnt-orange-flat","maple-flamed",1.32)
    f.orb("scroll","violin",(.282,.059,0),(.018,.021,.014),"mustard-flat","maple-flamed",1.34)
    for i,x in enumerate([.212,.224,.239,.251]):
        sign=1 if i%2 else -1
        f.path("peg-"+str(i),"violin",[(x,.061,0,.003),(x,.061,sign*.028,.003)],"brown-black","ebony",1.33)
        f.orb("peg-end-"+str(i),"violin",(x,.061,sign*.030),(.006,.007,.003),"brown-black","ebony",1.34)
    f.board("tailpiece","violin",[(.012,-.006),(.097,-.015),(.097,.015),(.012,.006)],.018,.027,"brown-black","ebony",1.36)
    f.orb("chin-cup","violin",(-.268,.079,.034),(.035,.010,.038),"brown-black","ebony",1.38)
    f.board("bridge","violin",[(.160,-.0207),(.164,-.0207),(.164,.0207),(.160,.0207)],.016,.0477,"cream","maple-bridge",1.39)
    for i,z in enumerate(strings):
        f.path("string-"+str(i),"violin",[(-.201,.087,z*.80,.0006),(-.131,.107,z,.0006),(.207,.090,z*.52,.0006)],"cream","string-steel",1.42,slender=True)
    for i,sign in enumerate([-1,1]):
        f.path("soundhole-"+str(i),"violin",[(-.165,.077,sign*.043,.0028),(-.152,.077,sign*.040,.0014),(-.125,.077,sign*.049,.0017),(-.113,.077,sign*.047,.0028)],"brown-black","spruce-top-aged",1.37)
    f.path("brazilwood-bow","bow",[(-.371,.296,.174,.0035),(-.181,.290,.175,.0032),(.083,.290,.175,.0027),(.321,.297,.178,.0023),(.349,.298,.179,.002)],"burnt-orange-flat","brazilwood",1.46)
    f.path("horsehair","bow",[(-.331,.280,.173,.0018),(.346,.281,.176,.0018)],"cream","horsehair",1.47)
    f.orb("frog","bow",(-.337,.287,.174),(.021,.008,.005),"brown-black","ebony",1.49)
    if wear:
        f.board("worn-shoulder","violin",[(.263,-.072),(.294,-.067),(.316,-.052),(.297,-.057),(.268,-.067)],.0165,.017,"cream","maple-bare-worn",1.37)
        f.path("silver-winding","bow",[(-.303,.294,.174,.004),(-.271,.293,.174,.004)],"cream","winding-silver",1.48)
    ch=decisions(("Student violin, long brazilwood bow and rectangular case with a loose shoulder sling.","Schülergeige, langer Brasilholzbogen und Rechteckkoffer mit losem Schultergurt."),("The spruce belly sits above maple ribs beneath a black chinrest.","Die Fichtendecke liegt auf Ahornzargen unter einem schwarzen Kinnhalter."),(f"{len(strings)} string lines across the bridge.",f"{len(strings)} Saitenlinien über dem Steg."),("Fine velvet pile is omitted.","Einzelne Samtfasern entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Student violin with open case and loose shoulder strap.","de":"Schülergeige mit offenem Etui und losem Schultergurt."} if s==50 else None)
if __name__=="__main__":
    violin(50,[(0,.022),(.012,.058),(.039,.088),(.091,.104),(.131,.098),(.153,.082),(.167,.077),(.179,.060),(.210,.059),(.231,.078),(.244,.085),(.282,.082),(.316,.063),(.344,.027),(.356,.012)],[(-.37,.063,-.123,.012),(-.376,.024,-.23,.011),(-.359,.015,-.446,.012),(-.253,.015,-.607,.013),(-.097,.015,-.672,.013),(0,.015,-.675,.013),(.166,.015,-.656,.013),(.302,.016,-.552,.012),(.371,.024,-.365,.012),(.371,.065,-.129,.011)],[-.012,-.004,.004,.012],True)
    violin(100,[(0,.021),(.018,.068),(.075,.102),(.118,.102),(.16,.080),(.181,.059),(.209,.059),(.244,.085),(.283,.081),(.321,.058),(.356,.012)],[(-.37,.064,-.123,.012),(-.376,.020,-.27,.012),(-.351,.015,-.46,.012),(-.246,.015,-.612,.013),(-.067,.015,-.675,.013),(.17,.015,-.651,.013),(.32,.016,-.518,.012),(.371,.024,-.352,.012),(.371,.065,-.129,.012)],[-.012,-.004,.004,.012],True)
    violin(200,[(0,.023),(.037,.086),(.100,.104),(.152,.082),(.182,.059),(.210,.059),(.251,.085),(.291,.079),(.356,.013)],[(-.37,.063,-.123,.012),(-.374,.022,-.31,.012),(-.345,.015,-.484,.012),(-.220,.015,-.629,.013),(-.054,.015,-.675,.013),(.173,.015,-.65,.013),(.322,.016,-.51,.012),(.371,.022,-.322,.012),(.371,.065,-.129,.012)],[-.011,0,.011],False)
    violin(500,[(0,.023),(.059,.098),(.111,.104),(.185,.059),(.209,.059),(.255,.085),(.291,.079),(.356,.012)],[(-.37,.063,-.123,.012),(-.374,.021,-.34,.012),(-.321,.015,-.530,.013),(-.18,.015,-.647,.013),(-.02,.015,-.675,.013),(.19,.015,-.64,.013),(.335,.017,-.49,.012),(.371,.021,-.31,.012),(.371,.065,-.129,.012)],[-.010,.010],False)
