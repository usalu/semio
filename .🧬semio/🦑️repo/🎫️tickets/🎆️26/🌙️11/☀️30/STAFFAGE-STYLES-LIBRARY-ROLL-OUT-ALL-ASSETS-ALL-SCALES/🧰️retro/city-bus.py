"""🚌 Twelve-metre battery bus with two pairs of sliding doors and a roof heat pump."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-53-study"
def electric_bus(s,windows,wheelSteps,slats,transom):
    f=Fig("city-bus","🚜️vehicles/city-bus",s,pen={50:.035,100:.028,200:.021,500:.015}[s])
    def panel(tag,b,x0,x1,y0,y1,z0,z1,col,mat,order):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,order)
    panel("low-floor","body",.15,11.86,.30,.34,-1.23,1.23,"brown-black","interior-trim",1.01)
    for axle,x in [("r",3.45),("f",9.35)]:
        for side,sg in [("l",1),("r",-1)]:
            k=axle+side;c=sg*1.05
            for tag,r,lo,hi,col,mat,h in [("tyre",.480,c-.138,c+.138,"brown-black","rubber",1.05),("rim",.286,c+sg*.141-.014,c+sg*.141+.014,"mustard-flat","steel-wheel",1.08),("boss",.133,c+sg*.157-.014,c+sg*.157+.014,"burnt-orange-flat","cast-iron",1.09)]:
                outline=[(x+r*math.cos(math.tau*j/wheelSteps),.480+r*math.sin(math.tau*j/wheelSteps)) for j in range(wheelSteps)]
                f.slab(tag+"-"+k,"wheel-"+axle,outline,lo,hi,col,mat,h)
    def skirt(tag,start,end,arches,side):
        pts=[(start,.33)]
        for x in arches:
            pts.extend([(x-.57,.33),(x-.56,.55),(x-.47,.80),(x-.29,.962),(x,.998),(x+.29,.962),(x+.47,.80),(x+.56,.55),(x+.57,.33)])
        pts.extend([(end,.33),(end,1.118),(start,1.118)])
        z=1.252*side
        f.slab(tag,"body",pts,z-.023,z+.023,"burnt-orange-flat","paint",1.16)
    skirt("left-skirt",.09,11.91,[3.45,9.35],1)
    for i,(l,r,arches) in enumerate([(.09,6.275,[3.45]),(7.528,10.198,[9.35]),(11.451,11.91,[])]):skirt("right-skirt-"+str(i),l,r,arches,-1)
    for side,sign in [("left",1),("right",-1)]:
        z=sign*1.245
        panels=windows if sign==1 else [(a,b) for a,b in windows if b<=6.275 or a>=7.527 and b<=10.200]
        for i,(x,xx) in enumerate(panels):
            panel(side+"-pane-"+str(i),"body",x,xx,1.115,2.50,z-.019,z+.019,"teal-flat","glass",1.22)
            panel(side+"-pillar-"+str(i),"body",x-.06,x,1.10,2.60,z-.025,z+.025,"mustard-flat","paint",1.23)
            if transom:panel(side+"-transom-"+str(i),"body",x,xx,2.18,2.215,z-.024,z+.024,"brown-black","interior-trim",1.24)
        panel(side+"-cant-rail","body",.16,11.53,2.50,2.66,z-.025,z+.025,"mustard-flat","paint",1.26)
    for b,x in [("door-m-aft",6.275),("door-m-fwd",6.900),("door-f-aft",10.200),("door-f-fwd",10.825)]:
        panel(b+"-leaf",b,x+.004,x+.621,.33,2.51,-1.306,-1.278,"mustard-flat","door-leaf",1.32)
        panel(b+"-window",b,x+.057,x+.570,1.03,2.425,-1.310,-1.307,"teal-flat","glass",1.33)
        panel(b+"-kick",b,x+.062,x+.565,.417,.91,-1.310,-1.307,"burnt-orange-flat","door-leaf",1.33)
    f.slab("rear-cap","body",[(0,.47),(.11,.33),(.255,.33),(.255,2.67),(.042,2.65)],-1.24,1.24,"burnt-orange-flat","paint",1.19)
    panel("rear-window","body",.010,.041,1.32,2.46,-1.10,1.10,"teal-flat","glass",1.24)
    f.slab("roof","body",[(.06,2.64),(.32,2.92),(.62,2.98),(11.18,2.98),(11.53,2.90),(11.75,2.66)],-1.237,1.237,"mustard-flat","paint",1.28)
    f.slab("front-mask","body",[(11.44,.34),(11.91,.34),(12,.47),(11.97,1.15),(11.45,1.15)],-1.275,1.275,"burnt-orange-flat","paint",1.23)
    f.slab("windscreen","body",[(11.88,1.12),(11.976,1.127),(11.67,2.735),(11.52,2.765)],-1.24,1.24,"teal-flat","glass",1.26)
    f.slab("destination-board","body",[(11.728,2.36),(11.778,2.36),(11.73,2.63),(11.70,2.63)],-.80,.80,"brown-black","interior-trim",1.32)
    for sig in (-1,1):
        panel("lamp-"+("right" if sig<0 else "left"),"body",11.92,11.98,.704,.865,sig*.91-.18,sig*.91+.18,"cream","interior-trim",1.34)
        z=sig*(1.4 if sig<0 else 1.36)
        f.path("mirror-arm-"+("right" if sig<0 else "left"),"body",[(11.63,2.39,sig*1.21,.025),(11.75,2.33,z,.027),(11.75,2.15,z,.023)],"brown-black","interior-trim",1.28)
        panel("mirror-"+("right" if sig<0 else "left"),"body",11.72,11.80,1.84,2.24,z-.091,z+.091,"brown-black","interior-trim",1.30)
    f.slab("battery-pod","battery",[(1,2.946),(7.30,2.946),(7.29,3.18),(7.15,3.292),(1.17,3.292),(1.02,3.18)],-1.040,1.040,"teal-flat","battery-housing",1.36)
    f.slab("roof-unit","hvac",[(8,2.948),(10.50,2.948),(10.40,3.202),(10.27,3.223),(8.20,3.223)],-.90,.90,"burnt-orange-flat","hvac-housing",1.38)
    for i,x in enumerate(slats):
        panel("vent-"+str(i),"hvac",x,x+.062,3.222,3.24,-.67,.67,"brown-black","hvac-housing",1.40)
    ch=decisions(("Low-floor electric bus with four sliding leaves and a long rooftop battery.","Niederflur-Elektrobus mit vier Schiebetürflügeln und langem Dachakku."),("Amber cant rails cap the teal window ribbon above the orange skirts.","Ockerfarbene Dachgurte schließen das türkise Fensterband über der orangen Schürze ab."),(f"{len(windows)} window bays along the kerb-opposite side.",f"{len(windows)} Fensterfelder auf der türlosen Seite."),("Individual passenger seats are omitted.","Einzelne Fahrgastsitze entfallen."))
    f.write(ch,ch,{"en":"Battery-electric urban bus.","de":"Batterieelektrischer Stadtbus."} if s==50 else None)
if __name__=="__main__":
    electric_bus(50,[(.29,1.68),(1.76,3.03),(3.10,4.36),(4.43,5.59),(5.66,6.24),(6.31,7.46),(7.56,8.74),(8.82,10.16),(10.25,11.38)],24,[8.32,8.57,8.82,9.07,9.32,9.57,9.82,10.07],True)
    electric_bus(100,[(.29,1.68),(1.77,3.04),(3.12,4.40),(4.47,6.24),(6.32,7.46),(7.56,8.74),(8.82,10.16),(10.25,11.38)],20,[8.37,8.74,9.11,9.48,9.85],True)
    electric_bus(200,[(.29,1.72),(1.80,3.53),(3.61,6.24),(6.32,7.46),(7.56,10.16),(10.25,11.38)],16,[8.45,9.07,9.69],False)
    electric_bus(500,[(.29,2.95),(3.04,6.24),(6.32,7.46),(7.56,10.16),(10.25,11.38)],12,[8.60,9.63],False)
