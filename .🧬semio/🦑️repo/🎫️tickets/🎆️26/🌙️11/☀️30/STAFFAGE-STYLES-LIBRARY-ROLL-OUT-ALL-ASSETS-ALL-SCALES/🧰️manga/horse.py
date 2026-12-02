"""🖋️ A warmblood’s arched neck, black mane and long diagonal face rise above slender cannon bones and dark hooves."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["short-coat","mane-tail-hair","hoof-horn","bare-skin","eye-surface","halter-webbing"]
NOTES=text(*["A warmblood’s arched neck, black mane and long diagonal face rise above slender cannon bones and dark hooves.","Ein gewölbter Hals mit schwarzer Mähne und langem schrägem Kopf steht über schlanken Röhrbeinen und dunklen Hufen."])
DECISIONS=bilingual_decisions([["Articulated legs, mane locks, eye, nostril and pasterns.","Gegliederte Beine, Mähnensträhnen, Auge, Nüster und Fesseln."],["Layered mane and articulated lower legs.","Geschichtete Mähne und gegliederte Unterbeine."],["Bold topline with long tapering legs.","Kräftige Oberlinie mit langen schlanken Beinen."],["Dark mane, tail, muzzle and hooves.","Dunkle Mähne, Schweif, Maul und Hufe."]],["A warmblood’s arched neck, black mane and long diagonal face rise above slender cannon bones and dark hooves.","Ein gewölbter Hals mit schwarzer Mähne und langem schrägem Kopf steht über schlanken Röhrbeinen und dunklen Hufen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rump pelvis W x/1.82 0 -283,-021,0,131,117 -184,-012,0,230,202 018,-044,0,295,250 268,-068,0,259,245 401,-082,0,219,218
all barrel lumbar W x/1.87 0 174,-067,0,250,231 382,-075,0,246,267 685,-102,0,240,301 923,-097,0,265,299 1150,-084,0,279,252
all chest thorax W x/1.79 0 893,-082,0,259,280 1114,-067,0,299,277 1305,-077,0,254,217 1400,-111,0,144,153
all crest-a neck-1 W x/1.68 0 1170,030,0,224,162 1322,094,0,232,140 1513,247,0,195,121 1652,401,0,136,097
all crest-b neck-2 W x/1.69 0 1495,257,0,156,132 1620,399,0,164,103 1748,535,0,128,085 1814,610,0,095,079
all poll neck-3 W x/1.68 0 1687,504,0,117,093 1823,642,0,129,084 1942,701,0,098,076
all cheek head W x/1.67 0 1838,680,0,086,076 1935,704,0,116,090 2048,633,0,107,083 2177,527,0,079,069 2288,452,0,065,058
all muzzle jaw K x/1.76 3 2220,479,0,063,060 2314,419,0,065,067 2361,405,0,047,051
all mane neck-2 K x/1.53 1 1240,260,-028,046,061 1430,396,-033,071,082 1650,585,-030,064,067 1835,738,-019,051,053 1928,792,-010,019,029
all dark-root tail-1 K x/1.58 1 -372,-034,0,079,073 -312,102,0,105,084 -230,146,0,075,072
all tail-mid tail-2 K y/1.74 1 -437,-290,0,084,068 -390,-138,0,089,076 -360,-030,0,080,073
all tail-low tail-3 K y/1.65 1 -477,-522,0,076,066 -435,-367,0,092,076 -420,-239,0,085,070
all brush tail-4 K y/1.59 1 -530,-827,0,024,029 -497,-706,0,061,058 -474,-528,0,081,067 -470,-475,0,077,064
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    L=k.lift[1]
    for tag in ("ff","fn","hf","hn"):
        fore=tag[0]=="f";sg=1 if tag[1]=="f" else -1
        segs=[("scapula",.49,.125,.088),("humerus",.33,.092,.063),("radius",.39,.064,.043),("cannon",.31,.044,.035),("pastern",.141,.041,.035)] if fore else [("thigh",.43,.137,.092),("shank",.44,.095,.052),("cannon",.36,.051,.035),("pastern",.14,.043,.035)]
        for j,(at,h,r,t) in enumerate(segs):
            b=at+"-"+tag;k.limb(f"limb-{tag}-{j}",b,"black" if sg<0 or j==3 else "white",[(0,0,0,r,r*.79),(h*.41,.004,0,r*.91,r*.79),(h,0,0,t,t*.86)],e=1.77,z=(sg*.25,.06*j,L*.5),material=M[0])
        b="hoof-"+tag;x,y,z=k.frames[b]["o"]
        k.loft("hoof-"+tag,b,"black","y",[(x+.025,L-1.312,z,.086,.051),(x+.014,L-1.263,z,.077,.050),(x-.013,L-1.211,z,.046,.039)],e=2.16,z=(z+.059,x+.12,.14),material=M[2])
    for tag,sg in (("n",-1),("f",1)):
        z=.048*sg
        k.loft("ear-"+tag,"ear-"+tag,"white","y",[(1.998,L+.765,z,.044,.037),(2.009,L+.835,z*1.25,.044,.033),(2.025,L+.902,z*1.50,.022,.020),(2.027,L+.934,z*1.55,.004,.004)],e=1.51,z=(z+.095,2.1,L+.94),material=M[0])
        if s!="500":
            k.cone("eye-"+tag,"head","black",(2.021,L+.696,.087*sg),(2.049,L+.691,.084*sg),.016,.011,z=(.16,2.4,L+.94),material=M[4])
            k.cone("nostril-"+tag,"jaw","white",(2.305,L+.434,.058*sg),(2.326,L+.423,.059*sg),.012,.009,z=(.17,2.41,L+.94),material=M[3])
    for j in range({"50":8,"100":5,"200":3,"500":0}[s]):
        t=j/max(1,{"50":7,"100":4,"200":2,"500":1}[s]);x=1.31+t*.52;y=L+.30+t*.42
        k.cone(f"lock-{j}","neck-2","black",(x,y,-.04),(x-.045,y-.105,-.099),.035,.004,z=(.16,2.42,L+.95),material=M[1])
def draw(a,s):
    figure(Kit("horse",a,None),s)
def model(m,s):
    figure(Kit("horse",None,m),s)
