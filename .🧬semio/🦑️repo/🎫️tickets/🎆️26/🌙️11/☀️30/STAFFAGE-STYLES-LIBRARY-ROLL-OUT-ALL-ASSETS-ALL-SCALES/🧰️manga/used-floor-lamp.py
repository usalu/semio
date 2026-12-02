"""🖋️ An uplighter on a cardboard pad carries a shallow bowl, spindle dimmer and trailing repaired cord."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel-black', 'chrome-steel', 'glass-yellowed', 'quartz', 'steatite', 'abs-black', 'abs-grey', 'abs-white', 'pvc-cable', 'pvc-black', 'pvc-tape', 'pp-white', 'cardboard']
NOTES=text(*["An uplighter on a cardboard pad carries a shallow bowl, spindle dimmer and trailing repaired cord.","Ein Deckenfluter auf Karton trägt eine flache Schale, Drehdimmer und reparierte Zuleitung."])
DECISIONS=bilingual_decisions([["Halogen tube, guard, stem joints and plug.","Halogenstab, Gitter, Rohrstöße und Stecker."],["Brass-height collar and dimmer.","Kragen am Kopf und Dimmer."],["Reflector bowl over a slender stem.","Reflektorschale über schlankem Rohr."],["Tall uplighter with trailing lead.","Hoher Fluter mit Zuleitung."]],["An uplighter on a cardboard pad carries a shallow bowl, spindle dimmer and trailing repaired cord.","Ein Deckenfluter auf Karton trägt eine flache Schale, Drehdimmer und reparierte Zuleitung."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all pad cardboard L y/12 12 0,0,0,225,225 0,7,0,225,225
all foot lamp K y/2 0 0,7,0,145,145 0,20,0,145,145 0,40,0,110,110 0,52,0,48,48
all mast lamp W y/2 1 0,46,0,12.5,12.5 0,1636,0,12.5,12.5
50/100 joint564 lamp K y/2 0 0,564,0,15,15 0,576,0,15,15
50/100 joint1090 lamp K y/2 0 0,1090,0,15,15 0,1102,0,15,15
all collar head K y/2 0 0,1610,0,22,22 0,1661,0,40,40
all reflector head L y/2 1 0,1647,0,34,34 0,1718,0,105,105 0,1768,0,166,166
all bowl bowl W y/2 2 0,1695,0,72,72 0,1758,0,151,151 0,1802,0,180,180 0,1807,0,179,179
50/100 tube head W x/2 3 -62,1778,0,5,5 62,1778,0,5,5
all knob knob D x/2 6 12,1000,0,16,16 31,1000,0,15,15
all cable1 cable K x/2 8 -259,6,27,3,3 -143,13,0,3,3
all cable2 cable K x/2 8 -422,4,43,3,3 -259,6,27,3,3
all cable3 cable K x/2 8 -643,3,1,3,3 -422,4,43,3,3
all tail riser K x/2 8 -945,3,0,3,3 -643,3,1,3,3
all plug plug K y/12 9 -965.5,-2.5,0,24.5,12 -965.5,17,0,24.5,12
50 tape cable W x/2 10 -359,5,36,4,4 -334,5,33,4,4
"""
def draw(a,s):
    plates(Kit("used-floor-lamp",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-floor-lamp",None,m),s,M,PLATES)
