"""🥁 Marching bass drum in its folding cradle beside an upright snare and carrier."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-47-study"
def march(s,basslugs,snarelugs,wires):
    f=Fig("used-marching-snare-and-bass-drum","🪑️objects/used-marching-snare-and-bass-drum",s,pen={50:.012,100:.009,200:.007,500:.005}[s])
    def rod(tag,b,stations,c,m,z):f.path(tag,b,stations,c,m,z)
    for k,z in enumerate([-.080,.080]):
        rod("floor-runner-"+str(k),"stand",[(-.272,.011,z,.010),(.272,.011,z,.010)],"brown-black","steel-coated",1.01)
        for tag,x in [("front",.235),("rear",-.235)]:
            rod(f"cradle-{tag}-{k}","stand",[(0,.025,z,.009),(0,.14,z,.011),(x,.334,z,.010)],"teal-flat","steel-coated",1.10)
            rod(f"foam-{tag}-{k}","stand",[(x*.78,.29,z,.015),(x,.334,z,.015)],"brown-black","rubber",1.12)
    rod("stand-crossbar","stand",[(0,.137,-.08,.010),(0,.137,.08,.010)],"mustard-flat","steel-coated",1.12)
    f.wheel("lacquered-bass-shell","bass",.305,.294,-.178,.178,"burnt-orange-flat","birch-lacquer",1.25)
    for k,z in enumerate([-.179,.179]):
        f.wheel("calfskin-head-"+str(k),"bass",.305,0,z-.001,z+.001,"cream","calfskin",1.30)
        f.wheel("wood-hoop-"+str(k),"bass",.319,.297,z-.017,z+.017,"mustard-flat","beech-lacquer",1.32)
    for i in range(basslugs):
        a=i*math.tau/basslugs;x,y=.306*math.cos(a),.555+.306*math.sin(a)
        rod("bass-tensioner-"+str(i),"bass",[(x,y,-.185,.004),(x,y,.185,.004)],"teal-flat","zinc-nickel",1.35)
        f.orb("lug-block-"+str(i),"bass",(x,y,0),(.012,.012,.024),"mustard-flat","zinc-nickel",1.36)
    f.turned("deep-snare","snare",[(.012,.164),(.012,.178),(.315,.178),(.317,.166)],"teal-flat","pvc-wrap",1.31)
    for k,h in enumerate([.010,.317]):
        f.turned("snare-head-"+str(k),"snare",[(h,0),(h,.176),(h+.002,.176),(h+.002,0)],"cream","pet-coated",1.35)
        f.turned("snare-rim-"+str(k),"snare",[(h-.010,.178),(h-.010,.188),(h+.012,.190),(h+.012,.180)],"mustard-flat","chrome-steel",1.38)
    for i in range(snarelugs):
        a=i*math.tau/snarelugs;x,z=.764+.181*math.cos(a),.181*math.sin(a)
        rod("snare-tensioner-"+str(i),"snare",[(x,.018,z,.003),(x,.312,z,.003)],"burnt-orange-flat","chrome-steel",1.38)
    for j in range(wires):
        z=-.021+j*.042/max(1,wires-1)
        rod("snare-wire-"+str(j),"snare-strainer",[(.589,.008,z,.001),(.938,.008,z,.001)],"brown-black","steel-wire",1.39)
    for tag,x,y in [("bass",-.356,.545),("snare",.502,.29)]:
        b=tag+"-carrier"
        f.stack(tag+"-chest-plate",b,[(y-.110,x,.003,.098,8),(y-.078,x,.003,.12,8),(y+.110,x,.003,.119,8)],"mustard-flat","aluminium",1.20)
        f.stack(tag+"-belly-pad",b,[(y-.110,x-.009,.006,.097,6),(y-.015,x-.010,.006,.111,5)],"brown-black","foam-pad",1.22)
        reach=.205 if tag=="bass" else .177
        for j,z in enumerate([-.096,.096]):
            rod(f"{tag}-shoulder-{j}",b,[(x,y+.054,z,.012),(x-.012,y+.314,z,.012),(x-.046,y+.421,z,.012),(x-.09,y+.46,z,.012),(x-.135,y+.468,z,.011),(x-.172,y+.434,z,.011),(x-reach,y+.338,z,.010)],"teal-flat","aluminium",1.24)
            rod(f"{tag}-shoulder-pad-{j}",b,[(x-.051,y+.428,z,.017),(x-.100,y+.464,z,.018),(x-.142,y+.458,z,.016)],"brown-black","foam-pad",1.26)
    for i,(tag,z) in enumerate([("r",-.035),("l",.035)]):
        f.run("stick-"+tag,"stick-"+tag,[(.568,.337,.005,.005,2),(.611,.337,.007,.007,2),(.908,.337,.005,.005,2),(.946,.337,.003,.003,2),(.961,.337,.006,.006,2)],"mustard-flat","hickory",1.41,zc=z)
    ch=decisions(("Lacquered bass drum rests in a low cradle beside a deep marching snare.","Lackierte große Trommel in flachem Ständer neben einer tiefen Marsch-Snare."),("Two padded shoulder carriers, gold hoops and paired wooden sticks distinguish the marching set.","Zwei gepolsterte Schulterträger, goldene Spannreifen und zwei Holzstöcke kennzeichnen das Marschset."),(f"{basslugs} bass tension rods and {snarelugs} snare tension rods.",f"{basslugs} Spannstangen an der großen Trommel und {snarelugs} an der Snare."),("Fine scratches on the chrome are omitted.","Feine Chromkratzer entfallen."))
    f.write(ch,ch,{"en":"Used marching snare and bass drum with carriers.","de":"Gebrauchte Marsch-Snare und große Trommel mit Trägern."} if s==50 else None)
if __name__=="__main__":
    march(50,12,10,8)
    march(100,10,8,5)
    march(200,7,6,3)
    march(500,5,4,1)
