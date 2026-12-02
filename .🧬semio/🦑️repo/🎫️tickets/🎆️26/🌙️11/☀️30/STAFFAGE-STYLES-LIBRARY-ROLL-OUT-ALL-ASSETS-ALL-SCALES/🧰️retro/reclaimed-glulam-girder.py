"""🌲 Long reclaimed hall girder, weathered timber, retained steel shoe and two lifting chokers."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-65-study"
def girder(s,rows,shadows,holes,chock):
    f=Fig("reclaimed-glulam-girder","🧱️components/reclaimed-glulam-girder",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for i,x in enumerate([1,6,11]):
        b="bearer-"+str(i+1)
        box("timber-"+str(i),b,x-.060,x+.060,0,.120,-.500,.500,"burnt-orange-flat","softwood-bearer",1.04)
        for j,z in enumerate([-.179,.081]):box("chock-"+str(i)+str(j),b,x-.058,x+.058,.120,chock,z,z+.098,"mustard-flat","softwood-bearer",1.06)
    for i,(y,h) in enumerate(rows):
        f.slab("glulam-layer-"+str(i),"girder",[(0,y),(11.993,y),(12,y+.004),(12,y+h),(0,y+h)],-.080,.080,"mustard-flat" if i%4 else "cream","glulam-weathered",1.13)
    box("fresh-saw-cut","girder",11.993,12,.120,1.120,-.080,.080,"cream","glulam-sawn",1.16)
    box("steel-shoe-sole","shoe",0,.300,.100,.120,-.130,.130,"teal-flat","steel-primed",1.15)
    for j,z in enumerate([-.090,.080]):box("steel-shoe-cheek-"+str(j),"shoe",0,.300,.120,.520,z,z+.010,"teal-flat","steel-primed",1.17)
    for i,x in enumerate([.100,.211]):
        for j,z in enumerate([-.097,.097]):f.orb("shoe-fastener-"+str(i)+str(j),"shoe",(x,.340,z),(.017,.015,.006),"mustard-flat","steel-primed",1.19)
    for j,(x,y) in enumerate(holes):f.orb("empty-bolt-hole-"+str(j),"girder",(x,y,-.0805),(.016,.016,.0012),"brown-black","glulam-sawn",1.16)
    for j,x in enumerate(shadows):box("hanger-trace-"+str(j),"girder",x,x+.049,.849,1.118,-.081,-.079,"burnt-orange-flat","glulam-weathered",1.15)
    for name,x in [("a",2.77),("b",8.77)]:
        b="choker-"+name
        for j,z in enumerate([-.112,.080]):box("choker-side-"+name+str(j),b,x-.0175,x+.0175,.104,1.135,z,z+.032,"teal-flat","polyester-sling",1.20)
        box("choker-under-"+name,b,x-.0175,x+.0175,.085,.120,-.112,.112,"teal-flat","polyester-sling",1.20)
        box("choker-over-"+name,b,x-.0175,x+.0175,1.120,1.155,-.112,.112,"teal-flat","polyester-sling",1.21)
    box("flat-sling-a","sling-leg-a",2.77,6.77,1.120,1.155,.0225,.0575,"burnt-orange-flat","polyester-sling",1.22)
    box("flat-sling-b","sling-leg-b",4.77,8.77,1.120,1.155,-.0575,-.0225,"burnt-orange-flat","polyester-sling",1.22)
    ch=decisions(("Reclaimed twelve-metre glulam hall girder on chocked bearers.","Wiedergewonnener zwölf Meter langer Hallenbinder auf verkeilten Unterlegern."),("A steel shoe remains at one end; the opposite end is freshly sawn. Two lifting chokers encircle the member.","An einem Ende sitzt ein Stahlschuh, die Gegenseite ist frisch gesägt. Zwei Hebeschlingen umfassen den Binder."),(f"{len(rows)} drawn laminations.",f"{len(rows)} gezeichnete Lamellen."),("Fine saw fibres are omitted.","Einzelne Sägefasern entfallen."))
    f.write(ch,ch,{"en":"Reclaimed glulam hall girder.","de":"Wiedergewonnener Brettschichtholzbinder."} if s==50 else None)
if __name__=="__main__":
    girder(50,[(.120+.040*i,.040) for i in range(25)],[1.84,3.54,5.25,6.97,8.66,10.38],[(11.72,.38),(11.85,.38),(11.72,.65),(11.85,.65)],.262)
    girder(100,[(.120+.080*i,.080) for i in range(12)]+[(1.080,.040)],[1.84,3.54,6.97,10.38],[(11.72,.38),(11.85,.38),(11.72,.65),(11.85,.65)],.259)
    girder(200,[(.120+.125*i,.125) for i in range(8)],[1.85,5.25,8.66],[(11.74,.38),(11.85,.65)],.254)
    girder(500,[(.120,.20),(.320,.20),(.520,.20),(.720,.20),(.920,.20)],[3.55,8.67],[],.250)
