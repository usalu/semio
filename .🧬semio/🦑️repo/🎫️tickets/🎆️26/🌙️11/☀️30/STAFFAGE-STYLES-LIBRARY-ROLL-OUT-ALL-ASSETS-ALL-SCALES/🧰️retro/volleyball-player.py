"""🏐 Indoor attacker in a chevron jersey, padded knees and two-piece court shoes."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-79-study"
def attacker(s,n,kneebands,mark):
    f=Fig("volleyball-player","👤️humans/volleyball-player",s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    f.stack("match-shorts","pelvis",[(-.124,-.012,.12,.166,4),(-.027,-.02,.133,.178,4),(.130,-.01,.116,.153,3)],"burnt-orange-flat","nylon-clothing",3)
    f.stack("tucked-shirt","torso",[(.101,.010,.128,.16,3),(.125,.013,.138,.169,3),(.218,.014,.124,.15,3),(.327,.012,.135,.17,3)],"teal-flat","jersey",3.1)
    f.stack("shirt","chest",[(.309,.014,.135,.17,3),(.459,.008,.142,.19,3),(.554,.005,.135,.192,3),(.606,-.011,.092,.146,3),(.632,-.018,.068,.084,3)],"teal-flat","jersey",3.2)
    if mark:
        f.slab("chest-flash","chest",[(.135,.48),(.137,.505),(.119,.554),(.109,.558)],-.132,.132,"cream","jersey",3.28)
    f.turned("athlete-neck","neck",taper(.103,.045,.039,n=n),"mustard-flat","skin",3.5)
    f.orb("jaw","head",(-.027,.777,0),(.100,.124,.080),"cream","skin",4,steps=n+3)
    f.stack("short-hair","head",[(.767,-.092,.039,.060,3),(.823,-.053,.091,.080,3),(.887,-.045,.086,.080,3),(.917,-.060,.047,.050,2)],"brown-black","hair",4.22)
    f.stack("sweatband","head",[(.830,-.038,.112,.085,3),(.858,-.038,.109,.085,3)],"burnt-orange-flat","nylon-clothing",4.32)
    if s<=100:f.orb("nose","head",(.077,.766,0),(.016,.028,.012),"mustard-flat","skin",4.15,steps=6)
    for side,sign in [("l",1),("r",-1)]:
        layer=2.6 if sign>0 else 5
        for b,L,r0,r1 in [("thigh",.469,.092,.062),("shank",.458,.060,.038),("upper-arm",.340,.059,.044),("forearm",.283,.048,.03),("hand",.105,.037,.026)]:
            bone=b+"-"+side
            f.turned("player-"+bone,bone,taper(L,r0,r1,n=n),"mustard-flat","skin",layer,flat=.73 if b=="hand" else 1)
        f.turned("fingertips-"+side,"fingers-"+side,taper(.060,.028,.015,n=n),"mustard-flat","skin",layer+.04,flat=.63)
        f.turned("short-sleeve-"+side,"upper-arm-"+side,[(0,0),(0,.061),(.114,.064),(.139,.061),(.139,0)],"teal-flat","jersey",layer+.10)
        f.turned("short-hem-"+side,"thigh-"+side,[(0,0),(0,.098),(.15,.093),(.199,.083),(.199,0)],"burnt-orange-flat","nylon-clothing",layer+.10)
        f.limb("knee-pad-"+side,"shank-"+side,[(-.043,0,.057,.061,3),(-.006,.002,.071,.072,3),(.064,0,.066,.070,3),(.125,0,.057,.058,3)],"teal-flat","pad-foam",layer+.15)
        if kneebands:f.turned("pad-binding-"+side,"shank-"+side,[(.090,0),(.090,.066),(.111,.062),(.111,0)],"cream","nylon-clothing",layer+.18)
        f.turned("ankle-sock-"+side,"shank-"+side,[(.367,0),(.367,.046),(.457,.045),(.465,0)],"cream","cotton-clothing",layer+.11)
        z=sign*.097
        f.run("shoe-upper-"+side,"foot-"+side,[(-.079,-.976,.034,.045,4),(-.040,-.959,.047,.054,3),(.060,-.971,.034,.055,3),(.145,-.989,.021,.054,3)],"burnt-orange-flat","leather-shoe",layer+.13,zc=z)
        f.run("shoe-sole-"+side,"foot-"+side,[(-.078,-1.001,.012,.047,4),(.065,-1.002,.013,.054,4),(.145,-1.003,.012,.054,4)],"teal-flat","leather-shoe",layer+.14,zc=z)
        f.run("shoe-toe-"+side,"toe-"+side,[(.138,-.992,.023,.054,3),(.201,-.995,.019,.049,3),(.235,-.996,.012,.030,3)],"burnt-orange-flat","leather-shoe",layer+.15,zc=z)
    ch=decisions(("Indoor volleyball athlete in short-sleeve kit and knee pads.","Hallenvolleyballspieler mit kurzärmligem Trikot und Knieschonern."),("Two-piece court shoes bend at the toes.","Zweiteilige Hallenschuhe beugen sich an den Zehen."),(f"{n+3} face sections.",f"{n+3} Gesichtsquerschnitte."),("Individual shoelaces are omitted.","Einzelne Schnürsenkel entfallen."))
    f.write(ch,ch,{"en":"Indoor volleyball player.","de":"Hallenvolleyballspieler."} if s==50 else None)
if __name__=="__main__":
    attacker(50,7,True,True)
    attacker(100,5,True,True)
    attacker(200,4,False,True)
    attacker(500,3,False,False)
