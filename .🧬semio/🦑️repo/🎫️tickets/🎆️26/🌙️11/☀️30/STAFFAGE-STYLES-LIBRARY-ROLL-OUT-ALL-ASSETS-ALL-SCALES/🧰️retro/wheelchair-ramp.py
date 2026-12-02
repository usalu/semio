"""♿ Two concrete ramp runs and level landings with wheel guards and continuous tubular handrails."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-74-study"
def access(s,joints,plates,rail):
    f=Fig("wheelchair-ramp","🧱️components/wheelchair-ramp",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    f.slab("lower-run","body",[(1.5,0),(5.10,0),(5.10,.30)],-.70,.70,"cream","concrete",1.04)
    box("rest-landing","body",5.10,6.60,0,.30,-.70,.70,"mustard-flat","concrete",1.04)
    f.slab("upper-run","body",[(6.60,0),(10.2,0),(10.2,.60),(6.60,.30)],-.70,.70,"cream","concrete",1.04)
    box("top-platform","body",10.2,11.7,0,.60,-.70,.70,"mustard-flat","concrete",1.04)
    for j,z in enumerate([-.7,.6]):
        for k,(x,u,y,v) in enumerate([(1.4917,5.10,0,.3),(5.10,6.60,.30,.30),(6.60,10.20,.30,.60),(10.20,11.70,.60,.60)]):
            f.slab("wheel-guard-"+str(j)+str(k),"body",[(x,y),(u,v),(u,v+.1),(x,y+.1)],z,z+.10,"burnt-orange-flat","concrete",1.08)
        zz=z+.05
        for group,(x0,h) in enumerate([(1.60,0),(6.70,.30)]):
            for k,dx in enumerate([0,1.135,2.265,3.40]):
                x=x0+dx;y=h+(x-(1.5 if group==0 else 6.6))/12
                f.path(f"post-{j}-{group}-{k}","handrail",[(x,y+.10,zz,.023),(x,y+.845,zz,.023)],"teal-flat","steel",1.14)
                if plates:box(f"sole-{j}-{group}-{k}","handrail",x-.047,x+.047,y+.10,y+.111,zz-.034,zz+.034,"mustard-flat","steel",1.15)
        f.path("continuous-rail-"+str(j),"handrail",[(1.22,.75,zz,rail),(1.22,.824,zz,rail),(1.25,.85,zz,rail),(1.50,.85,zz,rail),(5.10,1.15,zz,rail),(6.60,1.15,zz,rail),(10.20,1.45,zz,rail),(10.46,1.45,zz,rail),(10.48,1.422,zz,rail),(10.48,1.35,zz,rail)],"teal-flat","steel",1.17)
    for j,(x,y) in enumerate(joints):box("saw-joint-"+str(j),"body",x,x+.009,y,y+.001,-.60,.6,"burnt-orange-flat","concrete",1.07)
    ch=decisions(("Two sloping runs and a level intermediate landing bridge the 600 mm rise.","Zwei geneigte Läufe und ein waagerechtes Zwischenpodest überwinden 600 mm Höhe."),("Continuous handrails turn down at both ends. Concrete wheel guards follow both edges.","Durchlaufende Handläufe biegen an den Enden ab. Aufkantungen begleiten beide Ränder."),(f"{len(joints)} surface joints distinguish pours.",f"{len(joints)} Oberflächenfugen trennen Betonierabschnitte."),("Concrete pores are omitted.","Betonporen entfallen."))
    f.write(ch,ch,{"en":"Two-run wheelchair access ramp.","de":"Zweiläufige Rollstuhlrampe."} if s==50 else None)
if __name__=="__main__":
    access(50,[(3.30,.15),(5.85,.30),(8.40,.45),(10.95,.60)],True,.0212)
    access(100,[(3.30,.15),(8.40,.45),(10.95,.60)],True,.0212)
    access(200,[(5.85,.3),(10.95,.6)],False,.022)
    access(500,[],False,.023)
