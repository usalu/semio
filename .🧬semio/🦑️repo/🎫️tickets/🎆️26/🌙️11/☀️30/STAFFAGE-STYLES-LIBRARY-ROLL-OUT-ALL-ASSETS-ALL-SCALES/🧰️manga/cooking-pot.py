"""🖋️ Two loop handles frame a cutaway saucepan with a separate water surface."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['stainless', 'water']
NOTES=text(*["Two loop handles frame a cutaway saucepan with a separate water surface.","Zwei Bügelgriffe rahmen einen aufgeschnittenen Topf mit eigener Wasseroberfläche."])
DECISIONS=bilingual_decisions([["Cut wall, meniscus and steel handle sockets.","Schnittwand, Meniskus und Griffsockel."],["Waterline and open rear wall.","Wasserlinie und offene Rückwand."],["Two handles break the round rim.","Zwei Griffe durchbrechen den runden Rand."],["Two small ears and a dark waterline.","Zwei kleine Ohren und dunkle Wasserlinie."]],["Two loop handles frame a cutaway saucepan with a separate water surface.","Zwei Bügelgriffe rahmen einen aufgeschnittenen Topf mit eigener Wasseroberfläche."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all base pot W y/2 0 0,0,0,71,71 0,3,0,82,82 0,6,0,84,84
all water water L y/2 1 0,5,0,80,80 0,55,0,82,82
all surface surface K y/2 1 0,54,0,82,82 0,56,0,82,82
50 wall-0 pot W z/8 0 -82.386,52,-16.388,2,48 -84,52,0,2,48
50 wall-1 pot W z/8 0 -77.606,52,-32.145,2,48 -82.386,52,-16.388,2,48
50 wall-2 pot W z/8 0 -69.843,52,-46.668,2,48 -77.606,52,-32.145,2,48
50 wall-3 pot W z/8 0 -59.397,52,-59.397,2,48 -69.843,52,-46.668,2,48
50 wall-4 pot W x/8 0 -59.397,52,-59.397,48,2 -46.668,52,-69.843,48,2
50 wall-5 pot W x/8 0 -46.668,52,-69.843,48,2 -32.145,52,-77.606,48,2
50 wall-6 pot W x/8 0 -32.145,52,-77.606,48,2 -16.388,52,-82.386,48,2
50 wall-7 pot W x/8 0 -16.388,52,-82.386,48,2 0,52,-84,48,2
50 wall-8 pot W x/8 0 0,52,-84,48,2 16.388,52,-82.386,48,2
50 wall-9 pot W x/8 0 16.388,52,-82.386,48,2 32.145,52,-77.606,48,2
50 wall-10 pot W x/8 0 32.145,52,-77.606,48,2 46.668,52,-69.843,48,2
50 wall-11 pot W x/8 0 46.668,52,-69.843,48,2 59.397,52,-59.397,48,2
50 wall-12 pot W z/8 0 59.397,52,-59.397,2,48 69.843,52,-46.668,2,48
50 wall-13 pot W z/8 0 69.843,52,-46.668,2,48 77.606,52,-32.145,2,48
50 wall-14 pot W z/8 0 77.606,52,-32.145,2,48 82.386,52,-16.388,2,48
50 wall-15 pot W z/8 0 82.386,52,-16.388,2,48 84,52,0,2,48
100 wall-0 pot W z/8 0 -81.138,52,-21.741,2,48 -84,52,0,2,48
100 wall-1 pot W z/8 0 -72.746,52,-42,2,48 -81.138,52,-21.741,2,48
100 wall-2 pot W z/8 0 -59.397,52,-59.397,2,48 -72.746,52,-42,2,48
100 wall-3 pot W x/8 0 -59.397,52,-59.397,48,2 -42,52,-72.746,48,2
100 wall-4 pot W x/8 0 -42,52,-72.746,48,2 -21.741,52,-81.138,48,2
100 wall-5 pot W x/8 0 -21.741,52,-81.138,48,2 0,52,-84,48,2
100 wall-6 pot W x/8 0 0,52,-84,48,2 21.741,52,-81.138,48,2
100 wall-7 pot W x/8 0 21.741,52,-81.138,48,2 42,52,-72.746,48,2
100 wall-8 pot W x/8 0 42,52,-72.746,48,2 59.397,52,-59.397,48,2
100 wall-9 pot W z/8 0 59.397,52,-59.397,2,48 72.746,52,-42,2,48
100 wall-10 pot W z/8 0 72.746,52,-42,2,48 81.138,52,-21.741,2,48
100 wall-11 pot W z/8 0 81.138,52,-21.741,2,48 84,52,0,2,48
200 wall-0 pot W z/8 0 -77.606,52,-32.145,2,48 -84,52,0,2,48
200 wall-1 pot W z/8 0 -59.397,52,-59.397,2,48 -77.606,52,-32.145,2,48
200 wall-2 pot W x/8 0 -59.397,52,-59.397,48,2 -32.145,52,-77.606,48,2
200 wall-3 pot W x/8 0 -32.145,52,-77.606,48,2 0,52,-84,48,2
200 wall-4 pot W x/8 0 0,52,-84,48,2 32.145,52,-77.606,48,2
200 wall-5 pot W x/8 0 32.145,52,-77.606,48,2 59.397,52,-59.397,48,2
200 wall-6 pot W z/8 0 59.397,52,-59.397,2,48 77.606,52,-32.145,2,48
200 wall-7 pot W z/8 0 77.606,52,-32.145,2,48 84,52,0,2,48
500 wall-0 pot W z/8 0 -72.746,52,-42,2,48 -84,52,0,2,48
500 wall-1 pot W z/8 0 -42,52,-72.746,2,48 -72.746,52,-42,2,48
500 wall-2 pot W x/8 0 -42,52,-72.746,48,2 0,52,-84,48,2
500 wall-3 pot W x/8 0 0,52,-84,48,2 42,52,-72.746,48,2
500 wall-4 pot W x/8 0 42,52,-72.746,48,2 72.746,52,-42,48,2
500 wall-5 pot W z/8 0 72.746,52,-42,2,48 84,52,0,2,48
all ear-0 handles W z/3 0 -85,86,-23,5,4 -112,89,-18,6,4 -120,90,0,5,4 -112,89,18,6,4 -85,86,23,5,4
50/100 socket-0 handles K y/12 0 -81,81,-20.5,3,3.5 -81,91,-20.5,3,3.5
all ear-1 handles W z/3 0 85,86,-23,5,4 112,89,-18,6,4 120,90,0,5,4 112,89,18,6,4 85,86,23,5,4
50/100 socket-1 handles K y/12 0 81,81,-20.5,3,3.5 81,91,-20.5,3,3.5
50 bubble bubbles W y/2 1 16,55,13,3,3 16,57,13,2,2
"""
def draw(a,s):
    plates(Kit("cooking-pot",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("cooking-pot",None,m),s,M,PLATES)
