"""🖋️ Raised pull-up bars, paired dip rails and a sloping timber bench share buried footings."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel-painted', 'steel-galvanised', 'steel-worn', 'rust', 'robinia-weathered', 'epdm-worn', 'concrete', 'chewing-gum']
NOTES=text(*["Raised pull-up bars, paired dip rails and a sloping timber bench share buried footings.","Hohe Klimmzugstangen, parallele Barrenholme und eine geneigte Holzbank stehen auf eingegrabenen Fundamenten."])
DECISIONS=bilingual_decisions([["Clamps, polished grips and three bench boards.","Schellen, blanke Griffe und drei Bankbretter."],["Clamps and separated bench boards.","Schellen und einzelne Bankbretter."],["Bar pairs and foot roller.","Holmpaare und Fußrolle."],["Uprights, rails and bench slope.","Pfosten, Holme und Bankneigung."]],["Raised pull-up bars, paired dip rails and a sloping timber bench share buried footings.","Hohe Klimmzugstangen, parallele Barrenholme und eine geneigte Holzbank stehen auf eingegrabenen Fundamenten."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all base-a footing-a W y/12 6 0,-800,0,250,250 0,-100,0,250,250
all base-b footing-b W y/12 6 1400,-800,0,250,250 1400,-100,0,250,250
all base-dip-front footing-dip-front W y/12 6 2100,-800,0,160,460 2100,-100,0,160,460
all base-dip-rear footing-dip-rear W y/12 6 3500,-800,0,160,460 3500,-100,0,160,460
all base-bench-low footing-bench-low W y/12 6 4421,-800,0,150,220 4421,-100,0,150,220
all base-bench-high footing-bench-high W y/12 6 5472,-800,0,150,220 5472,-100,0,150,220
all masta post-a W y/2 0 0,-600,0,57,57 0,2520,0,57,57
50/100/200 clampa1000 post-a K y/2 1 0,968,0,63,63 0,1032,0,63,63
50/100/200 clampa2350 post-a K y/2 1 0,2318,0,63,63 0,2382,0,63,63
50 rusta post-a K y/2 3 0,0,0,58,58 0,68,0,58,58
all mastb post-b W y/2 0 1400,-600,0,57,57 1400,2520,0,57,57
50/100/200 clampb1000 post-b K y/2 1 1400,968,0,63,63 1400,1032,0,63,63
50/100/200 clampb2350 post-b K y/2 1 1400,2318,0,63,63 1400,2382,0,63,63
50 rustb post-b K y/2 3 1400,0,0,58,58 1400,68,0,58,58
all high bar-high W x/2 1 41,2350,0,17,17 1359,2350,0,17,17
50/100 griphigh387 bar-high K x/2 2 387,2350,0,18,18 592,2350,0,18,18
50/100 griphigh800 bar-high K x/2 2 800,2350,0,18,18 1005,2350,0,18,18
all low bar-low W x/2 1 41,1000,0,17,17 1359,1000,0,17,17
50/100 griplow387 bar-low K x/2 2 387,1000,0,18,18 592,1000,0,18,18
50/100 griplow800 bar-low K x/2 2 800,1000,0,18,18 1005,1000,0,18,18
all dip-postfront-260 dip-post-front W y/2 0 2100,-500,-260,24,24 2100,1250,-260,24,24
all dip-postfront260 dip-post-front W y/2 0 2100,-500,260,24,24 2100,1250,260,24,24
all dip-postrear-260 dip-post-rear W y/2 0 3500,-500,-260,24,24 3500,1250,-260,24,24
all dip-postrear260 dip-post-rear W y/2 0 3500,-500,260,24,24 3500,1250,260,24,24
all dipl dip-bar-l W x/2 1 1950,1250,260,24,24 3650,1250,260,24,24
all dipr dip-bar-r W x/2 1 1950,1250,-260,24,24 3650,1250,-260,24,24
all stand-low bench-frame-low K y/2 0 4421,-500,0,36,36 4421,354,0,36,36
all tee-low bench-frame-low W z/2 1 4421,354,-188,16,16 4421,354,188,16,16
all stand-high bench-frame-high K y/2 0 5472,-500,0,36,36 5472,721,0,36,36
all tee-high bench-frame-high W z/2 1 5472,721,-188,16,16 5472,721,188,16,16
all board-126 bench-board W x/12 4 4300,355,-126,18,59 5560,785,-126,18,59
all board0 bench-board W x/12 4 4300,355,0,18,59 5560,785,0,18,59
all board126 bench-board W x/12 4 4300,355,126,18,59 5560,785,126,18,59
all roller-post bench-frame-high K y/2 1 5472,720,0,17,17 5472,925,0,17,17
all roller bench-frame-high K z/2 5 5472,925,-204,61,61 5472,925,204,61,61
"""
def draw(a,s):
    plates(Kit("used-outdoor-fitness-station",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-outdoor-fitness-station",None,m),s,M,PLATES)
