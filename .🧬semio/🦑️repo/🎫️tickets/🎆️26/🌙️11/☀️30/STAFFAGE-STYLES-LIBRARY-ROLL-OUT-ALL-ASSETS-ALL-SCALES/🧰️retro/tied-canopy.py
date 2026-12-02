"""🏗 Glass canopy on a horizontal steel joist suspended from a tube tie and insulated concrete wall."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-70-study"
def canopy(s,anchors,glints,tie):
    f=Fig("tied-canopy","🧱️components/tied-canopy",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,x,u,y,v,z,w,c,m,l):
        f.slab(tag,"canopy",[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    box("concrete-core",-.5,-.2,0,5.35,-.5,.5,"cream","concrete",1.01)
    box("insulating-layer",-.2,-.02,0,5.35,-.5,.5,"mustard-flat","mineral-wool",1.02)
    box("render-skin",-.02,0,0,5.35,-.5,.5,"cream","render",1.03)
    for j,(y,h) in enumerate([(2.21,.24),(5.11,.20)]):
        box("thermal-anchor-"+str(j),-.20,-.02,y,y+h,-.10,.10,"burnt-orange-flat","anchor-pad",1.05)
        box("anchor-plate-"+str(j),-.02,.012,y,y+h,-.080,.080,"teal-flat","steel",1.06)
        if anchors:
            for k,yy in enumerate([y+.035,y+h-.035]):f.run(f"stud-{j}-{k}","canopy",[(-.30,yy,.016,.016,2),(.026,yy,.016,.016,2)],"mustard-flat","steel",1.07)
    box("beam-bottom-flange",0,5.5,2.25,2.261,-.041,.041,"teal-flat","steel",1.11)
    box("beam-web",0,5.492,2.261,2.399,-.004,.004,"teal-flat","steel",1.12)
    box("beam-top-flange",0,5.5,2.399,2.410,-.041,.041,"teal-flat","steel",1.13)
    for j,x in enumerate([.03,1.4025,2.775,4.1475]):
        box("laminated-pane-"+str(j),x,x+1.3525,2.418,2.4348,-.5,.5,"cream","glass",1.15)
        if j in glints:f.board("pane-highlight-"+str(j),"canopy",[(x+.18,-.34),(x+.65,.28),(x+.68,.28),(x+.21,-.34)],.1048,.1055,"mustard-flat","glass",1.16)
        if j<3:box("flexible-joint-"+str(j),x+1.3525,x+1.3725,2.418,2.4348,-.5,.5,"teal-flat","epdm",1.16)
    for tag,x,y,xx,yy in [("wall",.08,5.19,.20,5.08),("beam",3.78,2.46,3.66,2.56)]:
        f.slab(tag+"-gusset","canopy",[(x-.09,y-.050),(x+.035,y-.065),(xx+.032,yy+.023),(xx-.021,yy+.040)],-.012,.012,"burnt-orange-flat","steel",1.19)
        f.path(tag+"-pin","canopy",[(xx,yy,-.024,.018),(xx,yy,.024,.018)],"mustard-flat","steel",1.20)
    f.path("tension-tube","canopy",[(.194,5.08,0,tie),(3.66,2.563,0,tie)],"burnt-orange-flat","steel",1.21)
    ch=decisions(("Four glass sheets form a five-and-a-half-metre canopy tied back to an insulated concrete wall.","Vier Glasscheiben bilden ein fünfeinhalb Meter langes, an eine gedämmte Betonwand rückverankertes Vordach."),("Two pinned clevises join the diagonal tie to the wall plate and joist.","Zwei Gabelgelenke verbinden die Zugstrebe mit Wandplatte und Träger."),(f"{len(glints)} glass reflection marks in plan.",f"{len(glints)} Glasreflexe im Grundriss."),("Reinforcement mesh is omitted.","Das Bewehrungsgitter entfällt."))
    f.write(ch,ch,{"en":"Steel-tied glass canopy.","de":"Abgespanntes Glasvordach."} if s==50 else None)
if __name__=="__main__":
    canopy(50,True,[0,1,2,3],.0302)
    canopy(100,True,[0,2,3],.030)
    canopy(200,False,[0,3],.031)
    canopy(500,False,[],.032)
