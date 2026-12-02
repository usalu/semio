"""🌲 Drooping spruce whorls with pendant twig skirts and a tapering spire."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-24-study"
SLUG="norway-spruce"
BOUGHS=[(4.25,4.24,3.71),(6.20,3.98,3.53),(8.12,3.71,3.31),(10.03,3.46,3.06),(11.90,3.20,2.83),(13.75,2.96,2.61),(15.57,2.69,2.39),(17.35,2.43,2.13),(19.10,2.18,1.93),(20.80,1.92,1.68),(22.45,1.65,1.46),(24.04,1.39,1.22),(25.56,1.14,1.0),(26.95,.89,.76),(28.10,.65,.56)]


def spruce(s,tiers,fringes):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.24,100:.19,200:.13,500:.095}[s])
    f.stack("buttress","root-plate" if s<=100 else "trunk-1",[(0,0,.60,.54,3),(.64,.02,.40,.37,3)],"brown-black","spruce-bark",1)
    for k,lo,hi,r0,r1 in [("trunk-1",.46,7.53,.39,.30),("trunk-2",7.44,14.57,.30,.216),("trunk-3",14.41,20.56,.216,.145),("trunk-4",20.42,25.57,.145,.084),("leader",25.43,30,.084,.013)]:
        f.stack("spire-"+k,k if s!=500 or k=="trunk-1" else "trunk-2",[(lo,0,r0,r0*.94,3),(hi,.005,r1,r1*.93,3)],"burnt-orange-flat","spruce-bark",1.3)
    for j in tiers:
        y,rx,rz=BOUGHS[j];k=f"{j+1:02}";bn=("trunk-1" if j<2 else "trunk-2") if s==500 else "whorl-"+k
        f.stack("descending-skirt-"+k,bn,[(y-1.11,0,rx*.74,rz*.72,3),(y-.92,.04,rx,rz,3),(y-.58,.02,rx*.87,rz*.88,3),(y+.25,0,rx*.58,rz*.60,3),(y+1.23,0,rx*.20,rz*.21,3),(y+1.58,0,rx*.05,rz*.055,3)],"teal-flat" if j%4 else "mustard-flat","spruce-needles-shade",2+j*.061)
        if j in fringes:
            for n,sign in enumerate((-1,1)):
                b="spray-"+("w" if sign<0 else "e")+"-"+k
                x=sign*rx*.59;z=sign*rz*.34
                f.stack(f"pendant-spray-{k}-{n}",b,[(y-1.52,x+.025,rx*.034,rz*.034,3),(y-1.08,x,rx*.22,rz*.21,3),(y-.48,x*.97,rx*.30,rz*.31,3),(y+.11,x*.89,rx*.195,rz*.18,3),(y+.35,x*.84,rx*.055,rz*.051,3)],"mustard-flat" if (n+j)%3==0 else "teal-flat","spruce-needles-sun",2.029+j*.061,zc=z)
    f.stack("terminal-spire","trunk-2" if s==500 else "leader",[(27.56,0,.57,.53,3),(28.31,0,.43,.40,3),(29.25,0,.23,.22,3),(30,0,.015,.015,2)],"teal-flat","spruce-needles-sun",3.1)
    ch=decisions(("Norway spruce with drooping evergreen skirts and ochre needles.","Gemeine Fichte mit hängenden Astschürzen und ockerfarbenen Nadeln."),("Overlapping whorls rise from a short exposed trunk into a sharp leader.","Überlappende Quirle steigen vom kurzen freien Stamm zur scharfen Spitze auf."),(f"{len(tiers)} whorls and {len(fringes)} pairs of pendant sprays.",f"{len(tiers)} Quirle und {len(fringes)} Paare hängender Zweige."),("Individual needles and cones are omitted.","Einzelne Nadeln und Zapfen entfallen."))
    f.write(ch,ch,{"en":"Tall Norway spruce with hanging fringed whorls.","de":"Hohe Fichte mit fransig hängenden Quirlen."} if s==50 else None)


if __name__=="__main__":
    spruce(50,list(range(15)),list(range(15)))
    spruce(100,list(range(15)),[0,1,2,4,5,7,9,10,12,13])
    spruce(200,list(range(15)),[0,2,4,7,10])
    spruce(500,[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14],[])
