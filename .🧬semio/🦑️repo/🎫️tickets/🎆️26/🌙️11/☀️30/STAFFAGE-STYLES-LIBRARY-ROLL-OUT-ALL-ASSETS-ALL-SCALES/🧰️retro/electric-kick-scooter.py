"""🛴 Eight-and-a-half-inch electric kick scooter with hinged tiller and a deck battery."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-54-study"
def kick(s,n,grooves,neck,mark):
    f=Fig("electric-kick-scooter","🚜️vehicles/electric-kick-scooter",s,pen={50:.007,100:.005,200:.004,500:.003}[s])
    f.board("battery-deck","deck",[(-.304,-.057),(-.289,-.075),(.239,-.075),(.268,-.055),(.268,.055),(.239,.075),(-.289,.075),(-.304,.057)],.095,.148,"burnt-orange-flat","anodised",1.14)
    f.board("griptape","deck",[(-.283,-.059),(.235,-.059),(.247,-.047),(.247,.047),(.235,.059),(-.283,.059)],.149,.154,"brown-black","griptape",1.16)
    for i,x in enumerate(grooves):
        f.path("traction-mark-"+str(i),"deck",[(x,.155,-.045,.0025),(x+.018,.155,.045,.0025)],"mustard-flat","griptape",1.18)
    f.slab("curved-neck","deck",neck,-.042,.042,"teal-flat","anodised",1.17)
    for name,x in [("front",.430),("rear",-.430)]:
        b="wheel-"+name[0]
        for tag,r,t,col,mat,z in [("tyre",.108,.025,"brown-black","rubber",1.01),("rim",.077,.026,"cream","anodised",1.03),("hub",.056 if x>0 else .031,.028,"teal-flat","motor-alloy" if x>0 else "anodised",1.05)]:
            poly=[(x+r*math.cos(math.tau*j/n),.108+r*math.sin(math.tau*j/n)) for j in range(n)]
            f.slab(name+"-"+tag,b,poly,-t,t,col,mat,z)
    for side,z in [("left",.034),("right",-.034)]:
        f.path("tail-stay-"+side,"deck",[(-.286,.120,z,.014),(-.430,.108,z,.012)],"teal-flat","anodised",1.09)
        f.path("blade-"+side,"fork",[(.389,.377,0,.019),(.411,.264,z,.015),(.430,.108,z,.013)],"teal-flat","anodised",1.11)
    f.path("rear-mudguard","deck",[(-.548,.147,0,.009),(-.525,.187,0,.009),(-.478,.215,0,.010),(-.428,.220,0,.010),(-.363,.204,0,.009),(-.319,.153,0,.009)],"burnt-orange-flat","plastic",1.12)
    f.path("stand","deck",[(.103,.097,.083,.007),(-.028,.096,.086,.007)],"brown-black","anodised",1.14)
    f.orb("hinge","fork",(.379,.379,0),(.033,.034,.042),"mustard-flat","anodised",1.19)
    f.path("folding-stem","stem",[(.386,.390,0,.024),(.384,.453,0,.022),(.293,1.065,0,.021)],"teal-flat","anodised",1.21)
    f.path("fold-latch","stem",[(.369,.409,.026,.008),(.347,.462,.026,.009)],"burnt-orange-flat","anodised",1.23)
    f.path("handlebar","stem",[(.287,1.092,-.198,.011),(.290,1.092,.198,.011)],"mustard-flat","anodised",1.24)
    for side,z in [("left",1),("right",-1)]:
        f.path("grip-"+side,"stem",[(.289,1.092,z*.095,.018),(.289,1.092,z*.215,.018)],"brown-black","rubber",1.26)
    f.orb("dash","stem",(.289,1.083,0),(.032,.026,.029),"brown-black","plastic",1.27)
    f.orb("front-led","stem",(.318,1.083,0),(.008,.013,.012),"cream","plastic",1.29)
    f.path("rear-disc","wheel-r",[(-.433,.108,-.028,.027),(-.433,.108,-.032,.027)],"mustard-flat","steel-disc",1.08)
    if mark:f.orb("tail-marker","deck",(-.545,.151,0),(.006,.010,.018),"mustard-flat","plastic",1.20)
    ch=decisions(("Folding electric scooter with a low battery deck and front hub motor.","Faltbarer Elektroroller mit tiefem Akkutrittbrett und Vorderradnabenmotor."),("The teal stem folds at its ochre hinge above the neck.","Der türkise Lenkholm klappt am ockerfarbenen Gelenk über dem Rahmenhals."),(f"{len(grooves)} diagonal grip marks.",f"{len(grooves)} diagonale Grifflinien."),("Charging-port contacts are omitted.","Ladebuchsenkontakte entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Folding electric kick scooter.","de":"Faltbarer Elektro-Tretroller."} if s==50 else None)
if __name__=="__main__":
    kick(50,24,[-.234,-.172,-.110,-.048,.014,.076,.138,.200],[(.219,.102),(.257,.099),(.408,.274),(.416,.321),(.378,.319),(.309,.245),(.246,.161)],True)
    kick(100,20,[-.21,-.12,-.03,.06,.15],[(.219,.103),(.257,.099),(.409,.278),(.415,.321),(.377,.318),(.246,.161)],True)
    kick(200,16,[-.182,-.006,.17],[(.219,.104),(.259,.100),(.414,.289),(.413,.321),(.377,.317),(.245,.159)],False)
    kick(500,12,[],[(.219,.104),(.259,.101),(.414,.291),(.413,.321),(.375,.317),(.245,.159)],False)
