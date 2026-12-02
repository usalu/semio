"""🏝️ Sand volleyball court with tied boundary tapes, heel prints and two wind-ripple fields."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-80-study"
def court(s,steps,ripples):
    f=Fig("beach-volleyball-court","🪑️objects/beach-volleyball-court",s,pen=.004)
    def box(t,b,x,u,y,v,z,w,c,m,l):f.slab(t,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    box("sand-bed","sand",-13,13,-.40,-.03,-9,9,"mustard-flat","sand-quartz",1.01)
    box("raked-surface","sand",-13,13,-.030,0,-9,9,"cream","sand-quartz",1.02)
    for k,z in enumerate([-4,3.95]):box("sideline-"+str(k),"subsoil",-8,8,0,.002,z,z+.05,"burnt-orange-flat","tape-webbing",1.16)
    for k,x in enumerate([-8,7.95]):box("baseline-"+str(k),"subsoil",x,x+.05,0,.002,-3.95,3.95,"burnt-orange-flat","tape-webbing",1.16)
    for j,x in enumerate([-8,8]):
        for k,z in enumerate([-4,4]):
            f.path(f"anchor-cord-{j}-{k}","subsoil",[(x,0,z,.009),(x*1.024,-.298,z*1.048,.009)],"teal-flat","elastic-cord",1.12)
            box(f"deadman-{j}-{k}","subsoil",x*1.024-.10,x*1.024+.10,-.305,-.295,z*1.048-.10,z*1.048+.10,"teal-flat","hdpe-anchor",1.01)
    for k,(x,z) in enumerate(steps):
        for j,offset in enumerate([-.105,.105]):
            t=x+j*.17
            f.board(f"barefoot-print-{k}-{j}","tread",[(t-.105,z+offset-.03),(t-.108,z+offset+.025),(t-.046,z+offset+.036),(t+.026,z+offset+.035),(t+.089,z+offset+.051),(t+.154,z+offset+.021),(t+.146,z+offset-.026),(t+.059,z+offset-.048),(t-.024,z+offset-.018)],0,.001,"mustard-flat","sand-quartz",1.08)
    for k,offset in enumerate(ripples):
        for j,sgn in enumerate([-1,1]):
            f.path(f"wind-ridge-{j}-{k}","ripples",[(sgn*(10.15+offset),.001,sgn*5.65,.007),(sgn*(10.70+offset),.001,sgn*6.38,.007),(sgn*(10.89+offset),.001,sgn*7.19,.007),(sgn*(11.31+offset),.001,sgn*8.15,.007)],"mustard-flat","sand-quartz",1.06)
    ch=decisions(("Eight-by-sixteen metre sand court with anchored boundary webbing.","Acht mal sechzehn Meter großes Sandfeld mit verankerten Begrenzungsbändern."),("Pairs of barefoot prints interrupt the pale raked surface.","Paarige Fußspuren unterbrechen die helle geharkte Oberfläche."),(f"{len(steps)} pairs of footprints.",f"{len(steps)} Fußspurenpaare."),("Individual sand grains are omitted.","Einzelne Sandkörner entfallen."))
    f.write(ch,ch,{"en":"Beach volleyball court.","de":"Beachvolleyballfeld."} if s==50 else None)
if __name__=="__main__":
    court(50,[(5,-1.16),(3.1,-.70),(.72,.24),(-1.1,1.31),(-4.3,1.63),(-7.12,-2.14),(6.33,2.1)],[-.43,0,.41,.76])
    court(100,[(5,-1.16),(3.1,-.70),(.72,.24),(-1.1,1.31),(-4.3,1.63)],[-.43,0,.41])
    court(200,[(5,-1.16),(.72,.24),(-4.3,1.63)],[-.36,.34])
    court(500,[(5,-1.16),(-4.3,1.63)],[.12])
