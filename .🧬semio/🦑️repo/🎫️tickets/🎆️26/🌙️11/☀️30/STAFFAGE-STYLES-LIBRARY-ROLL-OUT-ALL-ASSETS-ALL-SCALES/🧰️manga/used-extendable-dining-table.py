"""🖋️ A split beech top opens above butterfly leaves and a shimmed short leg."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['beech-aged', 'beech-pale', 'beech-frame', 'steel-zinc', 'cardboard']
NOTES=text(*["A split beech top opens above butterfly leaves and a shimmed short leg.","Eine geteilte Buchenplatte öffnet sich über Faltblättern und einem unterlegten kurzen Bein."])
DECISIONS=bilingual_decisions([["Cardboard shim, cup ring and edge chip.","Pappunterlage, Tassenrand und Kantenschaden."],["Leaf hinge and contrasting extensions.","Blattscharnier und abgesetzte Einlagen."],["Split top and independent legs.","Geteilte Platte und getrennte Beine."],["A single seam identifies the extension.","Eine Fuge kennzeichnet den Auszug."]],["A split beech top opens above butterfly leaves and a shimmed short leg.","Eine geteilte Buchenplatte öffnet sich über Faltblättern und einem unterlegten kurzen Bein."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all board-0 top-left W y/12 0 349.5,728,0,349.5,450 349.5,750,0,349.5,450
all leg-00 top-left W y/8 2 100,0,-370,23,23 100,615,-370,34,34 100,731,-370,35,35
all leg-01 top-left W y/8 2 100,0,370,23,23 100,615,370,34,34 100,731,370,35,35
all board-1 top-right W y/12 0 1050.5,728,0,349.5,450 1050.5,750,0,349.5,450
all leg-10 leg-rr W y/8 2 1300,16,-370,23,23 1300,615,-370,34,34 1300,731,-370,35,35
all leg-11 top-right W y/8 2 1300,0,370,23,23 1300,615,370,34,34 1300,731,370,35,35
all shim shim K y/12 4 1300,0,-370,75,43 1300,16,-370,75,43
all guide-0 frame K y/12 3 700,655,-330,500,14 700,685,-330,500,14
all guide-1 frame K y/12 3 700,655,330,500,14 700,685,330,500,14
all leaf-a leaf-a W y/12 1 600,683,0,100,428 600,701,0,100,428
all leaf-b leaf-b W y/12 1 600,703,0,100,428 600,723,0,100,428
50 ring-arc top-left K x/2 0 217,750,119,1,2 235,750,134,1,3 258,750,127,1,2
50/100 hinge leaf-a K y/12 3 694,696,0,6,119 694,702,0,6,119
50/100/200 shadow top-right K y/12 0 1050.5,727,443.5,347.5,5.5 1050.5,732,443.5,347.5,5.5
"""
def draw(a,s):
    plates(Kit("used-extendable-dining-table",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-extendable-dining-table",None,m),s,M,PLATES)
