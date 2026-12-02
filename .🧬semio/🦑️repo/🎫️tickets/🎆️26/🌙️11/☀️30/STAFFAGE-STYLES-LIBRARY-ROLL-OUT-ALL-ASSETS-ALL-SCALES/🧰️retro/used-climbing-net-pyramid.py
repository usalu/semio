"""🪢 Four weathered rope faces around a capped climbing mast."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-45-study"
def pyramid(s,fractions,rungs,ferrules):
    f=Fig("used-climbing-net-pyramid","🪑️objects/used-climbing-net-pyramid",s,pen={50:.023,100:.019,200:.015,500:.011}[s])
    f.stack("central-mast","mast",[(0,0,.082,.082,2),(3.80,0,.082,.082,2)],"mustard-flat","steel-galvanised-weathered",1.01)
    f.stack("head-collar","head",[(3.79,0,.115,.115,2),(3.88,0,.118,.118,2),(3.95,0,.094,.094,2),(4,0,.025,.025,2)],"burnt-orange-flat","aluminium-cast-weathered",1.04)
    corners=[("fl",3,3),("bl",-3,3),("br",-3,-3),("fr",3,-3)]
    for tag,x,z in corners:
        f.stack("ground-plate-"+tag,"anchor-"+tag,[(0,x,.125,.125,12),(.014,x,.125,.125,12)],"brown-black","steel-rusted",1.14,zc=z)
        f.path("toggle-"+tag,"eye-"+tag,[(x,.015,z,.021),(x*.993,.103,z*.993,.019)],"mustard-flat","steel-galvanised-weathered",1.16)
        f.stack("hood-"+tag,"hood-"+tag,[(.014,x,.107,.099,4),(.05,x,.108,.101,4),(.106,x*.998,.069,.060,4)],"teal-flat","epdm-weathered",1.18,zc=z)
    for face,ends in [("front",((3,-3),(3,3))),("left",((3,3),(-3,3))),("back",((-3,3),(-3,-3))),("right",((-3,-3),(3,-3)))]:
        bone="net-"+face
        def pos(t,h):
            (ax,az),(bx,bz)=ends;k=1-.965*h
            return ((ax+(bx-ax)*t)*k,.11+3.74*h,(az+(bz-az)*t)*k)
        f.path("edge-"+face,bone,[(*pos(0,0),.014),(*pos(0,1),.014)],"burnt-orange-flat","rope-cover-weathered",1.22)
        for k,t in enumerate(fractions):
            hmax=1-.59*abs(2*t-1)
            f.path(f"radial-{face}-{k}",bone,[(*pos(t,0),.010),(*pos(t,.48*hmax),.011),(*pos(t,hmax),.010)],"teal-flat","rope-cover-weathered",1.24)
        for k,h in enumerate(rungs):
            f.path(f"crossrope-{face}-{k}",bone,[(*pos(0,h),.010),(*pos(.5,h-.012),.010),(*pos(1,h),.010)],"burnt-orange-flat" if k!=2 else "mustard-flat","rope-cover-new" if k==2 else "rope-cover-weathered",1.27)
            if ferrules:
                for j,t in enumerate([.25,.5,.75]):
                    x,y,z=pos(t,h-.008)
                    f.orb(f"junction-{face}-{k}-{j}",bone,(x,y,z),(.023,.022,.023),"brown-black","aluminium-cast-weathered",1.30)
        if face!="right":f.path("hem-"+face,bone,[(*pos(0,0),.012),(*pos(1,0),.012)],"teal-flat","rope-cover-weathered",1.29)
        else:
            for tag,l,r,drop in [("sag-a",0,.59,.047),("sag-b",.61,1,.024)]:
                x,y,z=pos((l+r)/2,0)
                f.path(tag,tag,[(*pos(l,0),.012),(x,y-drop,z,.012),(*pos(r,0),.012)],"teal-flat","rope-cover-weathered",1.29)
    ch=decisions(("Square rope pyramid with a gold centre mast and four covered corner anchors.","Quadratische Seilpyramide mit goldenem Mittelmast und vier abgedeckten Eckankern."),("Teal radial ropes and orange climbing rungs make the four faces legible, with a slack repaired hem on the right.","Petrolfarbene Radialseile und orangefarbene Querseile gliedern die vier Flächen. Rechts hängt die reparierte Saumleine durch."),(f"{len(rungs)} cross ropes per face.",f"{len(rungs)} Querseile pro Fläche."),("The wire braid is omitted.","Das Drahtgeflecht im Seilkern entfällt."))
    f.write(ch,ch,{"en":"Weathered playground climbing pyramid.","de":"Verwitterte Kletterpyramide auf dem Spielplatz."} if s==50 else None)
if __name__=="__main__":
    pyramid(50,[.10,.20,.30,.40,.50,.60,.70,.80,.90],[.118,.252,.385,.519,.653,.786],True)
    pyramid(100,[.125,.25,.375,.5,.625,.75,.875],[.118,.276,.436,.600,.786],True)
    pyramid(200,[.166,.333,.5,.667,.834],[.14,.35,.55,.75],False)
    pyramid(500,[.25,.50,.75],[.18,.45,.72],False)
