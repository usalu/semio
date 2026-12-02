"""🌿 Glossy evergreen laurel with broad paddles above five arching stems."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-17-study"
SLUG="cherry-laurel"
BUSH=[(1,.95,1.54,.44,.86,.81,.78,.10,.05),(2,-.95,1.51,.61,.87,.87,.83,-.08,.08),
      (3,.13,1.45,-.85,.91,.84,.85,.02,-.10),(4,-.01,2.23,.04,.925,.92,.79,0,0),
      (5,-.96,1.15,-.61,.83,.77,.74,-.10,-.06)]


def hedgerow(s,leaves,streak):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.065}[s])
    f.stack("mulched-stool","root-plate",[(0,0,.7,.52,3),(.06,-.01,.66,.48,3)],"burnt-orange-flat","bark-mulch",1)
    for i,x,y,z,rx,rz,ry,bx,bz in BUSH:
        bone="crown-"+str(i);rank=2+i*.2
        f.path("curved-stem-"+str(i),"stem-"+str(i),[(bx,.02,bz,.068),(bx*.4+x*.32,y*.33,bz*.5+z*.28,.048),(x*.72,y*.72,z*.71,.033),(x,y,z,.019)],"brown-black","laurel-bark",1.3,slender=True)
        f.stack("evergreen-mass-"+str(i),bone,[(y-ry,x-.07,.24*rx,.27*rz,3),(y-.51*ry,x-.04,.8*rx,.79*rz,3),(y+.04*ry,x,rx,rz,3),(y+.57*ry,x+.04,.81*rx,.76*rz,3),(y+ry,x+.09,.24*rx,.22*rz,2)],"teal-flat","laurel-leaf",rank,zc=z)
        for j,(sx,sz,dy,tilt) in enumerate(leaves):
            lx=x+sx*rx;lz=z+sz*rz;h=y+dy*ry
            f.stack(f"leathery-leaf-{i}-{j}",bone,[(h-.21,lx-.11*tilt,.018,.018,2),(h-.06,lx-.04*tilt,.12,.064,2),(h+.10,lx+.04*tilt,.145,.075,2),(h+.23,lx+.12*tilt,.067,.041,2),(h+.33,lx+.22*tilt,.012,.014,2)],"mustard-flat" if j%3!=1 else "burnt-orange-flat","laurel-leaf",rank+.1,zc=lz)
            if streak and j%2==0:
                f.path(f"leaf-gloss-{i}-{j}",bone,[(lx-.05*tilt,h-.09,lz+.054,.012),(lx+.04*tilt,h+.14,lz+.069,.011),(lx+.11*tilt,h+.25,lz+.04,.007)],"cream","laurel-leaf",rank+.12,role="detail",slender=True)
    ch=decisions(("Five arching laurel stems bear dense evergreen crowns with leathery leaf highlights.","Fünf gebogene Lorbeerstämme tragen dichte immergrüne Kronen mit ledrig glänzenden Blättern."),("Glossy paddle marks follow the lobes of the spreading evergreen.","Glänzende Spreiten folgen den Lappen des ausladenden Immergrüns."),(f"{len(leaves)} individual leaf marks per crown remain.",f"{len(leaves)} einzelne Blattmarken je Krone bleiben sichtbar."),("Marginal teeth and minor veins are omitted.","Randzähne und feine Adern entfallen."))
    f.write(ch,ch,{"en":"Evergreen laurel hedge printed in petrol, ochre, and a few cream glints.","de":"Immergrüne Lorbeerhecke in Petrol, Ocker und wenigen cremefarbenen Glanzlichtern."} if s==50 else None)


if __name__=="__main__":
    hedgerow(50,[(-.61,.49,.25,-1),(-.32,.68,.41,-1),(.03,.76,.35,1),(.4,.60,.36,1),(.51,-.44,.43,1),(-.21,-.68,.37,-1)],True)
    hedgerow(100,[(-.51,.54,.28,-1),(-.13,.73,.40,-1),(.34,.66,.34,1),(.42,-.49,.4,1)],False)
    hedgerow(200,[(-.39,.65,.31,-1),(.32,.68,.37,1)],False)
    hedgerow(500,[(.12,.71,.37,1)],False)
