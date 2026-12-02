"""🌲 Atlas cedar with broad horizontal needle shelves and exposed branch elbows."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-16-study"
SLUG="atlas-cedar"
TIERS=[
    ("w1",-5.50,7.35,1.14,3.00,2.52,1.56,5.2),("e1",5.05,8.05,-1.58,2.85,2.64,1.67,5.8),
    ("s1",.78,9.41,-4.63,2.81,2.98,1.59,7.2),("n1",-1.38,10.37,4.42,3.03,2.98,1.72,8),
    ("w2",-4.36,12.81,-1.38,3.10,2.70,1.54,10.4),("e2",4.56,14.01,1.64,3.01,2.80,1.61,11.8),
    ("s2",1.41,16.12,-3.18,2.51,2.68,1.48,13.4),("n2",-2.25,17.42,2.61,2.62,2.46,1.52,14.8),
    ("w3",-2.9,19.5,.63,2.37,2.10,1.53,17),("e3",2.57,20.84,-.94,2.33,1.98,1.49,18.3),
    ("top",.30,22.86,.19,2.11,1.88,2.14,21)]


def cedar(s,flakes,notches):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.18,100:.14,200:.1,500:.065}[s])
    f.stack("buttress","trunk-1",[(0,0,.62,.58,3),(.77,0,.48,.45,3),(3.1,-.03,.37,.36,3),(6.56,0,.32,.31,3)],"brown-black","cedar-bark",1)
    f.stack("bole","trunk-2",[(6.43,0,.33,.31,3),(10.1,.035,.28,.26,3),(12.61,.02,.22,.21,3)],"burnt-orange-flat","cedar-bark-upper",1.1)
    high="trunk-2" if s==500 else "trunk-3"
    f.stack("upper-bole",high,[(12.38,.02,.23,.21,3),(15.1,-.035,.18,.17,3),(18.1,0,.13,.12,3)],"burnt-orange-flat","cedar-bark-upper",1.1)
    f.stack("leader","trunk-2" if s==500 else "leader",[(17.9,0,.14,.12,3),(21.2,.03,.095,.08,3),(24.65,.23,.035,.03,3)],"brown-black","cedar-wood",1.1)
    for i,(tag,x,y,z,rx,rz,rise,y0) in enumerate(TIERS):
        bone="plate-"+tag
        f.path("limb-"+tag,"limb-"+tag,[(0,y0,0,.20 if i<4 else .14),(x*.42,y0+.26,z*.43,.14),(x*.75,y-.35,z*.76,.096),(x,y,z,.055)],"burnt-orange-flat","cedar-wood",1.3,slender=True)
        ink="teal-flat" if i%3!=1 else "mustard-flat"
        f.stack("shelf-"+tag,bone,[(y-.5,x,rx*.74,rz*.79,3),(y-.19,x,rx,rz,3),(y+.21,x-.06,rx*.95,rz*.92,3),(y+.56*rise,x-.14,rx*.66,rz*.61,3),(y+rise,x-.21,rx*.16,rz*.13,2)],ink,"cedar-needles-shade",2+i*.12,zc=z)
        if i in flakes:
            f.stack("sunlit-bough-"+tag,bone,[(y+.12,x+.11,rx*.86,rz*.81,3),(y+.29,x+.09,rx*.82,rz*.77,3),(y+rise*.74,x-.09,rx*.33,rz*.31,2)],"mustard-flat" if i%3!=1 else "teal-flat","cedar-needles-sun",2.06+i*.12,zc=z+.08)
        if i in notches:
            f.stack("needle-fan-"+tag,bone,[(y+.48,x-.36,rx*.54,rz*.61,3),(y+.73,x-.44,rx*.4,rz*.43,3),(y+rise+.12,x-.65,.15,.13,2)],"teal-flat","cedar-needles-sun",2.08+i*.12,zc=z-.18)
    ch=decisions(("Atlas cedar with a high leader and broad, stepped shelves of needles.","Atlaszeder mit hohem Leittrieb und breit gestuften Nadelpolstern."),("Flat undersides expose the elbows of the long scaffold branches.","Die flachen Unterseiten geben die Bögen der langen Gerüstäste frei."),(f"Eleven main tiers retain {len(flakes)} light planes and {len(notches)} upper fans.",f"Elf Hauptetagen tragen {len(flakes)} Lichtflächen und {len(notches)} obere Fächer."),("Single needles and fine bark scales are omitted.","Einzelne Nadeln und feine Borkenschuppen entfallen."))
    f.write(ch,ch,{"en":"Mountain cedar composed as horizontal petrol and ochre print shelves.","de":"Gebirgszeder aus waagerechten petrolfarbenen und ockerfarbenen Druckflächen."} if s==50 else None)


if __name__=="__main__":
    cedar(50,list(range(11)),[0,1,2,3,4,5,7,8,9])
    cedar(100,[0,1,2,3,4,5,7,9,10],[0,2,4,7])
    cedar(200,[0,2,3,5,8,10],[])
    cedar(500,[1,4,7],[])
