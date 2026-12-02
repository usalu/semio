"""🚰 Fluted hand pump with a polished lever and a chipped, water-filled granite trough."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-48-study"
def fountain(s,flutes,bolts,algae):
    f=Fig("used-pump-drinking-fountain","🪑️objects/used-pump-drinking-fountain",s,pen={50:.014,100:.011,200:.008,500:.006}[s])
    f.stack("bedding-slab","footing",[(-.25,.44,.66,.36,20),(0,.44,.66,.36,20)],"cream","concrete-weathered",1.01)
    f.turned("cast-pedestal","column",[(0,0),(0,.136),(.018,.138),(.033,.120),(.076,.112),(.101,.090),(.541,.080),(.589,.079),(.625,.088),(.66,.09),(.66,0)],"teal-flat","cast-iron-painted",1.13)
    for i in range(flutes):
        a=i*math.tau/flutes
        f.path("flute-"+str(i),"column",[(.088*math.cos(a),.12,.088*math.sin(a),.004),(.080*math.cos(a),.56,.080*math.sin(a),.004)],"mustard-flat","cast-iron-polished",1.17)
    f.turned("pump-head","head",[(0,0),(0,.095),(.016,.095),(.025,.083),(.248,.085),(.291,.090),(.315,.078),(.331,.073),(.349,.060),(.360,.020),(.360,0)],"teal-flat","cast-iron-painted",1.20)
    for k,h in enumerate([.043,.273]):
        f.turned("iron-band-"+str(k),"head",[(h,.08),(h,.094),(h+.013,.094),(h+.016,.083)],"burnt-orange-flat","cast-iron-rusted",1.23)
    for i in range(bolts):
        a=i*math.tau/bolts
        f.orb("anchor-nut-"+str(i),"column",(.111*math.cos(a),.028,.111*math.sin(a)),(.011,.009,.011),"mustard-flat","cast-iron-polished",1.24)
    f.path("spout","head",[(.046,.793,0,.032),(.122,.791,0,.030),(.183,.774,0,.029),(.219,.743,0,.027),(.242,.711,0,.023)],"teal-flat","cast-iron-painted",1.27)
    f.path("spout-lip","head",[(.229,.731,0,.029),(.246,.708,0,.026)],"burnt-orange-flat","cast-iron-rusted",1.29)
    for j,z in enumerate([-.041,.041]):
        f.path("pivot-cheek-"+str(j),"head",[(-.025,.904,z,.014),(-.079,1.043,z,.016),(-.100,1.100,z,.014)],"burnt-orange-flat","cast-iron-painted",1.27)
    f.path("pivot-pin","head",[(-.10,1.10,-.060,.011),(-.10,1.10,.060,.011)],"mustard-flat","steel-rod-greased",1.30)
    f.slab("iron-lever","lever",[(.017,1.057),(-.078,1.072),(-.132,1.093),(-.586,1.216),(-.581,1.244),(-.118,1.128),(-.073,1.112),(.017,1.082)],-.015,.015,"burnt-orange-flat","cast-iron-painted",1.33)
    f.path("polished-grip","lever",[(-.581,1.228,0,.017),(-.706,1.262,0,.018)],"mustard-flat","cast-iron-polished",1.35)
    f.turned("piston","rod",[(0,0),(0,.039),(.04,.039),(.042,.010),(.288,.010),(.288,0)],"mustard-flat","piston-brass-leather",1.21)
    f.board("trough-floor","trough",[(0,-.30),(.90,-.30),(.90,.30),(0,.30)],0,.103,"burnt-orange-flat","granite-weathered",1.38)
    for j,z in enumerate([-.260,.260]):
        f.stack("long-wall-"+str(j),"trough",[(.1,.60,.45,.040,14),(.400,.60,.45,.04,14),(.43,.600,.445,.038,12)],"burnt-orange-flat","granite-weathered",1.44,zc=z)
    for j,x in enumerate([.19,1.01]):
        f.stack("end-wall-"+str(j),"trough",[(.1,x,.040,.224,14),(.411,x,.040,.224,14),(.43,x,.038,.220,12)],"burnt-orange-flat","granite-weathered",1.44)
    f.stack("clear-water","water",[(.101,.60,.369,.219,16),(.418,.60,.369,.219,16)],"teal-flat","water",(1.40,1.40,1.47))
    for j,y in enumerate([.32,.225,.13]):
        b="jet-"+str(j+1)
        f.turned("water-link-"+str(j),b,[(0,0),(0,.010),(.036,.012),(.087,.009),(.096,.006),(.096,0)],"cream","water",1.49)
    if algae:
        f.slab("shaded-algae","trough",[(.230,.121),(.332,.113),(.476,.134),(.611,.126),(.693,.142),(.530,.153),(.358,.143)],-.301,-.300,"teal-flat","algae-biofilm",1.47)
    ch=decisions(("Cast hand pump beside a rectangular granite drinking trough.","Gusseiserne Schwengelpumpe neben rechteckigem Granittrog."),("The long polished grip falls behind the fluted stand, while the rust-coloured lip projects over the water.","Der lange blanke Griff liegt hinter dem gerippten Ständer, die rostfarbene Auslaufkante ragt über das Wasser."),(f"{flutes} cast flutes on the pump stand.",f"{flutes} Gussrippen am Pumpenständer."),("Fine mineral pitting is omitted.","Feine Korrosionsnarben entfallen."))
    f.write(ch,ch,{"en":"Used hand-pumped drinking fountain.","de":"Gebrauchter Trinkbrunnen mit Schwengelpumpe."} if s==50 else None)
if __name__=="__main__":
    fountain(50,10,6,True)
    fountain(100,7,4,True)
    fountain(200,4,3,False)
    fountain(500,0,2,False)
