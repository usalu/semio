"""🖋️ Glazing over a fine projecting I-beam with an inclined wall tie."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel', 'concrete', 'glass', 'mineral-wool', 'render', 'anchor-pad', 'epdm']
NOTES=text(*["Glazing over a fine projecting I-beam with an inclined wall tie.","Verglasung über einem auskragenden I-Träger mit schräger Zugstrebe."])
DECISIONS=bilingual_decisions([["Glazing pads and hinge shoes.","Glasauflager und Gelenkschuhe."],["Separate flanges and layered wall.","Einzelne Flansche und Wandschichten."],["Tie triangle and roof edge.","Strebendreieck und Dachkante."],["Wall, suspended beam and roof.","Wand, abgehängter Träger und Dach."]],["Glazing over a fine projecting I-beam with an inclined wall tie.","Verglasung über einem auskragenden I-Träger mit schräger Zugstrebe."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all concrete canopy L y/12 1 -337.5,0,0,162.5,500 -337.5,5350,0,162.5,500
all insulated-face canopy W y/12 3 -95,0,0,80,500 -95,5350,0,80,500
100 coat canopy L y/12 4 -7.5,0,0,7.5,500 -7.5,5350,0,7.5,500
all lower-flange canopy D y/12 0 2741,2250,0,2759,83 2741,2264,0,2759,83
all beam-web canopy W y/12 0 2741,2264,0,2759,9 2741,2397,0,2759,9
all upper-flange canopy D y/12 0 2741,2397,0,2759,83 2741,2410,0,2759,83
all glazing canopy W y/12 2 2750,2424,0,2750,490 2750,2442,0,2750,490
all tie canopy D x/2 0 4,5000,0,33,33 4880,2415,0,33,33
100 joint-0 canopy K y/12 0 19.5,4952,0,37.5,54 19.5,5048,0,37.5,54
100 joint-1 canopy K y/12 0 4887.5,2372,0,37.5,54 4887.5,2468,0,37.5,54
100 joint-2 canopy K y/12 0 19.5,2282,0,37.5,54 19.5,2378,0,37.5,54
50 gasket-0 canopy K y/12 6 82.5,2410,0,12.5,160 82.5,2424,0,12.5,160
50 gasket-1 canopy K y/12 6 1172.5,2410,0,12.5,160 1172.5,2424,0,12.5,160
50 gasket-2 canopy K y/12 6 2262.5,2410,0,12.5,160 2262.5,2424,0,12.5,160
50 gasket-3 canopy K y/12 6 3352.5,2410,0,12.5,160 3352.5,2424,0,12.5,160
50 gasket-4 canopy K y/12 6 4442.5,2410,0,12.5,160 4442.5,2424,0,12.5,160
"""
def draw(a,s):
    plates(Kit("tied-canopy",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("tied-canopy",None,m),s,M,PLATES)
