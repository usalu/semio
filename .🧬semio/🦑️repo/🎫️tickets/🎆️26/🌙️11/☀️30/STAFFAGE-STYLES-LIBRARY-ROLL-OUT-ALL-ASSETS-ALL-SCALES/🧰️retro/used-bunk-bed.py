"""🛏️ Reusable beech bunk bed with separate bed ends, ladder, roll slats and lashing straps."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-36-study"

def bunks(s,laths,buttons,quilts):
    f=Fig("used-bunk-bed","🛋️furniture/used-bunk-bed",s,pen={50:.035,100:.027,200:.020,500:.014}[s])
    wood="beech-lacquered"
    for tag,b,xa,xb in [("head","blanket",-.088,1.062),("foot","blanket-fold",1.062,2.212)]:
        f.slab("moving-felt-"+tag,b,[(xa,.002),(xa+.005,0),(xb,0),(xb,.008),(xa+.005,.008)],-.600,.600,"teal-flat","felt-blanket",1.72)
    for end,xc in [("head",.0285),("foot",2.0955)]:
        b=end+"-frame"
        for j,z in enumerate([-.4855,.4855]):
            f.stack(f"tall-post-{end}-{j}",b,[(0,xc,.0285,.0285,7),(.054,xc,.0285,.0285,7),(1.575,xc,.0285,.0285,7),(1.600,xc,.023,.023,6)],"burnt-orange-flat",wood,2.17,zc=z)
        for j,y in enumerate([.174,.593,1.090,1.485]):
            f.slab(f"end-board-{end}-{j}",b,[(xc-.014,y-.044),(xc+.014,y-.044),(xc+.014,y+.045),(xc-.014,y+.045)],-.457,.457,"mustard-flat",wood,2.20)
        f.slab("upper-infill-"+end,b,[(xc-.008,1.150),(xc+.008,1.150),(xc+.008,1.440),(xc-.008,1.440)],-.455,.455,"teal-flat",wood,2.25)
    for level,y in [("low",.120),("up",1.040)]:
        for side,z in [("l",.484),("r",-.484)]:
            b="rail-"+side+"-"+level
            f.slab("long-"+b,b,[(.057,y),(2.067,y),(2.067,y+.110),(.057,y+.110)],z-.014,z+.014,"burnt-orange-flat",wood,2.30)
            f.slab("slat-cleat-"+b,b,[(.060,y+.060),(2.064,y+.060),(2.064,y+.083),(.060,y+.083)],z-.027,z+.027,"mustard-flat","beech-raw",2.31)
        mb="mattress-"+level;sb="slats-"+level;mx=1.062;my=y+.103
        f.stack("pad-"+level,mb,[(my,mx,.981,.430,5),(my+.013,mx,1.000,.450,5),(my+.086,mx,1.000,.450,5),(my+.100,mx,.981,.430,5)],"cream" if level=="low" else "teal-flat","mattress-cover",2.39)
        for j in range(laths):
            x=.083+(j+.50)*(1.958/laths)
            f.slab(f"roll-lath-{level}-{j}",sb,[(x-.032,my-.020),(x+.032,my-.020),(x+.032,my),(x-.032,my)],-.447,.447,"mustard-flat","spruce-raw",2.33)
        for j,x in enumerate(quilts):
            f.path(f"stitch-{level}-{j}",mb,[(x-.009,my+.098,-.355,.0024),(x+.038,my+.100,-.155,.003),(x-.006,my+.100,.045,.003),(x+.035,my+.098,.348,.0024)],"mustard-flat","mattress-cover",2.46,slender=True)
    for side,z,xb in [("l",.488,2.067),("r",-.488,1.667)]:
        b="guard-"+side
        for j,y in enumerate([1.216,1.360]):
            f.slab(f"guardboard-{side}-{j}",b,[(.057,y),(xb,y),(xb,y+.080),(.057,y+.080)],z-.010,z+.010,"mustard-flat",wood,2.34)
        for j,x in enumerate([.108,xb-.051]):
            f.slab(f"guard-batten-{side}-{j}",b,[(x-.020,1.145),(x+.020,1.145),(x+.020,1.442),(x-.020,1.442)],z-.017,z+.017,"teal-flat",wood,2.36)
    for j,x in enumerate([1.648,2.048]):
        f.slab("ladder-stile-"+str(j),"ladder",[(x-.019,0),(x+.019,0),(x+.019,1.454),(x+.010,1.470),(x-.014,1.470),(x-.019,1.457)],-.555,-.498,"burnt-orange-flat",wood,2.40)
    for j,y in enumerate([.231,.491,.751,1.011]):
        f.slab("rung-"+str(j),"ladder",[(1.666,y-.014),(2.030,y-.014),(2.030,y+.014),(1.666,y+.014)],-.554,-.499,"mustard-flat",wood,2.43)
    for tag,x in [("a",.550),("b",1.570)]:
        b="strap-"+tag;m="pes-webbing" if tag=="a" else "pp-webbing";colour="burnt-orange-flat" if tag=="a" else "brown-black"
        for j,y in enumerate([.248,.808]):
            f.slab(f"belt-cross-{tag}-{j}",b,[(x-.0175,y),(x+.0175,y),(x+.0175,y+.002),(x-.0175,y+.002)],-.515,.515,colour,m,2.50)
        for j,z in enumerate([-.515,.515]):
            f.slab(f"belt-side-{tag}-{j}",b,[(x-.0175,.248),(x+.0175,.248),(x+.0175,.810),(x-.0175,.810)],z-.001,z+.001,colour,m,2.51)
        if buttons:f.slab("ratchet-"+tag,b,[(x-.025,.502),(x+.025,.502),(x+.025,.594),(x+.016,.600),(x-.022,.595)],.515,.545,"mustard-flat","steel-zinc",2.55)
    ch=decisions(("Dismantlable bunk bed with two mattresses, a side ladder and two lashing straps.","Zerlegbares Etagenbett mit zwei Matratzen, Seitenleiter und zwei Zurrgurten."),("The two ends, rails, guards and slat bases retain independent carry and setup motion.","Beide Endrahmen, Holme, Gitter und Lattenroste bleiben beim Tragen und Aufbau einzeln beweglich."),(f"{laths} slats per level and {len(quilts)} mattress stitch lines.",f"{laths} Latten je Ebene und {len(quilts)} Matratzennähte."),("Fine wood grain and webbing fibres are omitted.","Feine Holzmaserung und Gurtfasern entfallen."))
    f.write(ch,ch,{"en":"Reusable bunk bed with a separate ladder.","de":"Wiederverwendbares Etagenbett mit separater Leiter."} if s==50 else None)

if __name__=="__main__":
    bunks(50,14,True,[.315,.595,.875,1.155,1.435,1.715])
    bunks(100,11,True,[.415,.835,1.255,1.675])
    bunks(200,8,True,[.645,1.465])
    bunks(500,5,False,[])
