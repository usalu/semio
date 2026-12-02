"""🖋️ A weathered sill, crown lintel and two rebated jambs occupy separate pallet rows beside a crane fork."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['sandstone-weathered', 'lime-mortar', 'softwood-weathered', 'steel-painted', 'wrought-iron']
NOTES=text(*["A weathered sill, crown lintel and two rebated jambs occupy separate pallet rows beside a crane fork.","Verwitterte Sohlbank, bekrönter Sturz und zwei Falzgewände liegen in getrennten Reihen neben der Krangabel."])
DECISIONS=bilingual_decisions([["Drip profiles, rebates, pintles and setting marks.","Tropfnasen, Falze, Kloben und Versatzzeichen."],["Separate stones meet on their rigged courses.","Die einzelnen Werksteine treffen in ihren Einbaulagen zusammen."],["Carved ends distinguish sill and cornice.","Profilierte Enden unterscheiden Bank und Gesims."],["Four stones above separated pallet rows.","Vier Werksteine über getrennten Palettenreihen."]],["A weathered sill, crown lintel and two rebated jambs occupy separate pallet rows beside a crane fork.","Verwitterte Sohlbank, bekrönter Sturz und zwei Falzgewände liegen in getrennten Reihen neben der Krangabel."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all skid4 pallet L y/12 2 900,0,-786,900,84 900,33,-786,900,84
all block88-4 pallet W y/12 2 88,33,-786,64,68 88,150,-786,64,68
all block900-4 pallet W y/12 2 900,33,-786,64,68 900,150,-786,64,68
all block1708-4 pallet W y/12 2 1708,33,-786,64,68 1708,150,-786,64,68
all skid309 pallet L y/12 2 900,0,-481,900,84 900,33,-481,900,84
all block88-309 pallet W y/12 2 88,33,-481,64,68 88,150,-481,64,68
all block900-309 pallet W y/12 2 900,33,-481,64,68 900,150,-481,64,68
all block1708-309 pallet W y/12 2 1708,33,-481,64,68 1708,150,-481,64,68
all skid608 pallet L y/12 2 900,0,-182,900,84 900,33,-182,900,84
all block88-608 pallet W y/12 2 88,33,-182,64,68 88,150,-182,64,68
all block900-608 pallet W y/12 2 900,33,-182,64,68 900,150,-182,64,68
all block1708-608 pallet W y/12 2 1708,33,-182,64,68 1708,150,-182,64,68
all deck86 pallet W y/12 2 86,150,-485,82,400 86,202,-485,82,400
all deck401 pallet W y/12 2 401,150,-485,82,400 401,202,-485,82,400
all deck757 pallet W y/12 2 757,150,-485,82,400 757,202,-485,82,400
all deck1120 pallet W y/12 2 1120,150,-485,82,400 1120,202,-485,82,400
all deck1476 pallet W y/12 2 1476,150,-485,82,400 1476,202,-485,82,400
all deck1726 pallet W y/12 2 1722,150,-485,78,400 1722,202,-485,78,400
all sill sill W z/12 0 900,266,-835,800,64 900,274,-800,799,71 900,285,-665,794,82 900,296,-526,790,91
all sill-drip sill D y/12 0 899.5,207,-802.5,780.5,8.5 899.5,218,-802.5,780.5,8.5
all lintel lintel L y/13 0 900,203,-279,800,97 900,399,-279,800,98 900,420,-279,792,119 900,454,-279,800,132 900,480,-279,795,138
all jamb-left jamb-left W y/12 0 900,442,-672,750,84 900,644,-672,750,84
all rebate-left jamb-left L y/12 0 900,551,-571,750,18 900,644,-571,750,18
50/100 pintle-left391 jamb-left K x/2 4 391,567,-570,6,6 418,592,-543,6,6
50/100 pintle-left1360 jamb-left K x/2 4 1360,567,-570,6,6 1387,592,-543,6,6
all jamb-right jamb-right W y/12 0 900,582,-292,750,84 900,784,-292,750,84
all rebate-right jamb-right L y/12 0 900,691,-191,750,18 900,784,-191,750,18
50/100 pintle-right391 jamb-right K x/2 4 391,707,-190,6,6 418,732,-163,6,6
50/100 pintle-right1360 jamb-right K x/2 4 1360,707,-190,6,6 1387,732,-163,6,6
all spacer-a350 spacers-a L y/12 2 350,383,-676,45,109 350,438,-676,45,109
all spacer-a1350 spacers-a L y/12 2 1350,383,-676,45,109 1350,438,-676,45,109
all spacer-b350 spacers-b L y/12 2 350,522,-290,45,109 350,577,-290,45,109
all spacer-b1350 spacers-b L y/12 2 1350,522,-290,45,109 1350,577,-290,45,109
all fork-tine631 fork D y/12 3 631,10,558.5,36,326.5 631,57,558.5,36,326.5
all fork-tine1167 fork D y/12 3 1167,10,558.5,36,326.5 1167,57,558.5,36,326.5
all mast fork W y/12 3 898,47,833.5,36,36.5 898,1147,833.5,36,36.5
all yoke fork K x/2 3 616,87,832,31,31 1193,87,832,31,31
all lifting-eye fork K z/2 3 900,1149,813,51,51 900,1149,851,51,51
50 mark497 jamb-left K y/2 0 497,500,-551,2,2 502,535,-551,2,2
50 mark511 jamb-left K y/2 0 511,500,-551,2,2 516,535,-551,2,2
50 mark525 jamb-left K y/2 0 525,500,-551,2,2 530,535,-551,2,2
"""
def draw(a,s):
    plates(Kit("reclaimed-sandstone-window-surround",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-sandstone-window-surround",None,m),s,M,PLATES)
