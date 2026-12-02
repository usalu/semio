"""🌀 Expansion valve with diaphragm head, capillary spiral and strapped sensing bulb."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-76-study"
def valve(s,turns,facets,strap):
    f=Fig("expansion-valve","🏗️machinery/expansion-valve",s,pen=.00016)
    def pipe(tag,b,pts,c,m,z):f.path(tag,b,pts,c,m,z)
    pipe("inlet","body",[(0,0,0,.005),(0,.033,0,.005),(0,.037,0,.008),(0,.046,0,.008),(0,.049,0,.006),(0,.061,0,.006)],"burnt-orange-flat","copper",1.01)
    f.slab("valve-casting","body",[(-.012,.059),(.009,.058),(.016,.064),(.016,.077),(.008,.083),(.006,.088),(-.007,.088),(-.009,.081),(-.016,.075)],-.009,.009,"mustard-flat","brass",1.05)
    pipe("delivery","body",[(.009,.071,0,.008),(.017,.071,0,.008),(.019,.071,0,.006),(.042,.071,0,.006),(.043,.071,0,.0073),(.046,.071,0,.0073),(.047,.071,0,.006),(.082,.071,0,.006)],"burnt-orange-flat","copper",1.06)
    f.turned("diaphragm","head",[(-.001,0),(-.001,.007),(.003,.008),(.005,.017),(.007,.021),(.010,.021),(.013,.014),(.015,.006),(.015,0)],"cream","stainless-steel",1.12)
    f.limb("adjuster","stem",[(0,0,.007,.007,2),(.013,0,.007,.007,2),(.015,0,.009,.009,3),(.021,0,.009,.009,3)],"mustard-flat","brass",1.07)
    coil=[(.029*math.cos(2*math.pi*i/facets),.106+.014*i/(facets*turns),.029*math.sin(2*math.pi*i/facets),.0008) for i in range(facets*turns+1)]
    pipe("coil","body",coil,"burnt-orange-flat","copper",1.15)
    pipe("capillary-riser","head",[(0,.101,0,.001),(.009,.104,0,.001),(.029,.106,0,.001)],"burnt-orange-flat","copper",1.14)
    pipe("capillary-tail","body",[(.029,.120,0,.0008),(.023,.115,.016,.0008),(0,.106,.029,.0008),(-.036,.090,.026,.0008),(-.058,.071,.024,.0008)],"burnt-orange-flat","copper",1.13)
    pipe("sensing-bulb","bulb",[(-.057,.07125,.024,.0015),(-.060,.07125,.024,.0067),(-.064,.07125,.024,.00725),(-.104,.07125,.024,.00725),(-.109,.07125,.024,.002)],"mustard-flat","copper",1.08)
    pipe("suction-tube","bulb",[(-.114,.056,.024,.008),(-.050,.056,.024,.008)],"teal-flat","copper",1.04)
    if strap:f.slab("bulb-band","bulb",[(-.088,.050),(-.078,.050),(-.078,.079),(-.088,.079)],.020,.032,"cream","stainless-steel",1.10)
    ch=decisions(("Brass valve below a pressed diaphragm and coiled copper capillary.","Messingventil unter einer Membrankapsel mit gewickeltem Kupferkapillarrohr."),("Two parallel pipes identify the bulb and its suction line.","Zwei parallele Rohre kennzeichnen Fühler und Saugleitung."),(f"{turns} capillary turns.",f"{turns} Kapillarwindungen."),("Thread crests are omitted.","Gewindespitzen entfallen."))
    f.write(ch if s<=100 else None,ch,{"en":"Thermostatic expansion valve.","de":"Thermostatisches Expansionsventil."} if s==50 else None)
if __name__=="__main__":
    valve(50,4,16,True)
    valve(100,3,14,True)
    valve(200,2,12,False)
    valve(500,1,12,False)
