"""🐕 Golden Labrador with broad muzzle, pendant ears and a tapering otter tail."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-31-study"

def retriever(s,toes,lip,glints):
    f=Fig("labrador-dog","🐕️animals/labrador-dog",s,pen={50:.023,100:.018,200:.013,500:.009}[s])
    f.run("haunch","pelvis",[(-.118,-.011,.036,.048,2),(-.088,-.003,.082,.084,2),(-.026,-.008,.109,.106,2),(.067,-.023,.110,.108,2),(.156,-.040,.085,.098,2)],"mustard-flat","short-fur",2.0)
    f.run("retriever-ribs","lumbar",[(.012,-.039,.083,.086,2),(.092,-.041,.103,.106,2),(.209,-.038,.122,.121,2),(.311,-.045,.141,.129,2),(.412,-.048,.128,.116,2),(.492,-.056,.104,.087,2),(.516,-.052,.064,.065,2)],"mustard-flat","short-fur",2.08)
    f.run("chest-bib","thorax",[(.347,-.088,.072,.088,2),(.416,-.083,.097,.083,2),(.484,-.062,.081,.074,2),(.521,-.019,.063,.071,2)],"cream","short-fur",2.11)
    f.run("neck-ruff","neck",[(.411,-.020,.103,.091,2),(.477,.029,.099,.085,2),(.551,.091,.088,.074,2),(.622,.141,.061,.061,2)],"mustard-flat","short-fur",2.17)
    f.run("blocky-skull","head",[(.579,.148,.037,.044,3),(.605,.159,.059,.058,3),(.649,.157,.066,.068,3),(.692,.151,.059,.064,3),(.734,.146,.039,.051,3)],"mustard-flat","short-fur",2.32)
    f.run("square-muzzle","head",[(.685,.137,.039,.056,3),(.731,.134,.037,.052,3),(.781,.132,.029,.044,3),(.827,.130,.026,.037,3),(.847,.128,.018,.032,3)],"cream","short-fur",2.38)
    f.orb("nose-leather","head",(.841,.142,0),(.017,.017,.034),"brown-black","bare-skin",2.53,steps=12 if s<=100 else 8)
    f.run("lower-jaw","jaw",[(.645,.124,.019,.035,3),(.700,.114,.019,.040,3),(.769,.108,.015,.033,3),(.831,.109,.009,.025,3)],"mustard-flat","short-fur",2.35)
    if lip:
        f.run("tongue","jaw",[(.741,.117,.006,.020,2),(.799,.113,.005,.019,2),(.837,.108,.006,.013,2)],"burnt-orange-flat","tongue-mucosa",2.41)
    for side,sign in [("n",-1),("f",1)]:
        f.slab("drop-ear-"+side,"ear-"+side,[(.637,.196),(.670,.204),(.690,.187),(.689,.144),(.669,.104),(.646,.077),(.626,.092),(.620,.129),(.626,.174)],*sorted((sign*.053,sign*.080)),"burnt-orange-flat","short-fur",2.48)
        f.orb("eye-"+side,"head",(.707,.171,sign*.055),(.010,.009,.006),"brown-black","cornea",2.49,steps=8)
        if glints:
            f.orb("catchlight-"+side,"head",(.711,.174,sign*.06),(.003,.003,.0024),"cream","cornea",2.54,steps=8)
        for leg,segments in [("f",[("humerus",.055,.042),("forearm",.040,.023),("metacarpus",.025,.018)]),("h",[("thigh",.079,.054),("shank",.050,.032),("metatarsus",.029,.020)])]:
            foot=leg+side
            for i,(tag,r,w) in enumerate(segments):
                b=tag+"-"+foot;L=f.rest[b]["length"]
                f.limb("fur-"+b,b,[(-.013,0,r*.91,r*.80,2),(.32*L,.005,r,r*.79,2),(.74*L,.003,w*1.17,w,2),(L+.009,0,w,w*.91,2)],"mustard-flat" if i<2 else "cream","short-fur",2.19 if sign<0 else 1.77)
            b="paw-"+foot;x,y,z=f.rest[b]["o"]
            f.run("round-paw-"+foot,b,[(x-.019,y-.009,.014,.017,3),(x+.002,y-.011,.021,.023,3),(x+.025,y-.018,.015,.027,3),(x+.044,y-.023,.008,.021,3)],"cream","short-fur",2.31,zc=z)
            for i,off in enumerate(toes):
                f.orb(f"nail-{foot}-{i}",b,(x+.041,y-.023,z+off),(.007,.005,.004),"brown-black","claw-horn",2.39,steps=8)
    for j,(a,b,r,w) in enumerate([((-.063,.047),(-.19,-.026),.043,.038),((-.18,-.019),(-.300,-.074),.036,.025),((-.293,-.070),(-.398,-.088),.025,.003)]):
        bone="tail-"+str(j+1);f.path("otter-"+bone,bone,[(a[0],a[1],0,r),((a[0]+b[0])*.5,(a[1]+b[1])*.5-.004,0,(r+w)*.51),(b[0],b[1],0,w)],"mustard-flat","short-fur",1.94,slender=True)
    ch=decisions(("Yellow Labrador with a deep chest and otter tail.","Gelber Labrador mit tiefem Brustkorb und Otterrute."),("Block muzzle, drooping ears and light paws define the breed.","Kantiger Fang, Hängeohren und helle Pfoten prägen die Rasse."),(f"{len(toes)} visible nails per paw.",f"{len(toes)} sichtbare Krallen je Pfote."),("Individual hairs are omitted.","Einzelne Haare entfallen."))
    f.write(ch,ch,{"en":"Golden Labrador with amber ears.","de":"Goldener Labrador mit bernsteinfarbenen Ohren."} if s==50 else None)

if __name__=="__main__":
    retriever(50,[-.015,-.005,.005,.015],True,True)
    retriever(100,[-.014,0,.014],True,False)
    retriever(200,[-.010,.010],False,False)
    retriever(500,[],False,False)
