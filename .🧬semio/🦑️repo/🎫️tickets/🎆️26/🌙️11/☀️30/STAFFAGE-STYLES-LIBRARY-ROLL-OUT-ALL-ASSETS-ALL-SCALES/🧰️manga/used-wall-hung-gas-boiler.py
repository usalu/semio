"""🖋️ A compact combi boiler stands under a pair of ratchet straps."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['painted-steel-aged', 'polycarbonate', 'display-glass', 'paper-label', 'flue-aluminium', 'polypropylene', 'brass', 'copper', 'pe-hose', 'condensate-water', 'epdm', 'galv', 'steel', 'stainless-steel', 'burner-mesh', 'pallet-pine', 'spruce', 'polyester-webbing']
NOTES=text(*["A compact combi boiler stands under a pair of ratchet straps.","Ein kompakter Kombikessel steht unter zwei Ratschengurten."])
DECISIONS=bilingual_decisions([["Connection caps, display and wall rail","Anschlusskappen, Anzeige und Wandschiene"],["Boiler casing and concentric flue","Gehäuse und konzentrischer Abgasstutzen"],["Straps over a tall compact boiler","Gurte über kompaktem Kessel"],["Boiler above its pallet","Kessel über der Palette"]],["A compact combi boiler stands under a pair of ratchet straps.","Ein kompakter Kombikessel steht unter zwei Ratschengurten."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all runner-0 pallet L y/12 15 0,0,-344.5,600,40.5 0,94,-344.5,600,40.5
all runner-1 pallet L y/12 15 0,0,3.5,600,40.5 0,94,3.5,600,40.5
all runner-2 pallet L y/12 15 0,0,351.5,600,40.5 0,94,351.5,600,40.5
all deck-0 pallet W y/12 15 -494.5,94,0,105.5,400 -494.5,144,0,105.5,400
all deck-1 pallet W y/12 15 -247.5,94,0,105.5,400 -247.5,144,0,105.5,400
all deck-2 pallet W y/12 15 -0.5,94,0,105.5,400 -0.5,144,0,105.5,400
all deck-3 pallet W y/12 15 246.5,94,0,105.5,400 246.5,144,0,105.5,400
all deck-4 pallet W y/12 15 493.5,94,0,105.5,400 493.5,144,0,105.5,400
all bearer-0 pallet L y/12 16 1.5,144,-146,192.5,29 1.5,224,-146,192.5,29
all bearer-2 pallet L y/12 16 1.5,144,146,192.5,29 1.5,224,146,192.5,29
all shell boiler W y/9 0 0,224,0,175,220 0,924,0,175,220
all fascia boiler L y/12 1 180,305,0,5,207 180,422,0,5,207
100 display boiler K y/12 2 186.5,340,1,1.5,68 186.5,386,1,1.5,68
all flue boiler L y/2 4 -105,923,0,50,50 -105,1029,0,50,50
50 bore boiler K y/2 5 -105,1028,0,29,29 -105,1030,0,29,29
all wall-rail bracket D y/12 11 -184,869,0,9,199 -184,904,0,9,199
all stub-0 boiler D y/2 6 62,187,-155,9,9 62,224,-155,9,9
all stub-1 boiler D y/2 6 62,187,-79,9,9 62,224,-79,9,9
all stub-2 boiler D y/2 6 62,187,-3,9,9 62,224,-3,9,9
all stub-3 boiler D y/2 6 62,187,73,9,9 62,224,73,9,9
all stub-4 boiler D y/2 6 62,187,149,9,9 62,224,149,9,9
all foot-back0 strap-back-foot K y/2 17 -605,144,-138,7,7 -533,280,-138,7,7
all leg-back0 strap-back-leg K y/2 17 -533,280,-138,7,7 -175,924,-138,7,7
all top-back0 strap-back-top K x/2 17 -175,924,-138,7,7 0,924,-138,7,7
all foot-back2 strap-back-foot K y/2 17 -605,144,138,7,7 -533,280,138,7,7
all leg-back2 strap-back-leg K y/2 17 -533,280,138,7,7 -175,924,138,7,7
all top-back2 strap-back-top K x/2 17 -175,924,138,7,7 0,924,138,7,7
all foot-front0 strap-front-foot K y/2 17 605,144,-138,7,7 533,280,-138,7,7
all leg-front0 strap-front-leg K y/2 17 533,280,-138,7,7 175,924,-138,7,7
all top-front0 strap-front-top K x/2 17 0,924,-138,7,7 175,924,-138,7,7
all foot-front2 strap-front-foot K y/2 17 605,144,138,7,7 533,280,138,7,7
all leg-front2 strap-front-leg K y/2 17 533,280,138,7,7 175,924,138,7,7
all top-front2 strap-front-top K x/2 17 0,924,138,7,7 175,924,138,7,7
"""
def draw(a,s):
    plates(Kit("used-wall-hung-gas-boiler",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-wall-hung-gas-boiler",None,m),s,M,PLATES)
