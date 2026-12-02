"""♨ Wall-frame district-heating station with four valved connections and a panel heat exchanger."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-71-study"
def station(s,seams,clamps,cap):
    f=Fig("used-district-heating-substation","🧱️components/used-district-heating-substation",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for j,x in enumerate([0,.70]):box("bearer-"+str(j),"bearers",x,x+.10,0,.1,-.30,.30,"mustard-flat","weathered-softwood",1.01)
    for j,x in enumerate([0,.76]):box("frame-post-"+str(j),"station",x,x+.04,.1,1.20,.14,.18,"teal-flat","galvanised-steel",1.06)
    for j,y in enumerate([.30,.73,1.16]):box("rail-"+str(j),"station",.04,.76,y,y+.04,.14,.18,"teal-flat","galvanised-steel",1.06)
    box("insulation-shell","station",.335,.505,.545,1.121,.060,.14,"burnt-orange-flat","epp-foam",1.08)
    box("plate-exchanger","station",.3605,.4795,.57,1.096,.020,.10,"mustard-flat","stainless-steel",1.10)
    for j in range(seams):
        y=.585+j*.476/max(1,seams-1);box("brazed-seam-"+str(j),"station",.361,.479,y,y+.004,.019,.021,"burnt-orange-flat","copper",1.11)
    for j,(tag,x,h,dx,dest) in enumerate([("p1",.10,1.066,.110,.40),("p2",.26,.60,.110,.387),("s2",.56,.60,-.11,.463),("s1",.70,1.066,-.11,.46)]):
        r=.014 if j<2 else .021
        f.path("riser-"+tag,"station",[(x,.175,-.05,r),(x,h,-.05,r)],"burnt-orange-flat" if j%2==0 else "teal-flat","black-steel-pipe",1.13)
        f.path("header-"+tag,"station",[(x,h,-.05,r),(dest,h,-.05,r),(dest,h,.025,r)],"teal-flat","black-steel-pipe",1.14)
        f.path("cap-"+tag,"station",[(x,.145,-.05,r+cap),(x,.178,-.05,r+cap)],"mustard-flat","malleable-iron",1.18,n=5)
        vy=.465 if tag=="s2" else .235
        f.orb("ball-valve-"+tag,"station",(x,vy,-.05),(.026,.036,.027),"mustard-flat","brass",1.15)
        u,v=sorted([x-.009,x+dx])
        box("lever-"+tag,"lever-"+tag,u,v,vy-.009,vy+.009,-.100,-.088,"burnt-orange-flat","painted-steel",1.18)
        for k,y in enumerate(clamps):box("saddle-"+tag+str(k),"station",x-r-.005,x+r+.005,y,y+.012,-.072,.141,"teal-flat","galvanised-steel",1.12)
    box("control-actuator","station",.055,.145,.525,.615,-.240,-.10,"burnt-orange-flat","abs-housing",1.18)
    f.path("pressure-diaphragm","station",[(.26,.54,-.14,.070),(.26,.54,-.09,.068)],"mustard-flat","cast-iron",1.18)
    box("meter","station",.233,.287,.36,.47,-.083,-.02,"cream","abs-housing",1.17)
    box("exchange-label","station",.385,.455,.95,.99,.017,.021,"cream","aluminium-label",1.16)
    for shape in f.views["elevation"]:
        if shape["id"].startswith("frame-") or shape["id"].startswith("rail-"):shape["z"]=1.24
    ch=decisions(("Four capped primary and secondary branches flank a compact brazed plate exchanger.","Vier verschlossene Primär- und Sekundäranschlüsse flankieren einen kompakten gelöteten Plattenwärmeübertrager."),("Four moving ball-valve levers distinguish the independent circuits.","Vier bewegliche Kugelhähne kennzeichnen die getrennten Kreise."),(f"{seams} brazed plate seams remain visible.",f"{seams} gelötete Plattenfugen bleiben erkennbar."),("Fine control wiring is omitted.","Feine Steuerleitungen entfallen."))
    f.write(ch,ch,{"en":"Used compact district-heating substation.","de":"Gebrauchte kompakte Fernwärmeübergabestation."} if s==50 else None)
if __name__=="__main__":
    station(50,14,[.36,.71],.004)
    station(100,9,[.36,.71],.005)
    station(200,5,[.36],.006)
    station(500,2,[],.007)
