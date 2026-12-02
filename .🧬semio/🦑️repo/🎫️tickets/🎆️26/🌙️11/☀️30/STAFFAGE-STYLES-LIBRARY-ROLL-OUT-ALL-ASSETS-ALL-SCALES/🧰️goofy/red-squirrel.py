"""🎨 A tufted squirrel cups its paws beneath its snout and curls a cherry brush behind its back."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🐕️animals/red-squirrel",scale,pen={50:.031,100:.020,200:.013,500:.009}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.bead("rump","spine-r","cherry","fur-red",(.012,.002,0),(.032,.026,.026))
    k.bead("torso","spine-f","cherry","fur-red",(.083,0,0),(.067,.029,.026))
    k.bead("bib","spine-f","cream","fur-white",(.087,-.018,0),(.051,.018,.023))
    join("neck","head",.022,.019,"cherry","fur-red")
    k.bead("skull","head","cherry","fur-red",(.174,.012,0),(.032,.025,.023))
    k.bead("snout","head","cream","fur-white",(.196,.001,0),(.021,.014,.017))
    k.bead("nose","head","ink","bare-skin",(.215,.004,0),(.006,.006,.009))
    for sg,side in [(-1,"n"),(1,"f")]:
        k.rope("tuft-"+side,"head","cherry","fur-red",(.158,.026,sg*.014),(.151,.049,sg*.020),.010,pick(.002,.003,.004,.0045))
        k.bead("eye-"+side,"head","ink","cornea",(.187,.018,sg*.019),(.007,.009,.006))
        for chain in [("arm","forearm","hand"),("thigh","shank","foot")]:
            for i,(a,b) in enumerate(zip(chain,chain[1:])):join(a+"-"+side,b+"-"+side,.014 if i==0 else .009,.009 if i==0 else .005,"cherry","fur-red")
        for a,l in [("hand",.013),("foot",.022)]:
            f=a+"-"+side;x,y,z=k.frame(f)[0]
            k.bead(f,f,"shade","bare-skin",(x+.0079,y+.0016,z) if a=="foot" else (x+.006,y-.001,z),(l,.007,.008))
    for i,r in enumerate([.010,.018,.024,.027,.025],1):join(f"tail-{i}",f"tail-{i+1}",r,r*1.04,"cherry","tail-fur")
    k.rope("brush-tip","tail-6","cherry","tail-fur",k.frame("tail-6")[0],(-.177,.069,0),.024,.007)
    for i in [3,4,5][:pick(3,2,1,0)]:
        f=f"tail-{i}";x,y,z=k.frame(f)[0];k.bead(f+"-flash",f,"sunflower","tail-fur",(x,y+.016,0),(.017,.010,.015))
    if scale<=100:
        k.carried()
        k.finish()
    story=text("A tufted squirrel cups its paws beneath its snout and curls a cherry brush behind its back.","Ein Pinselohr-Eichhörnchen hält die Pfoten unter die Schnauze und rollt seinen roten Schweif hinter dem Rücken.")
    details=pick(text("Three golden tufts on the brush.","Drei goldene Schweifbüschel."),text("Two tufts on the brush.","Zwei Schweifbüschel."),text("One tuft on the solid brush.","Ein Büschel am massiven Schweif."),text("Broad unmarked brush.","Breiter einfarbiger Schweif."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
