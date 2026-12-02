"""🌿 Broad-lobed Mediterranean fig on a low spreading scaffold."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-20-study"
SLUG="fig-tree"
RADII=[((.99,1.66,.28),(2.01,2.11,.71),(2.74,2.22,1.02),(1.76,3.87,1.09)),((.28,1.64,.97),(.74,2.05,2),(1.06,2.16,2.73),(.13,3.73,2.1)),((-.66,1.78,.71),(-1.5,2.21,1.36),(-2.12,2.34,1.85),(-1.71,4.01,.96)),((-.95,1.66,-.24),(-2.06,2.09,-.38),(-2.85,2.2,-.47),(-1.81,3.77,-.92)),((-.22,1.70,-.89),(-.34,2.11,-2.01),(-.42,2.23,-2.8),(.10,3.9,-1.98)),((.73,1.76,-.68),(1.38,2.19,-1.52),(1.87,2.32,-2.14),(1.76,3.86,-1.11))]
LOBES=[(-.25,-.08),(-.38,.14),(-.21,.12),(-.32,.42),(-.10,.28),(-.04,.61),(.052,.55),(.12,.29),(.34,.43),(.23,.18),(.39,.21),(.28,-.04),(.08,-.14),(.052,-.32),(-.01,-.30),(.01,-.13)]


def orchard(s,prints,upperdots):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.097,100:.082,200:.059,500:.045}[s])
    f.stack("butt-flare","root-plate",[(0,0,.33,.31,3),(.28,.02,.22,.21,3)],"brown-black","fig-tree-bark",1)
    f.stack("low-fork","trunk",[(.23,0,.23,.21,3),(.59,.02,.18,.17,3),(.87,.026,.17,.15,3)],"burnt-orange-flat","fig-tree-bark",1.3)
    for i,(y,x,z,ey,ex,ez,rr) in enumerate([(.79,.03,.02,2.20,-.07,.05,.145),(2.19,-.07,.05,3.70,.05,-.04,.107),(3.69,.05,-.04,4.82,.08,.08,.073)],1):
        f.path("middle-stem-"+str(i),"leader-"+str(i),[(x,y,z,rr),(ex,ey,ez,rr*.66)],"burnt-orange-flat","fig-tree-bark-young",1.5,slender=True)
    for i,(knee,elbow,tip,cup) in enumerate(RADII,1):
        k=str(i);x,y,z=tip;u,v,w=cup
        for j,(a,b,rad) in enumerate([((.02,.86,.02),knee,.15),(knee,elbow,.116),(elbow,tip,.074)]):
            bone="main-"+k+("" if j==0 else "-"+str(j+1))
            f.path("bent-arm-"+k+"-"+str(j),bone,[(*a,rad),(*b,rad*.66)],"brown-black","fig-tree-wood",1.41,slender=True)
        f.path("rising-fork-"+k,"riser-"+k,[(*knee,.09),((knee[0]+u)*.5,v-.79,(knee[2]+w)*.5,.072),(*cup,.043)],"burnt-orange-flat","fig-tree-bark-young",1.56,slender=True)
        outer="main-"+k+"-3" if s==500 else "fol-main-"+k
        f.orb("low-leaf-cluster-"+k,outer,(x,y+.19,z),(.91,.82,.95),"teal-flat","fig-tree-leaf-shade",2+i*.05,steps=12 if s<=100 else 8)
        f.orb("raised-leaf-cluster-"+k,"fol-riser-"+k,cup,(1.08,.94,1.04),"mustard-flat" if i%2 else "teal-flat","fig-tree-leaf-sun",2.4+i*.06,steps=12 if s<=100 else 8)
        if i in prints:
            for j,(px,py,pz,fol) in enumerate([(x,y+.14,z+.8,outer),(u,v-.02,w+.88,"fol-riser-"+k)]):
                f.slab(f"deep-lobed-leaf-{k}-{j}",fol,[(px+a,py+b) for a,b in LOBES],pz-.015,pz+.014,"mustard-flat" if j==0 else "burnt-orange-flat","fig-tree-leaf-sun",3.1)
    for i,(x,y,z) in enumerate([(1.32,4.38,-.64),(-1.16,4.75,.78)],1):
        k=str(i);b="upper-"+k if s==500 else "fol-upper-"+k
        f.orb("capping-head-"+k,b,(x,y,z),(1.0,.925,1.07),"teal-flat","fig-tree-leaf-sun",2.8,steps=12 if s<=100 else 8)
        if i in upperdots:
            f.orb("capping-gold-"+k,b,(x+.21,y+.19,z+.27),(.65,.61,.63),"mustard-flat","fig-tree-leaf-sun",2.84,steps=8)
    ch=decisions(("Low orchard fig with deeply cut ochre leaf prints.","Niedriger Feigenbaum mit tief eingeschnittenen ockerfarbenen Blattdrucken."),("Six crooks spread underneath six slightly higher clusters.","Sechs geknickte Äste breiten sich unter sechs höher liegenden Laubgruppen aus."),(f"{len(prints)} pairs of lobed prints remain visible.",f"{len(prints)} Paare gelappter Blattdrucke bleiben sichtbar."),("Fine veins are omitted.","Feine Blattadern entfallen."))
    f.write(ch,ch,{"en":"Spreading orchard fig with ochre lobed leaves.","de":"Ausladende Obstfeige mit ockerfarbenen gelappten Blättern."} if s==50 else None)


if __name__=="__main__":
    orchard(50,[1,2,3,4,5,6],[1,2])
    orchard(100,[1,3,4,6],[1,2])
    orchard(200,[2,5],[2])
    orchard(500,[],[])
