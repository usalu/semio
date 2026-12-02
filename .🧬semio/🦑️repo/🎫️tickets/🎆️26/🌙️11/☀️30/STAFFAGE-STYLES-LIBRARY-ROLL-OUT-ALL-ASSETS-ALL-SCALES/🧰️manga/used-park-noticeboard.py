"""🖋️ A gable roof shelters a faded park map on mismatched larch posts."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['larch-weathered', 'larch-fresh', 'larch-painted', 'plywood-painted', 'softboard', 'poster-paper', 'laminated-glass', 'roof-deck', 'moss', 'zinc-weathered', 'titanium-zinc', 'concrete-weathered', 'gas-spring']
NOTES=text(*["A gable roof shelters a faded park map on mismatched larch posts.","Ein Satteldach schützt den verblichenen Parkplan auf zwei unterschiedlichen Lärchenpfosten."])
DECISIONS=bilingual_decisions([["Map paths, glass fractures and two gas springs.","Kartenwege, Glasrisse und zwei Gasfedern."],["Map, door rails and supports.","Karte, Türrahmen und Stützen."],["Map blocks and hinged frame.","Kartenflächen und Klapprahmen."],["Roof ridge, display and two posts.","Dachfirst, Schaukasten und zwei Pfosten."]],["A gable roof shelters a faded park map on mismatched larch posts.","Ein Satteldach schützt den verblichenen Parkplan auf zwei unterschiedlichen Lärchenpfosten."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all l-base footing-l W y/12 11 0,-800,810,200,200 0,-8,810,200,200
all l-shoe post-l K y/12 9 0,-25,810,73,72 0,176,810,73,72
all l-post post-l L y/12 0 0,38,810,57,58 0,2075,810,57,58
all springl strut-l K y/2 12 0,1550,700.65,9,9 52,1725,700.65,9,9
all rodl rod-l W y/2 12 44,1698,700.65,4,4 76,1801,700.65,4,4
all r-base footing-r W y/12 11 0,-800,-810,200,200 0,-8,-810,200,200
all r-shoe post-r K y/12 9 0,-25,-810,73,72 0,176,-810,73,72
all r-post post-r W y/12 1 0,38,-810,57,58 0,2075,-810,57,58
all springr strut-r K y/2 12 0,1550,-700.65,9,9 52,1725,-700.65,9,9
all rodr rod-r W y/2 12 44,1698,-700.65,4,4 76,1801,-700.65,4,4
all case case W y/12 3 -6.5,950,0,66.5,752 -6.5,1950,0,66.5,752
all cork case L y/12 4 62.5,981,0,2.5,716 62.5,1917,0,2.5,716
all map case W y/12 5 67,1014,1,1,657 67,1883,1,1,657
all stile-732 door K y/12 2 83.5,949,-732,8.5,18 83.5,1950,-732,8.5,18
all stile732 door K y/12 2 83.5,949,732,8.5,18 83.5,1950,732,8.5,18
all rail961 door W y/12 2 84,946,0,9,748 84,976,0,9,748
all rail1937 door W y/12 2 84,1922,0,9,748 84,1952,0,9,748
all roof-1 roof K x/12 7 -280,2042,0,13,998 0,2157,0,15,998
all roof1 roof K x/12 7 0,2157,0,15,998 280,2042,0,13,998
50/100/200/500 path0-plus-1 case K z/2 5 70,1120,-520,10,10 70,1240,-380,10,10
50/100/200/500 path0-plus-2 case K y/2 5 70,1240,-380,10,10 70,1390,-342,10,10
50/100/200/500 path0-plus-3 case K z/2 5 70,1390,-342,10,10 70,1450,-112,10,10
50/100/200/500 path0-plus-4 case K z/2 5 70,1450,-112,10,10 70,1580,47,10,10
50/100/200/500 path0-plus-5 case K z/2 5 70,1580,47,10,10 70,1680,200,10,10
50/100/200/500 path0-plus-6 case K z/2 5 70,1680,200,10,10 70,1700,425,10,10
50/100/200 path1-plus-1 case K z/2 5 70,1245,307,6,6 70,1175,471,6,6
50/100/200 path1-plus-2 case K y/2 5 70,1245,307,6,6 70,1390,236,6,6
50/100/200 path1-plus-3 case K z/2 5 70,1430,43,6,6 70,1390,236,6,6
50/100/200 path1-plus-4 case K z/2 5 70,1450,-112,6,6 70,1430,43,6,6
50/100 path2-plus-1 case K z/2 5 70,1696,-548,6,6 70,1580,-362,6,6
50/100 path2-plus-2 case K z/2 5 70,1580,-362,6,6 70,1510,-285,6,6
50/100 path2-plus-3 case K z/2 5 70,1510,-285,6,6 70,1450,-112,6,6
50/100/200 woodland0 case L x/2 5 69,1310,260,48,90 71,1310,260,48,90
50/100/200 woodland1 case L x/2 5 69,1500,-382,48,90 71,1500,-382,48,90
50/100/200 woodland2 case L x/2 5 69,1530,484,48,90 71,1530,484,48,90
50 crack0 door K y/2 6 93,1659,566,2,2 93,1750,610,2,2
50 crack1 door K z/2 6 93,1649,523,2,2 93,1659,566,2,2
50 crack2 door K y/2 6 93,1577,552,2,2 93,1659,566,2,2
"""
def draw(a,s):
    plates(Kit("used-park-noticeboard",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-park-noticeboard",None,m),s,M,PLATES)
