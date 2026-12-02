"""🍳 Four solid hotplates, dark oven, drop door and shallow storage drawer on a delivery pallet."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-60-study"
def stove(s,deck,railY,ringDetail,knobTicks,scuff):
    f=Fig("used-electric-cooker","🔌️appliances/used-electric-cooker",s,pen={50:.0045,100:.0035,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,layer):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,layer)
    for i,(lo,hi) in enumerate(deck):
        box("deck-"+str(i),"pallet-deck",lo,hi,.123,.144,-.40,.40,"mustard-flat","spruce-pallet",1.04)
    for i,z in enumerate([-.345,0,.345]):
        box("runner-"+str(i),"pallet",-.02,.58,0,.022,z-.055,z+.055,"burnt-orange-flat","spruce-pallet",1.01)
        for j,x in enumerate([.033,.280,.527]):
            box("block-"+str(i)+str(j),"pallet",x-.053,x+.053,.022,.123,z-.053,z+.053,"mustard-flat","spruce-pallet",1.02)
    box("oven-floor","carcass",.025,.552,.158,.338,-.249,.249,"teal-flat","steel-galvanised",1.10)
    box("oven-rear","carcass",0,.075,.159,.993,-.249,.249,"brown-black","enamel-oven-dark",1.11)
    for k,z in enumerate([-.249,.246]):
        box("enamel-side-"+str(k),"carcass",0,.56,.159,.993,z,z+.003,"cream","enamel-white-aged",1.18)
    box("hob","carcass",0,.56,.989,1.001,-.25,.25,"cream","enamel-hob-stained",1.26)
    for i,(x,z,r) in enumerate([(.410,.12,.088),(.410,-.12,.070),(.160,.12,.070),(.160,-.12,.088)]):
        f.stack("ring-"+str(i),"carcass",[(1.001,x,r+.005,r+.005,2),(1.004,x,r+.005,r+.005,2)],"mustard-flat","stainless-dulled",1.27,zc=z)
        f.stack("iron-plate-"+str(i),"carcass",[(1.004,x,r,r,2),(1.010,x,r-.003,r-.003,2)],"brown-black","cast-iron-aged",1.29,zc=z)
        if ringDetail:
            f.stack("hotplate-boss-"+str(i),"carcass",[(1.010,x,.012,.012,2),(1.011,x,.011,.011,2)],"burnt-orange-flat","cast-iron-aged",1.30,zc=z)
    box("control-fascia","carcass",.548,.568,.869,.993,-.249,.249,"mustard-flat","enamel-white-aged",1.23)
    for i,z in enumerate([-.185,-.111,-.037,.037,.111,.185]):
        f.run("selector-"+str(i),"carcass",[(.568,.931,.019,.019,2),(.595,.931,.017,.017,2)],"brown-black" if i==4 else "cream","pp-black" if i==4 else "abs-knob-aged",1.30,zc=z)
        if knobTicks:f.path("index-"+str(i),"carcass",[(.596,.935,z,.0015),(.596,.944,z-.001,.0015)],"burnt-orange-flat","abs-knob-aged",1.31)
    box("oven-tray","tray",.155,.535,.589,.597,-.194,.194,"teal-flat","enamel-oven-dark",1.15)
    for i,y in enumerate(railY):
        for j,z in enumerate([-.198,.198]):f.path("tray-guide-"+str(i)+str(j),"carcass",[(.104,y,z,.004),(.529,y,z,.004)],"mustard-flat","chrome-steel",1.14)
    box("hinged-frame","door",.561,.599,.339,.859,-.247,.247,"cream","enamel-white-aged",1.24)
    box("glazing-seal","door",.599,.601,.400,.769,-.209,.209,"brown-black","enamel-oven-dark",1.25)
    box("smoked-pane","door",.601,.603,.417,.752,-.193,.193,"teal-flat","door-glass",1.26)
    if s!=500:
        for j,z in enumerate([-.195,.195]):box("handle-support-"+str(j),"door",.599,.641,.797,.819,z-.012,z+.012,"burnt-orange-flat","pp-black",1.28)
        box("chrome-handle","door",.629,.645,.796,.823,-.213,.213,"mustard-flat","chrome-steel",1.29)
    box("drawer","drawer",.090,.571,.162,.322,-.231,.231,"teal-flat","steel-galvanised",1.13)
    box("drawer-face","drawer",.56,.58,.161,.3375,-.247,.247,"cream","enamel-white-aged",1.23)
    box("drawer-pull","drawer",.580,.584,.288,.311,-.095,.095,"brown-black","pp-black",1.25)
    for half in [0,1]:
        pts=[(-.018,.544+.085*math.cos(math.pi*(half+j/8)),.101+.085*math.sin(math.pi*(half+j/8)),.006) for j in range(9)]
        f.path("rear-flex-"+str(half),"carcass",pts,"brown-black","pvc-cable",1.13)
    if scuff:f.path("glass-scratch","door",[(.604,.688,-.139,.0015),(.604,.680,-.092,.0015),(.604,.674,-.062,.0015)],"cream","door-glass",1.27)
    for shape in f.views["plan"]:
        if shape["id"].startswith(("iron-plate","hotplate-boss","ring-","hob")):shape["z"]+=1
    ch=decisions(("Palleted electric cooker with mismatched controls.","Elektroherd auf Palette mit abweichendem Regler."),("Four iron plates, a glazed drop door and a drawer distinguish the unit.","Vier Gussplatten, verglaste Klapptür und Schublade prägen das Gerät."),(f"{len(railY)} shelf levels.",f"{len(railY)} Einschubebenen."),("Individual enamel pores are omitted.","Einzelne Emailleporen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used four-plate electric cooker.","de":"Gebrauchter Elektroherd mit vier Platten."} if s==50 else None)
if __name__=="__main__":
    stove(50,[(-.020,.103),(.139,.264),(.300,.425),(.458,.580)],[.449,.595,.729],True,True,True)
    stove(100,[(-.020,.102),(.140,.263),(.301,.424),(.459,.580)],[.451,.595,.726],True,False,True)
    stove(200,[(-.020,.109),(.145,.271),(.303,.429),(.460,.580)],[.453,.595],False,False,False)
    stove(500,[(-.020,.143),(.194,.370),(.419,.580)],[.595],False,False,False)
