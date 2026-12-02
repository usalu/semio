"""🏢 Stick curtain-wall bay with isolated mullions, double glazing and an enamelled insulated spandrel."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-63-study"
def glazing(s,lip,gaskets,brackets,glint):
    f=Fig("curtain-wall-bay","🧱️components/curtain-wall-bay",s,pen={50:.0044,100:.0035,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for k,x in enumerate([0,1.350]):
        box("mullion-tube-"+str(k),"frame",x,x+.050,0,3.30,-.058,.100,"cream","aluminium",1.20)
        box("thermal-isolator-"+str(k),"frame",x+.010,x+.040,0,3.30,-.079,-.058,"brown-black","polyamide",1.23)
        box("mullion-pressure-cap-"+str(k),"frame",x,x+.050,0,3.30,-.100,-.079,"mustard-flat","aluminium",1.25)
    for tag,y in [("sill",0),("mid",.850),("head",3.250)]:
        box(tag+"-transom","frame",.050,1.350,y,y+.050,-.058,.050,"cream","aluminium",1.21)
        box(tag+"-cap","frame",.050,1.350,y,y+.050,-.100,-.080,"mustard-flat","aluminium",1.25)
        if gaskets:box(tag+"-thermal-break","frame",.050,1.350,y+.011,y+.039,-.080,-.058,"brown-black","polyamide",1.23)
    box("outer-lite","igu",.035,1.365,.885,3.265,-.084,-.078,"teal-flat","glass",1.16)
    box("inner-lite","igu",.035,1.365,.885,3.265,-.062,-.056,"teal-flat","glass",1.14)
    for k,x in enumerate([.035,1.365-lip]):box("vertical-edge-seal-"+str(k),"igu",x,x+lip,.885,3.265,-.078,-.062,"brown-black","edge-seal",1.18)
    for j,y in enumerate([.885,3.265-lip]):box("horizontal-edge-seal-"+str(j),"igu",.035,1.365,y,y+lip,-.078,-.062,"brown-black","edge-seal",1.18)
    box("spandrel-facing","spandrel",.035,1.365,.035,.865,-.084,-.078,"burnt-orange-flat","spandrel-glass",1.17)
    box("spandrel-pack","spandrel",.052,1.348,.052,.848,-.058,.042,"mustard-flat","wool",1.13)
    box("steel-pan","spandrel",.050,1.350,.050,.850,.042,.045,"brown-black","steel",1.15)
    for k,x in enumerate(brackets):
        box("slab-cleat-"+str(k),"frame",x,x+.061,3.190,3.299,.022,.100,"teal-flat","steel",1.22)
        f.path("hanging-bolt-"+str(k),"frame",[(x+.031,3.203,.082,.005),(x+.031,3.290,.082,.005)],"mustard-flat","steel",1.24)
    if glint:
        for j,(x,y) in enumerate([(1.066,2.411),(.999,2.455)]):f.path("glazing-glint-"+str(j),"igu",[(x,y,-.085,.003),(x+.096,y+.141,-.085,.003)],"cream","glass",1.19)
    ch=decisions(("Aluminium curtain-wall bay with a glazed vision panel over an opaque spandrel.","Aluminium-Pfosten-Riegel-Feld mit Sichtverglasung über opaker Brüstung."),("Edge seals, caps, wool and the back pan distinguish the glazing and sill construction.","Randverbund, Deckleisten, Wolle und Rückwanne gliedern Glasfeld und Brüstung."),(f"{len(brackets)} visible head brackets.",f"{len(brackets)} sichtbare Kopfkonsolen."),("Individual screw threads are omitted.","Einzelne Schraubengewinde entfallen."))
    f.write(ch,ch,{"en":"Glazed curtain-wall bay.","de":"Verglastes Pfosten-Riegel-Feld."} if s==50 else None)
if __name__=="__main__":
    glazing(50,.014,True,[.052,1.287],True)
    glazing(100,.017,True,[.054,1.285],True)
    glazing(200,.021,False,[.056,1.283],False)
    glazing(500,.026,False,[],False)
