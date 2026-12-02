"""🏠 Nested trapezoidal zinc roof sheets with a removable weathered cover sheet and strapped battens."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-69-study"
def stack(s,groups,loss,cut):
    f=Fig("reclaimed-trapezoidal-sheet-stack","🧱️components/reclaimed-trapezoidal-sheet-stack",s,pen={50:.0036,100:.0031,200:.0025,500:.0018}[s])
    steel="galvanised-steel-weathered"
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for i,x in enumerate([.85,2.50,3.40,5.05]):
        b="bearer-"+str(i+1);box(b,b,x,x+.10,0,.1,-.60,.60,"mustard-flat","softwood-weathered",1.01)
    def corrugation(tag,b,y,thick,c,l):
        origin=f.basis(b)[1][1]
        for j in range(5):
            z=-.500+j*.207
            section=[(z,0),(z+.086,0),(z+.115,.034),(z+.159,.034),(z+.186,0),(z+.207,0)]
            ring=[(h+y-origin,w) for w,h in section]+[(h+y+thick-origin,w) for w,h in reversed(section)]
            start=cut if j==4 and b=="sheet-30" else 0
            name=tag+"-rib-"+str(j)
            f.shape(kit.VIEWS,{**f.base(name,b,c,l,"body"),"kind":"poly","points":kit.pts(ring),"closed":True,"solid":{"kind":"extruded","sweep":"u","z0":start,"z1":6}})
            f.solid(name,"extrude",b,c,steel,"body",{"profile":kit.pts(ring),"plane":"yz","from":start,"to":6})
    for j in range(groups):
        pitch=.0435/groups
        corrugation("nested-"+str(j),"bundle",.1+j*pitch,pitch-.0005,"teal-flat" if j%2==0 else "cream",1.10+j*.001)
    corrugation("removable-sheet","sheet-30",.1435,.001,"teal-flat",1.15)
    for j in range(5):
        z=-.500+j*.207+.130
        box("crown-glint-"+str(j),"sheet-30",cut if j==4 else .012,5.992,.17850,.17890,z,z+(.012 if s==50 else .018),"mustard-flat",steel,1.155)
    for j,x in enumerate(loss):box("screw-scar-"+str(j),"sheet-30",x,x+.032,.1785,.1795,.029,.053,"burnt-orange-flat",steel,1.16)
    for j,x in enumerate([.25,2.05,3.85,5.65]):
        box("timber-batten-"+str(j),"lashing",x,x+.1,.1785,.2785,-.515,.515,"mustard-flat","softwood-weathered",1.19)
        for k,(y,v,z,w) in enumerate([(.099,.101,-.538,.538),(.2785,.2795,-.538,.538),(.101,.2785,-.538,-.536),(.101,.2785,.536,.538)]):box("strap-"+str(j)+str(k),"lashing",x+.034,x+.066,y,v,z,w,"burnt-orange-flat","polyester-strapping",1.20)
    for b,x,u in [("sling-leg-a",.75,1.4875),("sling-leg-b",4.5125,5.25)]:
        box(b,b,x,u,.1785,.1945,-.025,.025,"mustard-flat","polyester-round-sling",1.18)
    ch=decisions(("Thirty galvanised roofing sheets show five trapezoidal pitches in section.","Dreißig verzinkte Dachbleche zeigen fünf Trapezrippen im Schnitt."),("The trimmed top sheet lifts independently from the nested lower sheets.","Das am Ortgang beschnittene oberste Blech hebt sich einzeln vom Stapel."),(f"The lower stack is drawn in {groups} strata.",f"Der untere Stapel ist in {groups} Schichten gegliedert."),("Individual zinc crystals are omitted.","Einzelne Zinkkristalle entfallen."))
    f.write(ch,ch,{"en":"Reclaimed trapezoidal roof sheet stack.","de":"Stapel wiedergewonnener Trapezbleche."} if s==50 else None)
if __name__=="__main__":
    stack(50,9,[.32,1.23,2.32,3.45,4.35,5.42],.105)
    stack(100,5,[.41,2.44,4.56],.13)
    stack(200,3,[.62,4.70],.15)
    stack(500,1,[],.18)
