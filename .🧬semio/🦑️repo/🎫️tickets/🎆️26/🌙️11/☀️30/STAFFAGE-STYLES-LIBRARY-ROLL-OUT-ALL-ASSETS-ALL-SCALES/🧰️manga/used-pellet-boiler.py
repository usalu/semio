"""🖋️ An ash door, day hopper and dark flue identify the strapped pellet boiler."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['powder-coat-faded', 'enamel-black', 'mineral-wool', 'borosilicate', 'galvanised-steel', 'polycarbonate', 'aluminium-plate', 'steel-sooted', 'cast-aluminium', 'steel-rusty', 'brass-tarnished', 'polymer-housing', 'pvc-spiral', 'spruce-weathered', 'chipboard-block', 'polyester-webbing', 'alloy-steel']
NOTES=text(*["An ash door, day hopper and dark flue identify the strapped pellet boiler.","Aschetür, Tagesbehälter und dunkler Abgasstutzen kennzeichnen den verzurrten Pelletkessel."])
DECISIONS=bilingual_decisions([["Ratchets, chain and service hatch","Ratschen, Kette und Wartungstür"],["Separate hopper and casing straps","Behälter und Gehäusegurte"],["Boiler, hopper and flue","Kessel, Behälter und Abgasrohr"],["Boiler block on pallet","Kesselblock auf Palette"]],["An ash door, day hopper and dark flue identify the strapped pellet boiler.","Aschetür, Tagesbehälter und dunkler Abgasstutzen kennzeichnen den verzurrten Pelletkessel."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all runner-0 pallet L y/12 13 0,0,-517.5,400,42.5 0,92,-517.5,400,42.5
all runner-1 pallet L y/12 13 0,0,-7.5,400,42.5 0,92,-7.5,400,42.5
all runner-2 pallet L y/12 13 0,0,502.5,400,42.5 0,92,502.5,400,42.5
all board-0 pallet W y/12 13 -326,92,0,74,600 -326,144,0,74,600
all board-1 pallet W y/12 13 -166,92,0,74,600 -166,144,0,74,600
all board-2 pallet W y/12 13 -6,92,0,74,600 -6,144,0,74,600
all board-3 pallet W y/12 13 154,92,0,74,600 154,144,0,74,600
all board-4 pallet W y/12 13 314,92,0,74,600 314,144,0,74,600
all combustion boiler W y/12 0 0,144,-216,375,284 0,1190,-216,375,284
all hopper boiler L y/12 0 0,144,284,375,216 0,1212,284,375,216
all door boiler D y/6 1 386,287,-228,11,225 386,930,-228,11,225
100 ash-hatch boiler W y/12 0 401.5,303,-229.5,4.5,191.5 401.5,487,-229.5,4.5,191.5
all window boiler W y/4 3 400.5,654,-224.5,5.5,125.5 400.5,829,-224.5,5.5,125.5
all spigot boiler D y/2 7 -267,1190,-295,65,65 -267,1350,-295,65,65
all cyclone boiler L y/2 8 -125,1212,267,52,52 -125,1320,267,88,88 -125,1390,267,74,74
all hose boiler D x/2 12 -410,1435,267,19,19 -125,1388,267,19,19
all rear-pipe boiler D x/2 10 -505,730,26,17,17 -370,730,26,17,17
all latch boiler K y/12 4 421,490,-24.5,15,11.5 421,545,-24.5,15,11.5
all r-front strap-r-front K y/8 15 377,144,-475,10,10 377,1196,-475,10,10
all r-front-top strap-r-front-top K x/8 15 0,1196,-475,10,10 377,1196,-475,10,10
all r-back strap-r-back K y/8 15 -377,144,-475,10,10 -377,1196,-475,10,10
all r-back-top strap-r-back-top K x/8 15 -377,1196,-475,10,10 0,1196,-475,10,10
50 ratchet-r strap-r-ratchet L y/12 16 384,555,-475,7,14 384,605,-475,7,14
all l-front strap-l-front K y/8 15 377,144,455,10,10 377,1216,455,10,10
all l-front-top strap-l-front-top K x/8 15 0,1216,455,10,10 377,1216,455,10,10
all l-back strap-l-back K y/8 15 -377,144,455,10,10 -377,1216,455,10,10
all l-back-top strap-l-back-top K x/8 15 -377,1216,455,10,10 0,1216,455,10,10
50 ratchet-l strap-l-ratchet L y/12 16 384,555,455,7,14 384,605,455,7,14
all sling-front sling-front D x/2 16 20,1200,-130,8,8 250,1227,-85,8,8
all sling-back sling-back D x/2 16 -250,1227,-115,8,8 20,1200,-130,8,8
"""
def draw(a,s):
    plates(Kit("used-pellet-boiler",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-pellet-boiler",None,m),s,M,PLATES)
