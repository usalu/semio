"""🖋️ Two strapped packs of vertical concrete squares retain independent reusable end slabs."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['concrete-slab', 'pallet-timber', 'pet-strap']
NOTES=text(*["Two strapped packs of vertical concrete squares retain independent reusable end slabs.","Zwei umreifte Pakete stehender Betonplatten behalten einzeln versetzbare Endplatten."])
DECISIONS=bilingual_decisions([["Twenty-two slab edges, arris chips and straps.","Zweiundzwanzig Plattenkanten, Abplatzungen und Bänder."],["Independent slabs lift away from both packs.","Einzelplatten lösen sich aus beiden Paketen."],["Two strapped bundles on pallet blocks.","Zwei Gurtpakete auf Palettenklötzen."],["Edge-standing slabs above fork openings.","Hochkantplatten über Gabeleinfahrten."]],["Two strapped packs of vertical concrete squares retain independent reusable end slabs.","Zwei umreifte Pakete stehender Betonplatten behalten einzeln versetzbare Endplatten."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all runner5 pallet L y/12 1 600,0,-320,600,72 600,26,-320,600,72
all foot70-5 pallet W y/12 1 70,26,-320,66,68 70,118,-320,66,68
all foot604-5 pallet W y/12 1 604,26,-320,66,68 604,118,-320,66,68
all foot1130-5 pallet W y/12 1 1130,26,-320,66,68 1130,118,-320,66,68
all runner325 pallet L y/12 1 600,0,0,600,72 600,26,0,600,72
all foot70-325 pallet W y/12 1 70,26,0,66,68 70,118,0,66,68
all foot604-325 pallet W y/12 1 604,26,0,66,68 604,118,0,66,68
all foot1130-325 pallet W y/12 1 1130,26,0,66,68 1130,118,0,66,68
all runner645 pallet L y/12 1 600,0,320,600,72 600,26,320,600,72
all foot70-645 pallet W y/12 1 70,26,320,66,68 70,118,320,66,68
all foot604-645 pallet W y/12 1 604,26,320,66,68 604,118,320,66,68
all foot1130-645 pallet W y/12 1 1130,26,320,66,68 1130,118,320,66,68
all deck2 pallet W y/12 1 600,118,-328,600,72 600,144,-328,600,72
all deck171 pallet W y/12 1 600,118,-159,600,72 600,144,-159,600,72
all deck330 pallet W y/12 1 600,118,0,600,72 600,144,0,600,72
all deck489 pallet W y/12 1 600,118,159,600,72 600,144,159,600,72
all deck658 pallet W y/12 1 600,118,328,600,72 600,144,328,600,72
all slab0-0 slab-r1 L y/16 0 49,144,0,24,248 49,634,0,24,249 49,644,0,21,242
all slab0-1 slab-r2 W y/16 0 99,144,0,24,248 99,634,0,24,249 99,644,0,21,242
all slab0-2 slab-r3 W y/16 0 149,144,0,24,248 149,634,0,24,249 149,644,0,21,242
50/100 slab0-3 pack-rear W y/16 0 199,144,0,24,248 199,634,0,24,249 199,644,0,21,242
200 slab0-3 pack-rear W y/16 0 224,144,0,49,248 224,634,0,49,249 224,644,0,46,242
500 slab0-3 pack-rear W y/16 0 274,144,0,99,248 274,634,0,99,249 274,644,0,96,242
50/100 slab0-4 pack-rear W y/16 0 249,144,0,24,248 249,634,0,24,249 249,644,0,21,242
50/100 slab0-5 pack-rear L y/16 0 299,144,0,24,248 299,634,0,24,249 299,644,0,21,242
200 slab0-5 pack-rear L y/16 0 324,144,0,49,248 324,634,0,49,249 324,644,0,46,242
50/100 slab0-6 pack-rear W y/16 0 349,144,0,24,248 349,634,0,24,249 349,644,0,21,242
50/100 slab0-7 pack-rear W y/16 0 399,144,0,24,248 399,634,0,24,249 399,644,0,21,242
200 slab0-7 pack-rear W y/16 0 424,144,0,49,248 424,634,0,49,249 424,644,0,46,242
500 slab0-7 pack-rear W y/16 0 474,144,0,99,248 474,634,0,99,249 474,644,0,96,242
50/100 slab0-8 pack-rear W y/16 0 449,144,0,24,248 449,634,0,24,249 449,644,0,21,242
50/100 slab0-9 pack-rear W y/16 0 499,144,0,24,248 499,634,0,24,249 499,644,0,21,242
200 slab0-9 pack-rear W y/16 0 524,144,0,49,248 524,634,0,49,249 524,644,0,46,242
50/100 slab0-10 pack-rear L y/16 0 549,144,0,24,248 549,634,0,24,249 549,644,0,21,242
all lower-rear5 band-rear K x/2 2 24,176,-190,4,4 572,176,-190,4,4
all upper-rear5 band-rear K x/2 2 24,641,-190,4,4 572,641,-190,4,4
all end-rear25-5 band-rear K y/2 2 25,176,-190,4,4 25,641,-190,4,4
all end-rear573-5 band-rear K y/2 2 573,176,-190,4,4 573,641,-190,4,4
all lower-rear385 band-rear K x/2 2 24,176,190,4,4 572,176,190,4,4
all upper-rear385 band-rear K x/2 2 24,641,190,4,4 572,641,190,4,4
all end-rear25-385 band-rear K y/2 2 25,176,190,4,4 25,641,190,4,4
all end-rear573-385 band-rear K y/2 2 573,176,190,4,4 573,641,190,4,4
50/100 slab1-0 pack-front W y/16 0 649,144,0,24,248 649,634,0,24,249 649,644,0,21,242
200 slab1-0 pack-front W y/16 0 674,144,0,49,248 674,634,0,49,249 674,644,0,46,242
500 slab1-0 pack-front W y/16 0 724,144,0,99,248 724,634,0,99,249 724,644,0,96,242
50/100 slab1-1 pack-front W y/16 0 699,144,0,24,248 699,634,0,24,249 699,644,0,21,242
50/100 slab1-2 pack-front W y/16 0 749,144,0,24,248 749,634,0,24,249 749,644,0,21,242
200 slab1-2 pack-front W y/16 0 774,144,0,49,248 774,634,0,49,249 774,644,0,46,242
50/100 slab1-3 pack-front W y/16 0 799,144,0,24,248 799,634,0,24,249 799,644,0,21,242
50/100 slab1-4 pack-front L y/16 0 849,144,0,24,248 849,634,0,24,249 849,644,0,21,242
200 slab1-4 pack-front L y/16 0 874,144,0,49,248 874,634,0,49,249 874,644,0,46,242
500 slab1-4 pack-front W y/16 0 924,144,0,99,248 924,634,0,99,249 924,644,0,96,242
50/100 slab1-5 pack-front W y/16 0 899,144,0,24,248 899,634,0,24,249 899,644,0,21,242
50/100 slab1-6 pack-front W y/16 0 949,144,0,24,248 949,634,0,24,249 949,644,0,21,242
200 slab1-6 pack-front W y/16 0 974,144,0,49,248 974,634,0,49,249 974,644,0,46,242
50/100 slab1-7 pack-front W y/16 0 999,144,0,24,248 999,634,0,24,249 999,644,0,21,242
all slab1-8 slab-f1 W y/16 0 1049,144,0,24,248 1049,634,0,24,249 1049,644,0,21,242
all slab1-9 slab-f2 L y/16 0 1099,144,0,24,248 1099,634,0,24,249 1099,644,0,21,242
all slab1-10 slab-f3 W y/16 0 1149,144,0,24,248 1149,634,0,24,249 1149,644,0,21,242
all lower-front5 band-front K x/2 2 624,176,-190,4,4 1172,176,-190,4,4
all upper-front5 band-front K x/2 2 624,641,-190,4,4 1172,641,-190,4,4
all end-front25-5 band-front K y/2 2 625,176,-190,4,4 625,641,-190,4,4
all end-front573-5 band-front K y/2 2 1173,176,-190,4,4 1173,641,-190,4,4
all lower-front385 band-front K x/2 2 624,176,190,4,4 1172,176,190,4,4
all upper-front385 band-front K x/2 2 624,641,190,4,4 1172,641,190,4,4
all end-front25-385 band-front K y/2 2 625,176,190,4,4 625,641,190,4,4
all end-front573-385 band-front K y/2 2 1173,176,190,4,4 1173,641,190,4,4
50/100 worn pack-rear L z/2 0 575,358,37,5,5 575,387,123,5,5
"""
def draw(a,s):
    plates(Kit("reclaimed-paving-slab-pallet",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-paving-slab-pallet",None,m),s,M,PLATES)
