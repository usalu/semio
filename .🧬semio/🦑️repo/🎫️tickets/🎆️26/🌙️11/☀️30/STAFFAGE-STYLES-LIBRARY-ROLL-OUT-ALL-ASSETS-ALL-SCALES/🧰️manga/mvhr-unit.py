"""🖋️ A four-port cabinet exposes the shrouded supply impeller through a round inspection window."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['painted-steel', 'galvanised-steel', 'polycarbonate', 'pp-impeller', 'epp-foam', 'polystyrene-plate', 'filter-media', 'epdm-seal']
NOTES=text(*["A four-port cabinet exposes the shrouded supply impeller through a round inspection window.","Ein Vierstutzengehäuse zeigt das Zuluftlaufrad durch ein rundes Sichtfenster."])
DECISIONS=bilingual_decisions([["Four spigot lips, casing seam and impeller.","Vier Stutzenlippen, Gehäusefuge und Laufrad."],["Glass rim frames the blades.","Ein Glasrand fasst die Schaufeln."],["Four upper connections and window.","Vier obere Anschlüsse und Sichtfenster."],["Rectangular cabinet under round spigots.","Rechteckgehäuse unter runden Stutzen."]],["A four-port cabinet exposes the shrouded supply impeller through a round inspection window.","Ein Vierstutzengehäuse zeigt das Zuluftlaufrad durch ein rundes Sichtfenster."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all cabinet casing W y/12 0 0,0,1,300,149 0,600,1,300,149
all access casing W y/12 0 0,22,-149,282,3 0,578,-149,282,3
all inspection casing D z/2 2 0,300,-154,88,88 0,300,-151,88,88
all vane0 impeller W x/2 3 20,300,-156,8,8 62.439,321.387,-156,8,8
all vane1 impeller W y/2 3 6.18,319.021,-156,8,8 -1.045,365.992,-156,8,8
all vane2 impeller W x/2 3 -63.085,319.398,-156,8,8 -16.18,311.756,-156,8,8
all vane3 impeller W y/2 3 -37.943,245.997,-156,8,8 -16.18,288.244,-156,8,8
all vane4 impeller W y/2 3 39.635,247.226,-156,8,8 6.18,280.979,-156,8,8
all port5 spigots L y/2 1 -205,599,0,57,57 -205,662,0,57,57
all bore5 spigots K y/2 7 -205,660,0,47,47 -205,662.2,0,47,47
all port140 spigots L y/2 1 -70,599,0,57,57 -70,662,0,57,57
all bore140 spigots K y/2 7 -70,660,0,47,47 -70,662.2,0,47,47
all port280 spigots L y/2 1 70,599,0,57,57 70,662,0,57,57
all bore280 spigots K y/2 7 70,660,0,47,47 70,662.2,0,47,47
all port415 spigots L y/2 1 205,599,0,57,57 205,662,0,57,57
all bore415 spigots K y/2 7 205,660,0,47,47 205,662.2,0,47,47
50/100 latch casing K y/12 0 236.5,270,-153.5,8.5,2.5 236.5,328,-153.5,8.5,2.5
"""
def draw(a,s):
    plates(Kit("mvhr-unit",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("mvhr-unit",None,m),s,M,PLATES)
