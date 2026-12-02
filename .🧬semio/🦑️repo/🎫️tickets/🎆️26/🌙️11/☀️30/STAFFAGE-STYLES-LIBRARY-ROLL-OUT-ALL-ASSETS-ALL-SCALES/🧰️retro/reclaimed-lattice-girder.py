"""🔩 Salvaged riveted factory-roof truss with paired angles, ten bays, crane straps and timber props."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-66-study"
def lattice(s,positions,rivetCount,chordFlanges,scars):
    f=Fig("reclaimed-lattice-girder","🧱️components/reclaimed-lattice-girder",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for i,(tag,x) in enumerate([("a",1.12),("b",9.12)]):box("sleeper-"+tag,"bearer-"+tag,x-.06,x+.06,0,.120,-.600,.600,"mustard-flat","softwood-weathered",1.05)
    for j,x in enumerate([2.60,7.64]):
        for side,sign in [("l",1),("r",-1)]:
            f.path("prop-"+str(j)+side,"prop-"+str(j+1)+side,[(x,.025,sign*.846,.023),(x,1.093,sign*.106,.023)],"mustard-flat","softwood-weathered",1.09)
    for tag,y0,y1 in [("bottom",.120,.200),("top",1.040,1.120)]:
        for j,(zl,zr) in enumerate([(-.085,-.005),(.005,.085)]):
            box(tag+"-chord-"+str(j),"girder",0,10.24,y0,y1,zl,zl+.010 if j==0 else zr,"burnt-orange-flat","steel-painted",1.19)
            if chordFlanges:box(tag+"-flange-"+str(j),"girder",0,10.24,y0,y0+.009,zl,zr,"burnt-orange-flat","steel-painted",1.20)
    for i,x in enumerate(positions):
        for j,(zl,zr) in enumerate([(-.055,-.005),(.005,.055)]):box("post-"+str(i)+str(j),"girder",x-.025,x+.025,.194,1.046,zl,zr,"teal-flat","steel-painted",1.17)
        for tag,y,sign in [("lower",.155,1),("upper",1.085,-1)]:
            half=.100 if i in (0,len(positions)-1) else .178
            f.slab(tag+"-plate-"+str(i),"girder",[(x-half,y),(x+half,y),(x+half*.7,y+sign*.118),(x,y+sign*.166),(x-half*.72,y+sign*.112)],-.006,.006,"burnt-orange-flat","steel-painted",1.18)
            for k,offset in enumerate([-.060,0,.060][:rivetCount]):f.orb(tag+"-rivet-"+str(i)+str(k),"girder",(x+offset,y+sign*.019,-.059),(.010,.010,.005),"mustard-flat","steel-bare",1.22)
    for i,(a,b) in enumerate(zip(positions,positions[1:])):
        y0,y1=(.198,1.042) if i<len(positions)//2 else (1.042,.198)
        for j,(zl,zr) in enumerate([(-.065,-.005),(.005,.065)]):
            f.slab("diagonal-"+str(i)+str(j),"girder",[(a+.031,y0),(a+.080,y0),(b-.031,y1),(b-.080,y1)],zl,zr,"teal-flat","steel-painted",1.18)
    for tag,x in [("a",3.62),("b",6.62)]:f.path("flat-sling-"+tag,"sling-"+tag,[(x,1.135,-.045,.015),(x+2.40,1.135,-.045,.015)],"mustard-flat","polyester",1.22)
    f.slab("cut-purlin-cleat","girder",[(7.07,1.111),(7.22,1.111),(7.22,1.174),(7.191,1.200),(7.073,1.187)],-.058,-.044,"brown-black","steel-cut",1.22)
    for i,x in enumerate(scars):box("paint-loss-"+str(i),"girder",x,x+.095,1.060,1.077,-.087,-.085,"cream","steel-bare",1.22)
    ch=decisions(("Riveted factory-roof lattice girder, stored on edge with props.","Genieteter Fachwerkträger eines Fabrikdachs, hochkant abgestützt gelagert."),("The paired chords, opposite diagonal slopes, riveted gussets and cut cleat are distinct.","Doppelgurte, gegenläufige Diagonalen, genietete Knotenbleche und abgeschnittene Konsole bleiben unterscheidbar."),(f"{rivetCount} rivet marks per gusset.",f"{rivetCount} Nietmarken je Knotenblech."),("Individual corrosion pits are omitted.","Einzelne Rostnarben entfallen."))
    f.write(ch,ch,{"en":"Reclaimed riveted lattice girder.","de":"Wiedergewonnener genieteter Fachwerkträger."} if s==50 else None)
if __name__=="__main__":
    lattice(50,[.131,1.131,2.127,3.126,4.123,5.120,6.117,7.114,8.113,9.109,10.109],3,True,[.049,2.420,6.145,9.870])
    lattice(100,[.131,1.130,2.127,3.125,4.122,5.120,6.118,7.115,8.113,9.110,10.109],2,True,[.051,6.147,9.865])
    lattice(200,[.132,1.131,2.128,3.125,4.123,5.120,6.117,7.115,8.112,9.109,10.108],1,True,[.055,9.862])
    lattice(500,[.134,1.132,2.129,3.126,4.123,5.120,6.117,7.114,8.111,9.108,10.106],0,False,[])
