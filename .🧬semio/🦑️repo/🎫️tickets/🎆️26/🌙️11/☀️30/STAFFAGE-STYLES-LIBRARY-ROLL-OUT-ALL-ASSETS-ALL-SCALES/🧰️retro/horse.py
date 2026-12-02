"""🐎 Chestnut horse with a black crest, hooked hocks and sweeping tail."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-30-study"

def chestnut(s,crest,stockings,blaze,ear):
    f=Fig("horse","🐕️animals/horse",s,pen={50:.044,100:.034,200:.025,500:.018}[s])
    f.run("hindquarter","pelvis",[(-.272,-.021,.067,.096,2),(-.222,-.008,.199,.207,2),(-.100,.003,.258,.248,2),(.091,-.012,.285,.271,2),(.289,-.071,.241,.244,2),(.467,-.083,.207,.230,2)],"burnt-orange-flat","short-coat",2.01)
    f.run("deep-barrel","lumbar",[(.103,-.057,.200,.235,2),(.305,-.086,.263,.270,2),(.575,-.101,.317,.302,2),(.824,-.105,.328,.295,2),(1.043,-.102,.304,.272,2),(1.246,-.089,.289,.219,2),(1.419,-.141,.186,.166,2),(1.461,-.165,.079,.095,2)],"burnt-orange-flat","short-coat",2.12)
    f.run("withers","thorax",[(.621,.083,.101,.174,3),(.875,.120,.116,.184,3),(1.096,.154,.147,.165,3),(1.293,.123,.141,.129,3),(1.400,.025,.113,.108,3)],"burnt-orange-flat","short-coat",2.18)
    for i,(stations,m) in enumerate([([(1.232,-.014,.210,.145,3),(1.353,.051,.228,.151,3),(1.454,.174,.198,.130,3),(1.582,.311,.175,.109,3),(1.666,.389,.122,.091,3)],[(1.265,.204),(1.339,.258),(1.495,.417),(1.596,.503),(1.605,.460),(1.526,.388),(1.416,.321),(1.360,.230)]),([(1.509,.263,.161,.117,3),(1.603,.353,.176,.108,3),(1.697,.463,.159,.091,3),(1.807,.565,.110,.077,3)],[(1.556,.467),(1.622,.535),(1.755,.652),(1.794,.662),(1.786,.613),(1.696,.552),(1.631,.486)]),([(1.738,.510,.135,.086,3),(1.803,.588,.123,.084,3),(1.884,.656,.105,.075,3),(1.977,.693,.077,.064,3)],[(1.746,.633),(1.806,.695),(1.905,.757),(1.972,.778),(1.963,.726),(1.899,.709),(1.828,.661)])]):
        b="neck-"+str(i+1);f.run("arched-"+b,b,stations,"burnt-orange-flat","short-coat",2.23+i*.02)
        f.slab("swept-mane-"+b,b,m,-.044,.034,"brown-black","mane-tail-hair",2.39+i*.02)
        if i in crest:
            hi=m[2];lo=m[-2]
            f.path("mane-glint-"+b,b,[(hi[0]-.008,hi[1]-.015,-.045,.007),(lo[0]+.018,lo[1]+.021,-.046,.009)],"mustard-flat","mane-tail-hair",2.53,slender=True)
    f.run("long-head","head",[(1.831,.593,.078,.066,3),(1.931,.635,.132,.102,3),(2.024,.588,.144,.119,3),(2.127,.485,.127,.097,3),(2.221,.393,.098,.077,3),(2.309,.309,.056,.055,3),(2.354,.280,.029,.041,3)],"burnt-orange-flat","short-coat",2.40)
    f.orb("velvet-muzzle","head",(2.316,.288,0),(.044,.037,.055),"brown-black","bare-skin",2.54,steps=12 if s<=100 else 8)
    f.run("mandible","jaw",[(1.940,.539,.070,.075,2),(2.021,.498,.079,.093,2),(2.129,.420,.061,.071,2),(2.249,.319,.033,.052,2)],"burnt-orange-flat","short-coat",2.36)
    f.path("forelock","head",[(1.948,.758,0,.033),(1.993,.763,-.007,.036),(2.050,.712,-.006,.030),(2.098,.666,-.011,.010)],"brown-black","mane-tail-hair",2.57,slender=True)
    if blaze:
        f.path("blaze","head",[(2.090,.679,0,.026),(2.132,.625,0,.022),(2.204,.529,0,.021),(2.265,.439,0,.014),(2.311,.356,0,.009)],"cream","short-coat",2.55,slender=True)
    for side,sign in [("n",-1),("f",1)]:
        f.path("pricked-ear-"+side,"ear-"+side,[(2.015,.731,sign*.057,.029),(2.026,.793,sign*.065,.036),(2.033,.854,sign*.077,.026),(2.053,.930,sign*.083,.004)],"burnt-orange-flat","short-coat",2.49,slender=True)
        if ear:
            f.path("ear-ink-"+side,"ear-"+side,[(2.045,.785,sign*.068,.013),(2.053,.836,sign*.076,.015),(2.057,.885,sign*.083,.004)],"brown-black","bare-skin",2.61,slender=True)
        f.orb("eye-"+side,"head",(2.067,.646,sign*.103),(.024,.018,.012),"brown-black","eye-surface",2.63,steps=8)
        f.orb("nostril-"+side,"head",(2.337,.302,sign*.039),(.012,.009,.009),"mustard-flat","bare-skin",2.65,steps=8)
        for leg,segments in [("f",[("humerus",.138,.099),("radius",.087,.055),("cannon",.051,.039),("pastern",.047,.041)]),("h",[("thigh",.166,.122),("shank",.117,.067),("cannon",.063,.043),("pastern",.047,.041)])]:
            foot=leg+side
            for j,(part,r,w) in enumerate(segments):
                b=part+"-"+foot;L=f.rest[b]["length"]
                f.limb("coat-"+b,b,[(-.036,0,r*.91,r*.78,3),(.24*L,.006,r,r*.81,3),(.68*L,.009,r*.73,r*.63,3),(L+.018,0,w,w*.86,3)],"cream" if j>=2 and foot in stockings else "burnt-orange-flat","short-coat",2.25 if sign<0 else 1.77)
            if leg=="f":
                b="scapula-"+foot;L=f.rest[b]["length"];f.limb("shoulder-"+foot,b,[(-.015,0,.123,.093,3),(.38*L,.016,.155,.101,3),(.77*L,.014,.139,.085,3),(L+.039,0,.115,.073,3)],"burnt-orange-flat","short-coat",2.20 if sign<0 else 1.82)
            b="hoof-"+foot;x,y,z=f.rest[b]["o"]
            f.run("hoof-wall-"+foot,b,[(x-.065,y-.045,.029,.043,4),(x-.039,y-.035,.039,.061,4),(x+.014,y-.033,.041,.063,4),(x+.055,y-.046,.029,.049,4),(x+.073,y-.060,.013,.037,4)],"brown-black","hoof-horn",2.47,zc=z)
    for j,(a,b,r,w) in enumerate([((-.246,.159),(-.366,-.055),.063,.076),((-.355,-.031),(-.433,-.268),.070,.088),((-.419,-.236),(-.474,-.512),.077,.091),((-.467,-.471),(-.507,-.733),.079,.012)]):
        bone="tail-"+str(j+1);f.path("tail-sweep-"+str(j),bone,[(a[0],a[1],0,r),((a[0]+b[0])*.5-.007,(a[1]+b[1])*.5,0,(r+w)*.52),(b[0],b[1],.004,w)],"brown-black","mane-tail-hair",1.94,slender=True)
    ch=decisions(("Chestnut horse with black mane and tail, a white blaze and dark hooves.","Fuchs mit schwarzer Mähne und Schweif, weißer Blesse und dunklen Hufen."),("High withers flow into an arched neck and long head.","Hoher Widerrist geht in gebogenen Hals und langen Kopf über."),(f"{len(stockings)} pale stockings and {len(crest)} mane highlights.",f"{len(stockings)} helle Abzeichen an den Beinen und {len(crest)} Mähnenlichter."),("Individual hairs and veins are omitted.","Einzelne Haare und Adern entfallen."))
    f.write(ch,ch,{"en":"Chestnut horse with a swept mane.","de":"Fuchs mit geschwungener Mähne."} if s==50 else None)

if __name__=="__main__":
    chestnut(50,[0,1,2],["fn","hn","ff"],True,True)
    chestnut(100,[0,2],["fn","hn"],True,True)
    chestnut(200,[1],["fn","hn"],True,False)
    chestnut(500,[],["fn"],False,False)
