"""🎨 A cherry accordion stands in its open case, with golden pleats and a row of ivory keys."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-accordion",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("case-bottom","case","shade","case-tolex",0,.010,.008,.250,.010,.125)
    box("case-back","case","shade","case-tolex",0,.256,.127,.247,.245,.010)
    for j,x in enumerate([-.241,.241]):box("end-"+str(j),"case","shade","case-tolex",x,.257,.012,.009,.249,.121)
    box("top","case","shade","case-tolex",0,.504,.011,.25,.006,.123)
    box("lid","lid","shade","case-tolex",0,.012,-.370,.25,.012,.250)
    box("plush","lid","grass","case-plush",0,.026,-.370,.235,.002,.232)
    k.rope("handle","handle","sunflower","leather",(-.057,.531,.011),(.060,.531,.011),.013,.013)
    box("treble","treble","cherry","celluloid",-.126,.255,0,.052,.223,.090)
    box("bass","bass","cherry","celluloid",.119,.255,0,.072,.213,.093)
    for i,x in enumerate([-.059,-.029,.001,.031]):
        f="bellows-"+str(i+1)
        box(f,f,"shade","bellows-card",x,.257,0,.016,.202,.084)
        box(f+"-fold",f,"sunflower","bellows-card",x,.257,0,.005,.208,.091)
    n=pick(24,18,12,7)
    for i in range(n):
        y=.050+(.405/(n-1))*i
        box("key-"+str(i),"treble","cream","key-plastic",-.187,y,-.040,.021,.185/n,.056)
        if i%7 in (0,1,3,4,5):box("sharp-"+str(i),"treble","ink","key-plastic",-.199,y+.171/n,-.017,.017,.089/n,.026)
    for row in range(pick(3,3,2,1)):
        for j in range(pick(9,7,5,4)):k.bead("button-"+str(row)+str(j),"bass","cream","key-plastic",(.09+row*.026,.105+j*.036,-.097),(.006,.006,.005))
    if scale<=200:
        k.carried()
        k.finish()
    story=text("A cherry accordion stands in its open case, with golden pleats and a row of ivory keys.","Ein rotes Akkordeon steht im offenen Koffer, mit goldenen Falten und einer Reihe elfenbeinfarbener Tasten.")
    details=pick(text("Twenty-four key groups and three bass rows.","Vierundzwanzig Tastengruppen und drei Bassreihen."),text("Eighteen key groups.","Achtzehn Tastengruppen."),text("Twelve key groups.","Zwölf Tastengruppen."),text("Seven broad keys.","Sieben breite Tasten."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
