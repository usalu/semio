"""🚗 Late-twenties French saloon with a long louvred bonnet and side-mounted spare."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-54-study"
def saloon(s,segments,spokes,louvres,windows):
    f=Fig("vintage-car-1929","🚜️vehicles/vintage-car-1929",s,pen={50:.023,100:.018,200:.013,500:.009}[s])
    def box(tag,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,"chassis",[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for axle,x in [("f",1.70),("r",-1.50),("spare",.92)]:
        centre=.820 if axle=="spare" else .370
        b="chassis" if axle=="spare" else "wheel-"+axle
        for side,z in ([("right",-.615)] if axle=="spare" else [("left",.70),("right",-.70)]):
            k=axle+"-"+side
            for half in [0,1]:
                path=[]
                for j in range(segments+1):
                    a=math.pi*(half+j/segments)
                    path.append((x+.313*math.cos(a),centre+.313*math.sin(a),z,.057))
                f.path("tyre-"+k+str(half),b,path,"brown-black","rubber",1.03 if axle!="spare" else 1.33)
            for i in range(spokes):
                a=math.tau*i/spokes
                f.path("wire-"+k+str(i),b,[(x,centre,z+.014,.008),(x+.267*math.cos(a),centre+.267*math.sin(a),z,.007)],"mustard-flat","steel-rim",1.04 if axle!="spare" else 1.34)
            f.orb("hub-"+k,b,(x,centre,z),(.080,.080,.066),"cream","nickel-plate",1.05 if axle!="spare" else 1.35)
    f.slab("coach-tub","chassis",[(-1.990,.572),(-1.915,.521),(.514,.52),(.522,1.139),(.445,1.161),(-1.893,1.16),(-1.990,1.04)],-.620,.620,"teal-flat","paint",1.16)
    f.slab("cabin","chassis",[(-1.888,1.140),(.509,1.141),(.467,1.599),(-1.789,1.624)],-.572,.572,"mustard-flat","paint",1.18)
    for side,sg in [("left",1),("right",-1)]:
        for i,(l,r) in enumerate(windows):
            f.slab("pane-"+side+str(i),"chassis",[(l,1.194),(r,1.194),(r-.018,1.569),(l+.045,1.569)],sg*.576-.006,sg*.576+.006,"teal-flat","glass",1.22)
        box("running-board-"+side,-1.02,1.030,.42,.455,sg*.725-.105,sg*.725+.105,"brown-black","rubber",1.26)
        for tag,x,width in [("rear",-1.50,.125),("front",1.70,.215)]:
            a=[(x-.52,.328),(x-.509,.517),(x-.385,.708),(x-.202,.826),(x,.861),(x+.226,.806),(x+.377,.680),(x+.462,.512)]
            poly=a+[(xx,yy-.047) for xx,yy in reversed(a)]
            z=sg*(.725 if tag=="rear" else .635)
            f.slab("wing-"+tag+side,"chassis",poly,z-width,z+width,"burnt-orange-flat","paint",1.28)
        f.orb("lamp-bowl-"+side,"chassis",(1.858,.98,sg*.43),(.083,.116,.118),"mustard-flat","nickel-plate",1.30)
        f.orb("lamp-glass-"+side,"chassis",(1.934,.980,sg*.43),(.014,.099,.100),"cream","glass",1.31)
    f.slab("roof","chassis",[(-1.874,1.597),(.660,1.597),(.642,1.650),(.535,1.678),(.15,1.700),(-1.672,1.698),(-1.851,1.660)],-.595,.595,"brown-black","fabric-roof",1.27)
    f.slab("screen","chassis",[(.472,1.204),(.503,1.204),(.474,1.582),(.448,1.582)],-.547,.547,"teal-flat","glass",1.25)
    f.run("bonnet","chassis",[(.51,.876,.316,.436,6),(.692,.870,.316,.415,6),(1.24,.863,.322,.357,6),(1.696,.853,.330,.293,6)],"mustard-flat","paint",1.24)
    for side,sg in [("left",1),("right",-1)]:
        for j,x in enumerate(louvres):
            z=sg*(.422-(x-.59)*.117)
            f.path("louvre-"+side+str(j),"chassis",[(x,.784,z,.008),(x+.012,1.059,z,.008)],"burnt-orange-flat","paint",1.26)
    box("radiator-surround",1.68,1.800,.520,1.200,-.297,.297,"cream","nickel-plate",1.28)
    box("radiator-core",1.800,1.809,.564,1.153,-.256,.256,"brown-black","cast-iron",1.30)
    f.orb("filler-cap","chassis",(1.74,1.226,0),(.039,.024,.037),"mustard-flat","nickel-plate",1.31)
    for end,x in [("nose",2.215),("tail",-2.215)]:
        box("bumper-"+end,x-.010,x+.010,.458,.586,-.710,.710,"cream","nickel-plate",1.29)
        for side,sg in [("left",1),("right",-1)]:
            f.path("bumper-iron-"+end+side,"chassis",[(x*.874,.443,sg*.38,.015),(x,.492,sg*.524,.020)],"brown-black","cast-iron",1.19)
    ch=decisions(("Late-twenties saloon with a side spare and a fabric roof.","Limousine der späten Zwanziger mit Seitenreserverad und Stoffdach."),("Separate crescent wings rise above spoked wheels and flank the running boards.","Separate Sichelkotflügel sitzen über Speichenrädern neben den Trittbrettern."),(f"{spokes} spokes per wheel and {len(louvres)} bonnet louvres per side.",f"{spokes} Speichen je Rad und {len(louvres)} Haubenschlitze je Seite."),("Fine nickel rivets are omitted.","Einzelne Nickel-Nieten entfallen."))
    f.write(ch,ch,{"en":"Late-1920s French touring saloon.","de":"Französische Reiselimousine der späten Zwanziger."} if s==50 else None)
if __name__=="__main__":
    saloon(50,14,14,[.70,.78,.86,.94,1.02,1.10,1.18,1.26,1.34,1.42,1.50,1.58],[(-1.76,-1.40),(-1.33,-.57),(-.49,.409)])
    saloon(100,12,10,[.74,.86,.98,1.10,1.22,1.34,1.46,1.58],[(-1.76,-1.40),(-1.33,-.57),(-.49,.409)])
    saloon(200,10,7,[.78,.97,1.16,1.35,1.54],[(-1.74,-.61),(-.52,.403)])
    saloon(500,8,5,[.83,1.15,1.47],[(-1.73,-.60),(-.515,.40)])
