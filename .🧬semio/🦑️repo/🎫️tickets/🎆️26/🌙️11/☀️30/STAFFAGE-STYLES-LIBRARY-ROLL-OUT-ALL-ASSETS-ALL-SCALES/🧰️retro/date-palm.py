"""🌴 Ringed date palm with separate feather fronds and two pendant fruit bunches."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-18-study"
SLUG="date-palm"
FRONDS=[("l1",1.65,1.56,.31),("r1",1.8,1.71,.32),("l2",1.88,1.78,.30),("r2",1.79,1.70,.30),
        ("l3",1.64,1.56,.31),("l4",1.65,1.52,.32),("r3",1.78,1.65,.30),("l5",1.71,1.58,.29),
        ("r4",1.59,1.47,.31),("r5",1.60,1.48,.29),("l6",1.82,1.66,.28),("r6",1.82,1.66,.29),
        ("l7",1.82,1.66,.27),("l8",1.82,1.66,.27),("r7",1.86,1.72,.26),("l9",1.86,1.72,.26)]


def oasis(s,rings,pairs,shown):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.065}[s])
    f.stack("basal-flare","root-plate",[(0,0,.33,.31,3),(.33,0,.27,.25,3)],"brown-black","palm-stem-bark",1)
    for bone,y0,y1,x0,x1,rr in [("stem-1",.26,3.35,0,0,.252),("stem-2",3.24,6.06,0,-.05,.224),("stem-3",5.95,8.48,-.05,-.05,.202)]:
        f.stack("trunk-"+bone,bone,[(y0,x0,rr,rr*.98,3),(y1,x1,rr*.89,rr*.88,3)],"burnt-orange-flat","palm-stem-bark",1.2)
        for j,t in enumerate(rings):
            y=y0+(y1-y0)*t;x=x0+(x1-x0)*t
            f.stack("scar-"+bone+str(j),bone,[(y,x,rr*.99,rr*.98,3),(y+.055,x,rr*1.03,rr*1.01,3),(y+.088,x,rr*.96,rr*.95,3)],"mustard-flat","palm-stem-bark",1.4)
    f.stack("crownshaft","crown",[(8.34,-.05,.21,.21,3),(8.64,-.05,.31,.29,3),(8.94,-.04,.23,.21,3)],"mustard-flat","palm-stem",2)
    for i,(tag,a,b,w) in enumerate(FRONDS):
        if i not in shown:continue
        for suffix,end,startwidth,finishwidth in [("a",a,.10,w),("b",b,w,.018)]:
            bone="fr-"+tag+suffix;ink="mustard-flat" if i%5==1 else "teal-flat";rank=2.2+i*.08
            f.limb("rachis-"+tag+suffix,bone,[(0,0,.022,.021,3),(end,0,.012,.013,3)],"mustard-flat","palm-frond",rank,slender=True)
            for j,t in enumerate(pairs):
                wj=startwidth*(1-t)+finishwidth*t
                for sign,side in ((1,"l"),(-1,"r")):
                    f.limb("pinna-"+tag+suffix+side+str(j),bone,[(t*end,0,.013,.012,3,0),((t+.055)*end,-.018,.021,.033,3,sign*wj*.62),((t+.123)*end,-.065,.005,.006,2,sign*wj)],ink,"palm-frond",rank+.02)
            if s>=200:
                f.limb("joined-fan-"+tag+suffix,bone,[(0,0,.02,max(.025,startwidth*.54),3),(.48*end,.008,.024,(startwidth+finishwidth)*.35,3),(end,0,.009,max(.009,finishwidth*.55),2)],ink,"palm-frond",rank)
    for sign,tag in ((1,"l"),(-1,"r")):
        bone="bunch-"+tag
        f.limb("fruit-pendant-"+tag,bone,[(0,0,.023,.023,3),(.48,0,.031,.034,3),(.61,0,.145,.12,3),(.87,.014,.196,.16,3),(1.05,.022,.136,.11,3),(1.2,.03,.032,.029,2)],"burnt-orange-flat","date-fruit",3.9)
        if s<=100:
            for j,(u,v) in enumerate(((.70,.09),(.81,.125),(.93,.103))):
                f.limb("date-"+tag+str(j),bone,[(u,v,.031,.026,2,sign*.074),(u+.067,v,.043,.041,2,sign*.076),(u+.126,v,.02,.018,2,sign*.076)],"mustard-flat","date-fruit",4)
    ch=decisions(("Date palm with a ring-scarred trunk, feathered crown and two rust fruit bunches.","Dattelpalme mit ringnarbigem Stamm, Fiederkrone und zwei rostroten Fruchtständen."),("Golden rachises carry pairs of swept leaflets from horizontal to upright fronds.","Goldene Mittelrippen tragen geschwungene Fiederpaare an waagerechten bis aufrechten Wedeln."),(f"{len(shown)} fronds retain {len(pairs)*2} leaflet pairs each.",f"{len(shown)} Wedel tragen jeweils {len(pairs)*2} Fiederpaare."),("Individual date pits and fibrous leaf bases are omitted.","Einzelne Dattelkerne und faserige Blattbasen entfallen."))
    f.write(ch,ch,{"en":"Oasis palm articulated in rust trunk bands and petrol feather fans.","de":"Oasenpalme mit rostroten Stammbändern und petrolfarbenen Fiederfächern."} if s==50 else None)


if __name__=="__main__":
    oasis(50,[.12,.28,.44,.60,.76,.9],[.02,.16,.30,.44,.58,.72,.86],list(range(16)))
    oasis(100,[.18,.39,.61,.82],[.04,.24,.44,.64,.84],list(range(16)))
    oasis(200,[.27,.68],[.48],[0,1,2,3,4,5,6,7,8,10,11,12,14,15])
    oasis(500,[.49],[],[0,1,2,3,4,5,6,7,10,11,14,15])
