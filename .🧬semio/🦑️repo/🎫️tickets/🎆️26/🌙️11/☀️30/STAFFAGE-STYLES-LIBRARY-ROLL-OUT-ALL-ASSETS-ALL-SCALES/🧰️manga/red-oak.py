"""🖋️ Massive horizontal scaffold branches support the broad, uneven crown of a red oak."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["red-oak-bark","red-oak-bark-young","red-oak-leaf-sun","red-oak-leaf-shade","red-oak-wood"]
NOTES=text(*["Massive horizontal scaffold branches support the broad, uneven crown of a red oak.","Massive waagerechte Gerüstäste tragen die breite unregelmäßige Roteichenkrone."])
DECISIONS=bilingual_decisions([["Fourteen individually bound limbs with angular shadow lobes.","Vierzehn einzeln gebundene Äste mit kantigen Schattenlappen."],["Eleven ascending leaf terraces.","Elf aufsteigende Laubterrassen."],["Seven broad plateaus and a high crown.","Sieben breite Plateaus und eine hohe Krone."],["Four spreading shelf crowns and a cap.","Vier ausgreifende Kronenstufen und eine Kuppe."]],["Massive horizontal scaffold branches support the broad, uneven crown of a red oak.","Massive waagerechte Gerüstäste tragen die breite unregelmäßige Roteichenkrone."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/1.6 0 0,0,0,910,810 0,500,0,590,560
all bole trunk W y/1.8 0 0,300,0,640,590 30,3550,0,480,420
all leader ld1 K y/1.7 0 30,3300,0,490,430 -30,8400,0,380,320 40,13200,0,220,210
all cap fol-top W y/1.65 2 -220,16120,100,1980,2010 30,18430,40,3920,3260 -200,20230,-90,2080,1940 -420,21100,-100,350,290
500 crown fol-l9 W y/1.7 2 120,7530,-140,3450,3410 260,11440,-40,7210,6430 -140,15460,10,6450,5640 -410,18560,100,3790,3180
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    tiers=[(1,5.78,5.92,1.54,3.57,3.29),(2,-4.67,6.21,3.94,4.36,3.71),(3,-1.54,6.57,-5.83,4.15,3.80),(4,1.82,7.84,5.57,4.01,3.54),(5,-5.58,8.78,-2.03,3.45,3.69),(6,4.53,10.02,-3.54,3.62,3.67),(7,-1.59,11.47,4.85,4.41,3.63),(8,-3.04,13.01,-3.87,3.75,3.40),(9,4.52,14.52,0,3.48,3.31),(10,-4,15.77,1.08,3.10,3.15),(11,1.32,16.78,-3.55,2.79,2.87),(12,1.91,17.90,2.41,2.75,2.60),(13,-2.37,18.67,-.78,2.47,2.33),(14,1.71,19.35,-.99,2.14,1.99)]
    keep={"50":range(1,15),"100":(1,2,3,4,5,6,7,9,10,12,13),"200":(1,2,3,4,6,9,10),"500":(1,2,3,4)}[s]
    for i,x,y,z,w,d in tiers:
        if i not in keep:continue
        a=f"l{i}-a";b=f"l{i}-b";f=f"fol-l{i}"
        ax,ay,az=k.frames[a]["o"];bx,by,bz=k.frames[b]["o"]
        k.cone(f"shoulder-{i}",a,"black",(ax,ay,az),(bx,by,bz),.38 if i<6 else .23,.19,z=(bz,bx,by),material=M[0])
        k.cone(f"wrist-{i}",b,"black",(bx,by,bz),(x,y,z),.19,.067,z=(z,x,y),material=M[1])
        height={"50":2.46,"100":2.75,"200":3.55,"500":4.05}[s]*(.69 if i>10 else 1)
        k.loft(f"shelf-{i}",f,"black","y",[(x,y-height*.71,z,w*.45,d*.40),(x,y-height*.31,z,w*.94,d*.95),(x,y+.32,z,w*.88,d*.87)],e=1.5,z=(z+d,x+w,y+.32),material=M[3])
        k.loft(f"roof-{i}",f,"white","y",[(x,y-height*.28,z,w*.94,d*.94),(x,y+.16,z,w,d),(x-.13,y+height*.61,z+.10,w*.77,d*.74),(x-.22,y+height,z+.17,w*.19,d*.21)],e=1.62,z=(z+d+.01,x+w+.01,y+height),material=M[2])
def draw(a,s):
    figure(Kit("red-oak",a,None),s)
def model(m,s):
    figure(Kit("red-oak",None,m),s)
