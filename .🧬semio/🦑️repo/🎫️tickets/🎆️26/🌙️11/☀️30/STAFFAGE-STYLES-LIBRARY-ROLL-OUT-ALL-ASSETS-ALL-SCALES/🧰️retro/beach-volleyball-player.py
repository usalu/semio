"""🏖️ Barefoot beach player with sun visor and two free fingers for partner signals."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-79-study"
def beach(s,n,seams,visor):
    f=Fig("beach-volleyball-player","👤️humans/beach-volleyball-player",s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    f.stack("board-shorts","pelvis",[(-.128,-.018,.113,.168,3),(-.035,-.019,.129,.176,3),(.126,-.020,.114,.149,3)],"teal-flat","shorts-fabric",3)
    f.stack("vest-waist","torso",[(.102,.008,.130,.166,3),(.164,.015,.119,.149,3),(.323,.012,.133,.163,3)],"burnt-orange-flat","jersey",3.1)
    f.stack("singlet","chest",[(.307,.012,.136,.164,3),(.419,.016,.138,.182,3),(.535,.010,.135,.188,3),(.588,-.002,.097,.128,3),(.625,-.016,.070,.080,3)],"burnt-orange-flat","jersey",3.2)
    if seams:f.slab("sun-stripe","chest",[(.143,.424),(.147,.455),(.125,.494),(.119,.470)],-.149,.149,"mustard-flat","jersey",3.32)
    f.turned("neck","neck",taper(.101,.044,.040,n=n),"mustard-flat","skin",3.45)
    f.orb("face","head",(-.027,.766,0),(.098,.121,.079),"cream","skin",4,steps=n+3)
    f.stack("windblown-hair","head",[(.755,-.090,.035,.06,2),(.812,-.06,.082,.08,3),(.863,-.043,.096,.083,3),(.906,-.06,.050,.055,2)],"brown-black","hair",4.2)
    f.stack("visor-band","head",[(.826,-.036,.112,.085,3),(.853,-.036,.110,.086,3)],"teal-flat","visor-fabric",4.3)
    f.slab("visor-bill","head",[(.037,.835),(.089,.826),(.089,.834),(.038,.850)],-visor,visor,"teal-flat","visor-fabric",4.4)
    if s<=100:f.orb("nose","head",(.074,.758,0),(.016,.022,.012),"mustard-flat","skin",4.1,steps=5)
    for side,sign in [("l",1),("r",-1)]:
        layer=2.7 if sign==1 else 5
        for b,L,r0,r1 in [("upper-arm",.336,.059,.044),("forearm",.280,.045,.030),("hand",.104,.036,.027),("thigh",.464,.090,.061),("shank",.453,.061,.038)]:
            bone=b+"-"+side
            f.turned(bone,bone,taper(L,r0,r1,n=n),"mustard-flat","skin",layer,flat=.72 if b=="hand" else 1)
        for k,b in enumerate(["index","middle","fingers"]):
            finger=b+"-"+side
            f.limb("signal-"+finger,finger,[(0,0,.013,.012,2,(k-1)*.018),(.049,0,.011,.010,2,(k-1)*.018),(.060,.002,.006,.007,2,(k-1)*.018)],"mustard-flat","skin",layer+.04)
        f.turned("trunk-leg-"+side,"thigh-"+side,[(0,0),(0,.095),(.13,.093),(.164,.086),(.164,0)],"teal-flat","shorts-fabric",layer+.10)
        z=sign*.095
        f.run("bare-heel-"+side,"foot-"+side,[(-.077,-.974,.025,.042,3),(-.041,-.954,.048,.052,3),(.071,-.964,.033,.052,3),(.141,-.979,.024,.052,3)],"mustard-flat","skin",layer+.1,zc=z)
        f.run("bare-toes-"+side,"toe-"+side,[(.134,-.980,.023,.052,3),(.184,-.980,.022,.050,3),(.232,-.983,.015,.035,3)],"mustard-flat","skin",layer+.12,zc=z)
    ch=decisions(("Barefoot player in a sun visor and loose beach trunks.","Barfüßige Person mit Sonnenschild und weiter Beachshorts."),("Two free signal fingers follow the beach hand rig.","Zwei frei bewegliche Signalfinger folgen dem Handrig."),(f"{n+3} face sections.",f"{n+3} Gesichtsquerschnitte."),("Individual toenails are omitted.","Einzelne Zehennägel entfallen."))
    f.write(ch,ch,{"en":"Beach volleyball player.","de":"Beachvolleyballspieler."} if s==50 else None)
if __name__=="__main__":
    beach(50,7,True,.078)
    beach(100,5,True,.077)
    beach(200,4,False,.075)
    beach(500,3,False,.072)
