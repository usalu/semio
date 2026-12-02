"""🏚️ Two stickered layers of salvaged rafters with birdsmouths, plumb cuts and lifting straps."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-67-study"
def rafters(s,mouth,holes,chip,grain):
    f=Fig("reclaimed-rafter-bundle","🧱️components/reclaimed-rafter-bundle",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for name,x in [("a",.95),("b",3.55)]:
        box("timber-bearer-"+name,"bearer-"+name,x-.05,x+.05,0,.100,-.500,.500,"burnt-orange-flat","yard-softwood",1.04)
        box("sticker-"+name,"bundle",x-.025,x+.025,.260,.290,-.400,.400,"cream","yard-softwood",1.07)
    for layer,y in enumerate([.100,.290]):
        for j,z in enumerate([-.3025,-.1975,-.0925,.0125,.1175,.2225]):
            b="rafter" if layer==1 and j==5 else "bundle"
            lo=.019 if (j+layer)%2 else 0
            tip=4.5-(.019 if (j+layer)%2==0 else 0)
            outline=[(lo,y),(.710,y),(.710+mouth,y+.038),(.823,y),(3.675,y),(3.675+mouth,y+.038),(3.788,y),(tip-.113,y),(tip,y+.160),(.115+lo,y+.160)]
            if chip and j==0:outline[-2:-2]=[(tip-.031,y+.115),(tip-.020,y+.119)]
            f.slab("pine-rafter-"+str(layer)+str(j),b,outline,z,z+.080,"mustard-flat" if j%3 else "burnt-orange-flat","reclaimed-softwood",1.12+layer*.01)
            if j in [0,5] and layer:
                for i,x in enumerate(holes):f.orb("nail-"+str(j)+"-"+str(i),b,(x,y+.160,z+.025),(.004,.001,.004),"brown-black","reclaimed-softwood",1.19)
    for j,(x,w,col,mat) in enumerate([(.45,.016,"teal-flat","polyester-strap"),(4.05,.016,"teal-flat","polyester-strap"),(1.15,.020,"burnt-orange-flat","polyester-sling"),(3.35,.020,"burnt-orange-flat","polyester-sling")]):
        wide=.333 if j>=2 else .304
        for k,z in enumerate([-wide,wide-.006]):box("binding-side-"+str(j)+str(k),"bundle",x-w,x+w,.087 if j>=2 else .099,.469 if j>=2 else .451,z,z+.006,col,mat,1.19)
        box("binding-upper-"+str(j),"bundle",x-w,x+w,.451,.480 if j>=2 else .453,-wide,wide,col,mat,1.20)
        box("binding-lower-"+str(j),"bundle",x-w,x+w,.071 if j>=2 else .098,.101,-wide,wide,col,mat,1.09)
        if j<2:box("buckle-"+str(j),"bundle",x-.022,x+.022,.453,.466,-.054,-.002,"cream","galvanised-steel",1.21)
    f.path("sling-a-leg","sling-a",[(1.15,.4583,0,.015),(3.25,.4583,0,.015)],"burnt-orange-flat","polyester-sling",1.22)
    f.path("sling-b-leg","sling-b",[(3.35,.4883,0,.015),(1.275,.4883,0,.015)],"burnt-orange-flat","polyester-sling",1.23)
    for j,(x,z) in enumerate(grain):f.path("old-paint-"+str(j),"bundle",[(x,.451,z,.002),(x+.135,.451,z+.009,.002)],"cream","reclaimed-softwood",1.17)
    ch=decisions(("Twelve salvaged rafters with plumb cuts and two bearings per piece.","Zwölf geborgene Sparren mit Lotschnitten und zwei Auflagern je Holz."),("One upper rafter can leave the strapped pack. The flat sling legs lie across the top.","Ein oberer Sparren kann das geschnürte Paket verlassen. Die flachen Hebeschlingen liegen obenauf."),(f"{len(holes)} visible nail marks per outer top rafter.",f"{len(holes)} sichtbare Nagelmarken je äußerem Sparren der oberen Lage."),("Individual wood fibres are omitted.","Einzelne Holzfasern entfallen."))
    f.write(ch,ch,{"en":"Bundle of reclaimed roof rafters.","de":"Bündel wiedergewonnener Dachsparren."} if s==50 else None)
if __name__=="__main__":
    rafters(50,.052,[.320,.687,1.048,1.402,1.775,2.139,2.490,2.852,3.223,3.579,3.934],True,[(.382,-.261),(2.18,-.052),(3.76,.152)])
    rafters(100,.053,[.320,1.048,1.775,2.490,3.223,3.934],True,[(.389,-.259),(3.75,.152)])
    rafters(200,.056,[.320,1.775,3.223],False,[(.397,-.257)])
    rafters(500,.061,[],False,[])
