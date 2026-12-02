"""🍃 Four ivy stems woven across a diamond-lattice garden screen."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-22-study"
SLUG="ivy-on-trellis"
DIAMONDS=[((-.9,1.53),(-.39,2.04)),((-.9,1.0),(.14,2.04)),((-.9,.47),(.67,2.04)),((-.49,.35),(.90,1.74)),((.05,.35),(.90,1.20)),((.57,.35),(.90,.68))]
LEAF=[(-.065,.038),(-.108,.066),(-.092,.007),(-.122,-.048),(-.048,-.034),(-.002,-.132),(.059,-.035),(.123,-.049),(.096,.008),(.111,.071),(.047,.046),(0,.079)]


def screen(s,grid,sites):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.023,100:.019,200:.014,500:.009}[s])
    for end,x in [("l",-.90),("r",.90)]:
        f.stack("timber-post-"+end,"post-"+end,[(0,x,.052,.107,12),(2.07,x,.052,.107,12),(2.1,x,.042,.099,12)],"burnt-orange-flat","timber-c24",1)
    for i in grid:
        (x,h),(u,v)=DIAMONDS[i]
        for j,sgn in enumerate([1,-1]):
            f.path(f"lattice-{i}-{j}","panel",[(sgn*x,h,-.107,.014),(sgn*u,v,-.107,.014)],"brown-black","timber-c24",1.3,slender=True)
    for h in (.35,2.035):
        f.path("panel-rail-"+str(int(h*100)),"panel",[(-.90,h,-.098,.023),(.90,h,-.098,.023)],"burnt-orange-flat","timber-c24",1.4,slender=True)
    for i,(x,lean,foot) in enumerate([(-.62,-.078,.85),(-.20,.062,.76),(.22,-.052,.74),(.64,.066,.83)],1):
        k=str(i);stem="stem-"+k
        f.path("climber-"+k,stem,[(x,0,.027,.024),(x+lean,.35,.01,.021),(x-lean,.70,.061,.018),(x+lean,1.19,.027,.017),(x-lean,1.56,.061,.014),(x+.3*lean,2.02,.049,.008)],"brown-black","ivy-stem",1.6,slender=True)
        for j,(lo,hi) in enumerate([(foot,1.34),(1.29,1.99)]):
            b=stem if s==500 else "fol-"+k+("-lo" if j==0 else "-hi")
            f.stack("leaf-panel-"+k+"-"+str(j),b,[(lo,x+lean,.101,.065,4),(lo+.13,x,.174,.095,5),(hi-.20,x-lean*.53,.224,.103,5),(hi-.055,x,.198,.096,4),(hi+.027,x+lean*.7,.102,.069,3)],"teal-flat" if i%3!=0 or j else "mustard-flat","ivy-leaf",2+i*.05+j*.011,zc=.015)
            for n,(u,t,size) in enumerate(sites):
                px=x+u;py=lo+t*(hi-lo)
                f.slab(f"pointed-ivy-{i}-{j}-{n}",b,[(px+a*size,py+c*size) for a,c in LEAF],.102,.122,"mustard-flat" if n%2 else "burnt-orange-flat","ivy-leaf",3+.01*n)
    ch=decisions(("Ivy vines weave through the diamond lattice of a timber screen.","Efeuranken durchflechten das Rautengitter eines Holzspaliers."),("Open lower diamonds reveal the four climbing stems.","Offene untere Rauten zeigen die vier Kletterstämme."),(f"{len(grid)*2} diagonal laths and {len(sites)} ivy prints per foliage panel.",f"{len(grid)*2} diagonale Latten und {len(sites)} Efeudrucke je Laubfläche."),("Adventitious root hairs are omitted.","Einzelne Haftwurzeln entfallen."))
    f.write(ch,ch,{"en":"Four ivies over a timber diamond lattice.","de":"Vier Efeuranken auf einem hölzernen Rautengitter."} if s==50 else None)


if __name__=="__main__":
    screen(50,list(range(6)),[(-.104,.28,.69),(.103,.49,.79),(-.033,.81,.76)])
    screen(100,list(range(6)),[(-.092,.34,.77),(.081,.73,.77)])
    screen(200,[0,1,2,3,4],[(.026,.55,.72)])
    screen(500,[1,2,3,4],[])
