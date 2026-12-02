"""🛢 Horizontal eight-hundred-litre buffer vessel with plugged tappings and rolled insulation."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-71-study"
def buffer(s,knuckles,collars,roll):
    f=Fig("used-buffer-storage-tank","🧱️components/used-buffer-storage-tank",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for b,x in [("bearer-a",.55),("bearer-b",1.35)]:
        box(b,b,x,x+.10,0,.10,-.40,.40,"burnt-orange-flat","spruce-weathered",1.01)
        for k,z in enumerate([-.39,.26]):box(b+"-chock-"+str(k),b,x,x+.1,.10,.176,z,z+.13,"mustard-flat","spruce-weathered",1.03)
    f.run("vessel","tank",[(x,.493,r,r,2) for x,r in knuckles],"teal-flat","primed-steel",1.11)
    for j,(z,y) in enumerate([(0,.213),(.2425,.633),(-.2425,.633)]):
        f.run("foot-"+str(j),"tank",[(.006,y,.030,.030,2),(.165,y,.030,.030,2)],"burnt-orange-flat","primed-steel",1.12,zc=z)
        f.run("foot-disc-"+str(j),"tank",[(0,y,.048,.048,2),(.006,y,.048,.048,2)],"mustard-flat","primed-steel",1.13,zc=z)
    for j,x in enumerate([.30,.70,1.15,1.55]):
        for k,sign in enumerate([-1,1]):
            f.path("sleeve-"+str(j)+str(k),"tank",[(x,.493,sign*.383,.024),(x,.493,sign*.435,.024)],"burnt-orange-flat","galvanised-iron",1.15)
            f.path("plug-"+str(j)+str(k),"tank",[(x,.493,sign*.435,.028),(x,.493,sign*.447,.028)],"mustard-flat","galvanised-iron",1.16,n=5)
    for j,x in enumerate(collars):
        f.run("shell-seam-"+str(j),"tank",[(x,.493,.395,.395,2),(x+.008,.493,.395,.395,2)],"mustard-flat","primed-steel",1.13)
    f.run("rolled-insulation","jacket-roll",[(.075,.29,.27,.273,2),(.089,.29,.290,.290,2),(1.710,.29,.290,.290,2),(1.725,.29,.274,.273,2)],"cream","fleece-jacket",1.18,zc=.80)
    for i,x in enumerate([.425,1.375]):f.run("jacket-strap-"+str(i),"jacket-roll",[(x,.29,.294,.294,2),(x+.050,.29,.294,.294,2)],"burnt-orange-flat","polyester-strap",1.19,zc=.80)
    if roll:
        for i,r in enumerate([.18,.096]):f.run("coil-end-"+str(i),"jacket-roll",[(1.725+i*.0008,.29,r,r,2),(1.7257+i*.0008,.29,r,r,2)],"mustard-flat" if i==0 else "cream","fleece-jacket",1.20+i*.001,zc=.80)
    for shape in f.views["front"]:
        if shape["id"].startswith("shell-seam-"):shape["z"]=1.09
    ch=decisions(("The buffer vessel lies between chocks beside its strapped insulation roll.","Der Pufferspeicher liegt zwischen Keilen neben seiner umreiften Dämmrolle."),("Eight plugged sockets mark the two circuit banks. Three feet project from the dished end.","Acht verschlossene Muffen markieren beide Anschlussreihen. Drei Füße stehen am gewölbten Ende vor."),(f"{len(collars)} circumferential seams shown.",f"{len(collars)} umlaufende Schweißnähte gezeichnet."),("Primer scratches are omitted.","Kratzer in der Grundierung entfallen."))
    f.write(ch,ch,{"en":"Used buffer tank and rolled insulation.","de":"Gebrauchter Pufferspeicher mit gerollter Dämmung."} if s==50 else None)
if __name__=="__main__":
    buffer(50,[(.10,.058),(.124,.209),(.163,.308),(.226,.379),(.286,.394),(1.60,.394),(1.677,.376),(1.738,.307),(1.782,.185),(1.80,.047)],[.284,1.593],True)
    buffer(100,[(.10,.064),(.148,.269),(.227,.378),(.28,.394),(1.60,.394),(1.688,.368),(1.755,.259),(1.80,.050)],[.28,1.594],True)
    buffer(200,[(.10,.072),(.163,.29),(.26,.394),(1.61,.394),(1.729,.30),(1.80,.056)],[.27],False)
    buffer(500,[(.10,.091),(.23,.394),(1.63,.394),(1.80,.094)],[],False)
