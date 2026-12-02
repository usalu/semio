"""🍸 Swivelling diner stool with a piped vinyl seat and a tubular foot rail."""
from math import cos,sin,pi
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-33-study"

def diner(s,stitch,seams,glints):
    f=Fig("bar-stool","🛋️furniture/bar-stool",s,pen={50:.018,100:.014,200:.010,500:.007}[s])
    for j,(sx,sz) in enumerate([(-1,-1),(-1,1),(1,-1),(1,1)]):
        f.path("splayed-tube-"+str(j),"frame",[(sx*.182,.012,sz*.182,.015),(sx*.173,.108,sz*.173,.013),(sx*.150,.290,sz*.150,.013),(sx*.103,.640,sz*.103,.014),(sx*.091,.677,sz*.091,.013)],"mustard-flat","chrome-steel",1.82+j*.024,slender=True)
        f.orb("rubber-shoe-"+str(j),"frame",(sx*.182,.010,sz*.182),(.015,.010,.015),"brown-black","rubber",2.0,steps=8)
        f.path("ring-tie-"+str(j),"frame",[(sx*.150,.290,sz*.150,.009),(sx*.169,.290,sz*.169,.010)],"mustard-flat","chrome-steel",2.11,slender=True)
        if glints:f.path("tube-glint-"+str(j),"frame",[(sx*.167,.128,sz*.174,.003),(sx*.131,.381,sz*.141,.003),(sx*.114,.514,sz*.122,.002)],"cream","chrome-steel",2.12,slender=True)
    for j in range(8):
        arc=[]
        for k in range(5):
            ang=pi*(j+k/4)/4
            arc.append((.238*cos(ang),.290,.238*sin(ang),.011))
        f.path("round-footrail-"+str(j),"frame",arc,"mustard-flat","chrome-steel",2.14,slender=True)
    f.turned("under-pan","frame",[(.659,0),(.659,.104),(.669,.153),(.680,.160),(.685,.153),(.685,0)],"brown-black","birch-plywood",2.23)
    f.turned("swivel-bearing","seat",[(-.018,0),(-.018,.080),(-.012,.094),(-.002,.094),(.006,.078),(.006,0)],"mustard-flat","chrome-steel",2.28)
    f.stack("vinyl-skirt","pad",[(.698,0,.148,.148,2),(.704,0,.173,.173,2),(.726,0,.180,.180,2),(.738,0,.175,.175,2)],"burnt-orange-flat","pu-leatherette",2.33)
    f.stack("vinyl-crown","pad",[(.731,0,.174,.174,2),(.743,0,.176,.176,2),(.751,0,.157,.157,2),(.752,0,.134,.134,2)],"teal-flat","pu-leatherette",2.41)
    if seams:
        for j in range(8):
            arc=[]
            for k in range(5):
                ang=pi*(j+k/4)/4;arc.append((.177*cos(ang),.735,.177*sin(ang),.0035))
            f.path("cream-piping-"+str(j),"pad",arc,"cream","pu-leatherette",2.49,slender=True)
    f.path("swept-back-stay","backrest",[(-.112,.694,0,.014),(-.163,.706,0,.018),(-.186,.749,0,.017),(-.190,.814,0,.015)],"mustard-flat","chrome-steel",2.27,slender=True)
    f.stack("curved-back-pad","backrest",[(.779,-.181,.017,.106,3),(.788,-.184,.026,.137,3),(.815,-.184,.027,.146,3),(.850,-.183,.025,.140,3),(.869,-.180,.017,.113,3)],"teal-flat","pu-leatherette",2.45)
    for j,offset in enumerate(stitch):
        f.path("back-pad-flute-"+str(j),"backrest",[(-.159,.793,offset,.0025),(-.157,.826,offset,.003),(-.161,.856,offset,.0025)],"cream","pu-leatherette",2.55,slender=True)
    ch=decisions(("Diner stool with a teal padded back, burnt-orange vinyl welt and a foot ring.","Barhocker mit petrolfarbener Lehne, oranger Sitzkante und Fußring."),("Four splayed tubes carry a revolving biscuit-shaped cushion.","Vier gespreizte Rohre tragen das drehbare runde Polster."),(f"{len(stitch)} cream flutes on the padded back.",f"{len(stitch)} cremefarbene Steppnähte an der Lehne."),("Underseat fasteners are omitted.","Verdeckte Sitzschrauben entfallen."))
    f.write(ch,ch,{"en":"Two-tone swivel bar stool.","de":"Zweifarbiger drehbarer Barhocker."} if s==50 else None)

if __name__=="__main__":
    diner(50,[-.080,-.040,0,.040,.080],True,True)
    diner(100,[-.062,0,.062],True,False)
    diner(200,[-.040,.040],False,False)
    diner(500,[],False,False)
