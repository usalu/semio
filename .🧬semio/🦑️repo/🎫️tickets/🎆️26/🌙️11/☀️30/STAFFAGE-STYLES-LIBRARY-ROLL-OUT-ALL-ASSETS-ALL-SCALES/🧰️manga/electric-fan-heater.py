"""🖋️ A rounded shell encloses the axial fan behind a slatted face."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['abs-cream', 'pc-heat', 'steel-mesh', 'pp-dial', 'rubber-foot', 'steel-zinc', 'nichrome-coil']
NOTES=text(*["A rounded shell encloses the axial fan behind a slatted face.","Ein gerundetes Gehäuse fasst den Axiallüfter hinter der Lamellenfront."])
DECISIONS=bilingual_decisions([["Dial index and slender slats.","Knopfmarke und schmale Lamellen."],["Alternating outlet bars.","Wechselnde Auslassstreben."],["Wide bars and dark intake.","Breite Stäbe und dunkler Einlass."],["Foot and rounded heater shell.","Fuß und gerundetes Heizgehäuse."]],["A rounded shell encloses the axial fan behind a slatted face.","Ein gerundetes Gehäuse fasst den Axiallüfter hinter der Lamellenfront."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50/100 shell body W y/5 0 -3,9,-8,88,102 -2,68,-9,96,116 -2,229,-8,95,116 -13,296,-8,71,100 -18,310,-8,53,83
200/500 shell body W y/5 0 -3,9,-7.408,88,96.9 -2,68,-8.334,96,110.2 -2,229,-7.408,95,110.2 -13,296,-7.408,71,95 -18,310,-7.408,53,78.85
50/100 foot body K y/6 4 0,0,-12,75,92 0,11,-12,80,95
200/500 foot body K y/6 4 0,0,-11.112,75,87.4 0,11,-11.112,80,90.25
50/100 outlet body D z/5 2 -1,147,112,71,101 -1,147,103,73,102
200/500 outlet body D z/5 2 -1,147,103.712,71,101 -1,147,95.378,73,102
50/100 slat65 body W x/2 2 -57,65,113,3,3 55,65,113,3,3
50/100 slat90 body W x/2 2 -57,90,113,3,3 55,90,113,3,3
50/100 slat115 body W x/2 2 -57,115,113,3,3 55,115,113,3,3
50/100 slat140 body W x/2 2 -57,140,113,3,3 55,140,113,3,3
50/100 slat165 body W x/2 2 -57,165,113,3,3 55,165,113,3,3
50/100 slat190 body W x/2 2 -57,190,113,3,3 55,190,113,3,3
50/100 slat215 body W x/2 2 -57,215,113,3,3 55,215,113,3,3
50/100 slat238 body W x/2 2 -57,238,113,3,3 55,238,113,3,3
200/500 bar83 body W x/2 2 -54,83,104.638,5,5 54,83,104.638,5,5
200/500 bar133 body W x/2 2 -54,133,104.638,5,5 54,133,104.638,5,5
200/500 bar183 body W x/2 2 -54,183,104.638,5,5 54,183,104.638,5,5
200/500 bar225 body W x/2 2 -54,225,104.638,5,5 54,225,104.638,5,5
50/100 dial knob K z/2 3 1,267,112,22,22 1,267,103,22,22
200/500 dial knob K z/2 3 1,267,103.712,22,22 1,267,95.378,22,22
50 index knob W y/2 3 0,271,114,2,2 0,283,114,2,2
50/100 blower fan K x/2 1 -53,145,-12,52,52 -31,145,-12,49,49
200/500 blower fan K x/2 1 -53,145,-11.112,52,52 -31,145,-11.112,49,49
"""
def draw(a,s):
    plates(Kit("electric-fan-heater",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("electric-fan-heater",None,m),s,M,PLATES)
