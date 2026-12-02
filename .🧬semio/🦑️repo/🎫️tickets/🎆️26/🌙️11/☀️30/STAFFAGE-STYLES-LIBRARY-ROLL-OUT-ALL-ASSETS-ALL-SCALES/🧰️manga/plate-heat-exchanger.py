"""🖋️ A diamond plate core separates four ducts in an open section."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['galvanised-steel', 'aluminium-plate']
NOTES=text(*["A diamond plate core separates four ducts in an open section.","Ein rautenförmiger Plattenkern trennt vier Kanäle im offenen Schnitt."])
DECISIONS=bilingual_decisions([["Plate ridges and bypass hinge","Plattenrippen und Bypassgelenk"],["Four spigots and diamond core","Vier Stutzen und Rautenkern"],["Plate block in a framed section","Plattenblock im offenen Rahmen"],["Heat-recovery core and ports","Rückgewinnungskern und Stutzen"]],["A diamond plate core separates four ducts in an open section.","Ein rautenförmiger Plattenkern trennt vier Kanäle im offenen Schnitt."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rail-0 frame D y/12 0 0,0,-194,250,20 0,35,-194,250,20
all rail-2 frame D y/12 0 0,0,194,250,20 0,35,194,250,20
all floor frame W y/12 0 0,32,0,250,250 0,49,0,250,250
all lid frame W y/12 0 0,593,0,250,250 0,610,0,250,250
all corner-0-0 frame W y/12 0 -246,45,-246,4,4 -246,596,-246,4,4
all corner-0-492 frame W y/12 0 -246,45,246,4,4 -246,596,246,4,4
all corner-492-0 frame W y/12 0 246,45,-246,4,4 246,596,-246,4,4
all corner-492-492 frame W y/12 0 246,45,246,4,4 246,596,246,4,4
all diamond plates L y/11 1 0,80,0,3,226 0,315,0,224,226 0,550,0,3,226
all ridge-0 plates D y/2 1 -144,234,-228,3,3 -144,396,-228,3,3
50 ridge-1 plates D y/2 1 -108,198,-228,3,3 -108,432,-228,3,3
all ridge-2 plates D y/2 1 -72,162,-228,3,3 -72,468,-228,3,3
50 ridge-3 plates D y/2 1 -36,126,-228,3,3 -36,504,-228,3,3
all ridge-4 plates D y/2 1 0,90,-228,3,3 0,540,-228,3,3
50 ridge-5 plates D y/2 1 36,126,-228,3,3 36,504,-228,3,3
all ridge-6 plates D y/2 1 72,162,-228,3,3 72,468,-228,3,3
50 ridge-7 plates D y/2 1 108,198,-228,3,3 108,432,-228,3,3
all ridge-8 plates D y/2 1 144,234,-228,3,3 144,396,-228,3,3
all spigot-00 ports W x/2 0 -249,168,0,100,100 -310,168,0,100,100
all spigot-02 ports W x/2 0 -249,462,0,100,100 -310,462,0,100,100
all spigot-20 ports W x/2 0 249,168,0,100,100 310,168,0,100,100
all spigot-22 ports W x/2 0 249,462,0,100,100 310,462,0,100,100
all damper damper L y/12 0 -6,608,0,195,220 -6,620,0,195,220
"""
def draw(a,s):
    plates(Kit("plate-heat-exchanger",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("plate-heat-exchanger",None,m),s,M,PLATES)
