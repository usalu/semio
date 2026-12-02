"""🖋️ A drop door and twin wire baskets fit between removable side panels on a half pallet."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['painted-steel', 'stainless-steel', 'tub-frame', 'bitumen-mat', 'base-unit', 'door-composite', 'panel-abs', 'knob-abs', 'laminate-chipboard', 'pp-plinth', 'pp-grey', 'cutlery-basket', 'coated-wire', 'rail-steel', 'pvc-hose', 'pvc-cable', 'packing-tape', 'pallet-spruce']
NOTES=text(*["A drop door and twin wire baskets fit between removable side panels on a half pallet.","Klapptür und zwei Drahtkörbe sitzen zwischen demontierbaren Seitenwänden auf der Halbpalette."])
DECISIONS=bilingual_decisions([["Dent, racks, controls and coiled hose.","Beule, Körbe, Bedienfeld und Schlauchrolle."],["Basket rails and programme dial.","Korbschienen und Programmknopf."],["The door meets an open tub.","Die Tür schließt vor dem offenen Spülraum."],["White box above three pallet runners.","Weißes Gehäuse über drei Palettenkufen."]],["A drop door and twin wire baskets fit between removable side panels on a half pallet.","Klapptür und zwei Drahtkörbe sitzen zwischen demontierbaren Seitenwänden auf der Halbpalette."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all runner7 pallet L y/12 17 300,0,-243,400,43 300,30,-243,400,43
all block7-10 pallet W y/12 17 -50,30,-243,42,43 -50,118,-243,42,43
all block7-360 pallet W y/12 17 300,30,-243,42,43 300,118,-243,42,43
all block7-710 pallet W y/12 17 650,30,-243,42,43 650,118,-243,42,43
all runner250 pallet L y/12 17 300,0,0,400,43 300,30,0,400,43
all block250-10 pallet W y/12 17 -50,30,0,42,43 -50,118,0,42,43
all block250-360 pallet W y/12 17 300,30,0,42,43 300,118,0,42,43
all block250-710 pallet W y/12 17 650,30,0,42,43 650,118,0,42,43
all runner493 pallet L y/12 17 300,0,243,400,43 300,30,243,400,43
all block493-10 pallet W y/12 17 -50,30,243,42,43 -50,118,243,42,43
all block493-360 pallet W y/12 17 300,30,243,42,43 300,118,243,42,43
all block493-710 pallet W y/12 17 650,30,243,42,43 650,118,243,42,43
all board3 pallet W y/12 17 -47,118,0,52,298 -47,144,0,52,298
all board169 pallet W y/12 17 119,118,0,52,298 119,144,0,52,298
all board336 pallet W y/12 17 286,118,0,52,298 286,144,0,52,298
all board502 pallet W y/12 17 452,118,0,52,298 452,144,0,52,298
all board698 pallet W y/12 17 648,118,0,52,298 648,144,0,52,298
all base base K y/12 4 289.5,144,0,289.5,286 289.5,260,0,289.5,286
all side10 side-r W y/12 0 292,163,-290,292,10 292,969,-290,292,10
all side590 side-l W y/12 0 292,163,290,292,10 292,969,290,292,10
all back back L y/12 0 9,162,0,9,287 9,972,0,9,287
all top worktop W y/12 8 300,964,0,300,300 300,994,0,300,300
all door door W y/12 5 569.5,268,0,24.5,282 569.5,949,0,24.5,282
all control door L y/12 6 595,862,0,5,283 595,947,0,5,283
all programme door D x/2 7 598,906,172,26,26 606,906,172,24,24
all pull door K y/12 6 599,876,-7.5,3,89.5 599,897,-7.5,3,89.5
all plinth plinth D y/12 9 541.5,157,0,15.5,276 541.5,257,0,15.5,276
all tray-lower basket-lower L y/12 10 296,310,0,230,250 296,317,0,230,250
all rail-lower2 basket-lower K x/2 12 75,375,-243,4,4 515,375,-243,4,4
50/100 post-lower2-83 basket-lower K y/2 12 83,315,-243,3,3 83,376,-243,3,3
50/100 post-lower2-181 basket-lower K y/2 12 181,315,-243,3,3 181,376,-243,3,3
50/100 post-lower2-279 basket-lower K y/2 12 279,315,-243,3,3 279,376,-243,3,3
50/100 post-lower2-377 basket-lower K y/2 12 377,315,-243,3,3 377,376,-243,3,3
50/100 post-lower2-492 basket-lower K y/2 12 492,315,-243,3,3 492,376,-243,3,3
all rail-lower488 basket-lower K x/2 12 75,375,243,4,4 515,375,243,4,4
50/100 post-lower488-83 basket-lower K y/2 12 83,315,243,3,3 83,376,243,3,3
50/100 post-lower488-181 basket-lower K y/2 12 181,315,243,3,3 181,376,243,3,3
50/100 post-lower488-279 basket-lower K y/2 12 279,315,243,3,3 279,376,243,3,3
50/100 post-lower488-377 basket-lower K y/2 12 377,315,243,3,3 377,376,243,3,3
50/100 post-lower488-492 basket-lower K y/2 12 492,315,243,3,3 492,376,243,3,3
all tray-upper basket-upper L y/12 10 296,632,0,230,250 296,639,0,230,250
all rail-upper2 basket-upper K x/2 12 75,697,-243,4,4 515,697,-243,4,4
50/100 post-upper2-83 basket-upper K y/2 12 83,637,-243,3,3 83,698,-243,3,3
50/100 post-upper2-181 basket-upper K y/2 12 181,637,-243,3,3 181,698,-243,3,3
50/100 post-upper2-279 basket-upper K y/2 12 279,637,-243,3,3 279,698,-243,3,3
50/100 post-upper2-377 basket-upper K y/2 12 377,637,-243,3,3 377,698,-243,3,3
50/100 post-upper2-492 basket-upper K y/2 12 492,637,-243,3,3 492,698,-243,3,3
all rail-upper488 basket-upper K x/2 12 75,697,243,4,4 515,697,243,4,4
50/100 post-upper488-83 basket-upper K y/2 12 83,637,243,3,3 83,698,243,3,3
50/100 post-upper488-181 basket-upper K y/2 12 181,637,243,3,3 181,698,243,3,3
50/100 post-upper488-279 basket-upper K y/2 12 279,637,243,3,3 279,698,243,3,3
50/100 post-upper488-377 basket-upper K y/2 12 377,637,243,3,3 377,698,243,3,3
50/100 post-upper488-492 basket-upper K y/2 12 492,637,243,3,3 492,698,243,3,3
all lower-spray spray-lower W x/2 10 134,283,-86,11,11 448,283,86,11,11
all upper-spray spray-upper W x/2 10 153,579,86,10,10 430,579,-86,10,10
all hose-bundle hoses D y/12 14 -12.5,378,0,15.5,82 -12.5,536,0,15.5,82
50 dent side-l L x/2 0 212,284,300,2,2 313,305,300,2,2
"""
def draw(a,s):
    plates(Kit("used-dishwasher",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-dishwasher",None,m),s,M,PLATES)
