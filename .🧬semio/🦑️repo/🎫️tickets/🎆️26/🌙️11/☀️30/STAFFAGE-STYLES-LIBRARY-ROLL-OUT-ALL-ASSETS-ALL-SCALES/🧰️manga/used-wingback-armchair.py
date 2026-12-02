"""🖋️ Flared wings, rolled arms and a sagged cushion face a matching low stool."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['velour-cotton', 'velour-faded', 'beech-stained', 'beech-frame', 'birch-plywood', 'spring-steel', 'brass-aged', 'pe-glide', 'moving-blanket', 'cardboard']
NOTES=text(*["Flared wings, rolled arms and a sagged cushion face a matching low stool.","Ausgestellte Ohren, gerollte Armlehnen und eine eingesunkene Sitzfläche stehen einem passenden Hocker gegenüber."])
DECISIONS=bilingual_decisions([["Turned legs with brass shoes and arm label.","Gedrechselte Messingfüße und Etikett."],["Wing profiles, ferrules and stool cushion.","Ohrenprofile, Beschläge und Hockerpolster."],["Rolled arms flank the back wings.","Gerollte Armlehnen flankieren die Ohren."],["Chair and stool read as a pair.","Sessel und Hocker bleiben als Paar lesbar."]],["Flared wings, rolled arms and a sagged cushion face a matching low stool.","Ausgestellte Ohren, gerollte Armlehnen und eine eingesunkene Sitzfläche stehen einem passenden Hocker gegenüber."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all pad blanket W y/12 8 700,0,0,750,500 700,12,0,750,500
all apron frame K y/6 3 442,158,0,348,364 442,310,0,348,364
all seat seat W y/5 0 479,301,0,278,272 489,343,0,295,281 504,412,0,278,264
all back back W y/4 0 198,226,0,77,269 182,493,0,81,285 104,961,0,75,286 102,1112,0,58,214
all wing-0 back W y/4 1 183,545,-260,57,38 197,780,-285,95,52 196,983,-288,103,54 141,1063,-278,61,44
all arm-0 frame W x/3 0 156,498,-324,94,64 284,533,-326,93,61 692,511,-329,87,68 771,493,-329,61,62
all leg-0rear leg-rear W y/2 2 106,12,-303,18,18 106,70,-299,25,25 106,109,-296,18,18 106,164,-295,31,31
50/100 shoe-0rear leg-rear K y/12 6 106,12,-303,19,19 106,42,-303,19,19
all leg-0front leg-front W y/2 2 740,12,-303,18,18 740,70,-299,25,25 740,109,-296,18,18 740,164,-295,31,31
50/100 shoe-0front leg-front K y/12 6 740,12,-303,19,19 740,42,-303,19,19
all wing-1 back W y/4 1 183,545,260,57,38 197,780,285,95,52 196,983,288,103,54 141,1063,278,61,44
all arm-1 frame W x/3 0 156,498,324,94,64 284,533,326,93,61 692,511,329,87,68 771,493,329,61,62
all leg-1rear leg-rear W y/2 2 106,12,303,18,18 106,70,299,25,25 106,109,296,18,18 106,164,295,31,31
50/100 shoe-1rear leg-rear K y/12 6 106,12,303,19,19 106,42,303,19,19
all leg-1front leg-front W y/2 2 740,12,303,18,18 740,70,299,25,25 740,109,296,18,18 740,164,295,31,31
50/100 shoe-1front leg-front K y/12 6 740,12,303,19,19 740,42,303,19,19
all stool-pad stool W y/5 0 1162,179,0,238,262 1162,202,0,251,276 1162,286,0,243,266 1162,307,0,212,237
all stool-foot-00 stool K y/2 2 961,12,-211,16,16 961,183,-211,27,27
all stool-foot-01 stool K y/2 2 961,12,211,16,16 961,183,211,27,27
all stool-foot-10 stool K y/2 2 1362,12,-211,16,16 1362,183,-211,27,27
all stool-foot-11 stool K y/2 2 1362,12,211,16,16 1362,183,211,27,27
50 tag frame W y/12 9 646.5,517,392,21.5,2 646.5,562,392,21.5,2
50/100/200 welt stool K y/12 0 1162,202,267.5,223,3.5 1162,209,267.5,223,3.5
"""
def draw(a,s):
    plates(Kit("used-wingback-armchair",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-wingback-armchair",None,m),s,M,PLATES)
