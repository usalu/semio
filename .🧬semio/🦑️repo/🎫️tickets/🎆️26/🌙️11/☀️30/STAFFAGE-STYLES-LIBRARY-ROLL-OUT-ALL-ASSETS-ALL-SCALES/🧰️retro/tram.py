"""🚊 Articulated low-floor tram section with plug doors and a jointed single-arm collector."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-54-study"
def streetcar(s,midWindows,endWindows,folds,wheelSides):
    f=Fig("tram","🚜️vehicles/tram",s,pen={50:.035,100:.028,200:.021,500:.015}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for k,x in [("f1",6.30),("f2",8.10),("r1",1.00),("r2",2.80)]:
        for side,sg in [("left",1),("right",-1)]:
            for tag,r,t,col,mat,z in [("flange",.322,.068,"brown-black","steel-wheel",1.03),("centre",.206,.071,"mustard-flat","cast-iron",1.05)]:
                outline=[(x+r*math.cos(math.tau*j/wheelSides),.300+r*math.sin(math.tau*j/wheelSides)) for j in range(wheelSides)]
                zz=sg*.739
                f.slab(tag+k+side,"ws-"+k,outline,zz-t,zz+t,col,mat,z)
    for k,x in [("f",7.20),("r",1.90)]:
        box("bogie-"+k,"bogie-"+k,x-1.11,x+1.11,.22,.528,-.719,.719,"brown-black","motor-steel",1.06)
    for b,x0,x1,windows,doors in [("body-mid",-6,-.45,midWindows,(-4,-2.70)),("body-end",.45,8.48,endWindows,(3.50,4.80))]:
        tag=b.split("-")[1]
        box(tag+"-floor",b,x0,x1,.281,.34,-1.16,1.16,"brown-black","interior-trim",1.10)
        for side,sg in [("left",1),("right",-1)]:
            z=sg*1.173
            for i,(l,r) in enumerate([(x0,x1)] if sg>0 else [(x0,doors[0]),(doors[1],x1)]):
                box(tag+side+"-skirt"+str(i),b,l,r,.28,1.162,z-.026,z+.026,"burnt-orange-flat","paint",1.18)
            for i,(l,r) in enumerate(windows):
                if sg<0 and l<doors[1] and r>doors[0]:continue
                box(tag+side+"-glass"+str(i),b,l,r,1.175,2.426,z-.018,z+.018,"teal-flat","glass",1.20)
                box(tag+side+"-post"+str(i),b,l-.059,l,1.150,2.46,z-.022,z+.022,"mustard-flat","paint",1.22)
            box(tag+side+"-fascia",b,x0,x1 if tag=="mid" else 7.89,2.443,3.126,z-.021,z+.021,"mustard-flat","paint",1.24)
        roofEnd=x1 if tag=="mid" else 7.86
        f.slab(tag+"-roof",b,[(x0,3.092),(roofEnd,3.092),(roofEnd,3.352),(roofEnd-.103,3.40),(x0+.094,3.40),(x0,3.352)],-1.16,1.16,"teal-flat","paint",1.26)
    box("middle-rear","body-mid",-6,-5.915,.30,3.09,-1.156,1.156,"burnt-orange-flat","paint",1.16)
    box("joint-passage","gangway",-.45,.45,.343,3.153,-.926,.926,"brown-black","rubber",1.14)
    for i,x in enumerate(folds):
        box("bellows-"+str(i),"gangway",x-.024,x+.024,.314,3.245,-1.002,1.002,"teal-flat","rubber",1.16)
    f.slab("cab-nose","body-end",[(8.44,.28),(9.27,.28),(9.45,.448),(9.416,1.15),(8.44,1.15)],-1.195,1.195,"burnt-orange-flat","paint",1.20)
    f.slab("cab-glass","body-end",[(8.445,1.146),(9.420,1.146),(8.965,2.648),(7.84,2.648)],-1.173,1.173,"teal-flat","glass",1.22)
    f.slab("brow","body-end",[(7.841,2.648),(8.967,2.648),(8.697,3.102),(7.857,3.398),(7.61,3.398)],-1.159,1.159,"mustard-flat","paint",1.24)
    for k,x in [("a1",3.50),("a2",4.15),("b1",-4),("b2",-3.35)]:
        b="door-"+k
        box("plug-leaf-"+k,b,x+.002,x+.646,.300,2.45,-1.212,-1.160,"mustard-flat","paint",1.29)
        box("door-glass-"+k,b,x+.056,x+.594,.90,2.376,-1.214,-1.212,"teal-flat","glass",1.31)
        box("door-kick-"+k,b,x+.065,x+.580,.376,.812,-1.214,-1.212,"burnt-orange-flat","paint",1.31)
    for side,sg in [("left",1),("right",-1)]:
        f.orb("lamp-"+side,"body-end",(9.362,.920,sg*.72),(.029,.069,.110),"cream","glass",1.28)
    box("collector-base","body-end",2.32,3.39,3.40,3.55,-.391,.391,"brown-black","pan-alloy",1.32)
    f.path("lower-arm","pan-lower",[(2.600,3.55,0,.044),(4.362,4.262,0,.040)],"burnt-orange-flat","pan-alloy",1.34)
    for side,sg in [("left",1),("right",-1)]:
        f.path("upper-arm-"+side,"pan-upper",[(4.362,4.262,sg*.085,.027),(2.600,4.974,sg*.293,.025)],"mustard-flat","pan-alloy",1.36)
    for k,x in [("rear",2.431),("fore",2.769)]:
        f.path("strip-"+k,"pan-head",[(x,4.965,-.643,.014),(x,4.986,-.524,.014),(x,4.986,.524,.014),(x,4.965,.643,.014)],"brown-black","carbon",1.39)
    ch=decisions(("Low-floor articulated tram with a powered cab and suspended middle module.","Niederflur-Gelenkbahn mit angetriebenem Kopf und schwebendem Mittelteil."),("The ribbed gangway separates the two ochre roof bands beneath a hinged collector.","Der Faltenbalg trennt die ockerfarbenen Dachbänder unter dem gelenkigen Stromabnehmer."),(f"{len(folds)} ribs describe the gangway.",f"{len(folds)} Rippen zeichnen den Übergang."),("Roof fixings are omitted.","Dachbefestiger entfallen."))
    f.write(ch,ch,{"en":"Articulated low-floor tram.","de":"Niederflur-Gelenkstraßenbahn."} if s==50 else None)
if __name__=="__main__":
    streetcar(50,[(-5.84,-4.06),(-3.96,-2.75),(-2.63,-1.72),(-1.65,-.53)],[(.61,1.83),(1.90,3.43),(3.56,4.73),(4.87,6.12),(6.19,7.36),(7.44,8.40)],[-.385,-.286,-.190,-.095,0,.095,.190,.286,.385],24)
    streetcar(100,[(-5.84,-4.06),(-3.96,-2.75),(-2.63,-.53)],[(.61,1.91),(1.98,3.43),(3.56,4.73),(4.87,6.32),(6.39,8.40)],[-.37,-.246,-.123,0,.123,.246,.37],20)
    streetcar(200,[(-5.84,-4.06),(-3.96,-2.75),(-2.63,-.53)],[(.61,3.43),(3.56,4.73),(4.87,6.53),(6.61,8.40)],[-.36,-.18,0,.18,.36],16)
    streetcar(500,[(-5.83,-4.06),(-3.96,-2.75),(-2.63,-.53)],[(.61,3.43),(3.56,4.73),(4.87,8.40)],[-.33,0,.33],12)
