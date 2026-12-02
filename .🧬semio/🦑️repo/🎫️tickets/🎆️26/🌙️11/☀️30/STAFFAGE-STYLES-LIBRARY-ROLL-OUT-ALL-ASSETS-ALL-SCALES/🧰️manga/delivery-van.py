"""🖋️ A folded cargo shell frames a sliding leaf, paired rear leaves and a raked cab."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['paint', 'glass', 'rubber', 'steel-rim', 'cast-iron', 'exhaust-steel', 'plastic-trim', 'engine-metal']
NOTES=text(*["A folded cargo shell frames a sliding leaf, paired rear leaves and a raked cab.","Ein gefalteter Kasten rahmt Schiebetür, Heckflügel und geneigte Kabine."])
DECISIONS=bilingual_decisions([["Wheel hubs, mirror brackets and door pulls.","Radnaben, Spiegelarme und Türgriffe."],["Black window masks separate cab and load bay.","Schwarze Fensterflächen trennen Kabine und Laderaum."],["Two rear leaves meet below the roof cap.","Zwei Heckflügel treffen unter dem Dachrand zusammen."],["A tall white box meets the sloped cab.","Ein hoher weißer Kasten trifft auf die schräge Kabine."]],["A folded cargo shell frames a sliding leaf, paired rear leaves and a raked cab.","Ein gefalteter Kasten rahmt Schiebetür, Heckflügel und geneigte Kabine."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all floor chassis D y/12 3 -35,380,0,2565,970 -35,510,0,2565,970
all roof chassis W y/12 0 -790,1860,0,1790,949 -790,1990,0,1790,949
all bonnet chassis W x/8 0 990,1050,0,490,962 1600,955,0,435,969 2570,880,0,347,922
all windscreen chassis D x/8 1 987,1674,0,184,883 1615,1330,0,84,906
all bumper chassis K y/12 6 2586.5,440,0,96.5,931 2586.5,650,0,96.5,931
all step chassis K y/12 6 -2595,366,0,75,944 -2595,481,0,75,944
all cab-right chassis W y/12 0 1150,505,-938,570,38 1150,1275,-938,570,38
all quarterlight-right chassis D x/5 1 617,1565,-938,260,32 994,1550,-938,262,32 1530,1362,-938,55,32
all pillar-right chassis W y/12 0 585.5,503,-938,48.5,40 585.5,1885,-938,48.5,40
all fixed-right chassis W y/12 0 -2140,500,-938,420,38 -2140,1868,-938,420,38
all panel-right slider W y/12 0 -592,505,-938,1118,36 -592,1855,-938,1118,36
all mirror-arm-right chassis K z/2 6 1130,1350,-1064,26,26 1150,1230,-938,26,26
all mirror-right chassis K y/12 6 1117,1310,-1100,73,35 1117,1510,-1100,73,35
all rear-right rear-door-r W y/12 0 -2565,518,-465,45,457 -2565,1855,-465,45,457
all rear-light-right chassis L y/12 6 -2600,760,-938,30,33 -2600,1100,-938,30,33
50/100 pull-right slider K x/2 6 342,1142,-981,21,21 495,1142,-981,21,21
all tyre-right-front wheel-f K z/2 2 1700,356,-983,356,356 1700,356,-757,356,356
50/100/200 hub-right-front wheel-f L z/2 3 1700,356,-990,207,207 1700,356,-974,207,207
all tyre-right-back wheel-r K z/2 2 -1600,356,-983,356,356 -1600,356,-757,356,356
50/100/200 hub-right-back wheel-r L z/2 3 -1600,356,-990,207,207 -1600,356,-974,207,207
all cab-left chassis W y/12 0 1150,505,938,570,38 1150,1275,938,570,38
all quarterlight-left chassis D x/5 1 617,1565,938,260,32 994,1550,938,262,32 1530,1362,938,55,32
all pillar-left chassis W y/12 0 585.5,503,938,48.5,40 585.5,1885,938,48.5,40
all fixed-left chassis W y/12 0 -2140,500,938,420,38 -2140,1868,938,420,38
all panel-left chassis W y/12 0 -592,505,938,1118,36 -592,1855,938,1118,36
all mirror-arm-left chassis K z/2 6 1150,1230,938,26,26 1130,1350,1064,26,26
all mirror-left chassis K y/12 6 1117,1310,1100,73,35 1117,1510,1100,73,35
all rear-left rear-door-l W y/12 0 -2565,518,465,45,457 -2565,1855,465,45,457
all rear-light-left chassis L y/12 6 -2600,760,938,30,33 -2600,1100,938,30,33
50/100 pull-left chassis K x/2 6 342,1142,981,21,21 495,1142,981,21,21
all tyre-left-front wheel-f K z/2 2 1700,356,757,356,356 1700,356,983,356,356
50/100/200 hub-left-front wheel-f L z/2 3 1700,356,974,207,207 1700,356,990,207,207
all tyre-left-back wheel-r K z/2 2 -1600,356,757,356,356 -1600,356,983,356,356
50/100/200 hub-left-back wheel-r L z/2 3 -1600,356,974,207,207 -1600,356,990,207,207
"""
def draw(a,s):
    plates(Kit("delivery-van",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("delivery-van",None,m),s,M,PLATES)
