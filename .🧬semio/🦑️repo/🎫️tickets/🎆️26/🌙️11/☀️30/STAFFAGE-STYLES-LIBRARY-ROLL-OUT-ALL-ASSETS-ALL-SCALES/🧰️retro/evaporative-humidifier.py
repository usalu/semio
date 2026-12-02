"""💧 Cutaway air-handler cassette with a fluted cellulose pack, water pan and overhead distribution trough."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-75-study"
def cassette(s,flutes,drops,gauge):
    f=Fig("evaporative-humidifier","🏗️machinery/evaporative-humidifier",s,pen={50:.0030,100:.0027,200:.0022,500:.0016}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for j,x in enumerate([-.21,.17]):box("runner-"+str(j),"casing",x,x+.04,0,.020,-.2,.2,"teal-flat","galvanised-steel",1.01)
    box("sump-bottom","casing",-.25,.25,.020,.025,-.2,.20,"teal-flat","galvanised-steel",1.02)
    box("far-service-cover","casing",-.24,.24,.021,.599,-.20,-.194,"cream","galvanised-steel",1.04)
    for k,x in enumerate([-.25,.24]):
        for j,z in enumerate([-.2,.19]):box("casing-post-"+str(k)+str(j),"casing",x,x+.01,.021,.60,z,z+.010,"teal-flat","galvanised-steel",1.19)
        box("end-frame-"+str(k),"casing",x,x+.010,.586,.60,-.20,.20,"teal-flat","galvanised-steel",1.19)
    for j,z in enumerate([-.20,.19]):box("top-flange-"+str(j),"casing",-.25,.25,.586,.60,z,z+.01,"teal-flat","galvanised-steel",1.18)
    box("sump-water","water",-.24,.24,.025,.053,-.194,.194,"teal-flat","water",1.05)
    box("cellulose-pack","pad",-.10,.10,.08,.480,-.18,.18,"mustard-flat","cellulose",1.09)
    for j in range(flutes):
        y=.10+j*.345/max(1,flutes-1)
        f.slab("pad-flute-"+str(j),"pad",[(-.10,y),(.10,y+.024),(.10,y+.030),(-.10,y+.006)],.179,.181,"burnt-orange-flat","cellulose",1.11)
    box("distribution-trough","trough",-.12,.12,.48,.494,-.187,.187,"teal-flat","pp-plastic",1.13)
    for j,x in enumerate([-.12,.114]):box("trough-lip-"+str(j),"trough",x,x+.006,.493,.530,-.187,.187,"teal-flat","pp-plastic",1.14)
    box("water-film","water",-.112,.112,.495,.497,-.183,.183,"cream","water",1.15)
    for j,z in enumerate(drops):f.orb("drip-"+str(j),"drip",(-.104,.479,z),(.004,.012,.004),"teal-flat","water",1.16,steps=4)
    f.stack("circulation-pump","casing",[(.025,.17,.032,.031,4),(.085,.17,.034,.034,4),(.109,.17,.024,.024,4)],"burnt-orange-flat","pp-plastic",1.11,zc=.135)
    f.path("riser","casing",[(.17,.102,.135,.007),(.17,.48,.135,.007),(.112,.512,.135,.007)],"teal-flat","pp-plastic",1.12)
    if gauge:f.orb("float","casing",(-.19,.066,.09),(.0225,.0225,.0225),"mustard-flat","pp-plastic",1.12)
    ch=decisions(("Cutaway humidifier exposes a cellulose cassette between the shallow sump and overhead trough.","Der aufgeschnittene Befeuchter zeigt eine Zellulosekassette zwischen flacher Wanne und oberer Rinne."),("The ribbed pad, circulating pump and falling droplets show the wetting circuit.","Geriffelte Matte, Umwälzpumpe und Tropfen machen den Befeuchtungskreis sichtbar."),(f"{flutes} flutes suggest the pad structure.",f"{flutes} Rillen zeichnen die Mattenstruktur."),("Cellular pore detail is omitted.","Einzelne Zellporen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Evaporative humidifier section.","de":"Schnitt durch einen Verdunstungsbefeuchter."} if s==50 else None)
if __name__=="__main__":
    cassette(50,14,[-.14,-.07,0,.07,.14],True)
    cassette(100,10,[-.12,0,.12],True)
    cassette(200,6,[-.09,.09],False)
    cassette(500,3,[0],False)
