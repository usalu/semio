"""♨️ Portable cream fan heater with a carrying arch, louvred outlet and side selector."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-56-study"
def fan_heater(s,body,louvres,blades,handle):
    f=Fig("electric-fan-heater","🔌️appliances/electric-fan-heater",s,pen={50:.0025,100:.0017,200:.0012,500:.001}[s])
    for tag,x in [("front",.058),("tail",-.061)]:
        f.board("rubber-foot-"+tag,"body",[(x-.015,-.09),(x+.015,-.09),(x+.015,.09),(x-.015,.09)],0,.019,"brown-black","rubber-foot",1.01)
    f.stack("case","body",body,"cream","abs-cream",1.10)
    f.stack("cap","body",[(.227,-.003,.083,.112,8),(.248,-.002,.083,.111,8),(.272,-.002,.071,.103,7)],"mustard-flat","pc-heat",1.14)
    f.path("carry-arch","body",handle,"burnt-orange-flat","abs-cream",1.16)
    f.run("outlet","body",[(.080,.145,.089,.096,9),(.089,.145,.085,.094,9)],"burnt-orange-flat","pc-heat",1.18)
    f.run("mesh","body",[(.089,.145,.079,.090,10),(.090,.145,.079,.090,10)],"brown-black","steel-mesh",1.19)
    for j,y in enumerate(louvres):
        f.path("louvre-"+str(j),"body",[(.092,y,-.089,.002),(.092,y,.089,.002)],"mustard-flat","pc-heat",1.24)
    f.run("inlet","body",[(-.091,.139,.090,.093,8),(-.084,.139,.090,.093,8)],"teal-flat","abs-cream",1.12)
    f.orb("impeller-hub","fan",(-.040,.145,0),(.012,.018,.018),"burnt-orange-flat","steel-zinc",1.20)
    for i in range(blades):
        a=math.tau*i/blades
        f.path("impeller-vane-"+str(i),"fan",[(-.042,.145+.014*math.cos(a),.014*math.sin(a),.006),(-.037,.145+.051*math.cos(a+.22),.051*math.sin(a+.22),.012),(-.034,.145+.063*math.cos(a+.44),.063*math.sin(a+.44),.009)],"teal-flat","pc-heat",1.21)
    if s!=500:f.orb("selector","knob",(0,.185,-.118),(.022,.022,.0075),"teal-flat","pp-dial",1.25)
    if s!=500:f.path("selector-grip","knob",[(-.014,.179,-.124,.002),(.013,.192,-.124,.002)],"mustard-flat","pp-dial",1.27)
    f.orb("cord-grommet","body",(-.093,.055,0),(.005,.009,.009),"brown-black","rubber-foot",1.16)
    ch=decisions(("Portable two-stage fan heater with a carrying arch.","Tragbarer zweistufiger Heizlüfter mit Tragebügel."),("The ribbed outlet and orange handle interrupt the cream shell.","Der gerippte Auslass und der orange Griff gliedern die cremefarbene Hülle."),(f"{len(louvres)} outlet vanes.",f"{len(louvres)} Auslasslamellen."),("The fine grille mesh is simplified.","Das feine Gittergewebe ist vereinfacht."))
    f.write(ch if s!=500 else None,ch,{"en":"Portable fan heater.","de":"Tragbarer Heizlüfter."} if s==50 else None)
if __name__=="__main__":
    fan_heater(50,[(.016,-.001,.078,.107,8),(.027,-.001,.083,.114,8),(.178,-.001,.083,.114,8),(.232,-.001,.081,.112,8)],[.071,.085,.099,.113,.127,.141,.155,.169,.183,.197,.211,.219],5,[(0,.272,-.065,.007),(0,.292,-.063,.008),(0,.302,-.052,.008),(0,.302,.052,.008),(0,.292,.063,.008),(0,.272,.065,.007)])
    fan_heater(100,[(.016,-.001,.078,.107,7),(.032,-.001,.083,.114,8),(.185,-.001,.083,.114,8),(.232,-.001,.081,.112,7)],[.073,.092,.111,.130,.149,.168,.187,.206,.217],5,[(0,.272,-.065,.007),(0,.293,-.062,.008),(0,.302,-.049,.008),(0,.302,.049,.008),(0,.293,.062,.008),(0,.272,.065,.007)])
    fan_heater(200,[(.016,-.001,.078,.107,7),(.040,-.001,.083,.114,7),(.232,-.001,.081,.112,7)],[.079,.106,.133,.160,.187,.214],4,[(0,.272,-.065,.008),(0,.302,-.050,.008),(0,.302,.050,.008),(0,.272,.065,.008)])
    fan_heater(500,[(.016,-.001,.078,.107,6),(.048,-.001,.083,.114,6),(.232,-.001,.081,.112,6)],[.083,.125,.167,.209],3,[(0,.272,-.065,.008),(0,.302,-.046,.008),(0,.302,.046,.008),(0,.272,.065,.008)])
