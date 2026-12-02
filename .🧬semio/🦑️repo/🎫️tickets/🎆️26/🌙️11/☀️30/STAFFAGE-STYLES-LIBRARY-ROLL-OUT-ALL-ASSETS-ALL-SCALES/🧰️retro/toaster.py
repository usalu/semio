"""🍞 Twin-slot chrome toaster with a lowering carriage, removable crumb tray and two slices."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-59-study"
def toast(s,body,sliceEdge,crumbs):
    f=Fig("toaster","🔌️appliances/toaster",s,pen={50:.002,100:.0015,200:.001,500:.0008}[s])
    def top(tag,x0,x1,z0,z1,y0,y1,c,mat,ord):
        f.board(tag,"base",[(x0,z0),(x1,z0),(x1,z1),(x0,z1)],y0,y1,c,mat,ord)
    for k,x in [("left",-.092),("right",.092)]:top("foot-"+k,x-.014,x+.014,-.062,.062,0,.015,"brown-black","rubber-foot",1.01)
    f.stack("base-pan","base",[(.010,0,.122,.073,7),(.016,0,.127,.079,7),(.030,0,.127,.079,7)],"teal-flat","pp-black",1.05)
    f.stack("chrome-body","base",body,"mustard-flat","chrome-steel",1.09)
    f.stack("crown","base",[(.175,0,.123,.074,6),(.181,0,.117,.069,6),(.188,0,.100,.063,6)],"cream","chrome-steel",1.12)
    for k,sg in [("near",-1),("far",1)]:
        z=sg*.033
        top("slot-"+k,-.084,.078,z-.013,z+.013,.187,.1885,"brown-black","mica-steel",1.14)
        f.slab("slice-"+k,"slices",sliceEdge,z-.0065,z+.0065,"burnt-orange-flat","bread-crust",1.16)
        f.slab("crumb-"+k,"slices",[(x*.93,y-.004) for x,y in sliceEdge],z-.0067,z+.0067,"mustard-flat","bread-crust",1.17)
        for j,(x,y) in enumerate(crumbs):f.orb("pore-"+k+str(j),"slices",(x,y,z-.0068),(.002,.0017,.00045),"burnt-orange-flat","bread-crust",1.19)
    f.run("lever","lever",[(.128,.14,.006,.014,5),(.148,.14,.0085,.020,5),(.150,.14,.005,.017,5)],"teal-flat","pp-black",1.21)
    f.run("dial","dial",[(.132,.056,.016,.016,2),(.146,.056,.015,.015,2)],"brown-black","pp-black",1.22)
    f.path("dial-marker","dial",[(.146,.057,0,.0013),(.146,.066,.005,.0013)],"mustard-flat","pp-black",1.24)
    f.path("base-flex","base",[(-.119,.021,-.077,.0038),(-.132,.010,-.076,.0038),(-.136,.0038,-.060,.0038),(-.136,.0038,.052,.0038)],"brown-black","pp-black",1.06)
    ch=decisions(("Two-slice toaster with shared carriage and side lever.","Doppelschlitztoaster mit gemeinsamem Schlitten und seitlichem Hebel."),("Two crusts protrude through the cream crown above the ochre shell.","Zwei Brotrinden ragen aus den Schlitzen über der ockerfarbenen Hülle."),(f"{len(crumbs)} crumb marks per slice.",f"{len(crumbs)} Krumenmarken je Scheibe."),("Fine chrome reflections are omitted.","Feine Chromreflexe entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Two-slice chrome toaster.","de":"Verchromter Doppelschlitztoaster."} if s==50 else None)
if __name__=="__main__":
    toast(50,[(.028,0,.123,.077,6),(.044,0,.133,.085,6),(.130,0,.134,.085,6),(.162,0,.128,.081,6),(.176,0,.121,.073,6)],[(-.0685,.085),(.0485,.085),(.0485,.178),(.045,.191),(.031,.198),(.014,.200),(-.004,.197),(-.019,.200),(-.038,.198),(-.060,.192),(-.0685,.182)],[(-.041,.190),(-.012,.192),(.019,.192)])
    toast(100,[(.028,0,.123,.077,6),(.050,0,.134,.085,6),(.145,0,.132,.084,6),(.176,0,.121,.073,6)],[(-.0685,.085),(.0485,.085),(.0485,.180),(.039,.194),(.016,.200),(-.005,.197),(-.029,.200),(-.059,.192),(-.0685,.181)],[(-.035,.190),(.015,.192)])
    toast(200,[(.028,0,.123,.077,6),(.061,0,.134,.085,6),(.146,0,.131,.083,6),(.176,0,.121,.073,6)],[(-.0685,.085),(.0485,.085),(.0485,.182),(.032,.197),(.012,.200),(-.009,.197),(-.035,.200),(-.062,.190),(-.0685,.180)],[])
    toast(500,[(.028,0,.123,.077,5),(.069,0,.134,.085,5),(.148,0,.131,.083,5),(.176,0,.121,.073,5)],[(-.0685,.085),(.0485,.085),(.0485,.181),(.025,.200),(-.010,.197),(-.039,.200),(-.0685,.180)],[])
