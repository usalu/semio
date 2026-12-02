"""🚪 Four insulated garage-door sections with sprung shaft, roller tracks and ceiling hangers."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-69-study"
def door(s,grooves,coils,segments,hinges):
    f=Fig("sectional-garage-door","🧱️components/sectional-garage-door",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for i in range(4):
        b="panel-"+str(i+1);y=.5*i
        box(b+"-slab",b,-.060,-.020,y+.022 if i==0 else y+.005,y+.495,-1.2075,1.2075,"cream","sandwich-skin",1.14+i*.002)
        for j,h in enumerate(grooves):box(b+"-pressed-flute-"+str(j),b,-.061,-.058,y+h,y+h+.009,-1.19,1.19,"mustard-flat","sandwich-skin",1.23)
        for k,z in enumerate([-1.2075,1.173]):box(b+"-stile-"+str(k),b,-.023,-.010,y+.025,y+.485,z,z+.0345,"teal-flat","steel",1.16)
        for k,z in enumerate(hinges):
            box(b+"-end-hinge-"+str(k),b,-.018,.001,y+.452,y+.49,z-.026,z+.026,"teal-flat","steel",1.21)
        for k,z in enumerate([-1.235,1.235]):f.path(b+"-roller-"+str(k),b,[(.001,y+.47,z-.012,.028),(.001,y+.47,z+.012,.028)],"mustard-flat","steel",1.22)
    box("threshold-strip","panel-1",-.058,-.022,0,.024,-1.2075,1.2075,"teal-flat","epdm",1.17)
    for k,z in enumerate([-1.2325,1.2325]):
        q="track-"+str(k)
        box(q+"-up","track",-.026,.026,0,2,z-.015,z+.015,"teal-flat","steel",1.19)
        outer=[(.5-.526*math.cos(i*math.pi/2/segments),2+.526*math.sin(i*math.pi/2/segments)) for i in range(segments+1)]
        inner=[(.5-.474*math.cos(i*math.pi/2/segments),2+.474*math.sin(i*math.pi/2/segments)) for i in reversed(range(segments+1))]
        f.slab(q+"-bend","track",outer+inner,z-.015,z+.015,"teal-flat","steel",1.20)
        box(q+"-guide","track",.5,2.60,2.474,2.526,z-.015,z+.015,"teal-flat","steel",1.20)
        for j,x in enumerate([1.30,2.50]):
            box(q+"-drop-"+str(j),"track",x-.015,x+.015,2.526,2.85,z-.015,z+.015,"mustard-flat","steel",1.21)
            box(q+"-foot-"+str(j),"track",x-.040,x+.040,2.824,2.85,z-.014,z+.014,"teal-flat","steel",1.22)
        box(q+"-bearing","track",-.075,.130,2.66,2.84,z-.0175,z+.0175,"teal-flat","steel",1.16)
    box("end-bar","track",2.56,2.60,2.48,2.52,-1.2175,1.2175,"teal-flat","steel",1.18)
    f.path("spring-shaft","spring-shaft",[(.070,2.75,-1.25,.013),(.070,2.75,1.25,.013)],"teal-flat","steel",1.21)
    f.path("torsion-spring","spring-shaft",[(.070,2.75,-.49,.0375),(.070,2.75,.49,.0375)],"burnt-orange-flat","steel",1.22)
    for j in range(coils):
        z=-.47+.94*j/max(1,coils-1)
        f.path("spring-winding-"+str(j),"spring-shaft",[(.070,2.75,z-.005,.039),(.070,2.75,z+.005,.039)],"mustard-flat","steel",1.23)
    ch=decisions(("Four cream sandwich panels rise between curved steel tracks.","Vier cremefarbene Sandwichpaneele laufen in gebogenen Stahlschienen."),("The ribbed torsion barrel sits above the opening. Hangers carry the horizontal runners.","Die gerippte Torsionswelle sitzt über der Öffnung. Abhänger tragen die waagerechten Schienen."),(f"{coils} bands describe the spring.",f"{coils} Bänder zeichnen die Feder nach."),("Roller bearings are simplified.","Rollenlager sind vereinfacht."))
    f.write(ch,ch,{"en":"Sectional garage door.","de":"Sektionalgaragentor."} if s==50 else None)
if __name__=="__main__":
    door(50,[.14,.28,.412],24,12,[-.89,0,.89])
    door(100,[.17,.351],15,9,[-.86,0,.86])
    door(200,[.25],8,6,[-.84,.84])
    door(500,[],3,4,[])
