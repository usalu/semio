"""🖋️ Swept horns, a pointed beard and cloven feet give the goat its alert profile."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["short-coat","bare-skin","horn","bone","suspensory-tissue"]
NOTES=text(*["Swept horns, a pointed beard and cloven feet give the goat its alert profile.","Rückwärts gebogene Hörner, Spitzbart und gespaltene Hufe formen das wachsame Ziegenprofil."])
DECISIONS=bilingual_decisions([["Ridged horns, muzzle stripe and split hooves.","Gerillte Hörner, Maulstreifen und gespaltene Hufe."],["Swept horn pairs and separate beard.","Geschwungenes Hornpaar und eigener Bart."],["Dark horn arcs and strong ankle silhouettes.","Dunkle Hornbögen und deutliche Fesselkonturen."],["Horn, beard and foot silhouettes.","Horn-, Bart- und Hufsilhouetten."]],["Swept horns, a pointed beard and cloven feet give the goat its alert profile.","Rückwärts gebogene Hörner, Spitzbart und gespaltene Hufe formen das wachsame Ziegenprofil."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rump pelvis W x/1.76 0 -107,2,0,068,082 -040,-026,0,125,133 140,-034,0,151,145 285,-030,0,146,148
all barrel lumbar W x/1.77 0 145,-041,0,138,143 315,-051,0,149,164 505,-052,0,146,168 685,-034,0,131,136 738,-015,0,090,105
all chest thorax W x/1.65 0 515,-033,0,124,145 646,-016,0,138,129 728,-028,0,109,102
all scruff neck W x/1.65 0 657,010,0,112,095 766,072,0,094,073 900,181,0,075,063 994,247,0,052,056
all cheek head W x/1.67 0 943,245,0,069,063 1000,255,0,081,074 1068,224,0,068,063 1152,181,0,041,042
all snout jaw K x/1.76 1 1092,184,0,041,040 1150,172,0,039,044 1174,172,0,025,032
all beard jaw K y/1.52 0 1052,045,0,009,009 1068,112,0,030,022 1085,175,0,039,026
50/100 mantle thorax L x/1.63 0 553,056,0,049,121 651,058,0,064,121 718,045,0,051,081
50/100/200 dorsal lumbar K x/1.63 0 155,089,0,022,038 347,100,0,025,052 576,091,0,018,031
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    L=k.lift[1]
    for tag in ("ff","fn","hf","hn"):
        fore=tag[0]=="f";side=1 if tag[1]=="f" else -1
        segs=[("scapula",.18,.063,.046),("humerus",.17,.047,.034),("forearm",.22,.034,.022),("metacarpus",.17,.023,.020)] if fore else [("thigh",.228,.065,.044),("shank",.245,.046,.026),("metatarsus",.18,.026,.021)]
        for j,(at,h,r,t) in enumerate(segs):
            b=at+"-"+tag;k.limb(f"shin-{tag}-{j}",b,"black" if side<0 or j==2 else "white",[(0,0,0,r,r*.79),(h*.43,0,0,r*.91,r*.77),(h,0,0,t,t*.84)],e=1.72,z=(side*.12,j*.01,L*.51),material=M[0])
        b="hoof-"+tag;x,y,z=k.frames[b]["o"]
        k.loft("hoof-"+tag,b,"black","y",[(x+.025,L-.639,z,.045,.025),(x+.019,L-.605,z,.043,.027),(x,L-.555,z,.024,.021)],e=2.35,z=(z+.04,x+.07,.11),material=M[2])
    for tag,sign in (("n",-1),("f",1)):
        z=.048*sign
        k.loft("horn-"+tag,"head","black","x",[(.823,L+.447,z*1.72,.003,.003),(.883,L+.423,z*1.63,.020,.014),(.941,L+.391,z*1.37,.029,.021),(.981,L+.320,z,.032,.024)],e=1.63,z=(z+.1,1.04,L+.45),material=M[2])
        k.cone("ear-"+tag,"ear-"+tag,"white",(1.008,L+.261,z),(.946,L+.321,.156*sign),.034,.010,z=(.16,1.09,L+.36),material=M[0])
        if s!="500":
            k.cone("eye-"+tag,"head","black",(1.028,L+.265,.067*sign),(1.041,L+.267,.068*sign),.010,.007,z=(.17,1.18,L+.45),material=M[1])
        if s=="50":
            for j in range(3):
                x=.906+j*.017;y=L+.406-j*.016
                k.cone(f"ring-{tag}-{j}","head","white",(x,y-.008,z*1.54),(x+.012,y+.006,z*1.55),.004,.003,z=(.18,1.19,L+.46),material=M[2])
    k.limb("tail-root","tail-1","black",[(0,0,0,.026,.026),(.082,0,0,.029,.028)],e=1.7,z=(.13,.02,L+.18),material=M[0])
    k.limb("tail-flag","tail-2","white",[(0,0,0,.028,.027),(.055,0,0,.038,.030),(.119,0,0,.005,.005)],e=1.55,z=(.15,.06,L+.3),material=M[0])
def draw(a,s):
    figure(Kit("goat",a,None),s)
def model(m,s):
    figure(Kit("goat",None,m),s)
