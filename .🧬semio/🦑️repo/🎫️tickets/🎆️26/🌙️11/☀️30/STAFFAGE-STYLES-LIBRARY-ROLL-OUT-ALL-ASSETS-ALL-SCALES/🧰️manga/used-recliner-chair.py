"""🖋️ Four waterfall cushions sit above a hinged footrest and taped arm roll."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['pvc-faux-leather', 'pu-foam', 'polyester-fibre', 'chipboard-p2', 'spruce-c24', 'birch-plywood', 'steel-black', 'polypropylene', 'moving-blanket', 'parcel-tape']
NOTES=text(*["Four waterfall cushions sit above a hinged footrest and taped arm roll.","Vier Kaskadenpolster liegen über einer klappbaren Fußstütze und einer geflickten Armrolle."])
DECISIONS=bilingual_decisions([["Tape, lever, rivets and pillow divisions.","Klebeband, Hebel, Nieten und Polsterfugen."],["Separate waterfall pads and release lever.","Einzelne Rückenpolster und Hebel."],["Broad back rolls and linked footrest.","Breite Rückenrollen und gelenkige Fußstütze."],["Dark arm boxes frame a pale seat.","Dunkle Armkästen rahmen den hellen Sitz."]],["Four waterfall cushions sit above a hinged footrest and taped arm roll.","Vier Kaskadenpolster liegen über einer klappbaren Fußstütze und einer geflickten Armrolle."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket W y/12 8 460,0,0,500,450 460,20,0,500,450
all plinth frame K y/12 3 461.5,33,0,351.5,358 461.5,358,0,351.5,358
all arm-0 frame D y/5 0 452,47,-343,338,71 461,420,-343,390,77 460,544,-343,382,76
all roll-0 frame W x/3 0 77,545,-343,47,63 185,573,-343,66,79 745,575,-343,69,82 860,550,-343,51,60
50/100 glide-0 glides K y/12 7 153,20,-343,27,20 153,47,-343,27,20
all arm-1 frame D y/5 0 452,47,343,338,71 461,420,343,390,77 460,544,343,382,76
all roll-1 frame W x/3 0 77,545,343,47,63 185,573,343,66,79 745,575,343,69,82 860,550,343,51,60
50/100 glide-1 glides K y/12 7 153,20,343,27,20 153,47,343,27,20
all seat seat W y/5 0 485,350,0,284,274 510,396,0,303,280 518,452,0,298,277 501,469,0,279,260
all pillow-0 back W y/4 0 192,429,0,58,264 180,482,0,75,282 172,546,0,75,279 164,591,0,60,260
all pillow-1 back W y/4 0 163,570,0,65,264 151,623,0,82,282 143,687,0,82,279 135,732,0,67,260
all pillow-2 back W y/4 0 135,718,0,68,264 123,771,0,85,282 115,835,0,85,279 107,880,0,70,260
all pillow-3 back W y/4 0 109,866,0,69,264 97,919,0,86,282 89,983,0,86,279 81,1028,0,71,260
all pad footrest W y/6 0 803,136,0,44,246 819,180,0,55,272 829,337,0,55,273 810,360,0,41,255
all link link K y/12 6 785.5,126,0,28.5,219 785.5,150,0,28.5,219
all release lever K y/4 7 598,370,-423,15,12 615,435,-434,12,10
50/100/200 tape frame K y/12 9 656,611,-357.5,31,39.5 656,634,-357.5,31,39.5
50 nick frame K y/12 0 747,616,-389,12,7 747,625,-389,12,7
"""
def draw(a,s):
    plates(Kit("used-recliner-chair",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-recliner-chair",None,m),s,M,PLATES)
