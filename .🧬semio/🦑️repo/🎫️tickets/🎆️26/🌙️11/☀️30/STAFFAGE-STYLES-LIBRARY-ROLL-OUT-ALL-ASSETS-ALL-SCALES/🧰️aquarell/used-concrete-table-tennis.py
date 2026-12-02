"""🏓 Outdoor concrete table with painted court, flared trestles and a perforated net."""
from ra33_joinery import pages,pool,board
INK={"stone":("concrete-precast","ultramarine-pale",.84),"slab":("concrete-footing","ultramarine-pale",.67),"field":("coating-acrylic","sap-green-pale",.87),"line":("paint-white","paper",.96),"net":("steel-net","ultramarine-pale",.86)}
def paint(p,count,line,mesh):
    for tag,x in [("a",-.78),("b",.78)]:
        board(p,"buried-block-"+tag,"footing-"+tag,"slab",1,x-.2,x+.2,-.8,0,-.65,.65)
        p.cloud("trestle-"+tag,"foot-"+tag,"stone",2,(x,0,0,.136,.55,10),(x,.055,0,.14,.53,10),(x,.55,0,.123,.36,9),(x,.696,0,.147,.45,10))
    board(p,"concrete-edge","table","stone",3,-1.37,1.37,.698,.759,-.7625,.7625)
    board(p,"green-court","table","field",3.1,-1.369,1.369,.758,.761,-.761,.761)
    for k,z in enumerate([-.75,.75]+([0] if line else [])):board(p,"long-stripe"+str(k),"table","line",3.3,-1.356,1.356,.761,.762,z-.005,z+.005)
    for k,x in enumerate([-1.354,1.354]):board(p,"end-stripe"+str(k),"table","line",3.3,x-.007,x+.007,.761,.762,-.754,.754)
    for j,z in enumerate([-.772,.772]):board(p,"net-post"+str(j),"net","net",4,-.014,.014,.761,.9125,z-.0085,z+.0085)
    for j in range(count):
        z=-.755+1.51*j/(count-1)
        p.branch("upright"+str(j),"net","net",4,(0,.768,z,.003),(0,.908,z,.003))
    for j,y in enumerate(mesh):p.branch("tension"+str(j),"net","net",4,(0,y,-.766,.003),(0,y,.766,.003))

pages("🪑️objects/used-concrete-table-tennis","ground",INK,[["A chalk-lined green court spans two flared concrete legs.","Ein grün gekreidetes Feld ruht auf zwei Betonwangen."],["The transverse steel net crosses a 2.74 m slab.","Das Stahlnetz quert die 2,74 m lange Platte."]],[0,0,1.2,0.65,0],[
    (lambda p:paint(p,23,True,[.771,.80,.83,.86,.89,.909]),0.025,["Perforated net and court lines","Gelochtes Netz und Spielfeldlinien"],["Pore grains","Porenkörner"]),
    (lambda p:paint(p,15,True,[.772,.816,.863,.909]),0.048,["Open mesh and central line","Offene Maschen und Mittellinie"],["Small aggregate","Feiner Zuschlag"]),
    (lambda p:paint(p,9,True,[.772,.842,.909]),0.09,["Broad trestles, sparse grid","Breite Wangen, lockeres Raster"],["Perforation detail","Lochdetail"]),
    (lambda p:paint(p,5,False,[.772,.909]),0.165,["Four court edges and net rail","Vier Feldränder und Netzsaum"],["Centre line","Mittellinie"]),
])
