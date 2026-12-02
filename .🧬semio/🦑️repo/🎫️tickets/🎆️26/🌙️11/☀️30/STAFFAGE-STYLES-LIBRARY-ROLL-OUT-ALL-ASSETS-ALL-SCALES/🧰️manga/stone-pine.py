"""🖋️ A high parasol of joined needle pads spreads above a long almost bare stone pine trunk."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["stone-pine-bark","stone-pine-bark-upper","stone-pine-needles-sun","stone-pine-needles-shade","stone-pine-wood"]
NOTES=text(*["A high parasol of joined needle pads spreads above a long almost bare stone pine trunk.","Ein hoher Schirm aus verbundenen Nadelpolstern breitet sich über einem langen fast kahlen Pinienstamm aus."])
DECISIONS=bilingual_decisions([["Fan ribs support interlocking needle pads.","Fächerrippen tragen verzahnte Nadelpolster."],["Six rounded umbrella pads over dark scaffolding.","Sechs runde Schirmpolster über dunklem Astgerüst."],["Four major pads and a central parasol.","Vier Hauptpolster und ein mittlerer Schirm."],["Single dark soffit and two broad crown halves.","Eine dunkle Unterseite und zwei breite Kronenhälften."]],["A high parasol of joined needle pads spreads above a long almost bare stone pine trunk.","Ein hoher Schirm aus verbundenen Nadelpolstern breitet sich über einem langen fast kahlen Pinienstamm aus."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/1.76 0 0,0,0,700,650 0,500,0,450,430
all bole trunk-1 W y/1.9 0 0,340,0,480,450 0,10940,0,320,300
all shaft trunk-2 K y/1.82 1 0,10820,0,330,320 -120,14230,0,240,210
all fork trunk-3 W y/1.73 1 -120,14150,0,250,230 -70,16580,0,186,170
all tip leader K y/1.73 1 -70,16450,0,190,180 -100,18750,0,85,75
all umbrella pl-top W y/1.72 2 -100,17920,0,2500,2220 -100,19030,0,4620,3830 -190,20050,50,3220,2790 -280,20450,90,1040,980
500 shadow pl-w3 K y/1.72 3 0,13920,0,2400,1800 110,15460,0,7230,5300 170,17130,0,6420,4820
500 west pl-w1 W y/1.74 2 -1600,15610,0,4820,4830 -1710,16750,0,5430,5290 -1380,18580,50,4600,4090 -800,19480,100,2180,2340
500 east pl-e1 W y/1.74 2 2670,15760,-70,3920,4640 2480,17080,-60,4840,5210 1990,18880,-20,3690,3980 1220,19470,50,1850,2300
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    palms=[("w3",-2.97,14.14,2.30,4.18,3.0),("e3",3.30,14.70,-2.70,4.02,2.62),("w1",-3.19,16.13,-2.65,3.95,2.66),("e1",3.41,16.67,2.79,3.91,2.52),("w2",-1.55,17.28,2.38,3.30,2.66),("e2",1.75,17.78,-2.77,3.23,2.50)]
    for tag,x,y,z,w,d in palms:
        a="limb-"+tag;b="pl-"+tag;o=tuple(k.frames[a]["o"])
        k.cone("rib-"+tag,a,"black",o,(x,y+.65,z),.27,.065,z=(z,x,y+.65),material=M[1])
        if s=="500" or (s=="200" and tag in ("w2","e2")):continue
        h={"50":1.86,"100":2.04,"200":2.42}[s]
        k.loft("lip-"+tag,b,"black","y",[(x,y-.22,z,w*.26,d*.28),(x,y+.46,z,w,d),(x,y+.88,z,w*.89,d*.88)],e=1.64,z=(z+d,x+w,y+.88),material=M[3])
        k.loft("pad-"+tag,b,"white","y",[(x,y+.49,z,w*.98,d*.98),(x-.04,y+h*.63,z+.05,w*.93,d*.87),(x-.09,y+h,z+.10,w*.48,d*.46)],e=1.69,z=(z+d+.01,x+w+.01,y+h),material=M[2])
    if s in ("50","100"):
        for t,x,y in [("w",-1.24,8.48),("e",1.19,9.97)]:k.cone("stub-"+t,"stub-"+t,"black",(0,y-.29,0),(x,y,.18),.13,.052,z=(.22,x,y),material=M[4])
    if s=="50":
        for j in range(8):
            x=-.16 if j%2 else .11;y=.72+j*1.10
            k.cone(f"furrow-{j}","trunk-1","black",(x,y,.35),(x+.074,y+.48,.35),.043,.014,z=(.49,.48,10.94),material=M[0])
def draw(a,s):
    figure(Kit("stone-pine",a,None),s)
def model(m,s):
    figure(Kit("stone-pine",None,m),s)
