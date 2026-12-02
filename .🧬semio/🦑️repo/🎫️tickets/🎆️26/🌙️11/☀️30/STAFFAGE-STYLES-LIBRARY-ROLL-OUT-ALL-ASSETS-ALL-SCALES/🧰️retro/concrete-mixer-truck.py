"""🚚 Four-axle cab-over mixer with inclined rotating pear drum and folding discharge chute."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-75-study"
def mixer(s,rounds,grilles,segments):
    f=Fig("concrete-mixer-truck","🏗️machinery/concrete-mixer-truck",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for k,z in enumerate([-.381,.296]):box("frame-rail-"+str(k),"chassis",-3.75,4.10,.81,1.08,z,z+.085,"teal-flat","paint-steel",1.01)
    box("subframe","chassis",-3.8,2.38,1.08,1.32,-.61,.61,"burnt-orange-flat","paint-steel",1.03)
    cab=[(2.58,1.22),(4.48,1.22),(4.48,2.13),(4.39,2.91),(4.25,3.10),(2.64,3.10),(2.58,2.99)]
    f.slab("cab-shell","chassis",cab,-1.14,1.14,"mustard-flat","paint-steel",1.15)
    f.slab("windscreen","chassis",[(4.386,2.87),(4.473,2.055),(4.482,2.064),(4.397,2.874)],-.95,.95,"teal-flat","glass",1.17)
    for j,z in enumerate([-1.15,1.14]):
        f.slab("door-glass-"+str(j),"chassis",[(3.12,2.09),(4.23,2.09),(4.25,2.23),(4.18,2.86),(3.12,2.86)],z,z+.01,"teal-flat","glass",1.18)
        box("mirror-"+str(j),"chassis",4.425,4.475,2.35,2.77,-1.275 if j==0 else 1.135,-1.135 if j==0 else 1.275,"teal-flat","cast-iron",1.20)
        box("door-pull-"+str(j),"chassis",3.15,3.36,1.95,2.01,z-.01,z+.02,"burnt-orange-flat","paint-steel",1.19)
    box("bumper","chassis",4.06,4.50,.42,.95,-1.16,1.16,"teal-flat","paint-steel",1.11)
    for j,y in enumerate(grilles):box("grille-"+str(j),"chassis",4.48,4.511,y,y+.042,-.78,.78,"burnt-orange-flat","cast-iron",1.19)
    for i,x in enumerate([3.025,1.23,-1.275,-2.675]):
        for side,sign in [("l",1),("r",-1)]:
            b=f"wheel-{i+1}-{side}";z=sign*(1.02 if i<2 else .92)
            f.wheel(b+"-tyre",b,.52,.245,z-.155,z+.155,"teal-flat","rubber",1.23,n=rounds)
            f.wheel(b+"-hub",b,.248,0,z-.16,z+.16,"burnt-orange-flat","cast-iron",1.24,n=rounds)
            if i>=2:f.wheel(b+"-inner",b,.516,.24,z-sign*.35-.14,z-sign*.35+.14,"teal-flat","rubber",1.22,n=rounds)
    f.path("exhaust","chassis",[(2.46,1.1,-.95,.062),(2.46,3.22,-.95,.062)],"teal-flat","exhaust-steel",1.13)
    f.path("water-tank","chassis",[(2.25,2.78,-.72,.25),(2.25,2.78,.72,.25)],"cream","galvanised-steel",1.12)
    radii=[(0,.29),(.10,.74),(.22,.85),(1.10,1.15),(1.9,1.15),(3.2,.935),(4.4,.74),(5.4,.56)]
    f.limb("mixer-drum","drum",[(u,0,r,r,2) for u,r in radii],"cream","drum-paint",1.14)
    for j,(u,v,r,rr) in enumerate([(1.11,1.26,1.154,1.154),(3.02,3.17,.971,.947),(5.33,5.40,.577,.568)]):
        f.limb("drum-band-"+str(j),"drum",[(u,0,r,r,2),(v,0,rr,rr,2)],"burnt-orange-flat","drum-paint",1.15)
    for k,phase in enumerate([0,math.pi]):
        stations=[]
        for i in range(segments+1):
            t=i/segments;u=1.42+2.9*t;r=1.146-max(0,u-1.9)*.164;a=phase+4.4*t
            stations.append((u,r*math.sin(a),.044,.044,2,r*math.cos(a)))
        f.limb("rotating-flash-"+str(k),"drum-spiral",stations,"teal-flat","drum-paint",1.17)
    for j,z in enumerate([-.54,.43]):f.slab("rear-pedestal-"+str(j),"chassis",[(-3.64,1.31),(-2.51,1.31),(-2.89,2.16),(-3.27,2.33)],z,z+.11,"burnt-orange-flat","paint-steel",1.08)
    f.slab("charging-hopper","chassis",[(-4.00,3.64),(-3.18,3.64),(-3.57,2.83),(-3.85,2.82)],-.55,.55,"mustard-flat","galvanised-steel",1.18)
    f.slab("chute-bed","chute",[(-3.91,2.00),(-5.176,1.52),(-5.10,1.41),(-3.95,1.86)],-.23,.23,"teal-flat","galvanised-steel",1.14)
    f.slab("folding-chute","chute-ext",[(-5.11,1.48),(-4.31,1.80),(-4.28,1.74),(-5.08,1.42)],-.19,.19,"mustard-flat","galvanised-steel",1.15)
    ch=decisions(("Eight-wheel cab-over truck with an inclined pear drum and folding discharge chute.","Vierachsiger Frontlenker mit geneigter Birnentrommel und klappbarer Auslaufschurre."),("Two curved paint flashes turn with the drum above fixed rear supports.","Zwei geschwungene Farbbänder drehen sich mit der Trommel über den festen Heckstützen."),(f"{rounds} outline facets per wheel.",f"{rounds} Kontursegmente je Rad."),("Individual tread blocks are omitted.","Einzelne Reifenprofilblöcke entfallen."))
    f.write(ch,ch,{"en":"Four-axle concrete mixer truck.","de":"Vierachsiger Fahrmischer."} if s==50 else None)
if __name__=="__main__":
    mixer(50,32,[1.34,1.47,1.60,1.73],20)
    mixer(100,24,[1.36,1.52,1.68],14)
    mixer(200,20,[1.38,1.65],10)
    mixer(500,16,[1.51],7)
