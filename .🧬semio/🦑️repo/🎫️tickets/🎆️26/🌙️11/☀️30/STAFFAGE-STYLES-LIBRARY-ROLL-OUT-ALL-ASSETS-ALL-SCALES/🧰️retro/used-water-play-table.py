"""💧 Three-pool playground water channel and a hand-cranked Archimedes screw."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-51-study"
def sluice(s,turnsteps,clamps,ripples):
    f=Fig("used-water-play-table","🪑️objects/used-water-play-table",s,pen={50:.014,100:.011,200:.008,500:.006}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,c,m,order):
        f.stack(tag,b,[(y0,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,15),(y1,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,15)],c,m,order,zc=(z1+z0)/2)
    for tag,x,z in [("rl",-.66,.17),("rr",-.66,-.17),("fl",.66,.17),("fr",.66,-.17)]:
        b="post-"+tag
        box("footing-"+tag,b,x-.15,x+.15,-.6,0,z-.15,z+.15,"cream","concrete-weathered",1.01)
        f.stack("robinia-"+tag,b,[(-.20,x,.047,.047,3),(.50,x,.052,.050,3)],"burnt-orange-flat","robinia-weathered",1.09,zc=z)
    box("deck","frame",-.78,.78,.500,.540,-.250,.250,"mustard-flat","douglas-greyed",1.14)
    for i,z in enumerate([-.254,.254]):
        box("apron-"+str(i),"frame",-.78,.78,.431,.539,z-.014,z+.014,"burnt-orange-flat","douglas-greyed",1.15)
        box("channel-wall-"+str(i),"frame",-.78,.78,.540,.681,z-.003,z+.003,"cream","stainless-scaled",1.23)
        box("rolled-edge-"+str(i),"frame",-.78,.78,.676,.682,z-.026,z+.026,"mustard-flat","stainless-scaled",1.25)
    for i,x in enumerate([-.777,.777]):
        box("end-board-"+str(i),"frame",x-.004,x+.004,.54,.678,-.25,.25,"mustard-flat" if i else "burnt-orange-flat","douglas-fresh" if i else "douglas-greyed",1.24)
    box("trough-floor","frame",-.778,.778,.540,.542,-.2485,.2485,"cream","stainless-scaled",1.18)
    for i,x in enumerate([.52,0,-.52],1):
        b="pool-"+str(i)
        box(b,b,x-.257,x+.257,.542,.577 if i==1 else .564 if i==2 else .553,-.248,.248,"teal-flat","water",(1.20,1.20,1.30))
    for k,x in enumerate([.26,-.26],1):
        b="gate-"+str(k)
        box(b,b,x-.002,x+.002,.542,.716,-.244,.244,"mustard-flat","polycarbonate-clouded",1.33)
        for j,z in enumerate([-.242,.242]):
            f.path(f"guide-{k}-{j}","frame",[(x,.541,z,.005),(x,.715,z,.005)],"burnt-orange-flat","stainless-scaled",1.35)
    f.path("outlet-spout","frame",[(-.78,.601,0,.022),(-.895,.594,0,.019)],"mustard-flat","stainless-scaled",1.28)
    f.stack("splash-hollow","frame",[(0,-.97,.22,.22,2),(.026,-.97,.209,.204,2)],"mustard-flat","sand-wet",1.06)
    f.stack("sand-drift","frame",[(.542,-.70,.077,.235,5),(.566,-.716,.046,.169,3)],"burnt-orange-flat","sand-wet",1.32)
    box("lower-plinth","basin",1.23,1.75,-.10,.15,-.26,.26,"cream","concrete-weathered",1.12)
    box("basin-floor","basin",1.245,1.735,.15,.154,-.21,.21,"cream","stainless-scaled",1.19)
    for j,z in enumerate([-.208,.208]):
        box("basin-cheek-"+str(j),"basin",1.245,1.735,.153,.342,z-.002,z+.002,"burnt-orange-flat","stainless-scaled",1.24)
    for j,x in enumerate([1.267,1.713]):
        box("basin-end-"+str(j),"basin",x-.022,x+.022,.152,.342,-.21,.21,"burnt-orange-flat","stainless-scaled",1.24)
    box("lower-pool","basin-water",1.282,1.698,.154,.2615,-.208,.208,"teal-flat","water",(1.20,1.20,1.28))
    for k,xx in enumerate(ripples):
        f.path("ripple-"+str(k),"basin-water",[(xx,.262,-.12,.002),(xx+.017,.262,-.077,.002),(xx+.020,.262,-.044,.002)],"cream","water",1.31)
    f.slab("supply-chute","screw-mount",[(.700,.667),(.884,.743),(.884,.751),(.700,.674)],-.050,.050,"mustard-flat","stainless-scaled",1.34)
    def shaft(t,a,r):return (.92+.7071*t+.7071*r*math.cos(a),.84-.7071*t+.7071*r*math.cos(a),r*math.sin(a))
    f.path("auger-shaft","screw",[(*shaft(0,0,0),.012),(*shaft(.89,0,0),.012)],"burnt-orange-flat","stainless-scaled",1.40)
    for j in range(4):
        pts=[(*shaft(.01+.21*(j+k/turnsteps),math.tau*(j+k/turnsteps),.065),.009) for k in range(turnsteps+1)]
        f.path("helical-flight-"+str(j),"screw",pts,"mustard-flat","stainless-scaled",1.43)
    for i,t in enumerate(clamps):
        f.path("tube-clamp-"+str(i),"screw-mount",[(*shaft(t,k*math.tau/18,.080),.004) for k in range(19)],"teal-flat","stainless-scaled",1.47)
    for j,a in enumerate([-.83,.83]):
        f.path("clear-sleeve-edge-"+str(j),"screw-mount",[(*shaft(0,a,.080),.003),(*shaft(.892,a,.080),.003)],"cream","polycarbonate-clouded",1.45)
    f.path("hand-crank","screw",[(.854,.886,0,.012),(.879,.903,0,.012),(.951,.999,0,.012)],"burnt-orange-flat","stainless-scaled",1.50)
    f.path("rotating-grip","grip",[(.952,.999,0,.016),(.862,1.089,0,.016)],"teal-flat","pe-grip",1.52)
    ch=decisions(("Play watercourse with three shallow pools, two gates and an inclined screw pump.","Spielwasserlauf mit drei flachen Becken, zwei Schützen und einer geneigten Schneckenpumpe."),("The hand crank turns the gold screw flights in the clear tube between the lower basin and high channel.","Die Handkurbel dreht die goldene Schnecke im klaren Rohr zwischen Tiefbecken und Hochrinne."),(f"{len(clamps)} tube clamps survive at this scale.",f"{len(clamps)} Rohrschellen bleiben in diesem Maßstab."),("Fine mineral tide lines are omitted.","Feine Kalkränder entfallen."))
    f.write(ch,ch,{"en":"Used sand-water play table and screw pump.","de":"Gebrauchter Sand-Wasser-Spieltisch mit Schneckenpumpe."} if s==50 else None)
if __name__=="__main__":
    sluice(50,22,[0,.28,.59,.89],[1.35,1.39,1.43])
    sluice(100,16,[0,.45,.89],[1.35,1.41])
    sluice(200,12,[0,.89],[1.38])
    sluice(500,8,[0,.89],[])
