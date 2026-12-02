"""🌳 Six independently lifted bench sectors, radial bearers and an exposed tree root."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-39-study"

def surround(s,slats,nuts,carrier):
    f=Fig("used-tree-surround-bench","🛋️furniture/used-tree-surround-bench",s,pen={50:.035,100:.026,200:.019,500:.014}[s])
    for i,angle in enumerate([0,60,120,180,240,300]):
        c=math.cos(math.radians(angle));t=math.sin(math.radians(angle))
        b=f"seg-{i}";ox,_,oz=f.rest[b]["o"]
        for j,(r,w) in enumerate(slats):
            outer=r+w;inner=r-w
            profile=[(inner,-inner*.577+.005),(outer,-outer*.577+.005),(outer,outer*.577-.005),(inner,inner*.577-.005)]
            points=[(x*c-z*t-ox,x*t+z*c-oz) for x,z in profile]
            new=i==4 and j==1
            f.board(f"wood-strip-{i}-{j}",b,points,0,.040,"cream" if new else ("mustard-flat" if j%2==0 else "burnt-orange-flat"),"robinia-fresh" if new else "robinia-weathered",2.22)
        if carrier:
            for tag,k in [("cw",-1),("ccw",1)]:
                points=[(x*c-z*t-ox,x*t+z*c-oz) for x,z in [(.616,k*.318),(.627,k*.340),(1.029,k*.571),(1.035,k*.549)]]
                f.board(f"seat-carrier-{i}-{tag}",b,points,-.009,0,"teal-flat","steel-powder-coated",2.14)
        a=math.radians(angle+30);u,v=math.cos(a),math.sin(a)
        bearer=f"bearer-{i}"
        f.limb("radial-arm-"+str(i),bearer,[(0,0,.020,.034,6),(.498,0,.020,.034,6)],"teal-flat","steel-powder-coated",2.09)
        for tag,r in [("i",.740),("o",1.100)]:
            x,z=r*u,r*v;rise=.030 if (i,tag)==(0,"i") else 0
            pad=[(x+u*dr-v*dt,z+v*dr+u*dt) for dr,dt in [(-.150,-.150),(.150,-.150),(.150,.150),(-.150,.150)]]
            f.board(f"concrete-pad-{i}-{tag}","ground",pad,rise-.080,rise,"cream","concrete-weathered",1.91)
            f.stack(f"levelling-shoe-{i}-{tag}","ground",[(rise,x,.044,.044,4),(rise+.012,x,.047,.047,4),(rise+.036,x,.019,.019,3),(rise+.078,x,.014,.014,3)],"burnt-orange-flat","steel-rusted",1.99,zc=z)
            f.stack(f"support-{i}-{tag}",f"leg-{i}-{tag}",[(rise+.057,x,.026,.026,5),(.112,x,.030,.030,5),(.362,x,.029,.029,5)],"teal-flat","steel-powder-coated",2.04,zc=z)
            if nuts:f.orb(f"bolt-{i}-{tag}","ground",(x+.032*u,rise+.016,z+.032*v),(.007,.005,.007),"brown-black","steel-rusted",2.05,steps=6)
    f.path("raised-root-flare","root",[(.253,-.071,.153,.104),(.337,-.046,.202,.105),(.442,-.060,.259,.095),(.546,-.091,.318,.074)],"burnt-orange-flat","bark",1.96,slender=True)
    f.path("root-under-pad","root",[(.482,-.120,.278,.058),(.553,-.121,.324,.059),(.686,-.119,.395,.044),(.779,-.114,.462,.022)],"brown-black","bark",1.95,slender=True)
    ch=decisions(("Hexagonal tree bench with six removable segments and one replaced board.","Sechseckige Baumbank mit sechs herausnehmbaren Segmenten und einer Ersatzbohle."),("Twelve separate pads carry the radial metal arms; one inner support is lifted by a root.","Zwölf einzelne Platten tragen die radialen Stahlarme; eine Wurzel hebt die innere Auflage an."),(f"{len(slats)} concentric wood strips per sector.",f"{len(slats)} konzentrische Holzstreifen je Segment."),("Individual weather cracks are omitted.","Einzelne Witterungsrisse entfallen."))
    f.write(ch,ch,{"en":"Weathered hexagonal tree-surround bench.","de":"Verwitterte sechseckige Baumbank."} if s==50 else None)

if __name__=="__main__":
    surround(50,[(.998,.041),(.906,.041),(.814,.041),(.722,.041),(.630,.041)],True,True)
    surround(100,[(.998,.041),(.906,.041),(.814,.041),(.722,.041),(.630,.041)],False,True)
    surround(200,[(.979,.060),(.845,.062),(.710,.062),(.614,.025)],False,False)
    surround(500,[(.934,.105),(.703,.114)],False,False)
