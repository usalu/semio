"""🛢 Three double-walled heating-oil battery tanks in transit with the shared pipe manifold retained."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-73-study"
def tanks(s,bands,q,label):
    f=Fig("used-steel-oil-storage-tanks","🧱️components/used-steel-oil-storage-tanks",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for b,x in [("bearer-a",.27),("bearer-b",1.27)]:box(b,b,x,x+.10,0,.1,-1.25,1.25,"burnt-orange-flat","spruce-weathered",1.01)
    for j,z in enumerate([.81,0,-.81]):
        b="tank-"+str(j+1)
        f.run(b+"-jacket",b,[(0,.650,.490,.330,q),(.034,.65,.539,.371,q),(.072,.65,.550,.380,q),(1.57,.65,.550,.380,q),(1.607,.65,.536,.372,q),(1.64,.65,.490,.330,q)],"cream" if j!=1 else "mustard-flat","steel-jacket",1.10,zc=z)
        for k,x in enumerate(bands):f.run(b+"-pressed-bead-"+str(k),b,[(x,.65,.554,.384,q),(x+.035,.65,.554,.384,q)],"teal-flat","steel-jacket",1.12,zc=z)
        for k,(y,r,end) in enumerate([(.40,.030,1.705),(.65,.030,1.705),(.90,.015,1.686)]):
            f.run(b+"-spigot-"+str(k),b,[(1.64,y,r,r,2),(end,y,r,r,2)],"mustard-flat","galvanised-steel",1.16,zc=z)
    for i,(x,y,r) in enumerate([(1.726,.40,.024),(1.726,.65,.024),(1.691,.90,.006)]):
        f.path("shared-line-"+str(i),"lines",[(x,y,-.93,r),(x,y,.93,r)],"burnt-orange-flat" if i==2 else "teal-flat","copper-oxidised" if i==2 else "galvanised-steel",1.18)
        if i!=2:
            for j,z in enumerate([-.95,.95]):f.path("end-cap-"+str(i)+str(j),"lines",[(x,y,z-.020,.030),(x,y,z+.020,.030)],"burnt-orange-flat","pe-cap",1.19)
    if label:box("inventory-plate","tank-3",.16,.45,.69,.83,-1.192,-1.187,"teal-flat","steel-jacket",1.17)
    for shape in f.views["front"]:
        if "-pressed-bead-" in shape["id"]:shape["z"]=1.09
    ch=decisions(("Three rectangular steel-jacketed storage tanks share a cut and capped manifold.","Drei rechteckige Stahlmanteltanks teilen sich eine gekappte und verschlossene Sammelleitung."),("The tanks lie on their long faces with filler, vent and copper extraction lines along the ends.","Die Tanks liegen auf ihren Längsseiten. Füll-, Lüftungs- und Kupferentnahmeleitungen laufen an den Stirnseiten."),(f"{len(bands)} pressed bands per jacket.",f"{len(bands)} Presssicken je Mantel."),("Tiny surface scratches are omitted.","Kleine Oberflächenkratzer entfallen."))
    f.write(ch,ch,{"en":"Used steel-jacketed heating-oil tanks.","de":"Gebrauchte Heizöltanks mit Stahlmantel."} if s==50 else None)
if __name__=="__main__":
    tanks(50,[.48,.80,1.12],8,True)
    tanks(100,[.48,.81,1.13],7,True)
    tanks(200,[.49,1.12],6,True)
    tanks(500,[.81],5,False)
