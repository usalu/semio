"""🔥 Reclaimed enamel-jacketed boiler with blank burner door, cleaning hatch and rear flue."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-71-study"
def boiler(s,dials,bolts,ribs):
    f=Fig("used-cast-iron-sectional-boiler","🧱️components/used-cast-iron-sectional-boiler",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for j,z in enumerate([-.27,.17]):
        box("timber-"+str(j),"bearers",-.02,.98,0,.1,z,z+.10,"mustard-flat","softwood",1.01)
        box("channel-"+str(j),"boiler",.12,.88,.10,.15,z+.024,z+.065,"teal-flat","steel",1.02)
    box("enamel-jacket","boiler",.1,.9,.15,.95,-.31,.31,"burnt-orange-flat","painted-steel",1.11)
    for j,x in enumerate(ribs):box("side-seam-"+str(j),"boiler",x,x+.006,.16,.94,-.311,-.309,"mustard-flat","painted-steel",1.12)
    f.slab("slope-panel","boiler",[(.70,.95),(.90,.95),(.90,.976),(.746,1.05),(.70,1.05)],-.30,.30,"mustard-flat","painted-steel",1.15)
    for j,z in enumerate(dials):f.run("empty-socket-"+str(j),"boiler",[(.811,1.015,.019,.019,2),(.822,1.014,.016,.018,2)],"teal-flat","steel",1.17,zc=z)
    f.run("cast-burner-door","boiler",[(.90,.70,.18,.20,9),(.953,.70,.176,.198,9),(.96,.70,.168,.192,9)],"teal-flat","cast-iron",1.15)
    f.run("burner-blank","boiler",[(.96,.70,.12,.12,2),(.972,.70,.119,.119,2)],"mustard-flat","steel",1.16)
    for j,(z,y) in enumerate(bolts):f.run("blank-bolt-"+str(j),"boiler",[(.972,y,.012,.012,4),(.98,y,.011,.011,4)],"teal-flat","steel",1.17,zc=z)
    box("cleanout","boiler",.90,.93,.20,.34,-.20,.20,"teal-flat","cast-iron",1.15)
    for j,y in enumerate([.56,.80]):box("door-hinge-"+str(j),"boiler",.92,.95,y,y+.04,.20,.23,"mustard-flat","cast-iron",1.16)
    f.run("inspection-plug","boiler",[(.96,.85,.020,.020,2),(.975,.85,.018,.018,2)],"mustard-flat","brass",1.18,zc=-.15)
    f.run("flue-collar","boiler",[(-.03,.78,.075,.075,2),(.10,.78,.075,.075,2)],"teal-flat","flue-steel",1.10)
    f.path("flow-nozzle","boiler",[(.22,.95,.15,.021),(.22,1.016,.15,.022)],"mustard-flat","brass",1.17)
    f.run("return-nozzle","boiler",[(.045,.30,.022,.022,2),(.10,.30,.021,.021,2)],"mustard-flat","brass",1.14,zc=-.15)
    box("plate","boiler",.16,.30,.80,.88,-.3115,-.310,"cream","aluminium",1.16)
    for j,x in enumerate([.30,.61]):f.slab("lifting-tab-"+str(j),"boiler",[(x-.025,.95),(x+.025,.95),(x+.017,.995),(x,1.008),(x-.017,.995)],-.006,.006,"teal-flat","steel",1.15)
    ch=decisions(("Faded orange jacket around a cast-iron boiler with the burner removed.","Verblasster orangefarbener Stahlmantel um einen Gusskessel mit ausgebautem Brenner."),("The circular blank sits on a cast door above the cleanout cover, opposite the flue socket.","Der runde Blinddeckel sitzt über der Reinigungsöffnung an der Gusstür, gegenüber dem Abgasstutzen."),(f"{len(dials)} empty dial seats in the sloped panel.",f"{len(dials)} leere Instrumentensitze im schrägen Bedienfeld."),("Enamel scratches are omitted.","Einzelne Lackkratzer entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used cast-iron sectional boiler.","de":"Gebrauchter Gussgliederkessel."} if s==50 else None)
if __name__=="__main__":
    boiler(50,[-.14,-.04,.08,.17],[(-.084,.616),(.084,.616),(-.084,.784),(.084,.784)],[.18,.32,.46,.60,.74])
    boiler(100,[-.13,.01,.15],[(-.084,.616),(.084,.616),(-.084,.784),(.084,.784)],[.24,.46,.68])
    boiler(200,[-.10,.10],[(-.084,.616),(.084,.784)],[.46])
    boiler(500,[],[],[])
