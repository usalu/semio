"""🪵 Fifteen stagger-jointed glulam lamellae on two short bearing plates."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-64-study"
def beam(s,rows,teeth,scars):
    f=Fig("glulam-beam","🧱️components/glulam-beam",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    for i,x in enumerate([0,7.88]):f.slab("bearing-"+str(i),"beam",[(x,0),(x+.12,0),(x+.12,.020),(x,.020)],-.080,.080,"teal-flat","steel",1.10)
    for i,(y,h,joints) in enumerate(rows):
        cuts=[0,*joints,8]
        def edge(x,isEnd):
            if isEnd:return [(x,y),(x,y+h)]
            return [(x+(.010 if k%2 else -.010),y+h*k/teeth) for k in range(teeth+1)]
        for j,(lo,hi) in enumerate(zip(cuts,cuts[1:])):
            outline=edge(lo,j==0)+list(reversed(edge(hi,j==len(cuts)-2)))
            f.slab("lamella-"+str(i)+"-board-"+str(j),"beam",outline,-.080,.080,"mustard-flat" if (i+j)%3 else "cream","glulam",1.15)
    for i,(x,y) in enumerate(scars):
        f.path("grain-mark-"+str(i),"beam",[(x,y,-.0805,.0018),(x+.100,y+.003,-.0805,.0018),(x+.225,y+.001,-.0805,.0018)],"burnt-orange-flat","glulam",1.17)
    ch=decisions(("Eight-metre glued-laminated beam on two end bearings.","Acht Meter langer Brettschichtholzträger auf zwei Endauflagern."),("Staggered board joints run through the lamella stack, above two dark steel plates.","Versetzte Brettstöße gliedern den Lamellenstapel über zwei dunklen Stahlplatten."),(f"{len(rows)} drawn laminations.",f"{len(rows)} gezeichnete Lamellen."),("Wood pores are omitted.","Einzelne Holzporen entfallen."))
    f.write(ch,ch,{"en":"Simply supported glued-laminated timber beam.","de":"Einfach gelagerter Brettschichtholzträger."} if s==50 else None)
if __name__=="__main__":
    beam(50,[(.020,.040,[1.85,6.30]),(.060,.040,[3.10]),(.100,.040,[1.22,5.62]),(.140,.040,[3.82]),(.180,.040,[2.45,6.80]),(.220,.040,[4.10]),(.260,.040,[1.49,5.40]),(.300,.040,[2.90,7.12]),(.340,.040,[.98,5.04]),(.380,.040,[3.50]),(.420,.040,[1.78,6.02]),(.460,.040,[2.70,7.23]),(.500,.040,[1.33,5.51]),(.540,.040,[3.34]),(.580,.040,[2.60,6.88])],4,[(.43,.040),(3.80,.198),(6.14,.439)])
    beam(100,[(.020,.080,[1.85,6.30]),(.100,.080,[3.21]),(.180,.080,[2.44,6.80]),(.260,.080,[1.49,5.40]),(.340,.080,[3.50]),(.420,.080,[1.78,6.02]),(.500,.080,[3.34]),(.580,.040,[2.60,6.88])],2,[(.58,.067),(5.10,.386)])
    beam(200,[(.020,.120,[1.85,6.30]),(.140,.120,[3.82]),(.260,.120,[1.49,5.40]),(.380,.120,[3.50]),(.500,.120,[2.60,6.88])],1,[])
    beam(500,[(.020,.200,[2.13,6.32]),(.220,.200,[3.96]),(.420,.200,[2.59,6.67])],1,[])
