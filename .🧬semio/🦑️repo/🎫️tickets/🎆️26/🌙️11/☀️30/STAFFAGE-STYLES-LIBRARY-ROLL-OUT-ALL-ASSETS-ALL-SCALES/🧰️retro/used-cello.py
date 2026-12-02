"""🎻 Full-size cello, bow and endpin stop in a hinged wheeled hard case."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-45-study"
def cello(s,edges,body,clasps,strings):
    f=Fig("used-cello","🪑️objects/used-cello",s,pen={50:.010,100:.008,200:.006,500:.004}[s])
    def symmetric(edge):return [(y,-w) for y,w in edge]+[(y,w) for y,w in reversed(edge)]
    def yz(tag,bone,profile,x0,x1,c,m,order):
        x,y,z=f.rest[bone]["o"]
        f.board(tag,bone,[(h-y,w-z) for h,w in profile],x-x1,x-x0,c,m,order)
    case=symmetric(edges)
    yz("back-shell","case",case,-.145,-.138,"burnt-orange-flat","abs-eps",1.01)
    yz("lid-shell","case-lid",case,.136,.145,"teal-flat","abs-eps",1.88)
    for i,((y,z),(h,w)) in enumerate(zip(case,case[1:]+case[:1])):
        wall=[(y,z),(h,w),(.68+(h-.68)*.982,w*.966),(.68+(y-.68)*.982,z*.966)]
        yz("rear-lip-"+str(i),"case",wall,-.14,-.048,"burnt-orange-flat","abs-eps",1.11)
        yz("lid-lip-"+str(i),"case-lid",wall,-.048,.140,"teal-flat","abs-eps",1.90)
    for i,z in enumerate([-.10,.10]):
        f.orb("trolley-wheel-"+str(i),"case-wheels",(-.112,.032,z),(.032,.032,.012),"brown-black","pu-wheel",1.32)
        f.path("webbing-"+str(i),"case",[(-.143,.21,z,.012),(-.157,.44,z*.90,.014),(-.157,.76,z*.65,.014),(-.144,1.04,z*.48,.012)],"mustard-flat","webbing",1.36)
    f.path("side-handle","case",[(-.048,.542,-.223,.012),(-.048,.565,-.237,.012),(-.048,.677,-.237,.012),(-.048,.698,-.221,.012)],"brown-black","rubber-grip",1.96)
    for i,(y,z) in enumerate(clasps):
        f.orb("silver-catch-"+str(i),"case-lid",(-.043,y,z),(.018,.021,.009),"mustard-flat","nickel-steel",1.98)
    outline=symmetric(body)
    yz("maple-ribs","cello",outline,-.132,.030,"burnt-orange-flat","maple-varnish",1.40)
    yz("spruce-belly","cello",outline,.029,.036,"mustard-flat","spruce-varnish",1.43)
    yz("neck","cello",[(.765,-.044),(.86,-.03),(1.116,-.021),(1.116,.021),(.86,.03),(.765,.044)],-.099,-.044,"burnt-orange-flat","maple-varnish",1.46)
    yz("fingerboard","cello",[(.482,-.036),(1.116,-.018),(1.116,.018),(.482,.036)],.038,.052,"brown-black","ebony",1.48)
    yz("pegbox","cello",[(1.105,-.020),(1.223,-.027),(1.265,-.018),(1.27,.018),(1.223,.027),(1.105,.020)],-.091,-.042,"burnt-orange-flat","maple-varnish",1.49)
    f.orb("scroll","cello",(-.063,1.265,0),(.035,.036,.023),"mustard-flat","maple-varnish",1.52)
    for i,y in enumerate([1.13,1.16,1.19,1.22]):
        sign=-1 if i%2 else 1
        f.path("peg-"+str(i),"cello",[(-.068,y,0,.005),(-.068,y,sign*.044,.006)],"brown-black","ebony",1.54)
        f.orb("tuning-knob-"+str(i),"cello",(-.068,y,sign*.049),(.012,.013,.008),"brown-black","ebony",1.55)
    yz("tailpiece","cello",[(.088,-.010),(.25,-.032),(.308,-.030),(.311,.030),(.25,.032),(.088,.010)],.040,.085,"brown-black","ebony",1.56)
    yz("bridge","cello",[(.423,-.047),(.430,-.044),(.430,.044),(.423,.047)],.038,.123,"cream","maple-bridge",1.60)
    for i,z in enumerate(strings):
        f.path("string-"+str(i),"cello",[(.084,.300,z*.9,.001),(.125,.428,z,.001),(.054,1.114,z*.54,.001)],"cream","steel-string",1.62,slender=True)
    for i,sign in enumerate([-1,1]):
        f.path("f-hole-"+str(i),"cello",[(.038,.360,sign*.101,.006),(.038,.378,sign*.095,.003),(.038,.436,sign*.116,.004),(.038,.457,sign*.109,.006)],"brown-black","spruce-bare",1.58)
    f.path("endpin","endpin",[(-.048,.035,0,.005),(-.048,.106,0,.007)],"mustard-flat","endpin-steel",1.45)
    f.stack("stop-disc","stopper",[(.014,-.048,.0425,.0425,2),(.031,-.048,.042,.042,2)],"brown-black","rosewood",1.48)
    f.path("bow-stick","bow",[(.091,.184,.146,.004),(.098,.416,.116,.005),(.103,.665,.079,.004),(.095,.902,.045,.004)],"burnt-orange-flat","pernambuco",1.68)
    f.path("bow-hair","bow",[(.081,.211,.144,.003),(.081,.896,.048,.003)],"cream","horsehair",1.69)
    f.orb("frog","bow",(.085,.232,.140),(.012,.030,.007),"brown-black","ebony",1.70)
    for i,(y,z) in enumerate([(.212,-.116),(.759,.086)]):
        yz("case-stripe-"+str(i),"case-lid",[(y,z),(y+.059,z+.009),(y+.149,z+.070),(y+.074,z+.055)],.145,.1455,"mustard-flat","abs-eps",1.93)
    ch=decisions(("Cello in a fitted wheeled hard case with hinged lid, bow and endpin stop.","Cello im passgenauen Rollenkoffer mit Klappdeckel, Bogen und Stachelhalter."),("The spruce body pinches into deep C-bouts below the ebony fingerboard and carved scroll.","Der Fichtenkorpus zieht sich unter Ebenholzgriffbrett und Schnecke zu tiefen C-Bügeln ein."),(f"{len(strings)} string marks remain on the bridge.",f"{len(strings)} Saitenlinien bleiben auf dem Steg."),("Individual hairs in the bow ribbon are omitted.","Einzelne Bogenhaare entfallen."))
    f.write(ch,ch,{"en":"Used cello in a wheeled shell case.","de":"Gebrauchtes Cello im Rollenschalenkoffer."} if s==50 else None)
if __name__=="__main__":
    cello(50,[(.006,.095),(.055,.185),(.14,.223),(.26,.235),(.43,.227),(.55,.193),(.68,.203),(.79,.165),(.89,.073),(1.22,.046),(1.31,.050),(1.361,.027)],[(.072,.068),(.103,.15),(.175,.205),(.26,.220),(.32,.213),(.385,.182),(.397,.165),(.446,.135),(.518,.135),(.557,.168),(.571,.181),(.64,.180),(.704,.157),(.756,.111),(.80,.046),(.827,.026)],[(.23,.235),(.64,.200),(.82,.148)],[-.029,-.010,.010,.029])
    cello(100,[(.006,.095),(.066,.191),(.18,.230),(.30,.235),(.55,.193),(.68,.203),(.80,.159),(.90,.069),(1.30,.050),(1.361,.027)],[(.072,.068),(.113,.17),(.21,.215),(.28,.22),(.385,.180),(.45,.136),(.52,.136),(.57,.181),(.66,.177),(.75,.122),(.827,.026)],[(.23,.235),(.64,.200)],[-.029,-.010,.010,.029])
    cello(200,[(.006,.095),(.08,.205),(.26,.235),(.54,.194),(.67,.202),(.90,.069),(1.31,.050),(1.361,.027)],[(.072,.068),(.17,.205),(.27,.22),(.45,.136),(.52,.136),(.59,.181),(.69,.164),(.827,.026)],[(.23,.235)],[-.025,0,.025])
    cello(500,[(.006,.095),(.11,.216),(.26,.235),(.60,.198),(.73,.184),(.90,.069),(1.361,.027)],[(.072,.068),(.20,.218),(.29,.215),(.47,.136),(.60,.180),(.70,.151),(.827,.026)],[],[-.020,.020])
