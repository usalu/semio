"""🖋️ Four arrow fingers turn on individual collars above a rusted post foot."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['zinc-weathered', 'steel-rusted', 'concrete-weathered', 'aluminium-cast-coated', 'sign-foil-weathered', 'sign-foil-sprayed']
NOTES=text(*["Four arrow fingers turn on individual collars above a rusted post foot.","Vier Wegweiserpfeile sitzen auf eigenen Schellen über einem verrosteten Pfostenfuß."])
DECISIONS=bilingual_decisions([["Arrowheads, printed destination bars, collars and labels.","Pfeilspitzen, Zielbalken, Schellen und Aufkleber."],["Directional lettering strokes on four fingers.","Schriftstriche auf vier Richtungsarmen."],["Four arrow blades and cast collars.","Vier Pfeiltafeln und Gussschellen."],["Loose lowest finger and three fixed directions.","Loser unterer Pfeil und drei feste Richtungen."]],["Four arrow fingers turn on individual collars above a rusted post foot.","Vier Wegweiserpfeile sitzen auf eigenen Schellen über einem verrosteten Pfostenfuß."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all footing footing W y/12 2 0,-800,0,151,151 0,0,0,151,151
all shaft post W y/2 0 0,-700,0,38,38 0,2956,0,38,38 0,2975,0,29,29
50/100 rust post K y/2 1 0,-4,0,39,39 0,129,0,39,39
all band1 clamp-1 K y/2 3 0,2217,0,49,49 0,2283,0,49,49
all arrow1 finger-1 W x/12 4 53.62,2250,-45.01,52,9 456.536,2250,-383.228,52,9 490.24,2250,-411.52,64,9 550.754,2250,-462.317,4,9
50/100/200 label1line1 finger-1 K x/2 4 129.879,2262,-97.272,3,3 352.019,2262,-283.742,3,3
50/100 label1line2 finger-1 K x/2 4 129.879,2236,-97.272,3,3 261.631,2236,-207.868,3,3
50 label1line3 finger-1 K x/2 4 129.879,2222,-97.272,3,3 229.459,2222,-180.862,3,3
all band2 clamp-2 K y/2 3 0,2392,0,49,49 0,2458,0,49,49
all arrow2 finger-2 W x/12 4 -675.86,2425,245.898,4,9 -601.6,2425,218.88,64,9 -560.24,2425,203.832,52,9 -65.8,2425,23.94,52,9
50/100/200 label2line1 finger-2 K x/2 4 -427.958,2437,146.124,3,3 -155.358,2437,46.944,3,3
50/100 label2line2 finger-2 K x/2 4 -317.038,2411,105.768,3,3 -155.358,2411,46.944,3,3
50 label2line3 finger-2 K x/2 4 -277.558,2397,91.404,3,3 -155.358,2397,46.944,3,3
all band3 clamp-3 K y/2 3 0,2567,0,49,49 0,2633,0,49,49
all arrow3 finger-3 W x/12 4 60.62,2600,35,52,9 516.136,2600,298,52,9 554.24,2600,320,64,9 622.654,2600,359.5,4,9
50/100/200 label3line1 finger-3 K x/2 4 135.792,2612,88.794,3,3 386.932,2612,233.794,3,3
50/100 label3line2 finger-3 K x/2 4 135.792,2586,88.794,3,3 284.744,2586,174.794,3,3
50 label3line3 finger-3 K x/2 4 135.792,2572,88.794,3,3 248.372,2572,153.794,3,3
all band4 clamp-4 K y/2 3 0,2742,0,49,49 0,2808,0,49,49
all arrow4 finger-4 W x/12 4 -622.654,2775,-359.5,4,9 -554.24,2775,-320,64,9 -516.136,2775,-298,52,9 -60.62,2775,-35,52,9
50/100/200 label4line1 finger-4 K x/2 4 -386.932,2787,-233.794,3,3 -135.792,2787,-88.794,3,3
50/100 label4line2 finger-4 K x/2 4 -284.744,2761,-174.794,3,3 -135.792,2761,-88.794,3,3
50 label4line3 finger-4 K x/2 4 -248.372,2747,-153.794,3,3 -135.792,2747,-88.794,3,3
50 sticker post L y/12 5 36.5,1200,0,3.5,18 36.5,1283,0,3.5,18
"""
def draw(a,s):
    plates(Kit("used-wayfinding-signpost",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-wayfinding-signpost",None,m),s,M,PLATES)
