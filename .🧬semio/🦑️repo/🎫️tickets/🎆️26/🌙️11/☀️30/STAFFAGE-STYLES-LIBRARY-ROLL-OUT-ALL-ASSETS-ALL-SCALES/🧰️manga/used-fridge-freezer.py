"""🖋️ Two hinged white doors divide a bottom-freezer cabinet beside an upright hand truck."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['cabinet-wall', 'divider-foam', 'door-panel', 'door-liner', 'pvc-gasket', 'abs-black', 'abs-white', 'hinge-steel', 'glass-shelf', 'ps-clear', 'aluminium-plate', 'aluminium-bar', 'compressor-steel', 'galvanised-steel', 'condenser-tube', 'condenser-wire', 'copper-pipe', 'power-cable', 'pp-feet', 'magnet', 'corrugated-board', 'truck-tube', 'truck-plate', 'tyre-rubber', 'rim-steel', 'pvc-grip', 'glass-bulb']
NOTES=text(*["Two hinged white doors divide a bottom-freezer cabinet beside an upright hand truck.","Zwei helle Türen teilen die Kühl-Gefrierkombination neben einer stehenden Sackkarre."])
DECISIONS=bilingual_decisions([["Separate handles, trays, condenser and truck wheels.","Einzelne Griffe, Böden, Verflüssiger und Karrenräder."],["Two door seals and tall truck frame.","Zwei Türdichtungen und hohes Karrengestell."],["Bottom freezer and upright trolley.","Unteres Gefrierteil und stehende Karre."],["Tall divided cabinet and narrow truck.","Hoher geteilter Schrank und schmale Karre."]],["Two hinged white doors divide a bottom-freezer cabinet beside an upright hand truck.","Zwei helle Türen teilen die Kühl-Gefrierkombination neben einer stehenden Sackkarre."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all carton cardboard L y/12 20 315,0,0,345,330 315,7,0,345,330
all back cabinet W y/12 0 17.5,21,0,17.5,298 17.5,1853,0,17.5,298
all floor cabinet K y/12 0 293,14,0,293,299 293,63,0,293,299
all roof cabinet W y/12 0 295.5,1815,0,295.5,300 295.5,1853,0,295.5,300
all side2 cabinet W y/12 0 304.5,44,-288,286.5,12 304.5,1826,-288,286.5,12
all side578 cabinet W y/12 0 304.5,44,288,286.5,12 304.5,1826,288,286.5,12
all divider cabinet L y/12 1 303.5,719,0,282.5,279 303.5,766,0,282.5,279
all shelf889 cabinet L y/12 8 311,889,0,250,272 311,897,0,250,272
all shelf1144 cabinet L y/12 8 311,1144,0,250,272 311,1152,0,250,272
all shelf1412 cabinet L y/12 8 311,1412,0,250,272 311,1420,0,250,272
all shelf1625 cabinet L y/12 8 311,1625,0,250,272 311,1633,0,250,272
all fridge-door-seal fridge-door K y/12 4 583,765,0,9,297 583,1839,0,9,297
all fridge-door-skin fridge-door W y/8 2 610.5,768,0,19.5,299 610.5,1837,0,19.5,299
all fridge-door-grip fridge-door L y/12 11 640,850,240,11,8 640,1074,240,11,8
all fridge-door-balcony0 fridge-door L y/12 9 546.5,904,0,30.5,258 546.5,957,0,30.5,258
all fridge-door-balcony1 fridge-door L y/12 9 546.5,1121,0,30.5,258 546.5,1174,0,30.5,258
all freezer-door-seal freezer-door K y/12 4 583,72,0,9,297 583,742,0,9,297
all freezer-door-skin freezer-door W y/8 2 610.5,75,0,19.5,299 610.5,740,0,19.5,299
all freezer-door-grip freezer-door L y/12 11 640,554,240,11,8 640,699,240,11,8
all freezer-door-balcony0 freezer-door L y/12 9 546.5,211,0,30.5,258 546.5,264,0,30.5,258
all freezer-door-balcony1 freezer-door L y/12 9 546.5,428,0,30.5,258 546.5,481,0,30.5,258
all condenser condenser D y/12 14 -20.5,330,0,10.5,244 -20.5,1650,0,10.5,244
all rail4 truck-frame K y/2 21 -690,130,-256,20,20 -742,1560,-256,20,20
all wheel4 truck-base K z/2 23 -690,130,-284,130,130 -690,130,-228,130,130
50/100 hub4 truck-base W z/2 24 -690,130,-288,54,54 -690,130,-224,54,54
all rail516 truck-frame K y/2 21 -690,130,256,20,20 -742,1560,256,20,20
all wheel516 truck-base K z/2 23 -690,130,228,130,130 -690,130,284,130,130
50/100 hub516 truck-base W z/2 24 -690,130,224,54,54 -690,130,288,54,54
all truck-bar truck-frame W z/2 21 -737,1457,-255,16,16 -737,1457,255,16,16
all truck-toe truck-frame L y/12 22 -579,16,0,128,251 -579,32,0,128,251
"""
def draw(a,s):
    plates(Kit("used-fridge-freezer",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-fridge-freezer",None,m),s,M,PLATES)
