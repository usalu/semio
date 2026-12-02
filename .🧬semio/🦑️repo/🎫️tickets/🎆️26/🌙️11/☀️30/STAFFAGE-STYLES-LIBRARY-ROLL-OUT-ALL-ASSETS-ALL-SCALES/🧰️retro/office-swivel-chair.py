"""🪑 Five-spoke rolling office chair with channel-quilted upholstery and twin castors."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-34-study"

def swivel(s,quilt,rims,levers):
    f=Fig("office-swivel-chair","🛋️furniture/office-swivel-chair",s,pen={50:.023,100:.018,200:.013,500:.009}[s])
    steel="steel-painted";plastic="pa-plastic"
    for tag,x,z in [("front",.300,0),("side-a",.093,.285),("side-b",.093,-.285),("back-a",-.243,.176),("back-b",-.243,-.176)]:
        arm="arm-"+tag;fork="swivel-"+tag;wheel="castor-"+tag
        f.path("star-"+tag,arm,[(0,.097,0,.026),(x*.33,.094,z*.33,.023),(x*.78,.072,z*.78,.017),(x,.055,z,.018)],"teal-flat",plastic,2.01,slender=True)
        f.path("fork-"+tag,fork,[(x,.067,z,.011),(x,.047,z,.013),(x-.013,.035,z,.014),(x-.019,.026,z,.010)],"mustard-flat",steel,2.12,slender=True)
        for j,off in enumerate([-.019,.019]):
            f.orb(f"castor-{tag}-{j}",wheel,(x-.020,.025,z+off),(.025,.025,.009),"brown-black","rubber",2.16,steps=12 if rims else 8)
            if rims:f.orb(f"hub-{tag}-{j}",wheel,(x-.020,.025,z+off*1.42),(.010,.010,.003),"mustard-flat",plastic,2.19,steps=8)
    f.stack("centre-boss","base",[(.056,0,.035,.035,2),(.067,0,.044,.044,2),(.117,0,.040,.040,2),(.129,0,.029,.029,2)],"teal-flat",plastic,2.16)
    f.turned("column-shroud","column-sleeve",[(-.054,0),(-.054,.024),(.184,.026),(.191,.024),(.191,0)],"brown-black",plastic,2.21)
    f.turned("lift-piston","column",[(.060,0),(.060,.014),(.256,.014),(.271,.017),(.271,0)],"mustard-flat",steel,2.22)
    f.stack("tilt-plate","seat",[(.339,0,.058,.052,3),(.348,0,.095,.073,3),(.384,.005,.107,.081,3),(.392,.010,.098,.075,3)],"brown-black",steel,2.30)
    f.stack("seat-bucket","seat",[(.384,.010,.191,.201,4),(.392,.010,.218,.231,4),(.411,.010,.224,.233,4)],"burnt-orange-flat",plastic,2.33)
    f.stack("waterfall-pad","seat",[(.402,.010,.221,.229,3),(.416,.010,.230,.240,3),(.440,.010,.224,.235,3),(.449,.008,.207,.216,3)],"teal-flat","fabric-upholstery",2.38)
    for tag,sign in [("left",1),("right",-1)]:
        f.path("arm-standard-"+tag,"seat",[(-.020,.381,sign*.188,.017),(-.021,.390,sign*.267,.019),(-.022,.420,sign*.286,.018),(-.024,.613,sign*.286,.017),(-.024,.642,sign*.288,.020)],"mustard-flat",steel,2.39,slender=True)
        f.run("arm-cap-"+tag,"seat",[(-.140,.647,.009,.026,3),(-.123,.646,.013,.040,3),(.083,.646,.013,.042,3),(.110,.647,.008,.030,3)],"brown-black",plastic,2.47,zc=sign*.288)
    if levers:
        f.path("seat-control","seat",[(0,.372,-.065,.006),(.023,.367,-.167,.006),(.040,.369,-.248,.008)],"mustard-flat",steel,2.37,slender=True)
        f.orb("paddle","seat",(.042,.369,-.249),(.027,.008,.017),"brown-black",plastic,2.40,steps=8)
    f.path("back-spine","backrest",[(-.167,.372,0,.026),(-.222,.409,0,.026),(-.251,.540,0,.023),(-.279,.706,0,.022)],"brown-black",steel,2.32,slender=True)
    f.stack("curved-back-shell","backrest",[(.497,-.246,.012,.102,3),(.543,-.253,.017,.155,3),(.675,-.277,.020,.176,3),(.832,-.304,.019,.168,3),(.959,-.319,.018,.159,3),(1.003,-.327,.013,.121,3)],"burnt-orange-flat",plastic,2.42)
    f.stack("upholstered-back","backrest",[(.507,-.234,.015,.099,3),(.554,-.237,.023,.151,3),(.684,-.257,.024,.168,3),(.833,-.284,.023,.163,3),(.957,-.302,.023,.150,3),(.994,-.310,.015,.119,3)],"teal-flat","fabric-upholstery",2.46)
    for j,z in enumerate(quilt):
        f.path("quilt-channel-"+str(j),"backrest",[(-.219,.559,z,.003),(-.234,.671,z,.004),(-.264,.817,z,.004),(-.288,.953,z,.003)],"cream","fabric-upholstery",2.54,slender=True)
    ch=decisions(("Rolling five-star swivel chair with channel-quilted teal cushions.","Drehstuhl mit fünfstrahligem Rollenfuß und petrolfarbenen Stepppolstern."),("Twin castors, lift column, padded arms and curved back stay articulated.","Doppelrollen, Hubsäule, Armauflagen und geschwungene Lehne bleiben beweglich."),(f"{len(quilt)} vertical upholstery channels.",f"{len(quilt)} vertikale Steppnähte."),("Hidden mechanism springs are omitted.","Verdeckte Mechanikfedern entfallen."))
    f.write(ch,ch,{"en":"Two-tone upholstered office chair.","de":"Zweifarbiger gepolsterter Bürostuhl."} if s==50 else None)

if __name__=="__main__":
    swivel(50,[-.100,-.050,0,.050,.100],True,True)
    swivel(100,[-.090,-.030,.030,.090],True,True)
    swivel(200,[-.065,.065],False,True)
    swivel(500,[],False,False)
