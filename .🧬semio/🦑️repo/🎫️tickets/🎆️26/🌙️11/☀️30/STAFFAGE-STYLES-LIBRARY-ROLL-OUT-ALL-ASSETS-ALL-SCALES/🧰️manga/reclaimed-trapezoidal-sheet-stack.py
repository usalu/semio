"""🖋️ Nested corrugations and four timber battens bind a low stack of zinc roof sheets."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['galvanised-steel-weathered', 'softwood-weathered', 'polyester-strapping', 'polyester-round-sling']
NOTES=text(*["Nested corrugations and four timber battens bind a low stack of zinc roof sheets.","Vier Querhölzer umspannen den niedrigen Stapel ineinandergreifender Trapezbleche."])
DECISIONS=bilingual_decisions([["Five crest channels, old screw holes and sling eyes.","Fünf Hochsicken, Schraublöcher und Schlingenaugen."],["The top sheet detaches above the pack.","Das oberste Blech löst sich vom Paket."],["Battens cross the crest lines.","Querhölzer kreuzen die Sicken."],["Low metal pack on four bearers.","Flaches Blechpaket auf vier Auflagern."]],["Nested corrugations and four timber battens bind a low stack of zinc roof sheets.","Vier Querhölzer umspannen den niedrigen Stapel ineinandergreifender Trapezbleche."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bearer0 bearer-1 L y/12 1 850,0,0,70,600 850,100,0,70,600
all bearer1 bearer-2 L y/12 1 2500,0,0,70,600 2500,100,0,70,600
all bearer2 bearer-3 L y/12 1 3400,0,0,70,600 3400,100,0,70,600
all bearer3 bearer-4 L y/12 1 5050,0,0,70,600 5050,100,0,70,600
all pack bundle L y/12 0 3000,101,0,3000,533 3000,145,0,3000,533
all crown0 sheet-30 W z/12 0 3000,145,-516,3000,2 3000,145,-464,3000,2 3000,178,-440,3000,2 3000,178,-391,3000,2 3000,145,-363,3000,2 3000,145,-312,3000,2
50/100 hole0-541 sheet-30 K y/2 0 541,179,-415,6,6 541,181,-415,6,6
50/100 hole0-2150 sheet-30 K y/2 0 2150,179,-415,6,6 2150,181,-415,6,6
50/100 hole0-4033 sheet-30 K y/2 0 4033,179,-415,6,6 4033,181,-415,6,6
50/100 hole0-5410 sheet-30 K y/2 0 5410,179,-415,6,6 5410,181,-415,6,6
all crown1 sheet-30 W z/12 0 3000,145,-309,3000,2 3000,145,-257,3000,2 3000,178,-233,3000,2 3000,178,-184,3000,2 3000,145,-156,3000,2 3000,145,-105,3000,2
50/100 hole1-541 sheet-30 K y/2 0 541,179,-208,6,6 541,181,-208,6,6
50/100 hole1-2150 sheet-30 K y/2 0 2150,179,-208,6,6 2150,181,-208,6,6
50/100 hole1-4033 sheet-30 K y/2 0 4033,179,-208,6,6 4033,181,-208,6,6
50/100 hole1-5410 sheet-30 K y/2 0 5410,179,-208,6,6 5410,181,-208,6,6
all crown2 sheet-30 W z/12 0 3000,145,-102,3000,2 3000,145,-50,3000,2 3000,178,-26,3000,2 3000,178,23,3000,2 3000,145,51,3000,2 3000,145,102,3000,2
50/100 hole2-541 sheet-30 K y/2 0 541,179,-1,6,6 541,181,-1,6,6
50/100 hole2-2150 sheet-30 K y/2 0 2150,179,-1,6,6 2150,181,-1,6,6
50/100 hole2-4033 sheet-30 K y/2 0 4033,179,-1,6,6 4033,181,-1,6,6
50/100 hole2-5410 sheet-30 K y/2 0 5410,179,-1,6,6 5410,181,-1,6,6
all crown3 sheet-30 W z/12 0 3000,145,105,3000,2 3000,145,157,3000,2 3000,178,181,3000,2 3000,178,230,3000,2 3000,145,258,3000,2 3000,145,309,3000,2
50/100 hole3-541 sheet-30 K y/2 0 541,179,206,6,6 541,181,206,6,6
50/100 hole3-2150 sheet-30 K y/2 0 2150,179,206,6,6 2150,181,206,6,6
50/100 hole3-4033 sheet-30 K y/2 0 4033,179,206,6,6 4033,181,206,6,6
50/100 hole3-5410 sheet-30 K y/2 0 5410,179,206,6,6 5410,181,206,6,6
all crown4 sheet-30 W z/12 0 3000,145,312,3000,2 3000,145,364,3000,2 3000,178,388,3000,2 3000,178,437,3000,2 3000,145,465,3000,2 3000,145,516,3000,2
50/100 hole4-541 sheet-30 K y/2 0 541,179,413,6,6 541,181,413,6,6
50/100 hole4-2150 sheet-30 K y/2 0 2150,179,413,6,6 2150,181,413,6,6
50/100 hole4-4033 sheet-30 K y/2 0 4033,179,413,6,6 4033,181,413,6,6
50/100 hole4-5410 sheet-30 K y/2 0 5410,179,413,6,6 5410,181,413,6,6
all batten616 lashing W y/12 1 616,181,0,36,557 616,239,0,36,557
all strap616-2 lashing K y/12 2 616,100,-548,8,3 616,242,-548,8,3
all strap616-1098 lashing K y/12 2 616,100,548,8,3 616,242,548,8,3
all batten1860 lashing W y/12 1 1860,181,0,36,557 1860,239,0,36,557
all strap1860-2 lashing K y/12 2 1860,100,-548,8,3 1860,242,-548,8,3
all strap1860-1098 lashing K y/12 2 1860,100,548,8,3 1860,242,548,8,3
all batten4145 lashing W y/12 1 4145,181,0,36,557 4145,239,0,36,557
all strap4145-2 lashing K y/12 2 4145,100,-548,8,3 4145,242,-548,8,3
all strap4145-1098 lashing K y/12 2 4145,100,548,8,3 4145,242,548,8,3
all batten5381 lashing W y/12 1 5381,181,0,36,557 5381,239,0,36,557
all strap5381-2 lashing K y/12 2 5381,100,-548,8,3 5381,242,-548,8,3
all strap5381-1098 lashing K y/12 2 5381,100,548,8,3 5381,242,548,8,3
all leg-a sling-leg-a K x/2 3 274,187,0,9,9 1488,187,0,9,9
all leg-b sling-leg-b K x/2 3 4512,187,0,9,9 5726,187,0,9,9
all buckle lashing D y/12 2 1861.5,237,0,19.5,39 1861.5,279,0,19.5,39
"""
def draw(a,s):
    plates(Kit("reclaimed-trapezoidal-sheet-stack",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-trapezoidal-sheet-stack",None,m),s,M,PLATES)
