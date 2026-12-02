"""🌬️ Four-way square supply diffuser with three stepped deflectors and a round duct collar."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-55-study"
def diffuser(s,rings,collarSteps,screws):
    f=Fig("ceiling-diffuser","🔌️appliances/ceiling-diffuser",s,pen={50:.004,100:.003,200:.002,500:.0015}[s])
    def surround(tag,r,w,y,h,c,order):
        for i,edge in enumerate([[(r,-r),(r,r),(r-w,r-w),(r-w,-r+w)],[(-r,r),(-r,-r),(-r+w,-r+w),(-r+w,r-w)],[(-r,-r),(r,-r),(r-w,-r+w),(-r+w,-r+w)],[(r,r),(-r,r),(-r+w,r-w),(r-w,r-w)]]):
            f.board(tag+str(i),"body",edge,y,y+h,c,"powder-coated-steel",order)
    surround("flush-flange",.2975,.043,-.012,.012,"cream",1.14)
    surround("backplate",.2625,.140,0,.0075,"teal-flat",1.16)
    for j,(r,inside,top,bottom) in enumerate(rings):
        for i,(dx,dz) in enumerate([(1,0),(-1,0),(0,1),(0,-1)]):
            if dx:
                pts=[(dx*r,top),(dx*(r-.006),top),(dx*(inside-.003),bottom),(dx*(inside+.004),bottom)]
                f.slab("deflector-"+str(j)+"x"+str(i),"body",pts,-inside,inside,"mustard-flat" if j==0 else "burnt-orange-flat","powder-coated-steel",1.10-j*.01)
            else:
                pts=[(-inside,dz*r),(inside,dz*r),(inside,dz*inside),(-inside,dz*inside)]
                f.board("deflector-"+str(j)+"z"+str(i),"body",pts,bottom,top,"mustard-flat" if j==0 else "burnt-orange-flat","powder-coated-steel",1.10-j*.01)
        surround("lip-"+str(j),r,.022,bottom,bottom*-0.08+.001,"cream",1.12-j*.01)
    f.stack("centre-cap","body",[(-.070,0,.096,.096,6),(-.067,0,.126,.126,7),(-.054,0,.135,.135,7),(-.040,0,.116,.116,6)],"mustard-flat","powder-coated-steel",1.07)
    for j in range(collarSteps):
        a,b=math.tau*j/collarSteps,math.tau*(j+1)/collarSteps
        section=[(.1272*math.cos(a),.1272*math.sin(a)),(.1272*math.cos(b),.1272*math.sin(b)),(.122*math.cos(b),.122*math.sin(b)),(.122*math.cos(a),.122*math.sin(a))]
        f.board("collar-"+str(j),"body",section,-.003,.050,"teal-flat","galvanised-steel",1.18)
    for i,(x,z) in enumerate(screws):
        f.orb("fixing-"+str(i),"body",(x,-.011,z),(.004,.002,.004),"brown-black","galvanised-steel",1.21)
    ch=decisions(("Four-way square ceiling diffuser with stepped vanes and a circular collar.","Quadratischer Vierwege-Deckenauslass mit gestuften Leitflächen und rundem Stutzen."),("The central square hangs below two nesting lips.","Das mittlere Quadrat hängt unter zwei umlaufenden Lippen."),(f"{collarSteps} facets define the collar.",f"{collarSteps} Facetten bilden den Stutzen."),("Galvanising grain is omitted.","Die Zinkstruktur entfällt."))
    f.write(ch if s!=500 else None,ch,{"en":"Four-way ceiling air diffuser.","de":"Vierwege-Deckenauslass."} if s==50 else None)
if __name__=="__main__":
    diffuser(50,[(.255,.204,-.007,-.022),(.19,.142,-.032,-.040)],24,[(.278,.278),(-.278,.278),(.278,-.278),(-.278,-.278)])
    diffuser(100,[(.255,.203,-.007,-.022),(.19,.141,-.031,-.040)],20,[(.278,.278),(-.278,-.278)])
    diffuser(200,[(.255,.200,-.008,-.022),(.19,.14,-.031,-.040)],16,[])
    diffuser(500,[(.255,.199,-.008,-.022),(.19,.139,-.030,-.040)],12,[])
