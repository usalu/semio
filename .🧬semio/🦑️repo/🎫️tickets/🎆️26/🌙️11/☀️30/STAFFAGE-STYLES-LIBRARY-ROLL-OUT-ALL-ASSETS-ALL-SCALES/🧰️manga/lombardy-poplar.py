"""🖋️ A tall Lombardy poplar carries narrow ascending boughs, producing an irregular column with a pointed crest."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["poplar-bark","poplar-leaf","poplar-wood"]
NOTES=text(*["A tall Lombardy poplar carries narrow ascending boughs, producing an irregular column with a pointed crest.","Eine hohe Pyramidenpappel trägt schmale aufstrebende Äste und bildet eine unregelmäßige Säule mit spitzem Wipfel."])
DECISIONS=bilingual_decisions([["Ascending twigs and stepped groups of foliage.","Aufstrebende Zweige und gestufte Blattgruppen."],["Tall overlapping lobes flank the pale bole.","Hohe überlappende Lappen flankieren den hellen Stamm."],["A narrow column of ascending masses.","Eine schmale Säule aus aufstrebenden Blattmassen."],["An irregular pointed column on one slim foot.","Eine unregelmäßige spitze Säule auf schlankem Fuß."]],["A tall Lombardy poplar carries narrow ascending boughs, producing an irregular column with a pointed crest.","Eine hohe Pyramidenpappel trägt schmale aufstrebende Äste und bildet eine unregelmäßige Säule mit spitzem Wipfel."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,470,420 0,440,0,320,290
all trunk trunk-1 W y/2 0 0,390,0,330,300 30,6350,20,230,220
all shaft trunk-2 K y/2 0 30,6250,20,240,220 -30,12350,0,170,160
all crest fol-top W y/1.82 1 20,18370,10,460,540 -20,20540,20,910,930 30,22640,10,750,730 20,24380,-10,410,420 -10,25800,0,25,25
50/100 score trunk-1 K y/1.57 0 150,410,140,150,130 140,6320,110,95,90
500 spire trunk-3 W y/1.86 1 0,2880,0,340,360 -20,4780,10,1430,1370 -10,7860,20,2230,2090 -30,11380,20,2150,2000 -30,15560,0,1730,1660 20,19770,0,1170,1090 20,22850,-10,580,610
500 ink trunk-4 K y/1.55 1 300,4610,530,490,590 830,7880,1000,1120,1050 830,11260,980,980,990 590,15430,670,760,760 340,19330,430,480,460 180,21860,210,230,220
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    if s=="500":return
    jets=[("1e",1.24,6.26,.32,.98,.84,3.54),("1w",-1.27,7.18,-.34,.97,.87,3.68),("1n",-.18,7.64,1.18,.88,.93,3.69),("1s",.24,8.52,-1.15,.85,.92,3.43),("2e",.69,9.23,1.03,1.06,.90,3.75),("2w",-.63,10.22,-1.05,.98,.93,3.76),("2n",-.93,10.65,.68,1.05,.96,3.74),("2s",.97,11.56,-.62,1.04,.92,3.38),("3e",.91,12.57,.48,.99,1.03,3.86),("3w",-.95,13.43,-.51,1.03,1.00,3.75),("3n",-.41,13.95,.87,.96,1.02,3.87),("3s",.40,14.88,-.85,.94,.98,3.85),("4e",.22,15.81,.77,1.02,.96,4.10),("4w",-.24,16.91,-.80,.96,.98,4.27),("4n",-.73,17.41,.24,.98,.90,4.18),("4s",.70,18.38,-.29,.88,.86,4.02)]
    for i,(tag,x,y,z,rx,rz,h) in enumerate(jets):
        if s=="200" and tag in ("2e","2n","3w","3s","4e","4n"):continue
        bone="fol-"+tag;br="br-"+tag
        if s=="50" or tag.startswith("1"):k.cone("twig-"+tag,br,"black",k.frames[br]["o"],(x,y+.16,z),.091,.028,z=0,material=M[2],role="body")
        k.loft("shaft-"+tag,bone,"black" if i%3==1 else "white","y",[(x*.69,y-1.11,z*.70,.31*rx,.30*rz),(x,y,z,rx,rz),(x*.95,y+.43*h,z*.95,.83*rx,.81*rz),(x*.82,y+.76*h,z*.81,.48*rx,.46*rz),(x*.63,y+h,z*.61,.10*rx,.12*rz)],e=1.77,z=(z+rz,x+rx,y+h),material=M[1])
        if s=="50" or (s=="100" and i%2==0):
            k.loft("crease-"+tag,bone,"white" if i%3==1 else "black","y",[(x+.19,y+.02*h,z+.24,.24*rx,.27*rz),(x+.25,y+.27*h,z+.32,.42*rx,.44*rz),(x+.13,y+.63*h,z+.21,.16*rx,.18*rz),(x,y+.79*h,z+.10,.035,.038)],e=1.4,z=(z+rz+.02,x+rx+.02,y+h+.02),material=M[1])
def draw(a,s):
    figure(Kit("lombardy-poplar",a,None),s)
def model(m,s):
    figure(Kit("lombardy-poplar",None,m),s)
