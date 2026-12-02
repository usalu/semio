"""🪨 Five worn granite steps with cross-stacked upper pair, scissor clamp and stepped foundation."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-68-study"
def granite(s,bevel,scars,crust):
    f=Fig("reclaimed-stone-steps","🧱️components/reclaimed-stone-steps",s,pen={50:.004,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for i,z in enumerate([-.45,.35]):box("bearer-"+str(i),"bearers",-.05,1.25,0,.1,z,z+.10,"burnt-orange-flat","softwood",1.01)
    for i,x in enumerate([.24,1.04]):box("batten-"+str(i),"battens",x,x+.08,.25,.33,-.60,.60,"mustard-flat","softwood",1.13)
    for i,x in enumerate([0,.4,.8]):
        b="step-"+str(i+1)
        f.slab(b+"-granite",b,[(x,.10),(x+.35,.10),(x+.35,.25),(x+.26,.25),(x+.10,.244),(x+bevel,.240),(x,.215)],-.60,.60,"cream","granite",1.10)
        if crust:f.slab(b+"-mortar",b,[(x+.05,.119),(x+.13,.116),(x+.29,.133),(x+.24,.148),(x+.07,.142)],-.62,-.60,"mustard-flat","old-mortar",1.12)
    for j,z in enumerate([-.60,.25]):
        b="step-"+str(4+j)
        f.slab(b+"-block",b,[(-.025,.33),(1.175,.33),(1.175,.48-bevel),(1.175-bevel,.48),(.037,.48),(-.025,.472)],z,z+.35,"cream","granite",1.15)
        for k,x in enumerate(scars):f.slab(b+"-spall-"+str(k),b,[(x,.448),(x+.028,.440),(x+.10,.458),(x+.071,.472)],z+.35,z+.351,"mustard-flat","granite",1.16)
    f.slab("concrete-backing","foundation",[(1.9,0),(3.1,0),(3.1,.60),(2.80,.60),(2.80,.45),(2.50,.45),(2.50,.30),(2.20,.30),(2.20,.15),(1.90,.15)],-.60,.60,"teal-flat","foundation-concrete",1.05)
    for i,(z,w,a,h) in enumerate([(.225,.240,.24,.25),(.61,.625,.60,.61)]):
        box("jaw-"+str(i),"clamp",.495,.655,.35,.47,z,w,"burnt-orange-flat","clamp-steel",1.23)
        box("grip-"+str(i),"clamp",.505,.645,.36,.45,a,h,"teal-flat","grip-rubber",1.24)
    for i,(x,a,b) in enumerate([(.555,.222,.556),(.595,.629,.294)]):
        f.path("scissor-arm-"+str(i),"clamp",[(x,.438,a,.020),(x,.905,b,.020)],"burnt-orange-flat","clamp-steel",1.26,n=5)
        f.path("pivot-link-"+str(i),"clamp",[(x,.905,b,.014),(.575,1.043,.425,.014)],"mustard-flat","clamp-steel",1.27)
    f.run("pivot-pin","clamp",[(.535,.66,.028,.028,2),(.613,.66,.028,.028,2)],"mustard-flat","clamp-steel",1.28,zc=.425)
    for j,(y,v,z,w) in enumerate([(1.011,1.030,.365,.485),(1.194,1.2115,.365,.485),(1.03,1.194,.365,.381),(1.03,1.194,.469,.485)]):box("lifting-eye-"+str(j),"clamp",.567,.583,y,v,z,w,"mustard-flat","clamp-steel",1.29)
    ch=decisions(("Five granite treads lie cross-stacked beside the concrete backing stair.","Fünf Granitstufen liegen kreuzweise neben der abgetreppten Betonunterkonstruktion."),("The upper block remains gripped between padded scissor jaws during the transfer.","Der obere Block hängt beim Umsetzen zwischen gummierten Scherenbacken."),(f"{len(scars)} visible edge spalls on each upper stone.",f"{len(scars)} sichtbare Abplatzungen je oberem Stein."),("Fine crystalline texture is omitted.","Die kristalline Feintextur entfällt."))
    f.write(ch,ch,{"en":"Reclaimed granite steps and lifting clamp.","de":"Geborgene Granitstufen mit Hebezange."} if s==50 else None)
if __name__=="__main__":
    granite(50,.014,[.08,.40,.83],True)
    granite(100,.018,[.16,.83],True)
    granite(200,.024,[.62],True)
    granite(500,.029,[],False)
