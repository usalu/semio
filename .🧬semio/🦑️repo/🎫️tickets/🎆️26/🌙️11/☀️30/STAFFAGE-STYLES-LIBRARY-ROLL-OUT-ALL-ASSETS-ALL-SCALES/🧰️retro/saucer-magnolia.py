"""🌸 Four flaring magnolia stems support upright saucer flowers."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-26-study"
SLUG="saucer-magnolia"
CROWNS=[(1.72,4.29,.97,1.56,1.36),(-.77,4.29,1.84,1.42,1.35),(-1.71,4.29,-1,1.48,1.51),(.71,4.29,-1.87,1.46,1.36)]
LOW=[(1.23,1.89,1.80),(-1.99,1.89,1.07),(-1.23,1.89,-1.80),(1.92,1.89,-1.17)]

def tepals(s,cups,petals,steps):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.080,100:.061,200:.045,500:.029}[s])
    f.stack("flared-stool","root-plate",[(0,0,.37,.31,4),(.16,0,.30,.28,4),(.33,0,.24,.21,4)],"brown-black","magnolia-bark",1)
    for i,((x,y,z,rx,rz),(u,v,w)) in enumerate(zip(CROWNS,LOW),1):
        a="s"+str(i)+"a";b="s"+str(i)+"b";br="br-"+str(i);top="fol-"+str(i) if s!=500 else a;low="fol-l"+str(i) if s!=500 else a
        foot=f.rest[a]["o"];fork=f.rest[b]["o"];branch=f.rest[br]["o"]
        f.path("outward-stem-"+str(i),a,[(*foot,.18),(*branch,.135),(*fork,.116)],"brown-black","magnolia-bark",1.3,slender=True)
        f.path("rising-stem-"+str(i),a if s==500 else b,[(*fork,.121),(x*.70,y-.85,z*.69,.086),(x,y,z,.054)],"burnt-orange-flat","magnolia-bark-young",1.55,slender=True)
        f.path("basal-fork-"+str(i),a if s==500 else br,[(*branch,.091),(u*.61,v-.23,w*.64,.075),(u,v,w,.045)],"burnt-orange-flat","magnolia-wood",1.54,slender=True)
        f.orb("lower-bower-"+str(i),low,(u,v+.25,w),(1.13,.91,1.10),"teal-flat","magnolia-leaf-shade",2+i*.05,steps=steps)
        f.orb("tulip-canopy-"+str(i),top,(x,y+.19,z),(rx,1.31,rz),"teal-flat" if i%2 else "mustard-flat","magnolia-leaf-sun",2.4+i*.06,steps=steps)
        for j,(dx,dh,dz,sz) in enumerate(cups):
            px=x+dx*rx;py=y+dh;pz=z+dz*rz
            f.stack(f"upright-cup-{i}-{j}",top,[(py,px,.09*sz,.09*sz,3),(py+.09*sz,px,.18*sz,.15*sz,3),(py+.26*sz,px+.015,.24*sz,.21*sz,3),(py+.34*sz,px+.023,.20*sz,.18*sz,3)],"burnt-orange-flat","magnolia-tepal",3.1+i*.06,zc=pz)
            for k,(ox,oz,ch) in enumerate(petals):
                cx=px+ox*sz;cz=pz+oz*sz
                f.stack(f"broad-tepal-{i}-{j}-{k}",top,[(py+.10*sz,px+ox*.3*sz,.074*sz,.07*sz,3),(py+.27*sz,cx,.135*sz,.102*sz,3),(py+ch*sz,cx+ox*.12,.063*sz,.048*sz,3)],"cream" if k!=1 else "mustard-flat","magnolia-tepal",3.12+i*.06,zc=cz)
    ch=decisions(("Saucer magnolia with upright ivory flowers on spreading stems.","Tulpenmagnolie mit aufrechten elfenbeinfarbenen Blüten an ausladenden Stämmen."),("Four stems fork above a common stool.","Vier Stämme verzweigen sich über einem gemeinsamen Stock."),(f"{len(cups)} flower cups per crown with {len(petals)} raised tepals.",f"{len(cups)} Blütenschalen je Krone mit {len(petals)} erhabenen Blütenblättern."),("Individual anthers are omitted.","Einzelne Staubbeutel entfallen."))
    f.write(ch,ch,{"en":"Upright cream saucers above a broad four-stem canopy.","de":"Aufrechte cremefarbene Blütenschalen über einer breiten vierstämmigen Krone."} if s==50 else None)

if __name__=="__main__":
    tepals(50,[(-.39,.62,.70,.85),(.36,.65,.68,.94),(.01,1.24,.19,1.0),(.13,.74,-.70,.91)],[(-.11,.07,.45),(.10,.09,.53),(.02,-.12,.49)],12)
    tepals(100,[(-.36,.62,.71,.96),(.31,.67,.67,.91),(.01,1.24,.19,1.0)],[(-.11,.07,.46),(.10,.09,.51)],12)
    tepals(200,[(-.26,.68,.70,1.0),(.06,1.25,.17,1.0)],[(.08,.06,.50)],8)
    tepals(500,[(.05,1.25,.18,1.0)],[(.08,.06,.49)],8)
