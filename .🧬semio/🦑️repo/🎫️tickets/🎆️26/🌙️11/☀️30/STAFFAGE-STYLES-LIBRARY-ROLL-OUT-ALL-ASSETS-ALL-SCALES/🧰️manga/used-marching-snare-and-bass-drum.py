"""🖋️ A calfskin bass drum rests in a tubular cradle with its marching snare and padded carriers alongside."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel-coated', 'rubber', 'birch-lacquer', 'calfskin', 'beech-lacquer', 'zinc-nickel', 'steel-nickel', 'aluminium', 'foam-pad', 'birch-ply', 'pvc-wrap', 'pet-coated', 'chrome-steel', 'chrome-brass', 'steel-wire', 'hickory']
NOTES=text(*["A calfskin bass drum rests in a tubular cradle with its marching snare and padded carriers alongside.","Eine Basstrommel mit Kalbfell liegt im Rohrständer neben Marschtrommel und gepolsterten Tragebügeln."])
DECISIONS=bilingual_decisions([["Tension rods, calfskin hoops, throw-off and paired sticks.","Spannstangen, Fellreifen, Abheber und zwei Stöcke."],["Tension hardware and shoulder pads.","Spannbeschläge und Schulterpolster."],["Bass hoop, snare rim and twin carrier arms.","Bassreifen, Snarerand und Tragearme."],["Separate drums, cradle and carriers.","Zwei Trommeln, Ständer und Tragebügel."]],["A calfskin bass drum rests in a tubular cradle with its marching snare and padded carriers alongside.","Eine Basstrommel mit Kalbfell liegt im Rohrständer neben Marschtrommel und gepolsterten Tragebügeln."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bass-shell bass W z/2 2 0,555,-178,305,305 0,555,178,305,305
all skin-186 bass W z/2 3 0,555,-189,301,301 0,555,-183,301,301
all hoop-186 bass K z/2 4 0,555,-195,309,309 0,555,-177,309,309
all skin-face-186 bass W z/2 3 0,555,-195,293,293 0,555,-197,293,293
all skin186 bass W z/2 3 0,555,183,301,301 0,555,189,301,301
all hoop186 bass K z/2 4 0,555,177,309,309 0,555,195,309,309
all skin-face186 bass W z/2 3 0,555,195,293,293 0,555,197,293,293
all snare-shell snare W y/2 10 764,10,0,179,179 764,316,0,179,179
all snare-hoop5 snare K y/2 12 764,5,0,188,188 764,17,0,188,188
all head5 snare W y/2 11 764,15,0,175,175 764,19,0,175,175
all snare-hoop315 snare K y/2 12 764,315,0,188,188 764,327,0,188,188
all head315 snare W y/2 11 764,325,0,175,175 764,329,0,175,175
50 bass-rod0 bass K z/2 5 306,555,-185,4,4 306,555,185,4,4
50 snare-rod0 snare K y/2 13 946,13,0,4,4 946,317,0,4,4
50 bass-rod1 bass K z/2 5 247.559,734.862,-185,4,4 247.559,734.862,185,4,4
50 snare-rod1 snare K y/2 13 911.241,13,106.977,4,4 911.241,317,106.977,4,4
50 bass-rod2 bass K z/2 5 94.559,846.023,-185,4,4 94.559,846.023,185,4,4
50 snare-rod2 snare K y/2 13 820.241,13,173.092,4,4 820.241,317,173.092,4,4
50 bass-rod3 bass K z/2 5 -94.559,846.023,-185,4,4 -94.559,846.023,185,4,4
50 snare-rod3 snare K y/2 13 707.759,13,173.092,4,4 707.759,317,173.092,4,4
50 bass-rod4 bass K z/2 5 -247.559,734.862,-185,4,4 -247.559,734.862,185,4,4
50 snare-rod4 snare K y/2 13 616.759,13,106.977,4,4 616.759,317,106.977,4,4
50 bass-rod5 bass K z/2 5 -306,555,-185,4,4 -306,555,185,4,4
50 snare-rod5 snare K y/2 13 582,13,0,4,4 582,317,0,4,4
50 bass-rod6 bass K z/2 5 -247.559,375.138,-185,4,4 -247.559,375.138,185,4,4
50 snare-rod6 snare K y/2 13 616.759,13,-106.977,4,4 616.759,317,-106.977,4,4
50 bass-rod7 bass K z/2 5 -94.559,263.977,-185,4,4 -94.559,263.977,185,4,4
50 snare-rod7 snare K y/2 13 707.759,13,-173.092,4,4 707.759,317,-173.092,4,4
50 bass-rod8 bass K z/2 5 94.559,263.977,-185,4,4 94.559,263.977,185,4,4
50 snare-rod8 snare K y/2 13 820.241,13,-173.092,4,4 820.241,317,-173.092,4,4
50 bass-rod9 bass K z/2 5 247.559,375.138,-185,4,4 247.559,375.138,185,4,4
50 snare-rod9 snare K y/2 13 911.241,13,-106.977,4,4 911.241,317,-106.977,4,4
100 bass-rod0 bass K z/2 5 306,555,-185,4,4 306,555,185,4,4
100 snare-rod0 snare K y/2 13 946,13,0,4,4 946,317,0,4,4
100 bass-rod1 bass K z/2 5 216.375,771.375,-185,4,4 216.375,771.375,185,4,4
100 snare-rod1 snare K y/2 13 892.693,13,128.693,4,4 892.693,317,128.693,4,4
100 bass-rod2 bass K z/2 5 0,861,-185,4,4 0,861,185,4,4
100 snare-rod2 snare K y/2 13 764,13,182,4,4 764,317,182,4,4
100 bass-rod3 bass K z/2 5 -216.375,771.375,-185,4,4 -216.375,771.375,185,4,4
100 snare-rod3 snare K y/2 13 635.307,13,128.693,4,4 635.307,317,128.693,4,4
100 bass-rod4 bass K z/2 5 -306,555,-185,4,4 -306,555,185,4,4
100 snare-rod4 snare K y/2 13 582,13,0,4,4 582,317,0,4,4
100 bass-rod5 bass K z/2 5 -216.375,338.625,-185,4,4 -216.375,338.625,185,4,4
100 snare-rod5 snare K y/2 13 635.307,13,-128.693,4,4 635.307,317,-128.693,4,4
100 bass-rod6 bass K z/2 5 0,249,-185,4,4 0,249,185,4,4
100 snare-rod6 snare K y/2 13 764,13,-182,4,4 764,317,-182,4,4
100 bass-rod7 bass K z/2 5 216.375,338.625,-185,4,4 216.375,338.625,185,4,4
100 snare-rod7 snare K y/2 13 892.693,13,-128.693,4,4 892.693,317,-128.693,4,4
200 bass-rod0 bass K z/2 5 306,555,-185,4,4 306,555,185,4,4
200 snare-rod0 snare K y/2 13 946,13,0,4,4 946,317,0,4,4
200 bass-rod1 bass K z/2 5 153,820.004,-185,4,4 153,820.004,185,4,4
200 snare-rod1 snare K y/2 13 855,13,157.617,4,4 855,317,157.617,4,4
200 bass-rod2 bass K z/2 5 -153,820.004,-185,4,4 -153,820.004,185,4,4
200 snare-rod2 snare K y/2 13 673,13,157.617,4,4 673,317,157.617,4,4
200 bass-rod3 bass K z/2 5 -306,555,-185,4,4 -306,555,185,4,4
200 snare-rod3 snare K y/2 13 582,13,0,4,4 582,317,0,4,4
200 bass-rod4 bass K z/2 5 -153,289.996,-185,4,4 -153,289.996,185,4,4
200 snare-rod4 snare K y/2 13 673,13,-157.617,4,4 673,317,-157.617,4,4
200 bass-rod5 bass K z/2 5 153,289.996,-185,4,4 153,289.996,185,4,4
200 snare-rod5 snare K y/2 13 855,13,-157.617,4,4 855,317,-157.617,4,4
500 bass-rod0 bass K z/2 5 306,555,-185,4,4 306,555,185,4,4
500 snare-rod0 snare K y/2 13 946,13,0,4,4 946,317,0,4,4
500 bass-rod1 bass K z/2 5 0,861,-185,4,4 0,861,185,4,4
500 snare-rod1 snare K y/2 13 764,13,182,4,4 764,317,182,4,4
500 bass-rod2 bass K z/2 5 -306,555,-185,4,4 -306,555,185,4,4
500 snare-rod2 snare K y/2 13 582,13,0,4,4 582,317,0,4,4
500 bass-rod3 bass K z/2 5 0,249,-185,4,4 0,249,185,4,4
500 snare-rod3 snare K y/2 13 764,13,-182,4,4 764,317,-182,4,4
all stand-floor-151 stand K x/2 1 -263,14,-151,14,14 262,14,-151,14,14
all cradle-left-151 stand W y/2 0 -245,19,-151,12,12 -190,335,-151,12,12
all cradle-right-151 stand W y/2 0 244,19,-151,12,12 191,335,-151,12,12
all cross-151 stand W x/2 0 -190,264,-151,13,13 191,264,-151,13,13
all stand-floor151 stand K x/2 1 -263,14,151,14,14 262,14,151,14,14
all cradle-left151 stand W y/2 0 -245,19,151,12,12 -190,335,151,12,12
all cradle-right151 stand W y/2 0 244,19,151,12,12 191,335,151,12,12
all cross151 stand W x/2 0 -190,264,151,13,13 191,264,151,13,13
all bass-plate bass-carrier W y/12 7 -361,505,0,11,108 -361,641,0,11,108
all bass-strap-96 bass-carrier W y/4 7 -361,552,-96,11,13 -399,910,-96,13,16 -420,977,-96,13,17 -477,1015,-96,17,20
all bass-pad-96 bass-carrier K x/2 8 -561,970,-96,13,13 -476,1015,-96,13,13
all bass-mount-96 bass-carrier K x/2 7 -361,552,-96,12,12 -270,502,-96,12,12
all bass-strap96 bass-carrier W y/4 7 -361,552,96,11,13 -399,910,96,13,16 -420,977,96,13,17 -477,1015,96,17,20
all bass-pad96 bass-carrier K x/2 8 -561,970,96,13,13 -476,1015,96,13,13
all bass-mount96 bass-carrier K x/2 7 -361,552,96,12,12 -270,502,96,12,12
all snare-plate snare-carrier W y/12 7 500,241,0,11,108 500,377,0,11,108
all snare-strap-96 snare-carrier W y/4 7 500,288,-96,11,13 462,659,-96,13,16 441,726,-96,13,17 384,764,-96,17,20
all snare-pad-96 snare-carrier K y/2 8 363,719,-96,13,13 385,764,-96,13,13
all snare-mount-96 snare-carrier K x/2 7 500,288,-96,12,12 640,238,-96,12,12
all snare-strap96 snare-carrier W y/4 7 500,288,96,11,13 462,659,96,13,16 441,726,96,13,17 384,764,96,17,20
all snare-pad96 snare-carrier K y/2 8 363,719,96,13,13 385,764,96,13,13
all snare-mount96 snare-carrier K x/2 7 500,288,96,12,12 640,238,96,12,12
all stick-l stick-l K x/2 15 586,337,35,5,5 966,342,35,5,5
all stick-r stick-r K x/2 15 586,337,-35,5,5 966,342,-35,5,5
50/100 strainer snare-strainer K y/12 12 763.5,91,-201,23.5,15 763.5,178,-201,23.5,15
"""
def draw(a,s):
    plates(Kit("used-marching-snare-and-bass-drum",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-marching-snare-and-bass-drum",None,m),s,M,PLATES)
