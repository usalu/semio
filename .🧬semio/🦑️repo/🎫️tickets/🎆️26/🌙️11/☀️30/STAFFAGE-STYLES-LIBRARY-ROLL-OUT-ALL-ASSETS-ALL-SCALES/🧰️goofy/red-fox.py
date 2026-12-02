"""🌿 A scarlet fox has dark stockings, pointed ears and a cream-tipped brush."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🐕️animals/red-fox",scale,pen={50:.07,100:.05,200:.031,500:.021}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.egg("torso","lumbar","cherry","red-fur","x",[(-.061,-.021,.067,.059),(.022,-.018,.103,.069),(.205,-.038,.106,.073),(.345,-.035,.10,.069),(.440,-.008,.074,.054)])
    join("neck","head",.072,.053,"cherry","red-fur")
    k.egg("face","head","cherry","red-fur","x",[(.461,.105,.056,.055),(.521,.115,.068,.066),(.572,.099,.042,.044),(.648,.068,.018,.021)])
    k.bead("button","jaw","ink","dark-fur",(.649,.070,0),(.016,.017,.024))
    for sg,side in [(-1,"n"),(1,"f")]:
        k.rope("ear-"+side,"ear-"+side,"cherry","red-fur",(.519,.144,sg*.033),(.505,.222,sg*.046),.030,.0035)
        k.bead("eye-"+side,"head","ink","dark-fur",(.555,.115,sg*.045),(.013,.014,.008))
        k.bead("ruff-"+side,"head","cream","red-fur",(.513,.077,sg*.041),(.051,pick(.034,.031,.029,.026),.025))
        if scale<=100:k.bead("ear-dark-"+side,"ear-"+side,"ink","dark-fur",(.512,.177,sg*.042),(.009,.027,.014))
        for tag,parts in [("h"+side,("thigh","shank","metatarsus","paw")),("f"+side,("humerus","forearm","metacarpus","paw"))]:
            for j,(a,b) in enumerate(zip(parts,parts[1:])):join(a+"-"+tag,b+"-"+tag,[.047,.031,.020][j],[.030,.020,.013][j],"cherry" if j<2 else "ink","red-fur" if j<2 else "dark-fur")
            f="paw-"+tag;x,y,z=k.frame(f)[0]
            k.bead(f,f,"ink","dark-fur",(x+.013,y-.013,z),(.032,.021,.020))
    join("tail-1","tail-2",.040,.054,"cherry","red-fur")
    join("tail-2","tail-3",.062,.056,"cherry","red-fur")
    k.rope("brush-tip","tail-3","cream","red-fur",(-.282,-.059,0),(-.429,-.078,0),.059,.018)
    if scale <= 200:
        k.carried()
        k.finish()
    story=text("A scarlet fox has dark stockings, pointed ears and a cream-tipped brush.","Ein scharlachroter Fuchs trägt dunkle Strümpfe, spitze Ohren und eine helle Rutenspitze.")
    details=pick(text("Dark ear insets and full cheek ruffs.","Dunkle Ohreinsätze und breite Backenbärte."),text("Slender cheek patches and ear insets.","Schmale Wangenflecken und Ohreinsätze."),text("Plain ears and compact cheeks.","Glatte Ohren und kompakte Wangen."),text("Small cream cheeks and a white brush tip.","Kleine helle Wangen und weiße Rutenspitze."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
