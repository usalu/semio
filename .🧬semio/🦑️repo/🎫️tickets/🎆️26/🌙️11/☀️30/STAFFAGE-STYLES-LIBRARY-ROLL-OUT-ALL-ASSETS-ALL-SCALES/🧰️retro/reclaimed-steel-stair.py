"""🪜 Salvaged fourteen-tread industrial flight with channel stringers, safety rail and four lifting chains."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-68-study"
def flight(s,nose,bolts,ridges):
    f=Fig("reclaimed-steel-stair","🧱️components/reclaimed-steel-stair",s,pen={50:.0040,100:.0035,200:.0028,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for b,x in [("bearer-low",.921),("bearer-high",3.681)]:box(b,b,x,x+.12,0,.1,-.55,.55,"mustard-flat","bearer-softwood",1.01)
    for side,sign in [("l",1),("r",-1)]:
        b="stringer-"+side;z,w=sorted([sign*.4,sign*.475]);a,h=sorted([sign*.4,sign*.409])
        box("web-"+side,b,0,4.663,.1,.3,a,h,"teal-flat","steel-stringer",1.15)
        for i,y in enumerate([.100,.279]):box("channel-lip-"+side+str(i),b,0,4.663,y,y+.021,z,w,"teal-flat","steel-stringer",1.16+i*.003)
        f.slab("base-"+side,b,[(-.054,.322),(.302,.056),(.316,.071),(-.040,.336)],z-.010,w+.010,"burnt-orange-flat","steel-stringer",1.17)
        f.slab("cleat-"+side,b,[(4.609,.231),(4.686,.221),(4.697,.297),(4.620,.309)],z-.010,w+.010,"burnt-orange-flat","steel-stringer",1.18)
        if bolts:
            for j,x in enumerate([.041,.171,4.648]):box("fixing-"+side+str(j),b,x,x+.026,.197 if j<2 else .251,.219 if j<2 else .273,z-.012,w+.012,"mustard-flat","steel-stringer",1.19)
    for i in range(14):
        x=.271+i*.312
        f.slab("chequer-tread-"+str(i),"flight",[(x,.266),(x+.025,.300),(x+.233,.145),(x+.212,.113),(x+.201,.119),(x+.219,.144),(x+.026,.286),(x+nose,.262)],-.392,.392,"burnt-orange-flat","chequer-steel",1.11)
        if i in ridges:f.slab("nosing-"+str(i),"flight",[(x+.010,.281),(x+.025,.301),(x+.044,.287),(x+.030,.276)],-.392,.392,"mustard-flat","chequer-steel",1.12)
    rail="handrail-yellow"
    for j,x in enumerate([.269,2.169,4.069]):f.slab("rail-post-"+str(j),"handrail",[(x-.020,.119),(x+.016,.107),(x+.751,1.091),(x+.720,1.114)],.475,.5174,"mustard-flat",rail,1.21)
    box("top-rail","handrail",.898,4.898,1.080,1.1225,.475,.5174,"mustard-flat",rail,1.22)
    box("knee-rail","handrail",.699,4.499,.6838,.7175,.479,.513,"mustard-flat",rail,1.21)
    for b,x,u,z in [("sling-lb",1.222,3.702,.425),("sling-lt",1.034,3.50,.455),("sling-rb",1.222,3.702,-.425),("sling-rt",1.034,3.50,-.455)]:
        box(b,b,x,u,.30,.318,z-.009,z+.009,"mustard-flat","chain-steel",1.20)
    for j,(x,u,z,w) in enumerate([(3.693,3.799,.372,.387),(3.693,3.799,.463,.478),(3.693,3.708,.387,.463),(3.784,3.799,.387,.463)]):box("master-link-"+str(j),"master-link",x,u,.301,.317,z,w,"burnt-orange-flat","chain-steel",1.23)
    ch=decisions(("Fourteen folded chequer treads bridge two channels. The safety rail follows one side.","Vierzehn gekantete Riffelblechstufen verbinden zwei U-Profile mit einseitigem Geländer."),("The flat-stored flight tips into position while the slings articulate.","Der flach gelagerte Lauf kippt in Einbaulage, die Anschlagketten bewegen sich mit."),(f"{len(ridges)} contrasting folded nosings.",f"{len(ridges)} farblich abgesetzte Stufenvorderkanten."),("Individual tread diamonds are omitted.","Einzelne Riffelmuster entfallen."))
    f.write(ch,ch,{"en":"Reclaimed steel stair flight.","de":"Wiedergewonnener Stahltreppenlauf."} if s==50 else None)
if __name__=="__main__":
    flight(50,.005,True,list(range(14)))
    flight(100,.007,True,[0,2,4,6,8,10,12,13])
    flight(200,.009,False,[0,4,9,13])
    flight(500,.011,False,[0,13])
