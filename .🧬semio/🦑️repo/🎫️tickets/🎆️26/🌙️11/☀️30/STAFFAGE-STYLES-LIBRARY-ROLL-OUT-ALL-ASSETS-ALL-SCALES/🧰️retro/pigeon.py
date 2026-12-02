"""🕊️ Rock pigeon with an iridescent bib, paired wing bars and pink walking feet."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-31-study"

def columba(s,primary,second,neckmarks,toenail):
    f=Fig("pigeon","🐕️animals/pigeon",s,pen={50:.006,100:.0045,200:.0035,500:.0025}[s])
    f.run("breast-keel","trunk",[(-.083,-.028,.009,.012,2),(-.057,-.024,.021,.022,2),(-.023,-.013,.035,.034,2),(.013,-.001,.045,.040,2),(.044,.002,.049,.041,2),(.070,.009,.047,.034,2),(.092,.020,.032,.026,2),(.106,.021,.014,.013,2)],"mustard-flat","plumage",2)
    f.run("dark-tail-band","tail",[(-.167,-.060,.003,.013,3),(-.154,-.056,.004,.020,3),(-.129,-.047,.005,.019,3),(-.110,-.038,.006,.017,3)],"brown-black","plumage",1.82)
    f.run("grey-tail-fan","tail",[(-.145,-.053,.004,.019,3),(-.109,-.040,.006,.020,3),(-.087,-.031,.008,.019,3),(-.058,-.023,.008,.014,3)],"teal-flat","plumage",1.86)
    for i,(a,b,r,w) in enumerate([((.061,.035),(.086,.072),.026,.022),((.083,.067),(.083,.098),.023,.018),((.082,.090),(.098,.112),.019,.016)]):
        f.path("puffed-neck-"+str(i),"neck-"+str(i+1),[(a[0],a[1],0,r),((a[0]+b[0])*.5,(a[1]+b[1])*.5,0,(r+w)*.52),(b[0],b[1],0,w)],"teal-flat","plumage",2.19+i*.01,slender=True)
    f.run("round-head","head",[(.074,.111,.008,.010,2),(.083,.113,.016,.014,2),(.098,.114,.0175,.017,2),(.115,.114,.015,.015,2),(.131,.109,.008,.009,2)],"teal-flat","plumage",2.33)
    f.run("beak","head",[(.123,.106,.005,.004,3),(.134,.105,.004,.004,3),(.145,.102,.002,.002,3),(.148,.100,.001,.001,3)],"brown-black","beak-keratin",2.44)
    f.orb("pale-cere","head",(.128,.110,0),(.006,.004,.005),"cream","cere-wax",2.48,steps=8)
    for side,sign in [("n",-1),("f",1)]:
        f.orb("amber-iris-"+side,"head",(.111,.118,sign*.013),(.0045,.0044,.003),"burnt-orange-flat","eye-tissue",2.46,steps=8)
        f.orb("pupil-"+side,"head",(.112,.118,sign*.015),(.0023,.0023,.0015),"brown-black","eye-tissue",2.48,steps=8)
        for j,(x,y) in enumerate(neckmarks):
            f.path(f"gorget-{side}-{j}","neck-2",[(x,y,sign*.019,.0024),(x+.005,y+.003,sign*.018,.0027),(x+.008,y+.007,sign*.016,.0015)],"burnt-orange-flat","plumage",2.34,slender=True)
        f.run("mantle-"+side,"humerus-"+side,[(-.061,-.008,.003,.002,2),(-.025,-.002,.013,.007,2),(.012,.009,.019,.011,2),(.039,.015,.019,.011,2),(.062,.020,.009,.006,2)],"teal-flat","plumage",2.20,zc=sign*.036)
        for i in primary:
            b=f"p{i}-{side}";L=f.rest[b]["length"]
            f.limb("flight-"+b,b,[(0,0,.003,.0015,2),(.25*L,.001,.0068,.004,3),(.65*L,.0006,.0062,.0038,3),(.96*L,0,.002,.002,2),(L,0,.0007,.0007,2)],"brown-black","remex",2.24+i*.001)
        for i in second:
            b=f"s{i}-{side}";L=f.rest[b]["length"]
            f.limb("grey-feather-"+b,b,[(0,0,.003,.003,2),(.33*L,0,.008,.005,3),(.77*L,.001,.008,.004,3),(L,0,.001,.001,2)],"teal-flat","remex",2.27)
        for j,profile in enumerate([[(-.046,-.016),(-.034,-.011),(-.004,.012),(.007,.012),(-.020,-.013),(-.040,-.022)],[(-.025,-.022),(-.010,-.014),(.020,.007),(.029,.006),(.005,-.014),(-.016,-.026)]]):
            f.slab(f"wing-bar-{side}-{j}","forearm-"+side,profile,*sorted((sign*.031,sign*.043)),"brown-black","plumage",2.39)
        for tag,r in [("thigh",.008),("shank",.005),("tarsus",.003)]:
            b=tag+"-"+side;L=f.rest[b]["length"]
            f.limb("leg-"+b,b,[(-.002,0,r,r*.79,2),(.45*L,0,r*.86,r*.72,2),(L+.001,0,r*.63,r*.62,2)],"mustard-flat" if tag=="thigh" else "burnt-orange-flat","plumage" if tag=="thigh" else "bare-skin",1.91)
        b="toes-"+side;x,y,z=f.rest[b]["o"]
        for j,(dx,dz) in enumerate([(.028,0),(.022,.012),(.020,-.011),(-.013,.003)]):
            f.path(f"toe-{side}-{j}",b,[(x,y,z,.0025),(x+.51*dx,y-.001,z+.48*dz,.0021),(x+dx,y-.003,z+dz,.0016)],"burnt-orange-flat","bare-skin",2.02,slender=True)
            if toenail:f.path(f"claw-{side}-{j}",b,[(x+dx*.92,y-.002,z+dz*.95,.0015),(x+dx*1.12,y-.003,z+dz*1.06,.0006)],"brown-black","claw-horn",2.08,slender=True)
    ch=decisions(("Stocky city pigeon with a shingled teal gorget and two black wing bars.","Gedrungene Stadttaube mit petrolfarbenem Kehlfleck und zwei schwarzen Flügelbinden."),("Round breast, short bill, pale cere and a banded tail remain distinct.","Runde Brust, kurzer Schnabel, helle Wachshaut und gebänderter Schwanz bleiben erkennbar."),(f"{len(primary)} primaries and {len(second)} secondaries per wing.",f"{len(primary)} Hand- und {len(second)} Armschwingen je Flügel."),("Hairlike feather filaments are omitted.","Haarfeine Federfilamente entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"City pigeon with dark wing bars.","de":"Stadttaube mit dunklen Flügelbinden."} if s==50 else None)

if __name__=="__main__":
    columba(50,[1,2,3,4,5,6,7,8,9,10],[1,3,5,7,9],[(.076,.071),(.084,.065),(.089,.075)],True)
    columba(100,[1,3,5,7,9,10],[1,4,7,10],[(.080,.072),(.089,.069)],True)
    columba(200,[2,5,8,10],[2,6,9],[(.082,.073)],False)
    columba(500,[3,7,10],[3,8],[],False)
