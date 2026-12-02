"""🌀 Fourteen pressed-steel wedge treads and an upper landing around a cylindrical spine."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-69-study"
def spiral(s,facets,posts,anchors):
    f=Fig("spiral-stair","🧱️components/spiral-stair",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def polar(a,r):return (r*math.cos(a),r*math.sin(a))
    f.slab("base-plate","column",[(-.2,0),(.2,0),(.2,.02),(-.2,.02)],-.2,.2,"burnt-orange-flat","steel",1.01)
    f.path("column-core","column",[(0,.02,0,.08415),(0,3.728,0,.08415)],"teal-flat","steel",1.02)
    f.path("column-cap","column",[(0,3.728,0,.085),(0,3.736,0,.082)],"mustard-flat","steel-bright",1.30)
    for i,(x,z) in enumerate(anchors):f.path("anchor-"+str(i),"column",[(x,.02,z,.020),(x,.048,z,.018)],"mustard-flat","steel-bright",1.04)
    pitch=math.pi/8;rise=2.8/15
    for i in range(14):
        b="tread-"+str(i+1);y=rise*(i+1);a=i*pitch-.0375;e=(i+1)*pitch
        angles=[a+(e-a)*j/facets for j in range(facets+1)]
        profile=[polar(t,.8) for t in angles]+[polar(t,.085) for t in reversed(angles)]
        shade="burnt-orange-flat" if i%4==0 else "mustard-flat"
        f.board(b+"-pan",b,profile,-.008,0,shade,"steel",1.07+i*.009)
        flange=[polar(a,.09),polar(a,.8),polar(a+.012,.8),polar(a+.012,.09)]
        f.board(b+"-flange",b,flange,-.072,-.008,"teal-flat","steel",1.066+i*.009)
        f.path(b+"-sleeve",b,[(0,y-rise+.019,0,.0889),(0,y,0,.0889)],"teal-flat","steel",1.08+i*.009)
        for j,t in enumerate(posts):
            ang=(i+t)*pitch;x,z=polar(ang,.775);top=1.124+(i+t-1/6)*rise
            f.path(b+"-baluster-"+str(j),"balustrade",[(x,y,z,.007),(x,top,z,.007)],"teal-flat","steel",1.09+i*.009)
    f.board("top-landing","tread-15",[(.035,-.077),(.544,-.587),(1.13137,0),(.56569,.56569),(.060,.060),(.085,0)],-.015,0,"burnt-orange-flat","steel",1.22)
    rail=[]
    end=14*pitch
    for j in range(14*facets+1):
        a=pitch/6+(end-pitch/6)*j/(14*facets)
        x,z=polar(a,.775);rail.append((x,1.124+(a/pitch-1/6)*rise,z,.0212))
    f.path("helical-rail","balustrade",rail,"mustard-flat","steel-bright",1.27)
    for j,(x,z) in enumerate([(.55,-.55),(1.096,0),(.55,.53)]):f.path("landing-post-"+str(j),"balustrade",[(x,2.799,z,.020),(x,3.707,z,.020)],"teal-flat","steel",1.25)
    for i,(a,b) in enumerate([((.55,-.55),(1.096,0)),((.074,.039),(.55,.530))]):
        f.path("landing-rail-"+str(i),"balustrade",[(a[0],3.707,a[1],.0212),(b[0],3.707,b[1],.0212)],"mustard-flat","steel-bright",1.28)
    ch=decisions(("Fourteen wedge treads and a square landing spiral around the central tube.","Vierzehn Keilstufen und ein quadratisches Podest winden sich um das Mittelrohr."),("The continuous outer handrail climbs with the steps and levels out at the landing.","Der äußere Handlauf steigt mit den Stufen an und läuft am Podest waagerecht weiter."),(f"{len(posts)} uprights are drawn per tread.",f"Je Stufe sind {len(posts)} Stäbe gezeichnet."),("Chequer pattern is omitted.","Riffelprägungen entfallen."))
    f.write(ch,ch,{"en":"Steel spiral staircase.","de":"Stählerne Spindeltreppe."} if s==50 else None)
if __name__=="__main__":
    spiral(50,7,[1/6,.5,5/6],[(-.15,-.15),(.15,-.15),(.15,.15),(-.15,.15)])
    spiral(100,5,[.16,.52,.84],[(-.15,-.15),(.15,.15)])
    spiral(200,4,[.20,.77],[])
    spiral(500,3,[.5],[])
