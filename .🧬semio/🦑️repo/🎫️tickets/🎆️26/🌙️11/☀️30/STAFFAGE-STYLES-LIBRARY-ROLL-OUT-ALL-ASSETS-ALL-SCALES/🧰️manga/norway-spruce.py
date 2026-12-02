"""🖋️ Long pendant boughs shingle the narrow spruce spire."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["spruce-bark","spruce-bark-young","spruce-needles-sun","spruce-needles-shade","spruce-wood"]
NOTES=text(*["Long pendant boughs shingle the narrow spruce spire.","Lange hängende Äste staffeln sich zur schmalen Fichtenspitze."])
DECISIONS=bilingual_decisions([["Fifteen skirts and forked lower sprays.","Fünfzehn Kränze mit gegabelten unteren Zweigen."],["Eleven overlapping branch skirts.","Elf überlappende Astkränze."],["Seven stepped crowns.","Sieben gestufte Kronen."],["Four major shelves and a single spire.","Vier breite Stufen und eine Spitze."]],["Long pendant boughs shingle the narrow spruce spire.","Lange hängende Äste staffeln sich zur schmalen Fichtenspitze."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot trunk-1 K y/1.8 0 0,0,0,600,550 0,720,0,400,380 60,6600,0,290,260
all tip leader W y/1.55 2 0,26800,0,740,720 30,28750,0,420,340 0,30000,0,18,20
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    skirts={
        "50":[(1,2.95,4.24,6.80,4.22,3.69),(2,4.63,6.17,8.52,4.12,3.56),(3,6.64,8.06,10.36,3.88,3.51),(4,8.64,10.04,12.10,3.74,3.28),(5,10.60,11.86,14.02,3.45,3.18),(6,12.47,13.70,15.92,3.17,2.95),(7,14.41,15.59,17.81,2.97,2.64),(8,16.22,17.35,19.51,2.69,2.43),(9,18.19,19.11,21.5,2.35,2.20),(10,19.92,20.78,23.01,2.06,1.90),(11,21.52,22.43,24.38,1.84,1.61),(12,23.21,24.04,25.89,1.50,1.44),(13,24.81,25.5,27.12,1.29,1.16),(14,26.41,26.96,28.22,1.01,.92),(15,27.65,28.13,29.3,.73,.60)],
        "100":[(1,2.92,4.35,7.59,4.20,3.70),(3,5.96,7.75,10.8,3.97,3.53),(4,8.62,10.0,12.80,3.75,3.38),(5,10.69,11.94,15.08,3.47,3.13),(7,13.57,15.52,18.64,3.08,2.77),(8,16.24,17.42,20.48,2.61,2.48),(10,18.89,20.68,23.59,2.21,2.03),(11,21.30,22.51,25.08,1.83,1.64),(12,23.23,24.1,26.33,1.55,1.43),(14,25.63,26.83,28.43,1.09,1.01),(15,27.62,28.2,29.48,.69,.65)],
        "200":[(1,2.88,4.35,9.0,4.21,3.7),(3,6.45,8.31,13.50,3.92,3.55),(6,10.90,13.3,18.51,3.41,3.12),(8,15.31,17.45,22.06,2.77,2.51),(10,19.10,20.95,24.88,2.14,1.99),(12,22.62,24.14,27.68,1.58,1.44),(14,25.98,27.05,29.37,1.10,.99)],
        "500":[(1,2.85,4.33,13.56,4.21,3.70),(5,9.71,12.0,20.74,3.54,3.24),(9,16.82,19.15,26.25,2.44,2.25),(13,23.75,25.67,29.58,1.31,1.17)]}
    for i,low,mid,high,w,d in skirts[s]:
        b=f"whorl-{i:02}";x=.055 if i%2 else -.035
        k.loft(f"eave-{i}",b,"black","y",[(x,low,-.02,w*.76,d*.73),(x,low+.35,0,w,d),(x,mid+.44,0,w*.51,d*.54)],e=1.57,z=(d,w,mid),material=M[3])
        k.loft(f"bough-{i}",b,"white","y",[(x,low+.36,0,w*.97,d*.97),(x-.08,mid+.21,.06,w*.75,d*.70),(0,high,0,.045,.045)],e=1.57,z=(d+.04,w+.05,high),material=M[2])
        if s=="50" and i<8:
            for tag,side in (("w",-1),("e",1)):
                k.cone(f"sprig-{tag}-{i}",f"spray-{tag}-{i:02}","black",(side*w*.65,mid+.25,.32*d),(side*w*.94,low-.17,.17*d),.14,.015,z=(d+.08,w+.1,high+.04),material=M[3])
def draw(a,s):
    figure(Kit("norway-spruce",a,None),s)
def model(m,s):
    figure(Kit("norway-spruce",None,m),s)
