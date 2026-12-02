"""🖥️ Tilted twenty-four-inch display with a sculpted pedestal and two hanging leads."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-55-study"
def monitor(s,base,vents,leads):
    f=Fig("desktop-monitor","🔌️appliances/desktop-monitor",s,pen={50:.004,100:.003,200:.002,500:.0015}[s])
    f.board("baseplate","base",[(x+.096,z) for x,z in base],0,.0122,"burnt-orange-flat","stand-plastic",1.01)
    f.stack("stem","neck",[(.012,-.069,.018,.039,6),(.038,-.073,.016,.039,6),(.158,-.073,.014,.026,5),(.254,-.066,.014,.028,5)],"mustard-flat","stand-plastic",1.05)
    f.path("tilt-hinge","neck",[(-.062,.250,-.058,.012),(-.062,.250,.058,.012)],"brown-black","housing-plastic",1.08)
    f.slab("rear-housing","panel",[(-.060,.406),(-.041,.411),(-.014,.091),(-.031,.089),(-.056,.120),(-.066,.240)],-.270,.270,"burnt-orange-flat","housing-plastic",1.12)
    f.slab("bezel","panel",[(-.042,.4109),(-.034,.410),(-.0054,.089),(-.014,.0883)],-.270,.270,"brown-black","bezel-plastic",1.14)
    f.slab("screen","panel",[(-.034,.403),(-.032,.403),(-.0068,.108),(-.009,.107)],-.2635,.2635,"teal-flat","display-glass",1.16)
    for i,z in enumerate(vents):
        f.path("vent-"+str(i),"panel",[(-.062,.260,z,.002),(-.062,.315,z,.002)],"brown-black","housing-plastic",1.18)
    f.orb("power-led","panel",(-.0065,.098,.246),(.0015,.0018,.003),"mustard-flat","bezel-plastic",1.19)
    for i,(z,x) in enumerate(leads):
        f.path("lead-"+str(i),"panel",[(-.054,.182,z,.003),(-.076,.151,z,.003),(-.077,.091,z*.84,.003),(-.070,.057,z*.66,.003),(-.066,.019,z*.66,.003),(x,.016,z*.66,.003)],"brown-black","rubber-foot",1.07)
    for shape in f.views["front"]:
        if shape["id"].startswith("vent-"):shape["z"]=1.13
    ch=decisions(("Tilted glass display, pedestal and two rear connections.","Geneigter Glasbildschirm, Standfuß und zwei rückseitige Anschlüsse."),("The teal screen is held in a narrow dark bezel above its amber pedestal.","Der türkise Bildschirm sitzt in schmalem, dunklem Rahmen über ockerfarbenem Standfuß."),(f"{len(vents)} rear ventilation slits.",f"{len(vents)} rückseitige Lüftungsschlitze."),("Panel pixels are omitted.","Einzelne Bildpunkte entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Desktop monitor on a pedestal.","de":"Desktopmonitor mit Standfuß."} if s==50 else None)
if __name__=="__main__":
    monitor(50,[(-.0955,-.091),(-.078,-.118),(-.042,-.125),(.063,-.125),(.106,-.112),(.1135,-.087),(.1135,.087),(.106,.112),(.063,.125),(-.042,.125),(-.078,.118),(-.0955,.091)],[-.156,-.123,-.090,-.057,.057,.090,.123,.156],[(-.058,-.094),(.058,-.094)])
    monitor(100,[(-.0955,-.090),(-.069,-.121),(.061,-.125),(.1135,-.093),(.1135,.093),(.061,.125),(-.069,.121),(-.0955,.090)],[-.143,-.081,.081,.143],[(-.058,-.094),(.058,-.094)])
    monitor(200,[(-.0955,-.088),(-.066,-.125),(.060,-.125),(.1135,-.093),(.1135,.093),(.060,.125),(-.066,.125),(-.0955,.088)],[-.113,.113],[(-.058,-.094),(.058,-.094)])
    monitor(500,[(-.0955,-.086),(-.057,-.125),(.058,-.125),(.1135,-.090),(.1135,.090),(.058,.125),(-.057,.125),(-.0955,.086)],[],[(-.052,-.094)])
