"""🖋️ A Holstein’s angular hips, capacious udder and ink-black patches distinguish its broad white barrel."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["white-hair","black-hair","bare-skin","claw-horn","bone"]
NOTES=text(*["A Holstein’s angular hips, capacious udder and ink-black patches distinguish its broad white barrel.","Kantige Hüften, großes Euter und schwarze Flecken kennzeichnen den breiten weißen Holsteinrumpf."])
DECISIONS=bilingual_decisions([["Four teats, split claws and crisp coat patches.","Vier Zitzen, geteilte Klauen und klare Fellflecken."],["Large flank islands and a tapered tail switch.","Große Flankenflecken und spitze Schwanzquaste."],["Two solid flank markings and sturdy feet.","Zwei kräftige Flankenflecken und feste Füße."],["One black saddle, muzzle and udder.","Ein schwarzer Sattel, Maul und Euter."]],["A Holstein’s angular hips, capacious udder and ink-black patches distinguish its broad white barrel.","Kantige Hüften, großes Euter und schwarze Flecken kennzeichnen den breiten weißen Holsteinrumpf."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rump pelvis W x/1.82 0 -282,-10,0,180,167 -180,-33,0,292,245 90,-65,0,354,286 352,-94,0,335,271
all barrel lumbar W x/1.92 0 170,-94,0,298,267 430,-93,0,356,338 740,-98,0,352,365 990,-73,0,330,331 1190,-43,0,291,286
all breast thorax W x/1.78 0 900,-60,0,310,313 1160,-43,0,331,291 1340,-84,0,260,233 1450,-112,0,145,160
all shoulder-patch thorax K x/1.62 1 1010,98,30,118,241 1152,77,32,214,278 1250,61,24,201,245 1332,15,21,152,211
all throat neck W x/1.67 0 1240,22,0,224,193 1440,27,0,183,164 1690,73,0,145,124 1930,98,0,102,105
all face head W x/1.70 0 1790,111,0,114,106 1900,133,0,137,123 2000,81,0,108,102 2100,-12,0,089,081
all nose jaw K x/1.82 2 2030,0,0,071,077 2140,-50,0,069,085 2180,-58,0,050,069
all udder udder W y/1.86 2 174,-694,0,100,090 183,-620,0,211,162 198,-514,0,244,184 188,-427,0,174,157
all saddle lumbar K x/1.65 1 280,037,030,132,260 448,018,028,252,315 610,-004,018,230,349 745,034,025,142,318
50/100 flank pelvis K x/1.52 1 -214,025,055,135,182 -104,008,085,221,199 010,052,070,139,220
50 rump-dot pelvis K x/1.63 1 -170,-173,189,047,049 -105,-191,209,075,069 -038,-200,217,044,047
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    for tag in ("ff","fn","hf","hn"):
        fore=tag[0]=="f";side=1 if tag[1]=="f" else -1
        segs=[("scapula",.43,.144,.111),("humerus",.32,.111,.077),("forearm",.40,.074,.050),("cannon",.27,.045,.039),("pastern",.101,.043,.039)] if fore else [("thigh",.44,.151,.093),("shank",.39,.093,.056),("metatarsus",.35,.052,.044),("pastern",.12,.047,.039)]
        for j,(at,h,r,t) in enumerate(segs):
            b=at+"-"+tag;k.limb(f"leg-{tag}-{j}",b,"white" if side<0 and j!=2 else "black",[(0,0,0,r,r*.79),(h*.36,.006,0,r*.96,r*.78),(h,0,0,t,t*.87)],e=1.73,z=(side*.21,j*.02,0),material=M[0 if side<0 else 1])
        b="hoof-"+tag;x,y,z=k.frames[b]["o"];L=k.lift[1]
        k.loft("hoof-"+tag,b,"black","y",[(x+.025,L-1.186,z,.094,.047),(x+.018,L-1.149,z,.086,.049),(x-.010,L-1.09,z,.048,.045)],e=2.60,z=(z+.06,x+.13,.116),material=M[3])
    for i,tag in enumerate(("n","f")):
        sign=(-1,1)[i];b="ear-"+tag;L=k.lift[1]
        p0=(1.926,L+.145,.075*sign);p1=(1.90,L+.182,.259*sign)
        k.cone("ear-"+tag,b,"black",p0,p1,.056,.019,z=(p1[2]+.06,2.1,L+.26),material=M[1])
        if s!="500":
            k.cone("eye-"+tag,"head","black",(1.991,L+.14,.108*sign),(2.010,L+.143,.111*sign),.017,.014,z=(.29,2.21,L+.30),material=M[2])
    for i,b,h,r,t in [(1,"tail-1",.31,.039,.028),(2,"tail-2",.46,.029,.023),(3,"tail-3",.39,.048,.027)]:
        k.limb(f"tail-{i}",b,"black" if i==3 else "white",[(0,0,0,r,r),(h*.68,0,0,r*1.03,r),(h,0,0,t,t)],e=1.70,z=(.37,-.3,1),material=M[1 if i==3 else 0])
    for i,(x,z) in enumerate([(.078,-.084),(.225,-.084),(.078,.084),(.225,.084)][:{"50":4,"100":4,"200":2,"500":0}[s]]):
        k.cone(f"teat-{i}","udder","black",(x,k.lift[1]-.65,z),(x+.003,k.lift[1]-.754,z),.027,.017,z=(z+.20,.49,.59),material=M[2])
def draw(a,s):
    figure(Kit("dairy-cow",a,None),s)
def model(m,s):
    figure(Kit("dairy-cow",None,m),s)
