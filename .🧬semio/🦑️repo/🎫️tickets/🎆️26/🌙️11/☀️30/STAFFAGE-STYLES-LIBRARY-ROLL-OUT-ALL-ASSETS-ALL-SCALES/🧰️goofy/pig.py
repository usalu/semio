"""🌿 A round red pig balances a pale snout disc on four small split hooves."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🐕️animals/pig",scale,pen={50:.07,100:.051,200:.034,500:.023}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.egg("barrel","lumbar","cherry","pig-skin","x",[(-.13,-.028,.105,.113),(-.029,-.021,.18,.153),(.24,-.047,.204,.163),(.51,-.036,.19,.157),(.74,-.023,.139,.129)])
    k.egg("face","head","cherry","pig-skin","x",[(.67,-.004,.118,.111),(.85,.002,.122,.109),(1.04,-.060,.073,.069)])
    k.bead("snout","jaw","cream","pig-skin",(1.057,-.054,0),(.059,.073,.075))
    for sg,side in [(-1,"n"),(1,"f")]:
        k.bead("nostril-"+side,"jaw","ink","pig-skin",(1.109,-.051,sg*.029),(.009,.013,.012))
        k.bead("eye-"+side,"head","ink","pig-skin",(.940,.034,sg*.087),(.018,.021,.014))
        k.rope("ear-"+side,"ear-"+side,"cherry","pig-skin",(.909,.079,sg*.057),(.878,.174,sg*.118),.052,.012)
        for tag,parts in [("h"+side,("thigh","shank","metatarsus","hoof")),("f"+side,("humerus","forearm","metacarpus","hoof"))]:
            for i,(a,b) in enumerate(zip(parts,parts[1:])):join(a+"-"+tag,b+"-"+tag,[.092,.056,.038][i],[.058,.039,.028][i],"cherry","pig-skin")
            f="hoof-"+tag;x,y,z=k.frame(f)[0]
            k.egg(f,f,"shade","horn","y",[(y-.075,x+.013,.045,.032),(y-.052,x+.013,.048,.036),(y+.018,x,.031,.026)],cz=z)
            if scale<=100:k.bead(f+"-split",f,"ink","horn",(x+.052,y-.057,z),(.009,.012,.005))
    k.rope("tail-root","tail-1","cherry","pig-skin",(-.095,.079,0),(-.152,.125,0),.026,.018)
    for j,(a,b) in enumerate(zip([(-.15,.124,0),(-.177,.153,0),(-.158,.173,0),(-.136,.16,0)],[(-.177,.153,0),(-.158,.173,0),(-.136,.16,0),(-.147,.142,0)])):
        k.rope("curl-"+str(j),"tail-2","cherry","pig-skin",a,b,pick(.011,.013,.015,.017),.010)
    if scale <= 500:
        k.carried()
        k.finish()
    story=text("A round red pig balances a pale snout disc on four small split hooves.","Ein rundes rotes Schwein trägt eine helle Rüsselscheibe und vier kleine Paarhufe.")
    details=pick(text("Split hoof marks and a fine curl.","Hufspalten und eine feine Locke."),text("Split marks and a round curl.","Hufspalten und eine runde Locke."),text("Plain hoof blocks.","Einfache Hufblöcke."),text("A stout tail curl and plain hooves.","Kräftiger Ringelschwanz und glatte Hufe."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
