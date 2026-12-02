"""✂️ Narrow electric access lift with four linked scissor stages and telescoping deck."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-77-study"
def lift(s,n,rungs,vents):
    f=Fig("scissor-lift","🏗️machinery/scissor-lift",s,pen=.0014)
    def box(t,b,x,u,y,v,z,w,c,m,l):f.slab(t,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    f.slab("power-chassis","chassis",[(-.915,.11),(-.83,.06),(.85,.06),(.915,.13),(.915,.36),(.82,.40),(-.84,.40),(-.915,.34)],-.24,.24,"mustard-flat","chassis-paint",1.04)
    for k,z in enumerate([-.385,.24]):box("equipment-tray-"+str(k),"chassis",-.47,.47,.075,.385,z,z+.145,"burnt-orange-flat","chassis-paint",1.06)
    for k,x in enumerate(vents):box("vent-"+str(k),"chassis",x,x+.034,.20,.33,-.386,-.385,"teal-flat","chassis-paint",1.07)
    for k,b in enumerate(["wheel-f","wheel-r"]):
        for j,(z,w) in enumerate([(-.405,-.295),(.295,.405)]):
            f.wheel(f"tyre-{k}-{j}",b,.1525,.071,z,w,"teal-flat","rubber",1.12,n=n)
            f.wheel(f"rim-{k}-{j}",b,.073,0,z,w,"cream","deck-steel",1.13,n=n)
    for level in range(1,5):
        for k,letter in enumerate("ab"):
            b=letter+str(level)
            for j,sign in enumerate([-1,1]):
                z=sign*(.295 if letter=="a" else .232)
                f.slab(f"arm-{b}-{j}",b,[(-.048,-.025),(-.02,-.048),(1.46,-.048),(1.505,-.019),(1.505,.019),(1.46,.048),(-.018,.048),(-.048,.022)],z-.025,z+.025,"teal-flat" if letter=="a" else "burnt-orange-flat","scissor-steel",1.14+k*.012+level*.001,world=False)
    for b,L,r,c in [("lift-cylinder",.55,.047,"mustard-flat"),("lift-rod",.30,.025,"cream")]:f.limb(b+"-barrel",b,[(0,0,r,r,2),(L,0,r,r,2)],c,"scissor-steel",1.18)
    box("platform-deck","platform",-.815,.815,.9,1.0,-.37,.37,"burnt-orange-flat","deck-steel",1.23)
    box("sliding-deck","deck-ext",-.105,.815,1,1.035,-.31,.31,"mustard-flat","deck-steel",1.24)
    for j,z in enumerate([-.37,.33]):
        for k,x in enumerate([-.815,-.02,.775]):box(f"upright-{j}-{k}","platform",x,x+.04,.96,2.11,z,z+.04,"mustard-flat","rail-steel",1.28)
        for k,y in enumerate([1.06,1.54,2.07]):box(f"side-rail-{j}-{k}","platform",-.79,.795,y,y+(.095 if k==0 else .04),z,z+.04,"mustard-flat","rail-steel",1.28)
    for j,x in enumerate([-.815,.775]):
        for k,y in enumerate([1.54,2.07]):box(f"end-rail-{j}-{k}","platform",x,x+.04,y,y+.04,-.35,.35,"mustard-flat","rail-steel",1.29)
    for j,z in enumerate([-.19,.16]):box("ladder-stile-"+str(j),"chassis",-.91,-.879,.14,.87,z,z+.031,"teal-flat","rail-steel",1.20)
    for k,y in enumerate(rungs):box("step-"+str(k),"chassis",-.914,-.875,y,y+.031,-.19,.19,"teal-flat","rail-steel",1.20)
    ch=decisions(("Four pairs of hinged arms lift the guarded work deck.","Vier Scherenpaare heben die umwehrte Arbeitsbühne."),("Contrasting arm directions distinguish the stacked stages.","Gegenläufige Arme unterscheiden sich durch ihre Farbe."),(f"{len(rungs)} entry rungs.",f"{len(rungs)} Einstiegssprossen."),("Individual axle nuts are omitted.","Einzelne Achsmuttern entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Electric scissor lift.","de":"Elektrische Scherenbühne."} if s==50 else None)
if __name__=="__main__":
    lift(50,28,[.23,.47,.71],[-.38,-.30,-.22,-.14,-.06])
    lift(100,24,[.23,.47,.71],[-.36,-.25,-.14,-.03])
    lift(200,20,[.29,.63],[-.33,-.13])
    lift(500,16,[.46],[-.23])
