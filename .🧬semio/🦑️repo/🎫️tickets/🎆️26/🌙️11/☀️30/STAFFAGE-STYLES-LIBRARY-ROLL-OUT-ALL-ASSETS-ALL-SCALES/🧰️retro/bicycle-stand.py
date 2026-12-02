"""🚲 Tubular Sheffield stand with continuous rounded shoulders and a welded crossbar."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-41-study"

def hoop(s,shoulder,wraps,weld):
    f=Fig("bicycle-stand","🪑️objects/bicycle-stand",s,pen={50:.019,100:.014,200:.010,500:.007}[s])
    steel="galv-steel"
    width=.0315 if s==500 else .024
    for side,sign in [("left",-1),("right",1)]:
        x=sign*.35085
        f.stack("grounded-post-"+side,"leg-"+side,[(0,x,.024,width,2),(.59585,x,.024,width,2)],"teal-flat",steel,2.01)
        f.path("round-shoulder-"+side,"bend-"+side,[(sign*x,y,0,.024) for x,y in shoulder],"teal-flat",steel,2.12,slender=True)
        for k,(lo,hi) in enumerate(wraps):
            f.stack("reflective-band-"+side+str(k),"leg-"+side,[(lo,x,.02415,.02415,2),(hi,x,.02415,.02415,2)],"mustard-flat",steel,2.22)
        if weld:
            f.stack("weld-collar-"+side,"leg-"+side,[(.379,x,.0242,.0242,2),(.388,x,.0242,.0242,2)],"burnt-orange-flat",steel,2.17)
    f.path("crown-rail","top-rail",[(-.17085,.77585,0,.024),(.17085,.77585,0,.024)],"mustard-flat",steel,2.16,slender=True)
    f.path("locking-bar","crossbar",[(-.35085,.400,0,.024),(.35085,.400,0,.024)],"burnt-orange-flat",steel,2.15,slender=True)
    ch=decisions(("Rounded cycle-parking hoop with straight central locking bar.","Fahrradbügel mit gerundeten Schultern und geradem Zwischenholm."),("Two sunk teal uprights turn into a short mustard crown.","Zwei eingelassene petrolfarbene Pfosten gehen in einen kurzen senffarbenen Scheitel über."),(f"{len(wraps)} visibility bands per upright.",f"{len(wraps)} Markierungsbänder je Pfosten."),("Small galvanising crystals are omitted.","Kleine Zinkkristalle entfallen."))
    f.write(ch,ch,{"en":"Retro Sheffield cycle stand with a locking bar.","de":"Retro-Fahrradbügel mit Zwischenholm."} if s==50 else None)

if __name__=="__main__":
    hoop(50,[(.35085,.59585),(.3474,.6310),(.3371,.6647),(.3205,.6959),(.2981,.7231),(.2709,.7456),(.2397,.7621),(.2059,.7724),(.17085,.77585)],[(.096,.111),(.128,.143)],True)
    hoop(100,[(.35085,.59585),(.3447,.6424),(.3267,.6858),(.2981,.7231),(.2609,.7517),(.2174,.7697),(.17085,.77585)],[(.105,.129)],True)
    hoop(200,[(.35085,.59585),(.3371,.6647),(.2981,.7231),(.2397,.7621),(.17085,.77585)],[(.106,.133)],False)
    hoop(500,[(.35085,.59585),(.3267,.6858),(.2609,.7517),(.17085,.77585)],[],False)
