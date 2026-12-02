"""🖋️ Long ropes of willow foliage hang from an arching, forked scaffold."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["willow-bark","willow-leaf","willow-wood"]
NOTES=text(*["Long ropes of willow foliage hang from an arching, forked scaffold.","Lange Weidenlaubstränge hängen von einem gebogenen gegabelten Astgerüst."])
DECISIONS=bilingual_decisions([["Close hanging twigs with pointed leaves.","Dichte Hängezweige mit spitzen Blättern."],["Twelve open willow curtains.","Zwölf offene Weidenvorhänge."],["Eight overlapping pendant curtains.","Acht überlappende hängende Vorhänge."],["Six broad pendant fans.","Sechs breite hängende Fächer."]],["Long ropes of willow foliage hang from an arching, forked scaffold.","Lange Weidenlaubstränge hängen von einem gebogenen gegabelten Astgerüst."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all basal root-plate K y/1.76 0 0,0,0,710,620 0,350,0,435,403
all lower trunk-1 W y/1.8 0 0,250,0,470,426 -60,2250,0,395,362
all neck trunk-2 K y/1.75 0 -60,2100,0,410,365 -90,3750,0,420,360
all crest cap-w W y/1.75 1 -2250,8650,90,2070,2410 -2310,10040,80,3100,3390 -1990,10740,60,2050,2290 -1660,11094,50,451,460
all crest-east cap-e W y/1.78 1 2110,8470,-130,2050,2830 2600,9750,-140,3020,3300 2250,10650,-110,1820,2100 1970,10980,-50,440,503
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    skirts=[("w4",-6.52,0,1.58,2.38,1.07,8.52),("e4",6.39,.13,1.61,2.42,.97,8.45),("w2",-2.84,-4.75,2.65,2.19,1.43,9.34),("e2",2.57,4.62,2.66,2.34,1.18,9.50),("w3",-4.93,3.54,2.26,2.44,1.09,9.17),("e3",4.87,-3.39,2.47,2.79,.93,9.20),("w1",-.79,4.34,2.19,2.46,1.45,8.94),("e1",.97,-4.58,2.13,2.23,1.57,8.83),("w4",-5.61,-2.62,1.85,1.82,1.16,8.41),("e4",5.55,2.89,1.96,1.80,1.29,8.49),("w2",-2.67,4.98,2.31,1.89,1.53,9.40),("e2",2.51,-4.92,2.29,1.91,1.67,9.34)]
    for tag,side in (("w",-1),("e",1)):
        a="limb-"+tag+"-a";b="limb-"+tag+"-b";c="limb-"+tag+"-c"
        k.cone("rise-"+tag,a,"black",tuple(k.frames[a]["o"]),tuple(k.frames[b]["o"]),.41,.27,z=(.33,side*1.5,7.8),material=M[0])
        k.cone("arch-"+tag,b,"black",tuple(k.frames[b]["o"]),tuple(k.frames[c]["o"]),.27,.17,z=(.25,side*4,9.9),material=M[0])
        k.cone("fall-"+tag,c,"black",tuple(k.frames[c]["o"]),(side*6.66,8.35,0),.18,.06,z=(.23,side*6.7,9.9),material=M[2])
    for i,(tag,x,z,w,d,lo,hi) in enumerate(skirts[:{"50":12,"100":12,"200":8,"500":6}[s]]):
        f="curt-"+tag
        k.loft(f"veil-{i}",f,"white" if i%3 else "black","y",[(x,lo,z,w*.11,d*.10),(x,lo+1.57,z,w*.54,d*.48),(x,(lo+hi)*.54,z,w*.81,d*.80),(x,hi-.72,z,w,d),(x*.89,hi+.27,z*.87,w*.56,d*.61)],e=1.53,z=(z+d,x+w,hi+.27),material=M[1])
        for j in range({"50":6,"100":3,"200":2,"500":1}[s]):
            frac=(j+1)/({"50":7,"100":4,"200":3,"500":2}[s]);cx=x+(frac-.5)*w*1.45;cz=z+d*.57
            k.cone(f"switch-{i}-{j}",f,"black",(cx,hi-.65,cz),(cx+.07,lo+.18+(j%3)*.21,cz+.10),.063,.008,z=(z+d+.04,x+w+.04,hi+.31),material=M[1])
def draw(a,s):
    figure(Kit("weeping-willow",a,None),s)
def model(m,s):
    figure(Kit("weeping-willow",None,m),s)
