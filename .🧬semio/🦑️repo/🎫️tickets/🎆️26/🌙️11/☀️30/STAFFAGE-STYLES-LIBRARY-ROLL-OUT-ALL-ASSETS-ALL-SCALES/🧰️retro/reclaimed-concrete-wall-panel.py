"""🏗️ Sawn sandwich wall on an A-rack, with chipped aggregate skin, steel stubs and crown loops."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-65-study"
def panel(s,chip,stubs,flecks,shoe):
    f=Fig("reclaimed-concrete-wall-panel","🧱️components/reclaimed-concrete-wall-panel",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for name,x in [("a",.75),("b",5.25)]:
        box("runner-"+name,"rack",x-.050,x+.050,0,.100,-.5053,1.1947,"teal-flat","rack-steel",1.07)
        box("timber-bearer-"+name,"bearer-"+name,x-.050,x+.050,.100,.200,-.200,.120,"mustard-flat","bearer-softwood",1.09)
        for j,z in enumerate([.164,.525]):f.path("trestle-leg-"+name+str(j),"rack",[(x,.122,z,.039),(x,2.38,.345,.039)],"teal-flat","rack-steel",1.08)
    box("rack-ridge","rack",.710,5.290,2.400,2.480,.305,.385,"teal-flat","rack-steel",1.10)
    for j,z in enumerate([.130,.535]):box("base-tie-"+str(j),"rack",.710,5.290,.102,.164,z,z+.034,"teal-flat","rack-steel",1.08)
    pieces=[("bottom",0,6,.2,1.0),("pier-a",0,1.80,1.0,2.60),("pier-b",4.20,6,1.0,2.60),("head",0,6,2.60,3.0)]
    for tag,a,b,y,h in pieces:
        box("inner-"+tag,"panel",a,b,y,h,-.010,.130,"cream","load-bearing-concrete",1.15)
        box("eps-"+tag,"panel",a,b,y,h,-.070,-.010,"mustard-flat","eps-insulation",1.16)
        if tag=="head":
            f.slab("weather-head","panel",[(0,2.6),(6,2.6),(6,2.918),(5.915,3.0),*chip,(0,3.0)],-.130,-.070,"burnt-orange-flat","exposed-aggregate-concrete",1.19)
        else:box("weather-"+tag,"panel",a,b,y,h,-.130,-.070,"burnt-orange-flat","exposed-aggregate-concrete",1.19)
    for j,x in enumerate([1.74,4.20]):box("window-return-"+str(j),"panel",x,x+.060,1.0,2.6,-.070,-.010,"cream","reveal-concrete",1.20)
    for j,y in enumerate([.940,2.600]):box("window-liner-"+str(j),"panel",1.74,4.26,y,y+.060,-.070,-.010,"cream","reveal-concrete",1.20)
    for i,x in enumerate([1.50,4.50]):
        f.path("lifting-eye-"+str(i),"panel",[(x-.065,2.989,.060,.009),(x-.065,3.063,.060,.009),(x-.042,3.094,.060,.009),(x,3.110,.060,.009),(x+.042,3.094,.060,.009),(x+.065,3.063,.060,.009),(x+.065,2.989,.060,.009)],"brown-black","rusted-steel",1.23)
    for i,y in enumerate(stubs):
        for j,(a,b) in enumerate([(-.060,0),(6,6.060)]):f.path("cut-bar-"+str(i)+str(j),"panel",[(a,y,.060,.008),(b,y,.060,.008)],"brown-black","rusted-steel",1.21)
    for i,(x,y) in enumerate(flecks):f.slab("exposed-stone-"+str(i),"panel",[(x,y),(x+.055,y-.010),(x+.074,y+.017),(x+.026,y+.037)],-.132,-.130,"mustard-flat","exposed-aggregate-concrete",1.21)
    if shoe:box("saw-scar","panel",5.991,6.001,.416,.467,-.008,.121,"teal-flat","sawn-concrete",1.21)
    ch=decisions(("Salvaged sandwich wall with a window opening on a component-yard rack.","Geborgene Sandwichwand mit Fensteröffnung auf einem Lagerbock."),("The chipped outer leaf, insulation and thick inner leaf appear separately at the cut edges.","Abgeplatzte Vorsatzschale, Dämmung und dicke Tragschale sind an den Schnittkanten unterscheidbar."),(f"{len(stubs)} cut bar levels.",f"{len(stubs)} Ebenen mit abgeschnittenen Stäben."),("Fine saw dust is omitted.","Einzelne Sägestaubkörner entfallen."))
    f.write(ch,ch,{"en":"Reclaimed precast concrete wall panel.","de":"Wiedergewonnene Betonfertigteilwand."} if s==50 else None)
if __name__=="__main__":
    panel(50,[(3.89,3.0),(3.85,2.972),(3.78,2.977),(3.73,2.961),(3.65,3.0)],[.70,1.30,1.90,2.50],[(.15,.42),(.26,.46),(.34,.40),(4.79,2.52),(4.90,2.47),(5.48,.65)],True)
    panel(100,[(3.90,3.0),(3.84,2.974),(3.75,2.964),(3.65,3.0)],[.70,1.30,1.90,2.50],[(.19,.43),(.33,.40),(4.84,2.50)],True)
    panel(200,[(3.92,3.0),(3.78,2.961),(3.63,3.0)],[.70,1.60,2.50],[(.25,.44)],False)
    panel(500,[(3.94,3.0),(3.78,2.960),(3.61,3.0)],[.70,2.50],[],False)
