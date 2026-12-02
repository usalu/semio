"""🏡 Timber pergola with a twisting wisteria and hanging flower racemes."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-28-study"
SLUG="wisteria-pergola"
RACEMES=[(-1.2,-1.2),(-1.2,.15),(-1.2,.78),(-.6,-.74),(-.6,.45),(-.6,1.20),(0,-.74),(0,.15),(.6,-.30),(.6,.78),(1.2,-1.2),(1.2,.15),(1.2,1.20)]

def gardenframe(s,rafters,blossoms,leafmarks):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.044,100:.034,200:.024,500:.016}[s])
    for tag,x,z in [("fl",1.5,1),("fr",1.5,-1),("bl",-1.5,1),("br",-1.5,-1)]:
        f.stack("square-post-"+tag,"post-"+tag,[(0,x,.07,.07,12),(2.62,x,.07,.07,12)],"burnt-orange-flat","timber-c24",1,zc=z)
    for tag,z in [("l",1),("r",-1)]:
        f.run("side-beam-"+tag,"beam-"+tag,[(-1.80,2.60,.093,.072,12),(1.8,2.60,.093,.072,12)],"brown-black","timber-c24",1.4,zc=z)
    for j,x in enumerate(rafters):
        f.path("roof-rafter-"+str(j),"rafters",[(x,2.76,-1.40,.065),(x,2.76,1.40,.065)],"burnt-orange-flat","timber-c24",1.6,n=12,slender=True)
    f.path("coiled-vine","trunk",[(1.30,0,-.82,.076),(1.39,.45,-.91,.067),(1.52,.88,-1.03,.057),(1.53,1.39,-.93,.050),(1.43,1.83,-.90,.050),(1.37,2.23,-1.01,.058),(1.46,2.59,-1.08,.051),(1.30,2.91,-.89,.044)],"brown-black","wisteria-wood",1.7,slender=True)
    f.path("lengthwise-vine","leader-r",[(1.30,2.91,-.89,.055),(.63,2.84,-1.06,.049),(-.31,2.94,-.96,.041),(-1.59,2.90,-1.04,.027)],"brown-black","wisteria-wood",1.75,slender=True)
    f.path("crosswise-vine","leader-x",[(1.3,2.91,-.83,.052),(1.21,2.94,-.22,.046),(1.35,2.88,.59,.040),(1.19,2.96,1.10,.024)],"brown-black","wisteria-wood",1.76,slender=True)
    for i,x in enumerate([-1.31,-.44,.44,1.31],1):
        bone="canopy-"+str(i)
        f.stack("leaf-bank-"+str(i),bone,[(2.82,x,.38,1.10,4),(2.91,x,.45,1.32,5),(3.015,x-.021,.44,1.35,4),(3.10,x-.015,.32,1.03,4)],"teal-flat" if i!=2 else "mustard-flat","wisteria-leaf",2.0+i*.04)
        for j,(u,v) in enumerate(leafmarks):
            f.orb(f"leaf-print-{i}-{j}",bone,(x+u,3.073,v),(.084,.019,.182),"mustard-flat" if i!=2 else "burnt-orange-flat","wisteria-leaf",2.4,steps=8)
    for i,(x,z) in enumerate(RACEMES,1):
        b="raceme-"+str(i);y=2.49-.025*(i%3)
        f.stack("flower-cluster-"+str(i),b,[(y,x,.009,.009,3),(y+.075,x-.009,.044,.040,3),(y+.17,x,.065,.060,3),(2.78,x+.006,.087,.078,3),(2.87,x,.047,.044,3)],"burnt-orange-flat" if i%3 else "cream","wisteria-flower",2.72+i*.012,zc=z)
        for j,(u,v,dh) in enumerate(blossoms):
            f.orb(f"pea-flower-{i}-{j}",b,(x+u,2.73+dh,z+v),(.051,.042,.043),"cream" if j%2==0 else "mustard-flat","wisteria-flower",2.73+i*.012,steps=8)
    ch=decisions(("Timber pergola with winding wisteria and pendant flower racemes.","Holzpergola mit windendem Blauregen und hängenden Blütentrauben."),("Four timber posts support two side beams and an overgrown rafter roof.","Vier Holzpfosten tragen zwei Längsbalken und ein bewachsenes Sparrendach."),(f"{len(rafters)} rafters and {len(blossoms)} pea-flower marks per raceme.",f"{len(rafters)} Sparren und {len(blossoms)} Einzelblütenmarken je Traube."),("Fine tendrils are omitted.","Feine Ranken entfallen."))
    f.write(ch,ch,{"en":"Wisteria pergola with printed pea flowers and winding stems.","de":"Blauregenpergola mit gedruckten Schmetterlingsblüten und windenden Stämmen."} if s==50 else None)

if __name__=="__main__":
    gardenframe(50,[-1.53,-1.02,-.51,0,.51,1.02,1.53],[(-.055,.022,.042),(.049,.039,.037),(-.025,.05,-.055),(.039,-.042,-.010)],[(-.20,-.77),(.17,.61),(.06,-.27)])
    gardenframe(100,[-1.53,-1.02,-.51,0,.51,1.02,1.53],[(-.049,.030,.037),(.041,.032,-.023)],[(-.17,-.70),(.16,.59)])
    gardenframe(200,[-1.53,-.77,0,.77,1.53],[(.038,.036,.012)],[(.055,.35)])
    gardenframe(500,[-1.53,-.51,.51,1.53],[],[])
