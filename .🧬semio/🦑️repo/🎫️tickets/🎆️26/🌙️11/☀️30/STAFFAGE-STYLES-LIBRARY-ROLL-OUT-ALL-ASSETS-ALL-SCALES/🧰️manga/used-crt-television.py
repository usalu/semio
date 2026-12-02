"""🖋️ A convex tube set with taped cable swivels over a folded moving blanket."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['crt-panel-glass', 'hips-anthracite', 'abs-stand', 'pvc-cable', 'felt-blanket', 'steel-band']
NOTES=text(*["A convex tube set with taped cable swivels over a folded moving blanket.","Ein Röhrenfernseher mit abgeklebtem Kabel dreht sich über einer gefalteten Transportdecke."])
DECISIONS=bilingual_decisions([["Screen burn, open controls and dusty vents.","Einbrennfleck, offene Bedienung und staubige Schlitze."],["Swivel neck and bunched cable.","Drehhals und gebündeltes Kabel."],["Front glass projects from the deep back.","Die Frontscheibe tritt vor dem tiefen Rücken hervor."],["A deep tube cabinet above the blanket.","Tiefes Röhrengehäuse auf der Decke."]],["A convex tube set with taped cable swivels over a folded moving blanket.","Ein Röhrenfernseher mit abgeklebtem Kabel dreht sich über einer gefalteten Transportdecke."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket L y/7 4 -85,0,0,365,450 -85,12,0,365,450
all stand base K y/5 2 -15,12,0,170,219 -15,28,0,163,211
all turntable swivel W y/2 2 -25,27,0,96,116 -25,55,0,96,116
all cabinet cabinet W x/8 1 -285,297,0,143,156 -243,289,0,175,209 71,310,0,264,346 213,311,0,265,350
all rim tube K x/7 1 206,323,0,228,324 223,323,0,227,320
all glass tube L x/6 0 221,329,0,205,302 236,329,0,201,294 246,328,0,150,230
all controls cabinet D y/12 1 214,58,167,3,66 214,87,167,3,66
50/100 switch119 cabinet W x/2 1 216,70,119,4,4 218,70,119,4,4
50/100 switch145 cabinet W x/2 1 216,70,145,4,4 218,70,145,4,4
50/100 switch171 cabinet W x/2 1 216,70,171,4,4 218,70,171,4,4
50/100 switch197 cabinet W x/2 1 216,70,197,4,4 218,70,197,4,4
50/100 slot7 cabinet K z/2 1 -173,482,124,4,4 -173,492,168,4,4
50/100 slot33 cabinet K z/2 1 -147,482,124,4,4 -147,492,168,4,4
50/100 slot59 cabinet K z/2 1 -121,482,124,4,4 -121,492,168,4,4
50/100 slot85 cabinet K z/2 1 -95,482,124,4,4 -95,492,168,4,4
50/100 slot111 cabinet K z/2 1 -69,482,124,4,4 -69,492,168,4,4
50/100 slot137 cabinet K z/2 1 -43,482,124,4,4 -43,492,168,4,4
all wire cabinet K y/5 3 -284,227,0,10,57 -286,257,0,10,54
all tape cabinet W y/12 5 -286.5,223,0,11.5,13 -286.5,246,0,11.5,13
50 ghost tube W y/12 0 243,446,149,2,10 243,459,149,2,10
"""
def draw(a,s):
    plates(Kit("used-crt-television",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-crt-television",None,m),s,M,PLATES)
