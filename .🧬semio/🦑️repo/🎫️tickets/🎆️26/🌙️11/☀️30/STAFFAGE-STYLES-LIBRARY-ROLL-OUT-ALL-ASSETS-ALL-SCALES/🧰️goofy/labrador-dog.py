"""🌿 A gold-coated Labrador wears floppy ears, a paddle tail and a hanging pink tongue."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🐕️animals/labrador-dog",scale,pen={50:.07,100:.05,200:.034,500:.023}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.egg("body","lumbar","sunflower","short-fur","x",[(-.124,-.026,.100,.097),(-.040,-.016,.134,.115),(.17,-.040,.135,.119),(.362,-.046,.151,.126),(.48,-.024,.109,.089)])
    join("neck","head",.103,.081,"sunflower","short-fur")
    k.bead("brow","head","sunflower","short-fur",(.675,.157,0),(.108,.083,.086))
    k.bead("muzzle","jaw","cream","short-fur",(.770,.122,0),(.093,.048,.060))
    k.bead("nose","jaw","ink","bare-skin",(.849,.134,0),(.029,.031,.048))
    k.bead("tongue","jaw","cherry","tongue-mucosa",(.779,.072,-.013),(.046,pick(.041,.040,.037,.034),.026))
    for side,sg in [("n",-1),("f",1)]:
        k.bead("flap-"+side,"ear-"+side,"shade","short-fur",(.644,.131,sg*.079),(.050,.083,.026))
        k.bead("eye-"+side,"head","ink","cornea",(.726,.178,sg*.070),(.018,.021,.011))
        if scale<=100:k.bead("eye-light-"+side,"head","cream","cornea",(.733,.184,sg*.079),(.006,.007,.004))
        for tag,parts in [("h"+side,("thigh","shank","metatarsus","paw")),("f"+side,("humerus","forearm","metacarpus","paw"))]:
            for j,(a,b) in enumerate(zip(parts,parts[1:])):join(a+"-"+tag,b+"-"+tag,[.057,.040,.028][j],[.039,.028,.023][j],"sunflower","short-fur")
            f="paw-"+tag;x,y,z=k.frame(f)[0]
            k.bead(f,f,"sunflower","short-fur",(x+.022,y-.007,z),(.054,.025,.034))
            for j in range(pick(3,2,1,0)):
                k.bead(f+"-toe-"+str(j),f,"shade","claw-horn",(x+.060,y-.015,z+(j-1)*.011),(.011,.008,.006))
    join("tail-1","tail-2",.047,.042,"sunflower","short-fur");join("tail-2","tail-3",.043,.031,"sunflower","short-fur")
    k.rope("tail-tip","tail-3","sunflower","short-fur",k.frame("tail-3")[0],(-.404,-.093,0),.032,.009)
    if scale <= 500:
        k.carried()
        k.finish()
    story=text("A gold-coated Labrador wears floppy ears, a paddle tail and a hanging pink tongue.","Ein goldener Labrador trägt Schlappohren, kräftige Rute und heraushängende rosa Zunge.")
    details=pick(text("Three claw tips and bright eyes.","Drei Krallenspitzen und helle Augen."),text("Two claw tips.","Zwei Krallenspitzen."),text("One claw per paw.","Eine Kralle pro Pfote."),text("Smooth paddle paws.","Glatte Paddelpfoten."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
