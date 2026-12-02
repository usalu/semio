"""🖋️ A fluted olive bole divides into low elbows below an airy silver canopy."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["olive-bark","olive-bark-young","olive-twig","olive-leaf-sun","olive-leaf-shade","olive-fruit","olive-wood"]
NOTES=text(*["A fluted olive bole divides into low elbows below an airy silver canopy.","Ein gefurchter Olivenstamm teilt sich unter der luftigen silbernen Krone."])
DECISIONS=bilingual_decisions([["Open crown and hanging olive fruit.","Offene Krone und hängende Oliven."],["Twisted bole and six silver foliage fans.","Gedrehter Stamm und sechs silberne Laubfächer."],["Broad silver clumps meet above the low elbows.","Breite silberne Büschel treffen über den Astknien zusammen."],["Squat trunk carries three overlapping crowns.","Gedrungener Stamm trägt drei überlappende Kronen."]],["A fluted olive bole divides into low elbows below an airy silver canopy.","Ein gefurchter Olivenstamm teilt sich unter der luftigen silbernen Krone."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/1.53 0 0,0,0,430,380 -60,340,20,280,260 -80,980,40,220,210 40,1530,0,290,260
all lip trunk W y/1.42 0 -160,40,120,170,220 -190,570,130,130,140 -30,1150,160,130,120 140,1480,60,120,100
all top fol-top W y/1.82 3 0,4520,0,780,990 -160,5630,-120,1700,1770 -110,6450,-80,1240,1130 -180,6870,0,140,120
500 shade fol-core-low K y/1.75 4 -100,2520,0,1200,1150 0,3540,0,3560,3310 100,4620,80,3120,2830
500 fan fol-w1 W y/1.85 3 -1050,3050,80,1600,1870 -1170,4210,120,2920,3720 -1040,5280,150,2330,2950 -600,6140,0,820,1300
500 fan-east fol-e2 W y/1.85 3 1050,3350,-180,1630,2210 1210,4600,-180,2830,3660 970,5740,-200,1930,2660 450,6380,0,580,850
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    elbows=[("w1",-.25,1.39,.06,-1.72,2.82,-.27,-2.61,3.19,-.43),("e1",.15,1.43,.04,1.87,2.87,.30,2.68,3.33,.45),("w2",-.11,1.51,.01,-1.22,4.18,.92,-1.94,4.92,1.45),("e2",.18,1.49,-.07,1.18,4.52,-.90,1.83,5.25,-1.37)]
    for tag,x,y,z,b,h,c,a,t,d in elbows:
        k.cone("arm-"+tag,"sc-"+tag+"a","black",(x,y,z),(b,h,c),.24,.14,z=(c,b,h),material=M[0])
        if s!="500":k.cone("wrist-"+tag,"sc-"+tag+"b","black",(b,h,c),(a,t,d),.14,.043,z=(d,a,t),material=M[1])
    clouds={"50":[("w1",-2.63,3.71,-.49,1.47,1.79),("e1",2.57,3.78,.44,1.48,1.88),("w2",-1.92,5.13,1.43,1.84,2.42),("e2",1.77,5.35,-1.31,1.79,2.54),("core-low",.12,3.86,-1.33,1.82,1.72),("core-up",-.24,4.81,1.52,1.55,1.82)],
        "100":[("w1",-2.55,3.81,-.42,1.55,1.97),("e1",2.53,3.83,.48,1.51,2.06),("w2",-1.84,5.08,1.36,1.92,2.49),("e2",1.71,5.25,-1.23,1.96,2.61),("core-low",.12,3.92,-1.05,1.94,2.12),("core-up",-.19,4.89,1.48,1.82,2.03)],
        "200":[("w1",-2.21,3.93,-.33,1.89,2.39),("e1",2.11,4.04,.36,1.94,2.46),("w2",-1.25,4.97,1.25,2.18,2.60),("e2",1.27,5.14,-1.17,2.16,2.67)],"500":[]}
    for i,(tag,x,y,z,w,d) in enumerate(clouds[s]):
        b="fol-"+tag
        k.loft("shadow-"+tag,b,"black","y",[(x,y-.74,z,w*.44,d*.42),(x,y-.3,z,w*.96,d*.96),(x,y+.38,z,w*.76,d*.73)],e=1.6,z=(z+d,x+w,y+.3),material=M[4])
        k.loft("silver-"+tag,b,"white","y",[(x,y-.27,z,w*.96,d*.96),(x,y+.13,z,w,d),(x+.07,y+.80,z-.05,w*.62,d*.60),(x+.12,y+1.04,z-.12,w*.15,d*.2)],e=1.7,z=(z+d+.02,x+w+.02,y+1.04),material=M[3])
        if s=="50" and i<4:
            for j in range(3):
                fx=x+(j-1)*.23;fz=z+d*.64
                k.loft(f"olive-{i}-{j}","spur-"+tag,"black","y",[(fx,y-.82,fz,.028,.03),(fx,y-.73,fz,.065,.060),(fx+.013,y-.61,fz,.055,.05),(fx+.018,y-.54,fz,.02,.018)],e=2,z=(z+d+.10,x+w+.1,y+1.11),material=M[5])
def draw(a,s):
    figure(Kit("olive-tree",a,None),s)
def model(m,s):
    figure(Kit("olive-tree",None,m),s)
