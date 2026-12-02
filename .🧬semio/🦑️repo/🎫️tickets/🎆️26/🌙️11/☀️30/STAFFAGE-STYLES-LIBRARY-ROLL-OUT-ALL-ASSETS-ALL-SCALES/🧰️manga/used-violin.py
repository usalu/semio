"""🖋️ A worn student violin lies in a velvet-lined case beside its bow and slack shoulder strap."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['spruce-top-aged', 'maple-flamed', 'maple-bare-worn', 'maple-bridge', 'ebony', 'string-steel', 'brazilwood', 'winding-silver', 'horsehair', 'rosin', 'covered-plywood', 'leathercloth-scuffed', 'velvet-lining', 'nickel-steel', 'pp-webbing', 'sticker-paper']
NOTES=text(*["A worn student violin lies in a velvet-lined case beside its bow and slack shoulder strap.","Eine gebrauchte Schülergeige liegt mit Bogen und losem Schultergurt im Samtkoffer."])
DECISIONS=bilingual_decisions([["Four strings, bridge and sound holes.","Vier Saiten, Steg und Schalllöcher."],["Paired strings and narrow waist.","Saitenpaare und schmale Taille."],["Two strings and separate bow.","Zwei Saiten und eigener Bogen."],["Violin silhouette and bow.","Geigenkontur und Bogen."]],["A worn student violin lies in a velvet-lined case beside its bow and slack shoulder strap.","Eine gebrauchte Schülergeige liegt mit Bogen und losem Schultergurt im Samtkoffer."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bed case L y/12 12 0,0,0,400,123 0,9,0,400,123
all rail-120 case K y/12 10 0,8,-120,400,3 0,81,-120,400,3
all rail120 case K y/12 10 0,8,120,400,3 0,81,120,400,3
all end-396 case W y/12 10 -396,7,0,4,122 -396,82,0,4,122
all end396 case W y/12 10 396,7,0,4,122 396,82,0,4,122
all lid lid W y/12 10 0,80,124,400,6 0,330,186,400,6
all lid-edge-395 lid K y/10 11 -395,80,130,5,14 -395,328,186,5,15
all lid-edge395 lid K y/10 11 395,80,130,5,14 395,328,186,5,15
all strap strap K x/8 14 -370,68,-130,3,12 -319,6,-325,3,12 -188,4,-550,3,12 42,4,-676,3,12 224,4,-511,3,12 345,68,-128,3,12
all body violin W x/2 0 -293,57,0,18,23 -267,58,0,22,78 -207,59,0,24,103 -146,59,0,24,91 -111,58,0,22,59 -75,59,0,22,56 -48,59,0,23,77 -11,59,0,22,83 40,58,0,21,65 65,58,0,18,22
all neck violin W x/4 2 39,57,0,13,22 250,62,0,11,13 280,62,0,15,20
all scroll violin W x/2 1 264,64,0,14,15 285,65,0,20,20 300,65,0,12,12
all board violin K x/5 4 -31,85,0,3,20 247,76,0,4,13
all bridge violin W y/5 3 -97,79,0,4,25 -97,105,0,3,21
all tail violin K x/4 4 -279,82,0,3,7 -213,90,0,4,19
50 string0 violin K x/2 5 -217,95,-15.3,1,1 -97,106,-17,1,1 247,81,-11.9,1,1
50 string1 violin K x/2 5 -217,95,-5.1,1,1 -97,106,-5.667,1,1 247,81,-3.967,1,1
50 string2 violin K x/2 5 -217,95,5.1,1,1 -97,106,5.667,1,1 247,81,3.967,1,1
50 string3 violin K x/2 5 -217,95,15.3,1,1 -97,106,17,1,1 247,81,11.9,1,1
100 string0 violin K x/2 5 -217,95,-15.3,1,1 -97,106,-17,1,1 247,81,-11.9,1,1
100 string1 violin K x/2 5 -217,95,0,1,1 -97,106,0,1,1 247,81,0,1,1
100 string2 violin K x/2 5 -217,95,15.3,1,1 -97,106,17,1,1 247,81,11.9,1,1
200 string0 violin K x/2 5 -217,95,-15.3,1,1 -97,106,-17,1,1 247,81,-11.9,1,1
200 string1 violin K x/2 5 -217,95,15.3,1,1 -97,106,17,1,1 247,81,11.9,1,1
500 string0 violin K x/2 5 -217,95,0,1,1 -97,106,0,1,1 247,81,0,1,1
50/100 sound-1 violin K x/2 4 -132,81,-49,3,3 -108,83,-56,3,5 -79,81,-41,2,3
50/100 sound1 violin K x/2 4 -132,81,49,3,3 -108,83,56,3,5 -79,81,41,2,3
all bow-stick bow W x/2 6 -375,275,170,4,4 -40,279,167,4,4 312,277,172,3,3 375,269,175,3,6
all bow-hair bow K x/2 8 -319,258,166,2,2 375,260,175,2,2
all frog bow K y/12 4 -327.5,255,166.5,25.5,4.5 -327.5,274,166.5,25.5,4.5
"""
def draw(a,s):
    plates(Kit("used-violin",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-violin",None,m),s,M,PLATES)
