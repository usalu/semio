"""🎨 A flock of cream wool curls sits above a charcoal face and four dark feet."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🐕️animals/sheep",scale,pen={50:.07,100:.05,200:.034,500:.023}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.bead("belly","lumbar","cream","fleece",(.307,-.015,0),(.488,.234,.205))
    for j,(x,y,z) in enumerate([(-.023,.095,0),(.15,.128,.077),(.34,.135,-.058),(.52,.104,.065),(.65,.069,0),(.20,-.010,-.139),(.43,-.014,.144),(.07,-.012,.113)][:pick(8,6,4,3)]):
        k.bead("lock-"+str(j),"lumbar","cream","fleece",(x,y,z),(.145,.116,.099))
    join("neck","head",.125,.074,"shade","short-hair")
    k.egg("face","head","shade","short-hair","x",[(.843,.168,.069,.069),(.925,.183,.081,.075),(1.016,.138,.059,.059),(1.075,.111,.040,.048)])
    k.bead("cap","head","cream","fleece",(.911,.232,0),(.104,.048,.077))
    for side,sg in [("n",-1),("f",1)]:
        k.bead("ear-"+side,"ear-"+side,"shade","short-hair",(.914,.184,sg*.088),(.063,.032,.073))
        k.bead("eye-"+side,"head","ink","bare-skin",(.972,.191,sg*.062),(.017,.018,.012))
        for tag,parts in [("h"+side,("thigh","shank","metatarsus","pastern","hoof")),("f"+side,("humerus","forearm","metacarpus","pastern","hoof"))]:
            for i,(a,b) in enumerate(zip(parts,parts[1:])):join(a+"-"+tag,b+"-"+tag,[.077,.049,.036,.027][i],[.051,.032,.026,.022][i],"cream" if i<2 else "shade","fleece" if i<2 else "short-hair")
            f="hoof-"+tag;x,y,z=k.frame(f)[0];k.bead(f,f,"ink","hoof-horn",(x+.014,y-.009,z),(.048,.022,.034))
    join("tail-1","tail-2",.047,.042,"cream","fleece")
    k.bead("bob","tail-2","cream","fleece",(-.13,-.04,0),(.048,.071,.050))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A flock of cream wool curls sits above a charcoal face and four dark feet.","Cremefarbene Wolllocken sitzen über dunklem Gesicht und vier dunklen Füßen.")
    details=pick(text("Eight overlapping wool curls.","Acht überlappende Wolllocken."),text("Six fleece curls.","Sechs Wolllocken."),text("Four wool puffs.","Vier Wollpolster."),text("Three large wool puffs.","Drei große Wollpolster."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
