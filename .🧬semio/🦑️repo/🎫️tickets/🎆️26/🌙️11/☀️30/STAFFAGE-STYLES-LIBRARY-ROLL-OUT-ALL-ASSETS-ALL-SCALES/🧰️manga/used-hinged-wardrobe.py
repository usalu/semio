"""🖋️ Three tall doors enclose a shelved bay and clothes rail; the middle door has a dark mirror."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['foil-chipboard', 'hdf-back', 'mirror-glass', 'chromed-steel', 'zinc-steel', 'beech-knob', 'moving-blanket']
NOTES=text(*["Three tall doors enclose a shelved bay and clothes rail; the middle door has a dark mirror.","Drei hohe Türen schließen ein Regalfach und eine Kleiderstange ein. Die mittlere Tür trägt einen dunklen Spiegel."])
DECISIONS=bilingual_decisions([["Mirror slash, replacement knob and restraint bracket.","Spiegelreflex, Ersatzknopf und Sicherungswinkel."],["Mirror and shelf edges survive.","Spiegel und Bodenkanten bleiben sichtbar."],["Three hinged leaves and mirror panel.","Drei Türflügel und eine Spiegelfläche."],["The dark mirror divides the white front.","Der dunkle Spiegel teilt die weiße Front."]],["Three tall doors enclose a shelved bay and clothes rail; the middle door has a dark mirror.","Drei hohe Türen schließen ein Regalfach und eine Kleiderstange ein. Die mittlere Tür trägt einen dunklen Spiegel."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket W y/12 6 750,0,15,746,275 750,12,15,746,275
all side-0 side-l W y/12 0 8,12,20,8,270 8,2012,20,8,270
all side-1 side-r W y/12 0 1492,12,20,8,270 1492,2012,20,8,270
all divider partition W y/12 0 500,88,17.5,8,261.5 500,1998,17.5,8,261.5
all back carcass W y/12 1 750,80,281.5,738,3.5 750,2002,281.5,738,3.5
all floor bottom W y/12 0 750,80,12.5,734,264.5 750,96,12.5,734,264.5
all lid top W y/12 0 750,1996,17.5,734,269.5 750,2012,17.5,734,269.5
all plinth plinth K y/12 0 750,12,-215.5,730,10.5 750,80,-215.5,730,10.5
all strap bracket K y/12 4 750,2009,273,30,7 750,2042,273,30,7
all shelf-0 shelf-1 W y/12 0 254,452,19.5,238,254.5 254,468,19.5,238,254.5
all shelf-1 shelf-2 W y/12 0 254,812,19.5,238,254.5 254,828,19.5,238,254.5
all shelf-2 shelf-3 W y/12 0 254,1172,19.5,238,254.5 254,1188,19.5,238,254.5
all shelf-3 shelf-4 W y/12 0 254,1532,19.5,238,254.5 254,1548,19.5,238,254.5
all hat hat-shelf W y/12 0 996,1672,19.5,488,254.5 996,1688,19.5,488,254.5
all rail rail K x/2 3 508,1612,17,13,13 1484,1612,17,13,13
all leaf-0 door-1 W y/12 0 249.5,74,-258,247.5,8 249.5,2007,-258,247.5,8
all pull-0 door-1 K y/12 5 453,1004,-277.5,10,12.5 453,1024,-277.5,10,12.5
all leaf-1 door-2 W y/12 0 748.5,74,-258,247.5,8 748.5,2007,-258,247.5,8
all pull-1 door-2 K y/12 3 952,1004,-277.5,10,12.5 952,1126,-277.5,10,12.5
all leaf-2 door-3 W y/12 0 1247.5,74,-258,247.5,8 1247.5,2007,-258,247.5,8
all pull-2 door-3 K y/12 3 1043,1004,-277.5,10,12.5 1043,1126,-277.5,10,12.5
all mirror door-2 K y/12 2 750,120,-268.5,220,2.5 750,1963,-268.5,220,2.5
50/100/200 glint door-2 W y/8 2 578,1310,-272,7,1 748,1740,-272,21,1
50 chip door-1 K y/12 0 16.5,132,-267,9.5,1 16.5,152,-267,9.5,1
50/100 bracket-base bracket W y/12 4 750,2011,250,30,26 750,2016,250,30,26
all backing-joint carcass K y/9 1 500,84,286,4,1 500,1996,286,4,1
all panel-joint carcass K y/9 1 999,84,286,3,1 999,1996,286,3,1
50/100 brace carcass W x/9 0 16,88,285,8,2 1484,88,285,8,2
"""
def draw(a,s):
    plates(Kit("used-hinged-wardrobe",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-hinged-wardrobe",None,m),s,M,PLATES)
