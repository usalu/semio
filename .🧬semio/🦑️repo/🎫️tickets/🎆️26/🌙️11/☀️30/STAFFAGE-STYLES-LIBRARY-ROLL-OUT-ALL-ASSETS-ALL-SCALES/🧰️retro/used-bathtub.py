"""🛁 Salvaged enamel bathtub standing on its end on a moving blanket."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-44-study"
def bath(s,folds,chips,levels):
    f=Fig("used-bathtub","🪑️objects/used-bathtub",s,pen={50:.012,100:.009,200:.007,500:.005}[s])
    u=(-.173648,.984808,0);v=(-.984808,-.173648,0);w=(0,0,1)
    def world(a,b,c):return [a*u[i]+b*v[i]+c*w[i]+(.018 if i==1 else 0) for i in range(3)]
    def plate(id,bone,corners,lo,hi,c,m,order):
        f.board(id,bone,corners,lo,hi,c,m,order)
    plate("quilted-moving-blanket","blanket",[(0,-.47),(.03,-.50),(.47,-.50),(.50,-.46),(.50,.48),(.47,.50),(.02,.50),(0,.46)],0,.018,"burnt-orange-flat","moving-blanket",1.01)
    for i,z in enumerate(folds):
        f.path("quilt-seam-"+str(i),"blanket",[(-.405,.018,z,.003),(.045,.018,z+.028,.003)],"mustard-flat","moving-blanket",1.05)
    outer=[(.015,-.344),(.046,-.375),(1.653,-.375),(1.70,-.34),(1.70,.34),(1.654,.375),(.046,.375),(.015,.344)]
    inner=[(.067,-.295),(.102,-.326),(1.592,-.326),(1.636,-.290),(1.636,.290),(1.592,.326),(.102,.326),(.067,.295)]
    for i in range(8):
        j=(i+1)%8
        plate("rolled-rim-"+str(i),"tub",[outer[i],outer[j],inner[j],inner[i]],-.019,.004,"cream","enamel-white-aged",1.64)
    for name,side in [("near",-1),("far",1)]:
        sec=[f.section("tub",world(mid,depth,side*wide),length,.007,12,u,w) for depth,mid,length,wide in levels]
        f._loft("sloping-side-"+name,"tub",sec,"teal-flat","enamelled-steel",1.42,"body",kit.VIEWS,True,{})
    for name,end in [("foot",-1),("head",1)]:
        sec=[f.section("tub",world(mid+end*length,depth,0),.007,wide,10,u,w) for depth,mid,length,wide in levels]
        f._loft("rounded-end-"+name,"tub",sec,"cream","enamel-white-aged",1.44,"body",kit.VIEWS,True,{})
    plate("enamel-floor","tub",[(.204,-.214),(.235,-.266),(1.421,-.266),(1.477,-.218),(1.477,.218),(1.422,.266),(.235,.266),(.204,.214)],.393,.401,"cream","enamel-white-aged",1.36)
    def rod(tag,b,a,bv,ink,mat,z):
        f.path(tag,b,[(*world(*a[:3]),a[3]),(*world(*bv[:3]),bv[3])],ink,mat,z)
    for j,a in enumerate([.445,1.235]):
        rod("support-rail-"+str(j),"feet",(a,.405,-.278,.013),(a,.405,.278,.013),"teal-flat","galvanised-steel",1.77)
        for k,z in enumerate([-.235,.235]):
            rod(f"threaded-leg-{j}-{k}","feet",(a,.407,z,.009),(a,.555,z,.009),"mustard-flat","galvanised-steel",1.81)
            rod(f"rubber-pad-{j}-{k}","feet",(a,.552,z,.015),(a,.565,z,.015),"brown-black","pe-hd-black",1.84)
    f.orb("overflow","tub",world(.094,.089,0),(.015,.011,.025),"mustard-flat","galvanised-steel",1.68)
    f.orb("drain","tub",world(.288,.388,0),(.014,.030,.030),"brown-black","galvanised-steel",1.58)
    for i,(a,z) in enumerate(chips):
        f.orb("rust-chip-"+str(i),"tub",world(a,-.020,z),(.004,.012,.007),"burnt-orange-flat","rust-chip",1.69)
    ch=decisions(("Salvaged bath resting end-up on its orange moving blanket.","Auf der Stirnseite abgestellte Altbauwanne auf orangefarbener Umzugsdecke."),("The cream rolled rim surrounds a tapering shell. Two pairs of black adjustable feet project behind.","Ein cremefarbener Rollrand umgibt die schrägen Wände. Zwei Paar schwarze Stellfüße ragen hinten heraus."),(f"{len(chips)} visible enamel chips.",f"{len(chips)} sichtbare Emailleabplatzer."),("Fine silicone residue is omitted.","Feine Silikonreste entfallen."))
    f.write(ch,ch,{"en":"Second-hand steel bath with exposed feet.","de":"Gebrauchte Stahlwanne mit sichtbaren Stellfüßen."} if s==50 else None)
if __name__=="__main__":
    bath(50,[-.42,-.27,-.11,.07,.24,.41],[(.10,-.350),(.33,.352),(1.54,-.352)],[(0,.850,.786,.328),(.05,.852,.764,.320),(.23,.852,.706,.298),(.362,.842,.658,.277),(.398,.840,.638,.266)])
    bath(100,[-.35,-.10,.14,.38],[(.10,-.350),(1.54,-.352)],[(0,.850,.786,.328),(.13,.852,.738,.308),(.35,.841,.663,.279),(.398,.840,.638,.266)])
    bath(200,[-.26,.24],[(.10,-.350)],[(0,.850,.786,.328),(.23,.850,.704,.296),(.398,.840,.638,.266)])
    bath(500,[],[],[(0,.850,.786,.328),(.398,.840,.638,.266)])
