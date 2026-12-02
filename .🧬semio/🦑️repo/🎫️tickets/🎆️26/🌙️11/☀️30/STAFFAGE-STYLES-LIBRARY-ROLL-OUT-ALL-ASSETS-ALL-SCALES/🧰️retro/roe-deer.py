"""🦌 Summer roe buck with a pale rump, slender cannons and two three-point antlers."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-32-study"

def capreolus(s,burrs,dew,face):
    f=Fig("roe-deer","🐕️animals/roe-deer",s,pen={50:.022,100:.017,200:.013,500:.009}[s])
    f.run("high-croup","pelvis",[(-.109,.002,.033,.036,2),(-.084,-.006,.091,.073,2),(-.025,-.006,.117,.088,2),(.084,-.003,.117,.089,2),(.187,-.038,.091,.081,2),(.277,-.046,.072,.077,2)],"burnt-orange-flat","summer-coat",2)
    f.run("summer-ribcage","thorax",[(.102,-.033,.094,.084,2),(.195,-.046,.110,.093,2),(.301,-.059,.132,.101,2),(.406,-.075,.131,.096,2),(.498,-.080,.113,.083,2),(.583,-.081,.089,.065,2),(.620,-.081,.051,.041,2)],"burnt-orange-flat","summer-coat",2.08)
    f.run("cream-rump","pelvis",[(-.113,-.003,.025,.023,2),(-.104,-.010,.061,.043,2),(-.092,-.008,.078,.050,2),(-.080,.007,.064,.043,2)],"cream","white-coat",2.15)
    f.run("upright-neck","neck",[(.512,-.060,.095,.075,2),(.562,-.014,.098,.067,2),(.614,.060,.076,.056,2),(.686,.136,.065,.044,2),(.756,.188,.050,.038,2)],"mustard-flat","summer-coat",2.23)
    f.run("long-mask","head",[(.729,.189,.033,.031,3),(.760,.190,.053,.044,3),(.800,.187,.055,.046,3),(.848,.160,.047,.040,3),(.891,.131,.034,.029,3),(.937,.102,.018,.019,3)],"burnt-orange-flat","summer-coat",2.37)
    f.run("pale-jaw","jaw",[(.769,.161,.026,.032,2),(.817,.146,.030,.035,2),(.877,.113,.019,.027,2),(.931,.091,.011,.017,2)],"cream","white-coat",2.36)
    f.orb("nose-leather","head",(.935,.100,0),(.011,.013,.020),"brown-black","bare-skin",2.50,steps=8)
    for side,sign in [("n",-1),("f",1)]:
        f.path("large-ear-"+side,"ear-"+side,[(.779,.233,sign*.028,.013),(.779,.258,sign*.044,.021),(.775,.293,sign*.061,.024),(.766,.328,sign*.078,.014),(.757,.354,sign*.088,.0025)],"burnt-orange-flat","summer-coat",2.39,slender=True)
        if face:f.path("inner-ear-"+side,"ear-"+side,[(.793,.258,sign*.044,.009),(.792,.292,sign*.060,.013),(.779,.324,sign*.076,.005)],"cream","white-coat",2.49,slender=True)
        f.orb("eye-"+side,"head",(.824,.199,sign*.042),(.0095,.009,.005),"brown-black","bare-skin",2.57,steps=8)
        f.path("antler-beam-"+side,"head",[(.821,.229,sign*.027,.012),(.825,.261,sign*.034,.012),(.841,.304,sign*.052,.010),(.837,.351,sign*.059,.008),(.842,.388,sign*.064,.006),(.850,.415,sign*.068,.002)],"mustard-flat","antler-bone",2.52,slender=True)
        f.path("brow-tine-"+side,"head",[(.839,.300,sign*.051,.010),(.859,.305,sign*.056,.008),(.879,.315,sign*.060,.005),(.901,.326,sign*.063,.002)],"mustard-flat","antler-bone",2.53,slender=True)
        f.path("back-tine-"+side,"head",[(.837,.358,sign*.060,.008),(.832,.378,sign*.064,.006),(.825,.401,sign*.066,.004),(.827,.417,sign*.067,.0015)],"mustard-flat","antler-bone",2.54,slender=True)
        if burrs:f.orb("antler-burr-"+side,"head",(.825,.255,sign*.034),(.016,.009,.016),"brown-black","antler-bone",2.55,steps=8)
        for leg,segments in [("h",[("thigh",.058,.040),("shank",.037,.024),("cannon",.024,.016)]),("f",[("humerus",.048,.035),("forearm",.032,.021),("cannon",.023,.015)])]:
            foot=leg+side
            for j,(tag,r,w) in enumerate(segments):
                b=tag+"-"+foot;L=f.rest[b]["length"]
                f.limb("coat-"+b,b,[(-.010,0,r*.91,r*.78,2),(.26*L,.003,r,r*.79,2),(.71*L,.002,w*1.14,w,2),(L+.009,0,w,w*.89,2)],"burnt-orange-flat" if j<2 else "mustard-flat","summer-coat",2.20 if sign<0 else 1.76)
            b="hoof-"+foot;x,y,z=f.rest[b]["o"]
            for j,off in enumerate([-.009,.009]):
                f.slab(f"claw-{foot}-{j}",b,[(x-.013,y+.002),(x+.012,y-.006),(x+.040,y-.048),(x+.046,y-.072),(x+.010,y-.075),(x-.011,y-.051)],z+off-.009,z+off+.009,"brown-black","hoof-horn",2.35)
                if dew:f.orb(f"dew-{foot}-{j}",b,(x-.014,y-.022,z+off),(.006,.009,.006),"brown-black","hoof-horn",2.37,steps=8)
    ch=decisions(("Summer roe buck with a white rump mirror and three-point antlers.","Sommerlicher Rehbock mit weißem Spiegel und dreizackigem Gehörn."),("Long legs, upright ears and short branched beams stay clear in silhouette.","Lange Läufe, aufrechte Lauscher und kurze verzweigte Stangen bleiben klar erkennbar."),("Burrs, inner ears and dewclaws reduce independently with scale.","Rosen, Ohrmuscheln und Afterklauen reduzieren sich je nach Maßstab."),("Individual hairs are omitted.","Einzelne Haare entfallen."))
    f.write(ch,ch,{"en":"Copper roe buck with ochre antlers.","de":"Kupferfarbener Rehbock mit ockerfarbenem Gehörn."} if s==50 else None)

if __name__=="__main__":
    capreolus(50,True,True,True)
    capreolus(100,True,False,True)
    capreolus(200,False,False,True)
    capreolus(500,False,False,False)
