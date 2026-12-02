"""🖋️ Two drop fronts flank a drawer and an open cable niche below a faded lid."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['chipboard-white-foil', 'chipboard-yellowed-foil', 'hdf-back', 'pp-feet', 'aluminium-handle', 'steel-runner', 'beech-knob', 'packing-tape', 'paper-label']
NOTES=text(*["Two drop fronts flank a drawer and an open cable niche below a faded lid.","Zwei Klappen flankieren Schublade und Kabelfach unter einer verblichenen Deckplatte."])
DECISIONS=bilingual_decisions([["Packing tape, label and replacement knob.","Klebeband, Etikett und Ersatzknopf."],["Separate doors and yellowed top.","Getrennte Fronten und vergilbte Platte."],["Dark cable recess between drop fronts.","Dunkles Kabelfach zwischen den Klappen."],["Three bays and low runners.","Drei Fächer und niedrige Füße."]],["Two drop fronts flank a drawer and an open cable niche below a faded lid.","Zwei Klappen flankieren Schublade und Kabelfach unter einer verblichenen Deckplatte."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all lid carcass W y/12 1 200,434,0,200,900 200,450,0,200,900
all bottom carcass W y/12 0 198,28,0,194,896 198,44,0,194,896
all back carcass K y/12 2 8.5,43,0,3.5,885 8.5,434,0,3.5,885
all side-0 carcass W y/12 0 198,30,-892,194,8 198,434,-892,194,8
all side-1 carcass W y/12 0 198,30,-298,194,8 198,434,-298,194,8
all side-2 carcass W y/12 0 198,30,298,194,8 198,434,298,194,8
all side-3 carcass W y/12 0 198,30,892,194,8 198,434,892,194,8
all flap-l flap-l W y/12 0 392,41,598,8,292 392,428,598,8,292
all pull-l flap-l K y/12 4 413.5,371,598,14.5,65 413.5,383,598,14.5,65
50/100 tape-l flap-l K y/12 7 400.5,404,740.5,0.5,8.5 400.5,429,740.5,0.5,8.5
all flap-r flap-r W y/12 0 392,41,-598,8,292 392,428,-598,8,292
all pull-r flap-r K y/12 4 413.5,371,-598,14.5,65 413.5,383,-598,14.5,65
50/100 tape-r flap-r K y/12 7 400.5,404,-455.5,0.5,8.5 400.5,429,-455.5,0.5,8.5
all shelf carcass W y/12 0 200.5,226,0,188.5,292 200.5,242,0,188.5,292
all drawer drawer W y/12 0 202.5,42,0,172.5,274 202.5,188,0,172.5,274
all front drawer W y/12 0 391,42,0,9,285 391,215,0,9,285
all knob drawer K x/2 6 400,151,0,10,10 423,151,0,16,16
all glide-00 carcass K y/12 3 41,0,-848,19,21 41,32,-848,19,21
all glide-01 carcass K y/12 3 349,0,-848,19,21 349,32,-848,19,21
all glide-10 carcass K y/12 3 41,0,0,19,21 41,32,0,19,21
all glide-11 carcass K y/12 3 349,0,0,19,21 349,32,0,19,21
all glide-20 carcass K y/12 3 41,0,848,19,21 41,32,848,19,21
all glide-21 carcass K y/12 3 349,0,848,19,21 349,32,848,19,21
50 label carcass W y/12 8 247.5,450,578.5,32.5,31.5 247.5,450.2,578.5,32.5,31.5
50/100/200 wear carcass K y/12 1 395,431,725,5,101 395,437,725,5,101
"""
def draw(a,s):
    plates(Kit("used-tv-sideboard",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-tv-sideboard",None,m),s,M,PLATES)
