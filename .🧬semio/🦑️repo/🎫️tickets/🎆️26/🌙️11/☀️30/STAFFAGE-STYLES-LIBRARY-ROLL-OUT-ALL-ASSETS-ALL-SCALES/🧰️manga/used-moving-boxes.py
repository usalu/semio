"""🖋️ Three worn cartons with hand slots rest on flattened cardboard, with four movable lid flaps on the top carton."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['kraft-board', 'kraft-board-worn', 'packing-tape', 'paper-label']
NOTES=text(*["Three worn cartons with hand slots rest on flattened cardboard, with four movable lid flaps on the top carton.","Drei gebrauchte Umzugskartons mit Griffschlitzen stehen auf flacher Pappe, vier Deckellaschen schließen den obersten Karton."])
DECISIONS=bilingual_decisions([["Torn hand holes, tape, label and creased board.","Ausgerissene Grifflöcher, Klebeband, Etikett und Knick."],["Hand slots, folded flaps and old labels.","Griffschlitze, Faltlaschen und alte Etiketten."],["Stack seams, holes and taped lids.","Stapelfugen, Griffe und verklebte Deckel."],["Three cartons and four moving flaps.","Drei Kartons und vier bewegliche Laschen."]],["Three worn cartons with hand slots rest on flattened cardboard, with four movable lid flaps on the top carton.","Drei gebrauchte Umzugskartons mit Griffschlitzen stehen auf flacher Pappe, vier Deckellaschen schließen den obersten Karton."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all flat flat-box L y/12 1 0,0,0,480,350 0,14,0,480,350
all base1 box-1 L y/12 0 0,14,0,307,172 0,22,0,307,172
all side1-172 box-1 W y/12 0 0,18,-172,307,3 0,356,-172,307,3
all side1172 box-1 W y/12 0 0,18,172,307,3 0,356,172,307,3
all end1-307 box-1 W y/12 0 -307,17,0,3,172 -307,264,0,3,172
all handle-jamb1-307-minus-108 box-1 W y/12 0 -307,262,-108,3,64 -307,295,-108,3,64
all handle-jamb1-307-plus-108 box-1 W y/12 0 -307,262,108,3,64 -307,295,108,3,64
all header1-307 box-1 W y/12 0 -307,293,0,3,172 -307,356,0,3,172
all end1307 box-1 W y/12 0 307,17,0,3,172 307,264,0,3,172
all handle-jamb1307-minus-108 box-1 W y/12 0 307,262,-108,3,64 307,295,-108,3,64
all handle-jamb1307-plus-108 box-1 W y/12 0 307,262,108,3,64 307,295,108,3,64
all header1307 box-1 W y/12 0 307,293,0,3,172 307,356,0,3,172
all lid1 box-1 W y/12 0 0,349,0,307,172 0,356,0,307,172
50/100/200 tape1 box-1 L y/12 2 0,356,0,307,22 0,357,0,307,22
50/100 label1 box-1 L y/12 3 -143,126,175.5,69,1.5 -143,198,175.5,69,1.5
50 strike1 box-1 K x/2 3 -200,137,177,3,3 -82,186,177,3,3
all base2 box-2 L y/12 0 0,356,0,307,172 0,364,0,307,172
all side2-172 box-2 W y/12 0 0,360,-172,307,3 0,710,-172,307,3
all side2172 box-2 W y/12 0 0,360,172,307,3 0,710,172,307,3
all end2-307 box-2 W y/12 0 -307,359,0,3,172 -307,618,0,3,172
all handle-jamb2-307-minus-108 box-2 W y/12 0 -307,616,-108,3,64 -307,649,-108,3,64
all handle-jamb2-307-plus-108 box-2 W y/12 0 -307,616,108,3,64 -307,649,108,3,64
all header2-307 box-2 W y/12 0 -307,647,0,3,172 -307,710,0,3,172
all end2307 box-2 W y/12 0 307,359,0,3,172 307,618,0,3,172
all handle-jamb2307-minus-108 box-2 W y/12 0 307,616,-108,3,64 307,649,-108,3,64
all handle-jamb2307-plus-108 box-2 W y/12 0 307,616,108,3,64 307,649,108,3,64
all header2307 box-2 W y/12 0 307,647,0,3,172 307,710,0,3,172
all lid2 box-2 W y/12 0 0,703,0,307,172 0,710,0,307,172
50/100/200 tape2 box-2 L y/12 2 0,710,0,307,22 0,711,0,307,22
50/100 label2 box-2 L y/12 3 -143,468,175.5,69,1.5 -143,540,175.5,69,1.5
50 strike2 box-2 K x/2 3 -200,479,177,3,3 -82,528,177,3,3
all base3 box-3 L y/12 0 0,710,0,307,172 0,718,0,307,172
all side3-172 box-3 W y/12 0 0,714,-172,307,3 0,1050,-172,307,3
all side3172 box-3 W y/12 0 0,714,172,307,3 0,1050,172,307,3
all end3-307 box-3 W y/12 0 -307,713,0,3,172 -307,958,0,3,172
all handle-jamb3-307-minus-108 box-3 W y/12 0 -307,956,-108,3,64 -307,989,-108,3,64
all handle-jamb3-307-plus-108 box-3 W y/12 0 -307,956,108,3,64 -307,989,108,3,64
all header3-307 box-3 W y/12 0 -307,987,0,3,172 -307,1050,0,3,172
all end3307 box-3 W y/12 0 307,713,0,3,172 307,958,0,3,172
all handle-jamb3307-minus-108 box-3 W y/12 0 307,956,-108,3,64 307,989,-108,3,64
all handle-jamb3307-plus-108 box-3 W y/12 0 307,956,108,3,64 307,989,108,3,64
all header3307 box-3 W y/12 0 307,987,0,3,172 307,1050,0,3,172
50/100 label3 box-3 L y/12 3 -143,822,175.5,69,1.5 -143,894,175.5,69,1.5
50 strike3 box-3 K x/2 3 -200,833,177,3,3 -82,882,177,3,3
all flapr flap-r W y/12 0 0,1057,-86.5,307,85.5 0,1064,-86.5,307,85.5
all flapl flap-l W y/12 0 0,1057,86.5,307,85.5 0,1064,86.5,307,85.5
all flapf flap-f W y/12 0 231,1050,0,76,168 231,1057,0,76,168
all flapb flap-b W y/12 0 -231,1050,0,76,168 -231,1057,0,76,168
50/100/200 tape-top flap-r L y/12 2 0,1063,-13.5,305,12.5 0,1065,-13.5,305,12.5
50/100 crease box-1 K x/2 1 -283,98,176,2,2 -88,56,176,2,2
50 crease-tail box-1 K x/2 1 -88,56,176,2,2 64,75,176,2,2
"""
def draw(a,s):
    plates(Kit("used-moving-boxes",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-moving-boxes",None,m),s,M,PLATES)
