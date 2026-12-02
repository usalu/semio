"""📦 Counterbalanced electric forklift carrying a strapped carton on a timber pallet."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-76-study"
def lift(s,n,slats,boards):
    f=Fig("forklift","🏗️machinery/forklift",s,pen=.0018)
    def plate(tag,b,xy,z,w,c,m,l):f.slab(tag,b,xy,z,w,c,m,l)
    def box(tag,b,x,u,y,v,z,w,c,m,l):plate(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    plate("body","chassis",[(-1.48,.29),(-1.30,.135),(-.42,.135),(-.29,.34),(.25,.36),(.24,.63),(-.32,.68),(-.36,.975),(-1.40,.975)],-.575,.575,"mustard-flat","paint",1.07)
    plate("ballast","counterweight",[(-2.032,.5),(-1.97,.31),(-1.52,.29),(-1.39,.51),(-1.39,1.04),(-1.90,1.02),(-2.015,.87)],-.568,.568,"burnt-orange-flat","cast-iron",1.10)
    box("battery-cover","battery",-1.32,-.44,.24,.87,-.582,-.574,"burnt-orange-flat","battery-case",1.11)
    for axle,r,z,w in [("f",.29575,.375,.60),("r",.2276,.38,.56)]:
        for i,(a,b) in enumerate([(z,w),(-w,-z)]):
            bone="wheel-"+axle
            f.wheel(f"tyre-{axle}-{i}",bone,r,.51*r,a,b,"teal-flat","rubber",1.20,n=n)
            f.wheel(f"hub-{axle}-{i}",bone,.515*r,0,a-.001,b+.001,"cream","steel",1.21,n=n)
    plate("seat","chassis",[(-1.16,1.65),(-1.09,1.705),(-.98,1.14),(-.56,1.14),(-.56,1.04),(-1.04,1.04)],-.248,.248,"teal-flat","interior",1.12)
    f.path("steering-column","chassis",[(-.10,.70,0,.044),(-.32,1.27,0,.042)],"teal-flat","steel",1.13)
    f.path("steering-rim","chassis",[(-.44,1.20,0,.019),(-.42,1.21,.12,.019),(-.33,1.27,.16,.019),(-.21,1.34,.10,.019),(-.20,1.35,-.10,.019),(-.33,1.27,-.16,.019),(-.42,1.21,-.12,.019),(-.44,1.20,0,.019)],"teal-flat","interior",1.14)
    for j,z in enumerate([-.525,.465]):
        plate("front-post-"+str(j),"chassis",[(-.29,2.18),(-.23,2.18),(0,.67),(-.06,.67)],z,z+.06,"burnt-orange-flat","steel",1.15)
        box("rear-post-"+str(j),"chassis",-1.49,-1.43,1.01,2.18,z,z+.06,"burnt-orange-flat","steel",1.15)
        box("overhead-rail-"+str(j),"chassis",-1.52,-.23,2.18,2.24,z,z+.06,"teal-flat","steel",1.16)
    for j,x in enumerate(slats):box("roof-slat-"+str(j),"chassis",x,x+.068,2.185,2.228,-.49,.49,"teal-flat","steel",1.16)
    box("beacon","chassis",-1.529,-1.449,2.24,2.325,-.041,.041,"mustard-flat","interior",1.17)
    for j,sign in enumerate([-1,1]):
        z=sign*.317
        box("outer-upright-"+str(j),"mast-outer",.12,.245,.12,2.165,z-.035,z+.035,"teal-flat","steel",1.23)
        z=sign*.25
        box("inner-upright-"+str(j),"mast-inner",.135,.255,.16,2.17,z-.032,z+.032,"burnt-orange-flat","steel",1.24)
        z=sign*.225
        plate("fork-"+str(j),"forks",[(.386,.055),(.412,.45),(.456,.45),(.456,.096),(1.485,.096),(1.575,.062),(1.55,.051)],z-.05,z+.05,"teal-flat","steel",1.22)
    box("mast-crown","mast-outer",.12,.22,2.105,2.165,-.35,.35,"teal-flat","steel",1.25)
    box("carriage","carriage",.28,.39,.20,.49,-.43,.43,"burnt-orange-flat","steel",1.25)
    for j,z in enumerate([-.40,-.05,.30]):
        box("pallet-runner-"+str(j),"pallet",.43,1.63,0,.022,z,z+.10,"burnt-orange-flat","wood",1.26)
        for k,x in enumerate([.43,.96,1.49]):box(f"pallet-block-{j}-{k}","pallet",x,x+.14,.022,.122,z,z+.10,"mustard-flat","wood",1.26)
    for j,z in enumerate(boards):box("pallet-board-"+str(j),"pallet",.43,1.63,.122,.144,z,z+.12,"burnt-orange-flat","wood",1.27)
    box("carton","pallet",.44,1.62,.144,1.044,-.39,.39,"cream","goods",1.29)
    for j,x in enumerate([.82,1.24]):box("load-strap-"+str(j),"pallet",x,x+.018,.144,1.047,-.393,.393,"teal-flat","goods",1.30)
    ch=decisions(("Counterweighted truck with open guard, telescopic mast and palletised load.","Gegengewichtsstapler mit offenem Schutzdach, Teleskopmast und Palettenlast."),("Two dark straps cross the cream carton above the fork pockets.","Zwei dunkle Gurte kreuzen den hellen Karton über den Gabeltaschen."),(f"{len(slats)} guard slats.",f"{len(slats)} Dachstreben."),("Wheel nuts are omitted.","Radmuttern entfallen."))
    f.write(ch,ch,{"en":"Electric forklift with pallet.","de":"Elektrostapler mit Palette."} if s==50 else None)
if __name__=="__main__":
    lift(50,32,[-1.51,-1.29,-1.07,-.85,-.63,-.41,-.30],[-.40,-.23,-.06,.11,.28])
    lift(100,24,[-1.51,-1.24,-.96,-.68,-.40,-.30],[-.40,-.17,.06,.28])
    lift(200,20,[-1.51,-1.11,-.71,-.30],[-.40,-.06,.28])
    lift(500,16,[-1.51,-.91,-.30],[-.40,-.06,.28])
