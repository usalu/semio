"""🖋️ Four insulated hinged leaves roll through curved guides beneath the torsion shaft."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['sandwich-skin', 'steel', 'pu-foam', 'epdm']
NOTES=text(*["Four insulated hinged leaves roll through curved guides beneath the torsion shaft.","Vier gedämmte Glieder rollen unter der Torsionswelle durch gebogene Schienen."])
DECISIONS=bilingual_decisions([["Guide curve, hinge eyes and spring drum.","Schienenbogen, Scharnieraugen und Federtrommel."],["Separate rollers follow each leaf.","Einzelne Rollen folgen jedem Glied."],["The four sections fold at their joints.","Die vier Sektionen knicken an ihren Gelenken."],["Segmented door beneath a horizontal return.","Gliedertor unter der Deckenschiene."]],["Four insulated hinged leaves roll through curved guides beneath the torsion shaft.","Vier gedämmte Glieder rollen unter der Torsionswelle durch gebogene Schienen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all leaf0 panel-1 W y/12 0 0,4,0,20,1226 0,495,0,20,1226
all seal0 panel-1 K y/12 3 0.5,0,0,17.5,1225 0.5,6,0,17.5,1225
all roller0-5 panel-1 D z/2 1 0,35,-1249,22,22 0,35,-1221,22,22
all roller0-2475 panel-1 D z/2 1 0,35,1221,22,22 0,35,1249,22,22
50/100 press0 panel-1 L z/2 0 20,263,-1166,3,3 20,263,1166,3,3
all leaf1 panel-2 W y/12 0 0,504,0,20,1226 0,995,0,20,1226
all seal1 panel-2 K y/12 3 0.5,500,0,17.5,1225 0.5,506,0,17.5,1225
all roller1-5 panel-2 D z/2 1 0,535,-1249,22,22 0,535,-1221,22,22
all roller1-2475 panel-2 D z/2 1 0,535,1221,22,22 0,535,1249,22,22
50/100 press1 panel-2 L z/2 0 20,763,-1166,3,3 20,763,1166,3,3
all leaf2 panel-3 W y/12 0 0,1004,0,20,1226 0,1495,0,20,1226
all seal2 panel-3 K y/12 3 0.5,1000,0,17.5,1225 0.5,1006,0,17.5,1225
all roller2-5 panel-3 D z/2 1 0,1035,-1249,22,22 0,1035,-1221,22,22
all roller2-2475 panel-3 D z/2 1 0,1035,1221,22,22 0,1035,1249,22,22
50/100 press2 panel-3 L z/2 0 20,1263,-1166,3,3 20,1263,1166,3,3
all leaf3 panel-4 W y/12 0 0,1504,0,20,1226 0,1995,0,20,1226
all seal3 panel-4 K y/12 3 0.5,1500,0,17.5,1225 0.5,1506,0,17.5,1225
all roller3-5 panel-4 D z/2 1 0,1535,-1249,22,22 0,1535,-1221,22,22
all roller3-2475 panel-4 D z/2 1 0,1535,1221,22,22 0,1535,1249,22,22
50/100 press3 panel-4 L z/2 0 20,1763,-1166,3,3 20,1763,1166,3,3
all rail-r1 track L y/8 1 -49,0,-1233,16,16 -49,1924,-1233,16,16
all rail-r2 track L y/8 1 -49,1924,-1233,16,16 -20,2090,-1233,16,16
all rail-r3 track L y/8 1 -20,2090,-1233,16,16 64,2251,-1233,16,16
all rail-r4 track L x/8 1 64,2251,-1233,16,16 196,2356,-1233,16,16
all rail-r5 track L x/8 1 196,2356,-1233,16,16 342,2417,-1233,16,16
all rail-r6 track L x/8 1 342,2417,-1233,16,16 488,2430,-1233,16,16
all rail-r7 track L x/8 1 488,2430,-1233,16,16 2600,2430,-1233,16,16
all rail-l1 track L y/8 1 -49,0,1233,16,16 -49,1924,1233,16,16
all rail-l2 track L y/8 1 -49,1924,1233,16,16 -20,2090,1233,16,16
all rail-l3 track L y/8 1 -20,2090,1233,16,16 64,2251,1233,16,16
all rail-l4 track L x/8 1 64,2251,1233,16,16 196,2356,1233,16,16
all rail-l5 track L x/8 1 196,2356,1233,16,16 342,2417,1233,16,16
all rail-l6 track L x/8 1 342,2417,1233,16,16 488,2430,1233,16,16
all rail-l7 track L x/8 1 488,2430,1233,16,16 2600,2430,1233,16,16
all shaft spring-shaft K z/2 1 70,2750,-1250,20,20 70,2750,1250,20,20
all drum10 spring-shaft D z/2 1 70,2750,-1191,100,100 70,2750,-1069,100,100
all drum2270 spring-shaft D z/2 1 70,2750,1069,100,100 70,2750,1191,100,100
all spring spring-shaft W z/2 1 70,2750,-463,48,48 70,2750,482,48,48
50/100 coil5 spring-shaft K z/2 1 70,2750,-435,49,49 70,2750,-429,49,49
50/100 coil57 spring-shaft K z/2 1 70,2750,-383,49,49 70,2750,-377,49,49
50/100 coil109 spring-shaft K z/2 1 70,2750,-331,49,49 70,2750,-325,49,49
50/100 coil161 spring-shaft K z/2 1 70,2750,-279,49,49 70,2750,-273,49,49
50/100 coil213 spring-shaft K z/2 1 70,2750,-227,49,49 70,2750,-221,49,49
50/100 coil265 spring-shaft K z/2 1 70,2750,-175,49,49 70,2750,-169,49,49
50/100 coil317 spring-shaft K z/2 1 70,2750,-123,49,49 70,2750,-117,49,49
50/100 coil369 spring-shaft K z/2 1 70,2750,-71,49,49 70,2750,-65,49,49
50/100 coil421 spring-shaft K z/2 1 70,2750,-19,49,49 70,2750,-13,49,49
50/100 coil473 spring-shaft K z/2 1 70,2750,33,49,49 70,2750,39,49,49
50/100 coil525 spring-shaft K z/2 1 70,2750,85,49,49 70,2750,91,49,49
50/100 coil577 spring-shaft K z/2 1 70,2750,137,49,49 70,2750,143,49,49
50/100 coil629 spring-shaft K z/2 1 70,2750,189,49,49 70,2750,195,49,49
50/100 coil681 spring-shaft K z/2 1 70,2750,241,49,49 70,2750,247,49,49
50/100 coil733 spring-shaft K z/2 1 70,2750,293,49,49 70,2750,299,49,49
50/100 coil785 spring-shaft K z/2 1 70,2750,345,49,49 70,2750,351,49,49
50/100 coil837 spring-shaft K z/2 1 70,2750,397,49,49 70,2750,403,49,49
50/100 coil889 spring-shaft K z/2 1 70,2750,449,49,49 70,2750,455,49,49
"""
def draw(a,s):
    plates(Kit("sectional-garage-door",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("sectional-garage-door",None,m),s,M,PLATES)
