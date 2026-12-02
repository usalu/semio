"""🥁 Five-piece rock kit in round road cases beside collapsed stands and pedals."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-46-study"
def kitset(s,lugs,casebands,cymballines):
    f=Fig("used-drum-kit","🪑️objects/used-drum-kit",s,pen={50:.014,100:.011,200:.008,500:.006}[s])
    def drumcyl(tag,b,x,z,r,y0,y1,col,mat,order,shape=2):
        f.stack(tag,b,[(y0,x,r,r,shape),(y1,x,r,r,shape)],col,mat,order,zc=z)
    def tube(tag,b,a,bb,r,c,mat,order):
        f.path(tag,b,[(*a,r),(*bb,r)],c,mat,order)
    f.stack("rug","rug",[(0,.27,.93,1.25,28),(.006,.27,.93,1.25,28)],"cream","carpet",1.01,zc=-.01)
    f.stack("trolley-deck","trolley",[(.176,-.05,.60,.35,18),(.195,-.05,.60,.35,18)],"burnt-orange-flat","plywood",1.06,zc=.91)
    for i,(tag,x) in enumerate([("rear",-.53),("front",.43)]):
        for j,z in enumerate([.665,1.155]):
            f.orb(f"castor-{tag}-{j}","trolley-wheels-"+tag,(x,.063,z),(.062,.063,.022),"brown-black","tpr-wheel",1.07)
            tube(f"fork-{tag}-{j}","trolley",(x,.063,z),(x+.012,.177,z),.014,"mustard-flat","steel-powder",1.09)
    for j,z in enumerate([.61,1.21]):
        tube("trolley-handle-"+str(j),"trolley",(-.626,.19,z),(-.665,.935,z),.014,"teal-flat","steel-powder",1.12)
    tube("trolley-grip","trolley",(-.665,.935,.61),(-.665,.935,1.21),.013,"brown-black","rubber",1.14)
    cases=[("kick",.215,.195,.325,.550),("floor",-.385,.195,.255,.440),("tom12",.215,.745,.210,.270),("tom10",.215,1.015,.185,.250),("snare",-.385,.635,.220,.180)]
    for j,(tag,x,h,r,L) in enumerate(cases):
        b="case-"+tag
        f.turned(tag+"-road-shell",b,[(0,0),(0,r-.012),(.011,r),(L-.019,r),(L-.018,r-.007),(.013,r-.008),(.010,0)],"teal-flat" if j%2==0 else "burnt-orange-flat","pe-case",1.48)
        f.turned(tag+"-lipped-lid",b,[(L-.024,r-.010),(L-.024,r+.002),(L-.006,r+.002),(L,r-.008),(L,0),(L-.005,0),(L-.005,r-.010)],"mustard-flat","pe-case",1.53)
        for k,t in enumerate(casebands):
            hh=L*t
            f.turned(tag+"-band-"+str(k),b,[(hh,r-.001),(hh,r+.003),(hh+.008,r+.003),(hh+.008,r-.001)],"brown-black","pe-case",1.51)
    for j,(tag,x,z,r,y0,y1,m) in enumerate([("kick",.215,.91,.279,.211,.668,0),("floor-tom",-.385,.91,.202,.205,.611,1),("tom12",.215,.91,.152,.755,.984,2),("tom10",.215,.91,.126,1.025,1.228,3),("snare",-.385,.91,.177,.645,.785,4)]):
        drumcyl(tag+"-shell",tag,x,z,r,y0+.003,y1-.003,"burnt-orange-flat" if m!=4 else "mustard-flat","birch-ply" if m!=4 else "chrome-steel",1.31)
        for k,h in enumerate([y0,y1-.004]):
            drumcyl(tag+"-head-"+str(k),tag,x,z,r-.004,h,h+.004,"cream","pet-head",1.34)
            f.stack(tag+"-hoop-"+str(k),tag,[(h-.003,x,r+.003,r+.003,2),(h+.002,x,r+.003,r+.003,2)],"mustard-flat","chrome-steel",1.32,zc=z)
        for k in range(lugs):
            a=math.tau*k/lugs
            xx,zz=x+(r+.002)*math.cos(a),z+(r+.002)*math.sin(a)
            tube(f"{tag}-lug-{k}",tag,(xx,y0+.012,zz),(xx,y1-.012,zz),.004,"teal-flat","chrome-steel",1.37)
    for tag,z in [("l",1.128),("r",.692)]:
        tube("kick-spur-"+tag,"kick-spur-"+tag,(-.002,.338,z),(-.029,.237,z),.007,"brown-black","chrome-steel",1.35)
    tube("tom-post","kick-holder",(.345,.689,.910),(.345,.738,.910),.013,"mustard-flat","chrome-steel",1.37)
    for k in range(3):
        a=k*math.tau/3;x,z=-.385+.232*math.cos(a),.91+.232*math.sin(a)
        tube("floor-tom-leg-"+str(k),"floor-tom-legs",(x,.225,z),(x,.603,z),.005,"teal-flat","chrome-steel",1.34)
    for b,x,z,h,spread in [("throne",0,-.34,.40,.22),("hihat-stand",.38,.12,.58,.21),("snare-stand",.30,-.22,.32,.19),("crash-stand",.95,.28,.55,.25),("ride-stand",.95,-1,.55,.25)]:
        for i in range(3):
            a=math.tau*i/3
            xx,zz=x+spread*math.cos(a),z+spread*math.sin(a)
            tube(f"{b}-tripod-{i}",b,(x,.20,z),(xx,.015,zz),.009,"teal-flat","chrome-steel",1.18)
            f.orb(f"{b}-shoe-{i}",b,(xx,.012,zz),(.015,.012,.014),"brown-black","rubber",1.19)
        tube(b+"-shaft",b,(x,.12,z),(x,h,z),.014,"mustard-flat","chrome-steel",1.20)
    f.stack("stool-seat","throne-seat",[(.400,0,.158,.158,2),(.427,0,.175,.175,2),(.480,0,.175,.175,2),(.500,0,.139,.139,2)],"burnt-orange-flat","vinyl-seat",1.26,zc=-.34)
    for tag,x,z,r,h in [("crash",.95,.28,.203,1.10),("ride",.95,-1,.254,1.10),("hihat",.38,.12,.178,.729)]:
        upper=tag+"-upper"
        tube(tag+"-extension",upper,(x,.55,z),(x,h-.045,z),.010,"mustard-flat","chrome-steel",1.21)
        disk=tag+"-cymbal" if tag!="hihat" else "hihat-rod"
        if tag!="hihat":tube(tag+"-boom",tag+"-boom",(x,.70,z),(x,h,z),.008,"teal-flat","chrome-steel",1.22)
        f.stack(tag+"-bronze",disk,[(h-.025,x,r,r,2),(h-.022,x,r,r,2),(h-.007,x,r*.34,r*.34,2),(h+.011,x,r*.13,r*.13,2)],"mustard-flat","bronze-b20",1.27,zc=z)
        f.orb(tag+"-nut",disk,(x,h+.019,z),(.011,.013,.011),"brown-black","felt",1.29)
        if tag=="hihat":drumcyl("lower-hat","hihat-upper",x,z,r,h-.030,h-.026,"burnt-orange-flat","bronze-b20",1.26)
        if cymballines:
            f.stack(tag+"-bell",disk,[(h+.001,x,r*.20,r*.20,2),(h+.013,x,r*.085,r*.085,2)],"burnt-orange-flat","bronze-b20",1.28,zc=z)
    for i,a in enumerate([0,2.095,4.189]):
        tube("snare-arm-"+str(i),"snare-basket",(.30,.32,-.22),(.30+.13*math.cos(a),.40,-.22+.13*math.sin(a)),.007,"teal-flat","chrome-steel",1.25)
    for tag,b,x,z in [("kick","kick-footboard",.30,-.34),("hat","hihat-footboard",.15,.12)]:
        f.run(tag+"-pedal",b,[(x,.019,.010,.030,6),(x+.16,.048,.009,.040,6),(x+.19,.051,.007,.029,5)],"burnt-orange-flat","alu-cast",1.24,zc=z)
    tube("pedal-upright","kick-pedal",(.555,.012,-.34),(.555,.20,-.34),.013,"brown-black","steel-powder",1.22)
    tube("felt-hammer-shaft","kick-beater",(.555,.20,-.34),(.562,.358,-.34),.005,"mustard-flat","chrome-steel",1.24)
    f.orb("felt-hammer","kick-beater",(.562,.363,-.34),(.020,.022,.023),"cream","felt",1.26)
    ch=decisions(("Five-piece drum kit in five round cases on its wheeled platform, beside the stands and pedals.","Fünfteiliges Schlagzeug in fünf runden Koffern auf dem Rollwagen neben Stativen und Pedalen."),("Two case stacks separate for the groove, revealing gold hoops, pale heads and independent cymbal hardware.","Die beiden Kofferstapel trennen sich zum Spielen und geben goldene Spannreifen, helle Felle und einzelne Beckenständer frei."),(f"{lugs} tension rods per drum at this scale.",f"{lugs} Spannschrauben je Trommel in diesem Maßstab."),("Fine lathe marks on the bronze are omitted.","Feine Drehrillen der Becken entfallen."))
    f.write(ch,ch,{"en":"Used five-piece touring drum kit.","de":"Gebrauchtes fünfteiliges Schlagzeug mit Transportkoffern."} if s==50 else None)
if __name__=="__main__":
    kitset(50,8,[.12,.70],True)
    kitset(100,6,[.14,.72],True)
    kitset(200,4,[.70],False)
    kitset(500,3,[],False)
