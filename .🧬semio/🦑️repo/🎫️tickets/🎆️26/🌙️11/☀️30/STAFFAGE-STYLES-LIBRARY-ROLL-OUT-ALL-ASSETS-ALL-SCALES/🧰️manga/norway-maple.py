"""🖋️ A broad Norway maple spreads its low scaffold under a dense dome of pointed leaf masses."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["maple-bark","maple-bark-young","maple-leaf-sun","maple-leaf-shade","maple-wood"]
NOTES=text(*["A broad Norway maple spreads its low scaffold under a dense dome of pointed leaf masses.","Ein Spitzahorn breitet sein tiefes Astgerüst unter einer dichten Kuppel aus spitzen Blattmassen aus."])
DECISIONS=bilingual_decisions([["Stout branch elbows and lobed leaf groups.","Kräftige Astknie und gelappte Blattgruppen."],["Layered lobes around the high leader.","Geschichtete Lappen um den hohen Leittrieb."],["One dark lower edge below pale canopy masses.","Eine dunkle Unterkante unter hellen Kronenmassen."],["A full rounded crown on a visible bole.","Eine volle runde Krone über sichtbarem Stamm."]],["A broad Norway maple spreads its low scaffold under a dense dome of pointed leaf masses.","Ein Spitzahorn breitet sein tiefes Astgerüst unter einer dichten Kuppel aus spitzen Blattmassen aus."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,680,590 0,340,0,430,400
all stem stem W y/2 0 0,280,0,440,400 30,3250,0,330,310
all shaft leader-1 K y/2 0 30,3170,0,340,310 10,9080,20,220,210
all cap fol-top W y/2 2 30,15920,60,1660,1770 40,17330,60,2520,2420 -30,18860,20,1690,1660 -80,20050,-30,220,250
all belly fol-core-low K y/2 3 30,4850,0,2310,2350 50,6700,0,4750,4690 70,8520,-40,5250,5360 60,10360,-50,3790,4010
50/100 rim stem K y/1.53 0 210,300,150,190,190 180,3210,130,140,150
500 dome fol-core-high W y/2 2 60,5670,0,3050,3200 80,8730,30,7410,7080 90,11860,40,7220,6960 -40,15270,-10,5280,5190 -80,18150,-30,2600,2540
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    lobes=[("1a",4.45,7.26,1.57,3.04,2.88,3.54),("1b",-.97,7.26,4.39,2.97,2.73,3.63),("1c",-4.29,7.44,-1.55,3.08,2.78,3.44),("1d",1.01,7.39,-4.26,3.10,2.79,3.55),("2a",1.84,10.18,3.91,2.82,2.67,3.19),("2b",-3.49,10.41,2.14,2.82,2.90,3.17),("2c",-1.71,10.28,-4.02,2.83,2.71,3.09),("2d",3.54,10.49,-2.02,2.78,2.69,3.03),("3a",3.24,13.69,.40,2.63,2.69,3.14),("3b",-1.60,14.01,2.64,2.55,2.63,3.05),("3c",-1.25,13.98,-2.92,2.74,2.62,3.15),("4a",.70,16.18,2.10,2.42,2.21,2.21),("4b",-2.14,16.31,-.20,2.41,2.22,2.24),("4c",1.46,16.36,-1.71,2.29,2.14,2.20)]
    for i,(tag,x,y,z,w,d,h) in enumerate(lobes):
        arm="limb-"+tag;b="fol-"+arm
        if tag[0]=="1":k.cone("bough-"+tag,arm,"black",k.frames[arm]["o"],(x,y+.17,z),.24,.072,z=0,material=M[4],role="body")
        if s=="500":continue
        k.loft("shadow-"+tag,b,"black","y",[(x,y-.68*h,z,.42*w,.40*d),(x,y,z,w,d),(x-.08,y+.23*h,z-.09,.77*w,.79*d),(x-.14,y+.39*h,z-.13,.31*w,.30*d)],e=1.90,z=(z+d,x+w,y+.4*h),material=M[3])
        k.loft("lit-"+tag,b,"white","y",[(x-.14,y-.16*h,z-.12,.62*w,.63*d),(x-.16,y+.23*h,z-.11,.87*w,.86*d),(x-.20,y+.62*h,z-.15,.67*w,.68*d),(x-.19,y+h,z-.13,.21*w,.23*d)],e=1.74,z=(z+d+.02,x+w+.02,y+h),material=M[2])
        for j,(u,v) in enumerate(((-.43,.32),(.39,.42),(.27,-.42)) if s=="50" else ((-.44,.31),) if s=="100" else ()):
            xx=x+w*u;zz=z+d*v;k.loft(f"tooth-{tag}-{j}",b,"white","y",[(xx,y+.16*h,zz,.24*w,.23*d),(xx,y+.43*h,zz,.40*w,.38*d),(xx-.13,y+.76*h,zz-.07,.09*w,.12*d)],e=1.55,z=(z+d+.04,x+w+.04,y+h+.02),material=M[2])
def draw(a,s):
    figure(Kit("norway-maple",a,None),s)
def model(m,s):
    figure(Kit("norway-maple",None,m),s)
