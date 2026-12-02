"""🎋 Six nodal canes carry tapered fans of bamboo leaflets."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-16-study"
SLUG="bamboo-clump"
CLUMPS=[
    (1,1.04,1.01,1.7,-.97,2.87,.47,.48,.41,.83),
    (2,1.26,1.22,2.03,-.33,3.49,-.44,.63,.40,1.04),
    (3,1.15,1.11,1.85,.22,3.18,.24,.63,.44,.94),
    (4,.98,.96,1.64,.8,2.71,-.39,.56,.45,.82),
    (5,.82,.8,1.36,1.04,2.25,.34,.45,.41,.69),
    (6,.67,.65,1.11,-1.08,1.86,-.28,.39,.39,.57)]


def grove(s,nodes,fronds,veins):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.065}[s])
    if s!=500:
        f.stack("litter-bed","root-plate",[(0,-.04,.98,.46,4),(.05,-.04,.93,.42,4)],"burnt-orange-flat","leaf-litter",1)
    for i,la,lb,lc,x,y,z,reach,spread,rise in CLUMPS:
        prefix="culm-"+str(i)+"-"
        for j,(k,length,r) in enumerate((("a",la,.032),("b",lb,.026),("c",lc,.022))):
            bone=prefix+k
            f.turned("cane-"+str(i)+k,bone,[(0,0),(0,r),(length,r*(.58 if j==2 else .85)),(length,0)],"mustard-flat","bamboo-culm",2+i*.05)
            for m,t in enumerate(nodes):
                at=length*t
                f.turned("node-"+str(i)+k+str(m),bone,[(at-.009,0),(at-.009,r*1.16),(at+.015,r*1.12),(at+.015,0)],"brown-black","bamboo-culm",2.4+i*.05)
        for j,(high,dx,dz) in enumerate(fronds):
            mid=y+rise*high
            sx=x+reach*dx;sz=z+spread*dz
            bone="fol-"+str(i)
            f.path(f"twig-{i}-{j}",bone,[(x,mid-.19,z,.014),((x+sx)*.5,mid+.06,(z+sz)*.5,.011),(sx,mid-.03,sz,.006)],"teal-flat","bamboo-culm",3.1,slender=True)
            for h,t in enumerate((.39,.68,.93) if veins else (.64,)):
                px=x+(sx-x)*t;pz=z+(sz-z)*t
                tipx=px+dx*reach*.13;tipz=pz+dz*spread*.15
                f.stack(f"lance-{i}-{j}-{h}",bone,[(mid-.19,tipx,.011,.012,2),(mid-.08,px,.075 if s<200 else .096,.048,2),(mid+.025,px-.033*dx,.044,.032,2),(mid+.062,px-.047*dx,.008,.009,2)],"mustard-flat" if (i+j+h)%5==0 else "teal-flat","bamboo-leaf",3.2+i*.06,zc=tipz)
        f.limb("terminal-"+str(i),"fol-"+str(i),[(0,0,.022,.035,3),(.46*rise,0,.034,.054,3),(rise,0,.006,.008,2)],"teal-flat","bamboo-leaf",3.5)
    ch=decisions(("Six gold-jointed bamboo canes with hanging leaf sprays.","Sechs goldgegliederte Bambushalme mit überhängenden Blattbüscheln."),("Open internodes separate narrow hanging leaves from the cane silhouettes.","Offene Internodien trennen die schmalen hängenden Blätter vom Halmumriss."),(f"{len(fronds)} sprays per cane and {len(nodes)} node bands per segment remain.",f"{len(fronds)} Büschel pro Halm und {len(nodes)} Knotenbänder je Segment bleiben sichtbar."),("Litter fragments and fine veins are omitted.","Streufragmente und feine Blattadern entfallen."))
    f.write(ch,ch,{"en":"Printed bamboo screen with ochre internodes and drooping teal leaves.","de":"Gedruckter Bambusschirm mit ockerfarbenen Internodien und hängenden petrolfarbenen Blättern."} if s==50 else None)


if __name__=="__main__":
    grove(50,[.17,.41,.65,.88],[(.15,-.94,.83),(.25,.79,-.85),(.36,-.75,-.81),(.46,.81,.82),(.61,-.57,.58),(.73,.41,-.49)],True)
    grove(100,[.24,.54,.83],[(.17,-.94,.84),(.27,.79,-.87),(.43,-.75,-.81),(.52,.81,.83),(.71,-.48,.57)],True)
    grove(200,[.35,.76],[(.19,-.94,.84),(.29,.83,-.87),(.48,-.77,-.81),(.59,.83,.83)],False)
    grove(500,[.56],[(.2,-.94,.84),(.31,.83,-.87),(.52,-.77,-.81),(.62,.83,.83)],False)
