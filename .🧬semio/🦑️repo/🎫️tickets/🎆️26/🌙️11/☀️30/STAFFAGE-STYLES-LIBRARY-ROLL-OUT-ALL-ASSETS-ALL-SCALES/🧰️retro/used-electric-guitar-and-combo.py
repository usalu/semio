"""🎶 Six-string double-cut guitar, open-backed valve combo, hinged instrument lead and tripod."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-60-study"
def setpiece(s,body,frets,strings,vents,keys):
    f=Fig("used-electric-guitar-and-combo","🔌️appliances/used-electric-guitar-and-combo",s,pen={50:.0045,100:.0035,200:.0025,500:.0018}[s])
    def ampbox(tag,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,"amp",[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for i,x in enumerate([0,.602]):
        ampbox("combo-side-"+str(i),x,x+.018,.012,.502,-.130,.130,"teal-flat","tolex",1.17)
    for i,y in enumerate([.012,.484]):ampbox("combo-rail-"+str(i),.018,.602,y,y+.018,-.130,.130,"teal-flat","tolex",1.18)
    ampbox("cloth-grille",.018,.602,.030,.398,-.118,-.111,"mustard-flat","grille-cloth",1.24)
    ampbox("valve-control-panel",.030,.590,.398,.480,-.110,-.103,"burnt-orange-flat","steel-chassis",1.23)
    for i,x in enumerate(keys):f.orb("volume-pot-"+str(i),"amp",(x,.440,-.116),(.013,.013,.012),"brown-black","knob-plastic",1.25)
    for i,y in enumerate(vents):f.path("cloth-stripe-"+str(i),"amp",[(.026,y,-.119,.0015),(.594,y,-.119,.0015)],"burnt-orange-flat","grille-cloth",1.25)
    for i,x in enumerate([.041,.553]):
        for j,z in enumerate([-.097,.097]):ampbox("rubber-foot-"+str(i)+str(j),x,x+.026,0,.015,z-.012,z+.012,"brown-black","rubber",1.03)
    f.path("strap","amp",[(.215,.500,0,.009),(.242,.525,0,.009),(.376,.525,0,.009),(.405,.500,0,.009)],"brown-black","leather",1.25)
    for i,(lo,hi) in enumerate([(.030,.250),(.407,.484)]):ampbox("open-back-rail-"+str(i),.018,.602,lo,hi,.112,.130,"teal-flat","tolex",1.16)
    f.orb("speaker-basket","amp",(.310,.212,-.045),(.153,.153,.056),"brown-black","speaker",1.12)
    f.orb("speaker-magnet","amp",(.310,.212,.010),(.050,.050,.019),"mustard-flat","speaker",1.13)
    for i,x in enumerate([.125,.169,.207]):f.orb("power-valve-"+str(i),"amp",(x,.356,.072),(.015,.043,.015),"cream","valve-glass",1.14)
    f.slab("tolex-tear","amp",[(.003,.279),(.023,.295),(.043,.280),(.027,.255)],-.131,-.129,"burnt-orange-flat","birch-ply",1.25)
    for name,x,z in [("left",.659,-.047),("right",1.141,-.047),("back",.900,.372)]:
        f.path("tripod-"+name,"stand",[(x,.009,z,.009),(.900,.128,.095,.008)],"brown-black","stand-steel",1.12)
    f.path("stand-mast","stand",[(.900,.114,.095,.010),(.900,.915,.082,.010)],"teal-flat","stand-steel",1.14)
    f.path("neck-yoke","stand",[(.855,.926,.044,.008),(.860,.914,.082,.008),(.940,.914,.082,.008),(.945,.926,.044,.008)],"mustard-flat","foam",1.13)
    for i,x in enumerate([.812,.988]):f.path("cradle-"+str(i),"stand",[(.900,.156,.085,.007),(x,.148,.082,.008),(x,.151,-.014,.009),(x,.180,-.020,.008)],"brown-black","foam",1.15)
    def plate(tag,profile,front,back,col,mat,z):
        f.shape(kit.VIEWS,{**f.base(tag,"guitar",col,z,"body"),"kind":"poly","points":kit.pts(profile,kit.r4),"closed":True,"solid":{"kind":"extruded","sweep":"w","z0":front,"z1":back}})
        f.solid(tag,"extrude","guitar",col,mat,"body",{"profile":kit.pts(profile),"plane":"xy","from":front,"to":back})
    plate("double-cut-body",body,-.0215,.0215,"burnt-orange-flat","alder-poly",1.27)
    plate("pickguard",[(.084,-.085),(.096,-.113),(.201,-.091),(.271,-.061),(.324,-.068),(.349,-.045),(.324,-.029),(.300,.012),(.256,.039),(.227,.083),(.185,.103),(.141,.083),(.124,.041)],-.024,-.0215,"cream","pickguard-abs",1.28)
    plate("maple-neck",[(.330,-.028),(.808,-.021),(.808,.021),(.330,.028)],-.016,.014,"mustard-flat","maple-neck",1.29)
    plate("fretboard",[(.331,-.028),(.806,-.021),(.806,.021),(.331,.028)],-.023,-.016,"brown-black","rosewood",1.30)
    plate("headstock",[(.805,-.021),(.855,-.025),(.937,-.040),(.977,-.036),(.993,-.016),(.987,.010),(.965,.037),(.936,.047),(.910,.031),(.872,.027),(.835,.021),(.805,.021)],-.012,.010,"mustard-flat","maple-neck",1.30)
    for i,u in enumerate([.838,.864,.890,.916,.942,.967]):
        plate("tuner-"+str(i),[(u-.004,.025),(u-.006,.058),(u+.004,.068),(u+.010,.062),(u+.006,.032)],-.003,.006,"cream","chrome-steel",1.31)
    for i,u in enumerate([.174,.247,.315]):
        bias=-.006 if i==0 else 0
        plate("pickup-"+str(i),[(u-.008,-.035),(u+.008,-.035),(u+.008+bias,.035),(u-.008+bias,.035)],-.029,-.024,"brown-black","pickguard-abs",1.31)
    plate("vibrato-bridge",[(.132,-.036),(.173,-.036),(.173,.036),(.132,.036)],-.032,-.023,"mustard-flat","chrome-steel",1.32)
    for i,u in enumerate(frets):plate("fret-"+str(i),[(u,-.023),(u+.002,-.023),(u+.002,.023),(u,.023)],-.024,-.023,"cream","nickel-steel",1.31)
    for i,v in enumerate(strings):plate("string-"+str(i),[(.148,v-.0005),(.810,v*.72-.0005),(.810,v*.72+.0005),(.148,v+.0005)],-.033,-.032,"cream","nickel-steel",1.33)
    for i,(b,points) in enumerate([
        ("cable-1",[(.565,.436,-.171),(.527,.327,-.166),(.470,.215,-.161)]),
        ("cable-2",[(.470,.215,-.161),(.515,.094,-.149),(.588,.006,-.131)]),
        ("cable-3",[(.588,.006,-.131),(.701,.003,-.151),(.803,.003,-.137),(.908,.004,-.091)]),
        ("cable-4",[(.908,.004,-.091),(.966,.082,-.081),(1.028,.212,-.077),(1.028,.212,-.021)]),
        ("mains-cord-1",[(.075,.20,.165),(.075,.100,.168),(.075,.004,.165)]),
        ("mains-cord-2",[(.075,.004,.165),(.141,.004,.242),(.207,.005,.318),(.252,.018,.347)])]):
        f.path("lead-"+str(i),b,[(*pt,.0033 if i<4 else .004) for pt in points],"brown-black","pvc-cable",1.19)
    for shape in f.views["plan"]:
        if shape["id"]=="combo-rail-1":shape["z"]=1.24
    ch=decisions(("Used double-cut electric guitar beside a valve combo.","Gebrauchte E-Gitarre mit doppeltem Cutaway neben einem Röhrencombo."),("The instrument lead runs from the control panel to the jack through four animated sections.","Das Gitarrenkabel führt in vier animierten Abschnitten vom Bedienfeld zur Buchse."),(f"{len(strings)} string lines and {len(frets)} fret marks.",f"{len(strings)} Saitenlinien und {len(frets)} Bundmarken."),("Individual cloth fibres are omitted.","Einzelne Stofffasern entfallen."))
    f.write(ch,ch,{"en":"Used electric guitar, tripod and amplifier.","de":"Gebrauchte E-Gitarre mit Stativ und Verstärker."} if s==50 else None)
if __name__=="__main__":
    setpiece(50,[(0,-.041),(.014,-.102),(.041,-.145),(.087,-.162),(.144,-.151),(.194,-.119),(.235,-.095),(.264,-.093),(.291,-.108),(.333,-.120),(.367,-.112),(.378,-.093),(.352,-.086),(.329,-.078),(.308,-.053),(.312,-.031),(.337,-.026),(.340,.022),(.325,.044),(.317,.063),(.339,.084),(.378,.091),(.402,.104),(.390,.125),(.351,.139),(.301,.124),(.258,.106),(.231,.109),(.173,.144),(.127,.163),(.074,.155),(.029,.120),(.005,.069)],[.345,.361,.380,.400,.422,.446,.472,.500,.530,.562,.596,.632,.671,.711,.755,.790],[-.023,-.014,-.005,.005,.014,.023],[.061,.102,.143,.184,.225,.266,.307,.348,.383],[.084,.150,.216,.282,.348,.414,.480])
    setpiece(100,[(0,-.047),(.033,-.137),(.093,-.162),(.159,-.146),(.241,-.094),(.276,-.096),(.332,-.119),(.377,-.101),(.345,-.085),(.308,-.052),(.335,-.026),(.341,.024),(.317,.061),(.341,.084),(.400,.104),(.385,.128),(.348,.137),(.259,.105),(.218,.116),(.135,.162),(.074,.155),(.022,.110)],[.350,.383,.423,.473,.530,.597,.670,.755],[-.023,-.014,-.005,.005,.014,.023],[.076,.141,.205,.270,.334,.382],[.084,.152,.220,.288,.356,.424,.492])
    setpiece(200,[(0,-.048),(.036,-.139),(.098,-.161),(.164,-.143),(.244,-.093),(.333,-.118),(.373,-.102),(.308,-.051),(.338,-.025),(.341,.026),(.319,.060),(.399,.104),(.383,.128),(.346,.136),(.252,.105),(.143,.160),(.075,.155),(.017,.098)],[.372,.431,.505,.597,.710],[-.021,-.007,.007,.021],[.091,.186,.281,.373],[.092,.189,.286,.383,.480])
    setpiece(500,[(0,-.052),(.043,-.144),(.105,-.160),(.247,-.091),(.333,-.117),(.368,-.101),(.309,-.052),(.339,-.024),(.341,.026),(.320,.059),(.396,.104),(.375,.131),(.345,.135),(.249,.105),(.139,.161),(.068,.150)], [.398,.545,.712],[-.018,.018],[.121,.243,.365],[.107,.231,.355,.479])
