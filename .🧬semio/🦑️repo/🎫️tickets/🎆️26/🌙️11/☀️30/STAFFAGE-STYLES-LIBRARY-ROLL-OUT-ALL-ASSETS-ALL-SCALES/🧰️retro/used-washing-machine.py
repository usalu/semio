"""🫧 Palleted front loader, glazed porthole, rotating drum, transit bolts and a loop of drain hose."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-62-study"
def washer(s,deck,backBolts,holes,coilSteps,stain):
    f=Fig("used-washing-machine","🔌️appliances/used-washing-machine",s,pen={50:.0044,100:.0035,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for i,(lo,hi) in enumerate(deck):
        box("pallet-slat-"+str(i),"pallet",lo,hi,.122,.144,-.30,.30,"mustard-flat","pallet-softwood",1.04)
    for i,x in enumerate([-.350,0,.350]):
        box("skid-"+str(i),"pallet",x-.050,x+.050,0,.022,-.300,.300,"burnt-orange-flat","pallet-softwood",1.01)
        for j,z in enumerate([-.247,0,.247]):
            box("pallet-block-"+str(i)+str(j),"pallet",x-.050,x+.050,.022,.120,z-.052,z+.052,"mustard-flat","pallet-softwood",1.02)
    for i,x in enumerate([-.253,.213]):
        for j,z in enumerate([-.246,.246]):f.stack("foot-"+str(i)+str(j),"cabinet",[(.144,x,.018,.018,2),(.171,x,.019,.019,2)],"brown-black","steel-foot",1.07,zc=z)
    box("base-pan","cabinet",-.290,.248,.164,.174,-.289,.289,"teal-flat","galvanised-steel",1.08)
    box("back-panel","cabinet",-.299,-.292,.171,.967,-.286,.286,"teal-flat","galvanised-steel",1.14)
    for j,z in enumerate([-.290,.286]):box("cabinet-side-"+str(j),"cabinet",-.290,.250,.172,.969,z,z+.004,"cream","enamelled-steel-aged",1.19)
    box("worktop","cabinet",-.300,.265,.969,.994,-.300,.300,"mustard-flat","melamine-chipboard-aged",1.29)
    box("front","cabinet",.242,.250,.172,.864,-.2895,.2895,"cream","enamelled-steel-aged",1.22)
    box("top-fascia","cabinet",.242,.265,.864,.969,-.2895,.2895,"cream","abs-aged",1.24)
    box("soap-drawer","cabinet",.265,.275,.875,.955,-.285,-.085,"teal-flat","abs-aged",1.25)
    box("drawer-grip","cabinet",.275,.277,.922,.942,-.251,-.119,"brown-black","abs-aged",1.27)
    f.run("programme-selector","cabinet",[(.265,.915,.030,.030,2),(.290,.915,.027,.027,2)],"burnt-orange-flat","abs-aged",1.27,zc=.180)
    f.run("tub","cabinet",[(-.161,.624,.259,.259,2),(-.116,.624,.270,.270,2),(.212,.624,.266,.266,2),(.242,.624,.187,.187,2)],"teal-flat","pp-tub",1.13)
    f.run("drum-barrel","drum",[(-.120,.624,.227,.227,2),(.191,.624,.235,.235,2),(.210,.624,.161,.161,2)],"mustard-flat","stainless-steel",1.15)
    f.run("rubber-gasket","cabinet",[(.249,.624,.166,.166,2),(.252,.624,.160,.160,2)],"brown-black","pp-tub",1.23)
    f.run("chrome-door","door",[(.250,.624,.166,.166,2),(.265,.624,.170,.170,2),(.282,.624,.165,.165,2),(.285,.624,.148,.148,2)],"burnt-orange-flat","abs-chrome-worn",1.25)
    f.run("porthole","door",[(.265,.624,.125,.125,2),(.284,.624,.124,.124,2),(.296,.624,.102,.102,2)],"teal-flat","door-glass",1.26)
    f.run("door-pull","door",[(.269,.625,.040,.009,5),(.290,.625,.037,.009,5)],"brown-black","abs-chrome-worn",1.27,zc=.171)
    for i,(z,y) in enumerate(backBolts):f.run("transit-bolt-"+str(i),"cabinet",[(-.309,y,.015,.015,5),(-.295,y,.015,.015,5)],"mustard-flat","steel-foot",1.17,zc=z)
    for half in [0,1]:
        pts=[(-.321,.560+.175*math.cos(math.pi*(half+j/coilSteps)),.175*math.sin(math.pi*(half+j/coilSteps)),.015) for j in range(coilSteps+1)]
        f.path("drain-hose-"+str(half),"cabinet",pts,"brown-black","pvc-hose",1.18)
    for i,a in enumerate(holes):
        theta=math.radians(a)
        f.run("drum-perforation-"+str(i),"drum",[(.210,.624+.105*math.sin(theta),.003,.003,2),(.211,.624+.105*math.sin(theta),.003,.003,2)],"brown-black","stainless-steel",1.16,zc=.105*math.cos(theta))
    if stain:f.path("drawer-stain","cabinet",[(.278,.887,-.172,.002),(.278,.878,-.167,.002),(.278,.879,-.147,.002)],"mustard-flat","abs-aged",1.28)
    ch=decisions(("Palleted washing machine with a bolt-on worktop and a worn chrome door.","Waschmaschine auf Palette mit verschraubter Arbeitsplatte und abgenutzter Chromtür."),("The smaller porthole, soap drawer and rear drain hose distinguish the washer.","Kleines Bullauge, Waschmittelschublade und rückwärtiger Ablaufschlauch kennzeichnen die Maschine."),(f"{len(deck)} deck boards.",f"{len(deck)} Deckbretter."),("Individual fibres in the hose braid are omitted.","Einzelne Fasern im Schlauchgeflecht entfallen."))
    f.write(ch,ch,{"en":"Used front-loading washing machine.","de":"Gebrauchte Frontlader-Waschmaschine."} if s==50 else None)
if __name__=="__main__":
    washer(50,[(-.400,-.300),(-.236,-.130),(-.055,.055),(.130,.236),(.300,.400)],[(-.183,.762),(.183,.762),(0,.372)],[0,30,60,90,120,150,180,210,240,270,300,330],14,True)
    washer(100,[(-.400,-.297),(-.236,-.127),(-.056,.056),(.127,.236),(.297,.400)],[(-.183,.762),(.183,.762),(0,.372)],[0,45,90,135,180,225,270,315],10,True)
    washer(200,[(-.400,-.272),(-.185,-.049),(.048,.184),(.272,.400)],[(-.183,.762),(.183,.762),(0,.372)],[0,90,180,270],8,False)
    washer(500,[(-.400,-.218),(-.096,.096),(.218,.400)],[(-.183,.762),(.183,.762)],[],6,False)
