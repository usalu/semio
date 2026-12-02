"""🖋️ Slotted inclined uprights carry the child seat, footplate and clip-on bow."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['beech-lacquered', 'beech-plywood', 'polypropylene', 'pp-glide', 'wool-felt', 'eva-foam', 'zinc-steel']
NOTES=text(*["Slotted inclined uprights carry the child seat, footplate and clip-on bow.","Geneigte Nutenholme tragen Kindersitz, Fußplatte und Steckbügel."])
DECISIONS=bilingual_decisions([["Seat slots, felt glide and tooth mark.","Sitznuten, Filzgleiter und Bissspur."],["Seat grooves and clipped tray.","Sitznuten und Stecktablett."],["Uprights separate the two plates.","Holme trennen die zwei Platten."],["Open step-chair silhouette on its mat.","Offene Stufenstuhlsilhouette auf der Matte."]],["Slotted inclined uprights carry the child seat, footplate and clip-on bow.","Geneigte Nutenholme tragen Kindersitz, Fußplatte und Steckbügel."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all mat mat W y/12 5 -4,0,6,306,306 -4,12,6,306,306
all runner-r runner-r W x/6 0 -270,35,-216,15,19 202,38,-216,18,19 221,32,-216,13,16
all upright-r upright-r W y/7 0 100,22,-216,33,18 -173,779,-216,32,18 -184,802,-216,23,16
50/100 slot-r0 upright-r K y/12 0 19,245,-198.5,23,1.5 19,249,-198.5,23,1.5
50 slot-r1 upright-r K y/12 0 3.52,288,-198.5,23,1.5 3.52,292,-198.5,23,1.5
50/100 slot-r2 upright-r K y/12 0 -11.6,330,-198.5,23,1.5 -11.6,334,-198.5,23,1.5
50 slot-r3 upright-r K y/12 0 -27.08,373,-198.5,23,1.5 -27.08,377,-198.5,23,1.5
50/100 slot-r4 upright-r K y/12 0 -42.92,417,-198.5,23,1.5 -42.92,421,-198.5,23,1.5
50 slot-r5 upright-r K y/12 0 -58.04,459,-198.5,23,1.5 -58.04,463,-198.5,23,1.5
50/100/200 glide-r runner-r K y/12 3 -215,12,-216,15,12 -215,23,-216,15,12
all runner-l runner-l W x/6 0 -270,35,216,15,19 202,38,216,18,19 221,32,216,13,16
all upright-l upright-l W y/7 0 100,22,216,33,18 -173,779,216,32,18 -184,802,216,23,16
50/100 slot-l0 upright-l K y/12 0 19,245,233.5,23,1.5 19,249,233.5,23,1.5
50 slot-l1 upright-l K y/12 0 3.52,288,233.5,23,1.5 3.52,292,233.5,23,1.5
50/100 slot-l2 upright-l K y/12 0 -11.6,330,233.5,23,1.5 -11.6,334,233.5,23,1.5
50 slot-l3 upright-l K y/12 0 -27.08,373,233.5,23,1.5 -27.08,377,233.5,23,1.5
50/100 slot-l4 upright-l K y/12 0 -42.92,417,233.5,23,1.5 -42.92,421,233.5,23,1.5
50 slot-l5 upright-l K y/12 0 -58.04,459,233.5,23,1.5 -58.04,463,233.5,23,1.5
50/100/200 glide-l runner-l K y/12 4 -215,12,216,15,12 -215,23,216,15,12
all seat seat W y/12 1 30.5,464,0,100.5,207 30.5,482,0,100.5,207
all step footplate W y/12 1 95,244,0,110,207 95,262,0,110,207
all slat-0 backrest W y/12 1 -144,609,0,10,206 -144,663,0,10,206
all slat-1 backrest W y/12 1 -176,729,0,10,206 -176,783,0,10,206
all bar stretcher K y/12 6 57.5,100,0,8.5,217 57.5,124,0,8.5,217
all tray bow W x/6 2 -100,488,0,9,180 53,496,0,11,214 125,502,0,14,201 150,500,0,12,170
"""
def draw(a,s):
    plates(Kit("used-high-chair",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-high-chair",None,m),s,M,PLATES)
