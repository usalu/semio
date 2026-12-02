"""🎨 An alert roe buck balances a forked golden crown above large ears and fine legs."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🐕️animals/roe-deer",scale,pen={50:.07,100:.05,200:.034,500:.023}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.egg("body","lumbar","shade","summer-coat","x",[(-.10,-.01,.077,.072),(.015,-.015,.116,.087),(.23,-.025,.126,.093),(.43,-.033,.147,.094),(.57,-.025,.092,.073)])
    k.bead("mirror","pelvis","cream","white-coat",(-.069,.022,0),(.055,.078,.075))
    join("neck","head",.099,.070,"shade","summer-coat")
    k.egg("cheek","head","shade","summer-coat","x",[(.707,.188,.064,.053),(.770,.207,.079,.070),(.837,.191,.058,.054),(.931,.167,.031,.034)])
    k.bead("nose","jaw","ink","bare-skin",(.934,.165,0),(.020,.022,.035))
    for side,sg in [("n",-1),("f",1)]:
        k.bead("eye-"+side,"head","ink","bare-skin",(.816,.222,sg*.053),(.023,.024,.016))
        k.rope("ear-"+side,"ear-"+side,"shade","summer-coat",(.767,.232,sg*.026),(.716,.291,sg*.091),.031,.010)
        k.rope("beam-"+side,"head","sunflower","antler-bone",(.766,.247,sg*.029),(.739,.404,sg*.058),.018,.005)
        k.rope("tine-"+side,"head","sunflower","antler-bone",(.754,.319,sg*.044),(.792,.378,sg*.065),.012,.003)
        if scale<=100:k.rope("rear-tine-"+side,"head","sunflower","antler-bone",(.744,.353,sg*.052),(.710,.389,sg*.071),pick(.010,.012,.014,.014),.003)
        for tag,parts in [("h"+side,("thigh","shank","cannon","hoof")),("f"+side,("humerus","forearm","cannon","hoof"))]:
            for i,(a,b) in enumerate(zip(parts,parts[1:])):join(a+"-"+tag,b+"-"+tag,[.053,.032,.021][i],[.031,.021,.015][i],"shade","summer-coat")
            f="hoof-"+tag;x,y,z=k.frame(f)[0]
            k.egg(f,f,"ink","hoof-horn","y",[(y-.076,x+.013,.039,.024),(y-.048,x+.009,.039,.024),(y+.012,x,.019,.016)],cz=z)
    if scale==50:k.bead("chin","jaw","cream","white-coat",(.870,.144,0),(.052,.021,.032))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("An alert roe buck balances a forked golden crown above large ears and fine legs.","Ein wacher Rehbock trägt eine gegabelte goldene Krone über großen Ohren und feinen Läufen.")
    details=pick(text("Three antler points and a pale chin.","Drei Geweihspitzen und helles Kinn."),text("Three rounded antler points.","Drei runde Geweihspitzen."),text("Two antler points per side.","Zwei Geweihspitzen pro Seite."),text("A simple fork above the ears.","Eine einfache Gabel über den Ohren."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
