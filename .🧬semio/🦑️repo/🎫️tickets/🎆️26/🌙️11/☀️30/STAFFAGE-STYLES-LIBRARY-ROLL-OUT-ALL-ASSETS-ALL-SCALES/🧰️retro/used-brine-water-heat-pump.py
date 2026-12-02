"""♨ Open-front geothermal cabinet showing a scroll compressor, two exchangers and capped circuits."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-71-study"
def groundsource(s,plates,pipes,gauge):
    f=Fig("used-brine-water-heat-pump","🧱️components/used-brine-water-heat-pump",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for i,z in enumerate([-.30,-.05,.20]):
        box("lower-runner-"+str(i),"pallet",-.4,.4,0,.022,z,z+.10,"burnt-orange-flat","softwood",1.01)
        for j,x in enumerate([-.4,-.052,.296]):box("pallet-foot-"+str(i)+str(j),"pallet",x,x+.104,.022,.1,z,z+.10,"mustard-flat","softwood",1.02)
    for j,x in enumerate([-.4,-.052,.296]):box("cross-board-"+str(j),"pallet",x,x+.104,.1,.122,-.3,.3,"burnt-orange-flat","softwood",1.03)
    for j,z in enumerate([-.30,-.17,-.05,.07,.19]):box("deck-"+str(j),"pallet",-.4,.4,.122,.144,z,z+.11,"mustard-flat","softwood",1.04)
    for i,x in enumerate([-.39,.35]):box("chock-"+str(i),"pallet",x,x+.04,.144,.184,-.26,.26,"burnt-orange-flat","softwood",1.05)
    for i,x in enumerate([-.33,.31]):
        for j,z in enumerate([-.30,.26]):box("mount-"+str(i)+str(j),"unit",x,x+.04,.144,.19,z,z+.04,"teal-flat","rubber",1.07)
    box("base-pan","unit",-.35,.35,.19,.233,-.30,.30,"teal-flat","galvanised-steel",1.08)
    for j,z in enumerate([-.30,.288]):box("side-panel-"+str(j),"unit",-.35,.35,.229,1.293,z,z+.012,"cream","casing-panel",1.10)
    box("interior-back","unit",-.350,-.329,.229,1.293,-.29,.29,"teal-flat","acoustic-foam",1.09)
    box("roof","unit",-.35,.35,1.274,1.294,-.30,.30,"mustard-flat","casing-panel",1.26)
    f.stack("scroll-compressor","unit",[(.265,.10,.079,.075,2),(.30,.10,.117,.118,2),(.56,.10,.119,.118,2),(.638,.10,.082,.084,2),(.668,.10,.042,.044,2)],"burnt-orange-flat","compressor-steel",1.16,zc=-.129)
    for j,(x,z,y,v) in enumerate([(-.30,.149,.29,.81),(-.28,-.249,.33,.79)]):
        box("plate-exchanger-"+str(j),"unit",x,x+.17,y,v,z,z+.10,"mustard-flat","stainless-steel",1.15)
        for k in range(plates):
            h=y+.028+(v-y-.065)*k/max(1,plates-1)
            box("plate-seam-"+str(j)+str(k),"unit",x+.169,x+.173,h,h+.006,z,z+.10,"teal-flat","stainless-steel",1.17)
    for i,(x,z) in enumerate([(-.26,-.199),(-.14,-.199),(-.27,.199),(-.13,.199)]):
        r=.014 if i<2 else .025
        f.path("riser-"+str(i),"unit",[(x,.74,z,r),(x,1.40,z,r)],"burnt-orange-flat" if i<2 else "teal-flat","copper" if i<2 else "armaflex",1.18)
        f.path("plug-"+str(i),"unit",[(x,1.40,z,r+.005),(x,1.42,z,r+.005)],"mustard-flat","brass",1.28,n=5)
    for j,z in enumerate([-.199,.199]):f.run("circulator-"+str(j),"unit",[(-.17,.992,.047,.047,2),(-.09,.992,.061,.056,2),(-.050,.992,.051,.05,2)],"burnt-orange-flat","cast-iron",1.20,zc=z)
    if pipes:f.path("refrigerant-return","unit",[(.10,.65,-.13,.012),(.10,.82,-.13,.012),(.09,.86,-.10,.012),(-.17,.86,.19,.012),(-.17,.79,.19,.012)],"mustard-flat","copper",1.20)
    box("control-box","unit",.22,.32,1.13,1.273,-.249,.249,"cream","polymer",1.22)
    if gauge:box("display","unit",.32,.322,1.19,1.25,-.08,.04,"teal-flat","polymer",1.23)
    for shape in f.views["elevation"]:
        if shape["id"]=="side-panel-1":shape["z"]=1.35
    ch=decisions(("Open-front ground-source heat pump with two plate heat exchangers and a scroll compressor.","Offene Sole-Wasser-Wärmepumpe mit zwei Plattenwärmeübertragern und Scrollverdichter."),("Four capped risers project through the lid above the exposed circulators.","Vier verschlossene Steigleitungen ragen über den offenliegenden Umwälzpumpen durch den Deckel."),(f"{plates} plate seams per exchanger.",f"{plates} Plattenfugen je Übertrager."),("Fine terminal wiring is omitted.","Feine Anschlussleitungen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used brine-to-water heat pump.","de":"Gebrauchte Sole-Wasser-Wärmepumpe."} if s==50 else None)
if __name__=="__main__":
    groundsource(50,12,True,True)
    groundsource(100,8,True,True)
    groundsource(200,4,False,True)
    groundsource(500,1,False,False)
