"""🖋️ A tall sycamore maple opens five long lower boughs beneath a heavy rounded canopy with palmate foliage."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["maple-bark","maple-bark-young","maple-leaf-sun","maple-leaf-shade","maple-wood"]
NOTES=text(*["A tall sycamore maple opens five long lower boughs beneath a heavy rounded canopy with palmate foliage.","Ein hoher Bergahorn spreizt fünf lange untere Äste unter einer schweren gerundeten Krone mit handförmigem Laub."])
DECISIONS=bilingual_decisions([["Sixteen boughs with palmate scallops.","Sechzehn Äste mit handförmigen Bögen."],["Twelve interlocking crown lobes.","Zwölf überlappende Kronenlappen."],["Eight major crown lobes and a rounded top.","Acht große Kronenlappen und eine runde Kuppe."],["Large dome with five low shoulders.","Große Kuppel mit fünf tiefen Schultern."]],["A tall sycamore maple opens five long lower boughs beneath a heavy rounded canopy with palmate foliage.","Ein hoher Bergahorn spreizt fünf lange untere Äste unter einer schweren gerundeten Krone mit handförmigem Laub."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all basal root-plate K y/1.76 0 0,0,0,920,790 0,440,0,620,560
all stem stem W y/1.85 0 0,320,0,660,590 60,4680,0,480,430
all shaft leader-1 K y/1.74 1 60,4540,0,490,440 40,11060,20,360,330
all mid leader-2 W y/1.78 1 40,10960,20,370,330 -30,17050,-20,270,250
all high leader-3 K y/1.74 1 -30,16910,-20,280,250 10,22260,10,140,120
all cap fol-top W y/1.75 2 -60,20040,20,2380,2330 70,22300,100,4570,4300 -160,24270,30,2970,2790 -280,25100,-80,560,580
all dark-core fol-core-low K y/1.83 3 60,6110,0,1910,2310 110,9430,-110,5460,5360 120,13890,-60,5330,5270 20,16800,80,2840,2800
500 dome fol-core-high W y/1.78 2 120,8480,-260,4910,4880 110,12760,170,9110,8940 -150,16900,120,8680,8270 -120,21030,160,6310,6040 -110,23600,70,2810,2700
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    limbs=[("1a",7.29,8.73,1.55,3.11,3.32),("1b",1.84,8.81,7.05,3.57,3.38),("1c",-6.71,9.01,3,3.67,3.33),("1d",-5.47,8.90,-4.64,3.89,3.55),("1e",3.73,8.88,-6.32,3.72,3.28),("2a",5.39,13.26,4.58,3.85,3.73),("2b",-4.95,13.63,4.66,3.98,3.71),("2c",-5.13,13.42,-4.86,3.70,3.66),("2d",5.16,13.93,-4.42,3.81,3.62),("3a",5.50,17.92,.32,3.37,3.50),("3b",.10,18.18,5.29,3.33,3.42),("3c",-5.48,18.02,-.46,3.42,3.28),("3d",-.10,18.38,-5.25,3.42,3.29),("4a",1.81,21.97,3.16,2.77,2.66),("4b",-3.55,22.16,.23,2.81,2.75),("4c",1.82,22.07,-3.20,2.76,2.68)]
    keep={"100":"1a 1b 1c 1d 1e 2a 2b 2c 3a 3c 4a 4c","200":"1a 1b 1c 1d 1e 2b 3a 3c","500":"1a 1b 1c 1d 1e"}
    for i,(tag,x,y,z,w,d) in enumerate(limbs):
        if s!="50" and tag not in keep[s].split():continue
        a="limb-"+tag;b="fol-"+a;o=tuple(k.frames[a]["o"])
        k.cone("sweep-"+tag,a,"black",o,(x*.52,(o[1]+y)*.52,z*.52),.45 if i<5 else .29,.22,z=(z*.52,x*.52,y),material=M[0])
        k.cone("elbow-"+tag,a,"black",(x*.52,(o[1]+y)*.52,z*.52),(x,y+.27,z),.23,.084,z=(z,x,y+.27),material=M[1])
        h={"50":2.42,"100":2.53,"200":2.76,"500":2.98}[s]
        k.loft("shadow-"+tag,b,"black","y",[(x,y-h*.58,z,w*.28,d*.30),(x,y-.21,z,w*.93,d*.93),(x,y+.57,z,w*.91,d*.90)],e=1.63,z=(z+d,x+w,y+.57),material=M[3])
        k.loft("crown-"+tag,b,"white","y",[(x,y-.16,z,w*.93,d*.93),(x,y+.47,z,w,d),(x-.08,y+h*.68,z+.05,w*.77,d*.77),(x-.20,y+h,z+.12,w*.23,d*.26)],e=1.66,z=(z+d+.02,x+w+.02,y+h),material=M[2])
        if s=="50":
            k.loft("scallop-"+tag,b,"white","y",[(x+w*.21,y+.55,z+d*.33,w*.48,d*.39),(x+w*.25,y+1.24,z+d*.31,w*.50,d*.46),(x+w*.19,y+1.91,z+d*.27,w*.26,d*.23)],e=1.58,z=(z+d+.04,x+w+.04,y+h+.02),material=M[2])
def draw(a,s):
    figure(Kit("sycamore-maple",a,None),s)
def model(m,s):
    figure(Kit("sycamore-maple",None,m),s)
