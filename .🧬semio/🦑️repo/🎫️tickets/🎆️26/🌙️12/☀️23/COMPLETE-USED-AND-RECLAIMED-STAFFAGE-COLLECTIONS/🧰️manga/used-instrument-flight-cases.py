"""🧳️ Three black flight cases in white frames stand stacked on trailing castors: a long trunk with a big stencilled 07, a tall case behind and a low one ahead whose lid opens on toned foam."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-instrument-flight-cases"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M={"ply":"laminate-ply","alu":"aluminium","zinc":"zinc-steel","grip":"grip-pvc","pu":"wheel-pu","rubber":"wheel-rubber","foam":"pe-foam","tape":"tape","paint":"stencil-paint"}
NOTES=text("Three used flight cases, stacked on the castors of the largest. Every outline and solid was typed for this drawing at its own scale; nothing was taken from the realistic geometry.","Drei gebrauchte Flightcases, gestapelt auf den Rollen des größten. Jeder Umriss und jeder Körper ist für diese Zeichnung in seinem Maßstab von Hand gesetzt, nichts stammt aus der realistischen Geometrie.")
DECISIONS=bilingual_decisions([
["Black sides cut by white glints, dark-toned tops, white edge angles with round white corners, a slit band at every joint; toned latches with white wings, one of them turned loose, white handle dishes; stencilled 07, 12 and 03, arrows, tape cross, torn label, scratches along the foot; one light replacement wheel; toned foam under a hard shadow in the small case.","Schwarze Seiten mit weißen Glanzkeilen, dunkel getönte Deckel, weiße Kantenwinkel mit runden weißen Ecken, ein geschlitztes Band an jeder Fuge; getönte Verschlüsse mit weißen Flügeln, einer davon verdreht, weiße Griffschalen; Schablonenziffern 07, 12 und 03, Pfeile, Klebekreuz, abgerissenes Etikett, Kratzer am Fuß; ein helles Ersatzrad; getönter Schaum unter hartem Schatten im kleinen Case."],
["Wider white frame, one plain band per joint, latches as a white bar on a black field, handles as a dish with a black recess, larger numbers, one glint per case; tape cross, one scratch, light replacement wheel and foam stay.","Breiterer weißer Rahmen, ein glattes Band je Fuge, Verschlüsse als weißer Balken auf schwarzem Feld, Griffe als Schale mit schwarzer Mulde, größere Ziffern, ein Glanzkeil je Case; Klebekreuz, ein Kratzer, helles Ersatzrad und Schaum bleiben."],
["Trunk in a broad white frame with a giant 07; the two upper cases are black boxes under all-white lids with a toned top; black castors; the small case stays hollow with light foam.","Truhe in breitem weißem Rahmen mit riesiger 07; die zwei oberen Cases sind schwarze Kästen unter ganz weißen Deckeln mit getönter Oberseite; schwarze Rollen; das kleine Case bleibt hohl mit hellem Schaum."],
["A sign: three black boxes, each under a white lid, on four black castors; the opened small case shows a white field.","Ein Zeichen: drei schwarze Kästen, jeder unter einem weißen Deckel, auf vier schwarzen Rollen; das geöffnete kleine Case zeigt ein weißes Feld."]],
["True cases, joints, wheels and stack; the white frame is 33, 44 and 60 mm wide instead of 30 mm, the corner balls 62 and 72 mm instead of 52 mm, the 07 is 230, 260 and 315 mm high instead of 120 mm so that they stay readable; the foam of the small case is 45 mm thick and takes in its corner balls; from 1:200 the upper cases stand about 20 mm further in, so that a white rim of the trunk shows in plan.","Wahre Cases, Fugen, Räder und Stapelung; der weiße Rahmen ist 33, 44 und 60 mm statt 30 mm breit, die Kugelecken 62 und 72 mm statt 52 mm, die 07 ist 230, 260 und 315 mm statt 120 mm hoch, damit sie lesbar bleiben; der Schaum des kleinen Case ist 45 mm dick und nimmt dessen Kugelecken auf; ab 1:200 stehen die oberen Cases rund 20 mm weiter innen, damit im Grundriss ein weißer Rand der Truhe bleibt."],
["Rivets, embossing, lid stays and label print; from 1:100 hinges of the closed cases, wings, brake pedals and the 03, from 1:200 corners, latches, handles, tape and the odd wheel, at 1:500 frame, numbers and foam.","Nieten, Prägung, Deckelstützen und Etikettendruck; ab 1:100 Scharniere der geschlossenen Cases, Flügel, Bremspedale und die 03, ab 1:200 Ecken, Verschlüsse, Griffe, Klebeband und das fremde Rad, bei 1:500 Rahmen, Ziffern und Schaum."])
VOLUME_DECISIONS=DECISIONS
PARTS="""
50 a-core trunk K ply body box -600,600 128,728 -300,300
50 a-top trunk D ply body box -569,569 727,730 -269,269
50 a-lit-end trunk D ply body box -602,-599 159,697 -269,269
50 a-foot-edge trunk L alu body frame 125,158 -603,603 -303,303 33
50 a-lid-edge trunk W alu body frame 698,731 -603,603 -303,303 33
50 a-post trunk W alu body posts 158,698 -603,603 -303,303 33,33
50 a-band trunk W alu body frame 546,610 -606,606 -306,306 12
50 a-slit trunk K alu texture frame 573,583 -608,608 -308,308 6
50 a-ball-low trunk W zinc body balls 144,31 -584,584 -284,284
50 a-ball-high trunk W zinc body balls 712,31 -584,584 -284,284
50 a-glint-wide trunk W ply texture side -302,-299 -569,322 -569,420 -497,546 -441,546
50 a-glint-slim trunk W ply texture side -302,-299 -569,276 -569,302 -429,546 -414,546
50 a-glint-lid trunk W ply texture side -302,-299 -556,616 -500,616 -463,692 -519,692
50 a-number trunk W paint texture sidetext 07 -172,238 1500,1290 -302,-299
50 a-arrow-1 trunk W paint texture side -302,-299 404,286 436,286 436,390 460,390 420,466 380,390 404,390
50 a-arrow-2 trunk W paint texture side -302,-299 500,286 532,286 532,390 556,390 516,466 476,390 500,390
50 a-label trunk L tape detail side -304,-299 -556,176 -436,176 -436,262 -556,262
50 a-label-torn trunk W tape texture side -306,-303 -556,222 -508,214 -494,240 -474,236 -470,262 -556,262
50 a-lid-tape trunk W tape detail side -304,-299 -196,634 -66,640 -68,676 -198,670
50 a-scratch-1 trunk W ply texture pen -398,186,-301,6 -40,214,-301,0
50 a-scratch-2 trunk W ply texture pen 236,296,-301,9 306,398,-301,0
50 a-scratch-3 trunk W ply texture pen 274,290,-301,7 332,372,-301,0
50 a-scratch-4 trunk W ply texture pen 560,184,-301,7 300,206,-301,0
50 a-kick-1 trunk W ply texture pen -20,172,-301,7 88,178,-301,0
50 a-kick-2 trunk W ply texture pen 118,170,-301,7 246,180,-301,0
50 a-latch-dish-* trunk D zinc body box -86,86 501,628 -311,-300
50 a-latch-well-* trunk K zinc texture box -72,72 513,569 -313,-310
50 a-latch-wing-1 trunk W zinc detail side -316,-312 -392,515 -342,529 -318,529 -268,515 -268,567 -318,553 -342,553 -392,567
50 a-latch-wing-2 trunk W zinc detail side -316,-312 285,491 324,525 346,535 397,544 375,591 336,557 314,547 263,538
50 a-latch-hook-* trunk K zinc texture box -8,8 578,612 -313,-310
50 a-latch-catch-* trunk K zinc texture box -26,26 606,618 -313,-310
50 a-hinge-* trunk W zinc detail box -36,36 568,588 305,316
50 a-far-glint trunk W ply texture side 299,302 180,190 262,190 422,520 340,520
50 a-far-glint-slim trunk W ply texture side 299,302 290,190 312,190 472,520 450,520
50 a-far-label trunk W tape detail side 299,304 -500,210 -360,204 -356,300 -496,306
50 a-far-label-bar trunk K tape texture side 303,306 -480,262 -376,258 -375,278 -479,282
50 a-grip-dish-* trunk W zinc body box 599,611 338,458 -82,82
50 a-grip-well-* trunk K zinc texture box 610,613 362,434 -56,56
50 a-grip-bar-* trunk W grip texture box 612,617 371,391 -40,40
50 a-pull-dish-* trunk W zinc body box -611,-599 338,458 -82,82
50 a-pull-well-* trunk K zinc texture box -613,-610 362,434 -56,56
50 a-pull-bar-* trunk W grip texture box -617,-612 371,391 -40,40
50 a-end-arrow trunk W paint texture end 599,602 -16,312 16,312 16,410 42,410 0,490 -42,410 -16,410
50 a-end-glint trunk W ply texture end 599,602 -262,172 -214,172 -136,318 -184,318
50 a-end-glint-lid trunk W ply texture end 599,602 -236,616 -176,616 -139,692 -199,692
50 a-end-scratch-1 trunk W ply texture pen 601,196,252,7 601,226,40,0
50 a-end-scratch-2 trunk W ply texture pen 601,476,60,7 601,520,226,0
50 a-lit-scratch-1 trunk K ply texture pen -603,210,-200,8 -603,306,-130,0
50 a-lit-scratch-2 trunk K ply texture pen -603,200,-168,6 -603,276,-112,0
50 a-lit-shade trunk K ply texture end -604,-601 -269,545 269,545 269,470 210,512 -269,524
50 a-drop trunk K ply texture flat 729,732 32,-269 78,-269 112,232 32,232
50 a-top-tape trunk W tape detail flat 729,733 104,-132 156,-126 154,-74 102,-80
50 a-top-scratch trunk W ply texture pen 60,731,60,6 146,731,190,0
50 fork-front-* trunk D zinc body side -26,26 552,120 542,88 500,40 475,30 450,40 442,72 462,104 462,120
50 castor-front-plate-* trunk K zinc body box 455,565 114,127 -43,43
50 castor-front-axle-* trunk K zinc texture rod -28,28 475,50,9
50 castor-front-brake-* trunk K zinc detail box 540,584 94,107 -14,14
50 fork-rear-* trunk D zinc body side -26,26 -468,120 -478,88 -520,40 -545,30 -570,40 -578,72 -558,104 -558,120
50 castor-rear-plate-* trunk K zinc body box -565,-455 114,127 -43,43
50 castor-rear-axle-* trunk K zinc texture rod -28,28 -545,50,9
50 wheel-front-* wheels-front K pu body rod -17,17 475,50,50
50 wheel-front-hub-* wheels-front W pu texture rod -20,20 475,50,33
50 wheel-front-mark-* wheels-front K pu texture side -22,22 475,50 490,18 505,30
50 wheel-spare wheels-rear L rubber body rod -240,-200 -545,50,50
50 wheel-spare-hub wheels-rear K rubber texture rod -242,-198 -545,50,26
50 wheel-spare-mark wheels-rear W rubber texture side -243,-197 -545,50 -531,29 -521,40
50 wheel-rear wheels-rear K pu body rod 203,237 -545,50,50
50 wheel-rear-hub wheels-rear W pu texture rod 200,240 -545,50,33
50 wheel-rear-mark wheels-rear K pu texture side 198,242 -545,50 -530,18 -515,30
50 b-shoe case-b K ply texture box -548,8 729,739 -228,228
50 b-core case-b K ply body box -570,30 738.5,1138.5 -250,250
50 b-top case-b D ply body box -539,-1 1137.5,1140.5 -219,219
50 b-lit-end case-b D ply body box -572,-569 769.5,1107.5 -219,219
50 b-foot-edge case-b L alu body frame 735.5,768.5 -573,33 -253,253 33
50 b-lid-edge case-b W alu body frame 1108.5,1141.5 -573,33 -253,253 33
50 b-post case-b W alu body posts 768.5,1108.5 -573,33 -253,253 33,33
50 b-band case-b W alu body frame 1010.5,1066.5 -576,36 -256,256 12
50 b-slit case-b K alu texture frame 1033.5,1043.5 -578,38 -258,258 6
50 b-ball-low case-b W zinc body balls 754.5,31 -554,14 -234,234
50 b-ball-high case-b W zinc body balls 1122.5,31 -554,14 -234,234
50 b-glint-wide case-b W ply texture side -252,-249 -539,850 -539,926 -491,1010 -448,1010
50 b-glint-slim case-b W ply texture side -252,-249 -539,806 -539,830 -436,1010 -422,1010
50 b-number case-b W paint texture sidetext 12 -345,782 1200,1040 -252,-249
50 b-scratch-1 case-b W ply texture pen -46,788,-251,8 -8,862,-251,0
50 b-latch-dish-* case-b D zinc body box -54,54 977.5,1080 -261,-250
50 b-latch-well-* case-b K zinc texture box -44,44 986,1028 -263,-260
50 b-latch-wing-* case-b W zinc detail side -266,-262 -39,989 -8,999 8,999 39,989 39,1025 8,1015 -8,1015 -39,1025
50 b-latch-hook-* case-b K zinc texture box -6,6 1036,1070 -263,-260
50 b-hinge-* case-b W zinc detail box -36,36 1029,1048 255,266
50 b-far-glint case-b W ply texture side 249,252 -300,790 -226,790 -122,986 -196,986
50 b-grip-dish case-b W zinc body box 29,41 829,949 -82,82
50 b-grip-well case-b K zinc texture box 40,43 853,925 -56,56
50 b-grip-bar case-b W grip texture box 42,47 862,882 -40,40
50 b-pull-dish case-b W zinc body box -581,-569 829,949 -82,82
50 b-pull-well case-b K zinc texture box -583,-580 853,925 -56,56
50 b-pull-bar case-b W grip texture box -587,-582 862,882 -40,40
50 b-tape-1 case-b W tape detail flat 1140,1142.5 -424,-112 -226,-94 -231,-46 -429,-64
50 b-tape-2 case-b W tape detail flat 1141,1144 -348,-176 -302,-172 -312,20 -358,16
50 b-label case-b L tape detail flat 1140,1142.5 -178,54 -58,60 -62,154 -182,148
50 b-label-bar case-b K tape texture flat 1142,1144.5 -164,84 -78,88 -79,106 -165,102
50 b-top-scratch-1 case-b K ply texture pen -500,1141,90,8 -404,1141,180,0
50 b-top-scratch-2 case-b K ply texture pen -472,1141,84,6 -398,1141,152,0
50 b-top-scratch-3 case-b K ply texture pen -28,1141,-196,8 -116,1141,-92,0
50 b-top-shade case-b K ply texture flat 1140,1142 -1,-219 -1,219 -22,190 -14,-219
50 c-shoe case-c K ply texture box 192,548 729,739 -248,248
50 c-floor case-c K ply body box 172,568 738.5,752 -268,268
50 c-wall case-c K ply body frame 739,900 170,570 -270,270 12
50 c-foam case-c L foam body box 181,559 751,786 -259,259
50 c-foam-shade case-c K foam texture flat 785,788 182,-258 208,-258 232,214 558,232 558,258 182,258
50 c-foam-press case-c D foam texture flat 785,788 282,-196 498,-196 498,72 452,130 452,176 328,176 328,130 282,72
50 c-foot-edge case-c L alu body frame 735.5,768.5 167,573 -273,273 33
50 c-post case-c W alu body posts 768.5,887 167,573 -273,273 33,13
50 c-rim case-c W alu body frame 886,907.5 164,576 -276,276 30
50 c-ball-low case-c W zinc body balls 753,29 184.5,555.5 -255.5,255.5
50 c-grip-dish case-c W zinc body box 288,452 770,880 -282,-269
50 c-grip-well case-c K zinc texture box 314,426 792,858 -284,-281
50 c-grip-bar case-c W grip texture box 330,410 800,820 -288,-283
50 c-pull-dish case-c W zinc body box 288,452 770,880 269,282
50 c-pull-well case-c K zinc texture box 314,426 792,858 281,284
50 c-pull-bar case-c W grip texture box 330,410 800,820 283,288
50 c-scratch-1 case-c W ply texture pen 212,784,-271,8 262,858,-271,0
50 c-scratch-2 case-c W ply texture pen 236,780,-271,6 276,840,-271,0
50 c-scratch-3 case-c W ply texture pen 528,858,-271,7 466,804,-271,0
50 c-number case-c W paint texture endtext 03 -92,775 800,600 569,572
50 c-end-scratch case-c W ply texture pen 571,782,-228,8 571,834,-180,0
50 c-latch-dish-* case-c D zinc body box 569,581 848,907.5 -54,54
50 c-latch-well-* case-c K zinc texture box 580,583 856,898 -44,44
50 c-latch-wing-* case-c W zinc detail end 582,586 -39,859 -8,869 8,869 39,859 39,895 8,885 -8,885 -39,895
50 c-hinge-* case-c K zinc detail box 157,167 899,918 -36,36
50 c-lid-rim lid-c W alu body frame 909.5,931 164,576 -276,276 30
50 c-lid-wall lid-c K ply body frame 916,987 170,570 -270,270 12
50 c-lid-roof lid-c K ply body box 172,568 976,987 -268,268
50 c-lid-foam lid-c L foam body box 181,559 941,977 -259,259
50 c-lid-foam-shade lid-c K foam texture flat 939,942 558,-258 558,258 182,258 182,222 474,212 508,-258
50 c-lid-foam-dent lid-c D foam texture flat 939,942 262,-170 470,-170 470,-20 262,-20
50 c-top lid-c D ply body box 201,539 986,990.5 -239,239
50 c-lid-edge lid-c W alu body frame 958.5,991.5 167,573 -273,273 33
50 c-ball-high lid-c W zinc body balls 974,29 184.5,555.5 -255.5,255.5
50 c-latch-keeper-* lid-c D zinc body box 569,581 909.5,950 -54,54
50 c-latch-hook-* lid-c K zinc texture box 580,583 914,936 -6,6
50 c-top-label lid-c W tape detail flat 990,993 238,24 354,18 360,154 244,160
50 c-top-label-bar lid-c K tape texture flat 992,995 256,62 338,58 340,80 258,84
50 c-top-scratch-1 lid-c K ply texture pen 402,991,-206,8 478,991,-94,0
50 c-top-scratch-2 lid-c K ply texture pen 432,991,-212,6 492,991,-124,0
50 c-top-shade lid-c K ply texture flat 990,992 539,-239 539,239 520,204 526,-239
100 a-core trunk K ply body box -600,600 128,728 -300,300
100 a-top trunk D ply texture box -558,558 726,731 -258,258
100 a-lit-end trunk D ply body box -604,-598 170,686 -258,258
100 a-foot-edge trunk W alu body frame 124,168 -605,605 -305,305 44
100 a-lid-edge trunk W alu body frame 688,732 -605,605 -305,305 44
100 a-post trunk W alu body posts 168,688 -605,605 -305,305 44,44
100 a-band trunk W alu body frame 550,602 -609,609 -309,309 16
100 a-ball-low trunk W zinc body balls 146,36 -582,582 -282,282
100 a-ball-high trunk W zinc body balls 710,36 -582,582 -282,282
100 a-glint trunk W ply texture side -304,-299 -561,300 -561,440 -497,550 -416,550
100 a-number trunk W paint texture sidetext 07 -195,224 1700,1440 -304,-299
100 a-arrow trunk W paint texture side -304,-299 438,232 488,232 488,370 526,370 463,484 400,370 438,370
100 a-lid-tape trunk W tape texture side -306,-299 -180,618 -40,628 -44,674 -184,664
100 a-scratch trunk W ply texture pen 430,196,-302,14 60,190,-302,0
100 a-latch-dish-* trunk D zinc body box -86,86 501,628 -313,-300
100 a-latch-well-* trunk K zinc texture box -66,66 511,581 -316,-312
100 a-latch-bar-* trunk W zinc texture box -50,50 527,565 -319,-315
100 a-far-glint trunk W ply texture side 299,305 160,190 270,190 440,510 330,510
100 a-grip-dish-* trunk W zinc body box 598,612 332,464 -86,86
100 a-grip-well-* trunk K zinc texture box 611,615 370,426 -48,48
100 a-pull-dish-* trunk W zinc body box -612,-598 332,464 -86,86
100 a-pull-well-* trunk K zinc texture box -615,-611 370,426 -48,48
100 a-end-glint trunk W ply texture end 599,605 -250,180 -180,180 -110,310 -180,310
100 a-lit-shade trunk K ply texture end -607,-602 -258,549 258,549 258,450 190,504 -258,520
100 a-drop trunk K ply texture flat 730,735 34,-258 86,-258 122,220 34,220
100 castor-front-* trunk D zinc body side -30,30 556,126 544,84 500,38 470,38 442,72 460,126
100 castor-rear-* trunk D zinc body side -30,30 -464,126 -476,84 -520,38 -550,38 -578,72 -560,126
100 wheel-front-* wheels-front K pu body rod -18,18 475,50,50
100 wheel-front-hub-* wheels-front K pu texture rod -34,34 475,50,16
100 wheel-spare wheels-rear L rubber body rod -240,-200 -545,50,50
100 wheel-spare-hub wheels-rear K rubber texture rod -254,-186 -545,50,16
100 wheel-rear wheels-rear K pu body rod 202,238 -545,50,50
100 wheel-rear-hub wheels-rear K pu texture rod 186,254 -545,50,16
100 b-shoe case-b K ply texture box -540,0 727,739 -220,220
100 b-core case-b K ply body box -570,30 738.5,1138.5 -250,250
100 b-top case-b D ply texture box -531,-9 1136,1141 -211,211
100 b-lit-end case-b D ply body box -574,-568 780,1096 -208,208
100 b-foot-edge case-b W alu body frame 734.5,778.5 -575,35 -255,255 44
100 b-lid-edge case-b W alu body frame 1098.5,1142.5 -575,35 -255,255 44
100 b-post case-b W alu body posts 778.5,1098.5 -575,35 -255,255 44,44
100 b-band case-b W alu body frame 1016.5,1060.5 -579,39 -259,259 16
100 b-ball-low case-b W zinc body balls 756.5,36 -552,12 -232,232
100 b-ball-high case-b W zinc body balls 1120.5,36 -552,12 -232,232
100 b-number case-b W paint texture sidetext 12 -352,790 1450,1000 -254,-249
100 b-glint case-b W ply texture side -254,-249 -531,820 -531,910 -484,996 -484,906
100 b-latch-dish-* case-b D zinc body box -56,56 972,1082 -264,-250
100 b-latch-well-* case-b K zinc texture box -36,36 988,1030 -268,-263
100 b-far-glint case-b W ply texture side 249,255 -320,800 -220,800 -126,980 -226,980
100 b-grip-dish case-b W zinc body box 28,42 823,955 -86,86
100 b-grip-well case-b K zinc texture box 41,45 861,917 -48,48
100 b-pull-dish case-b W zinc body box -582,-568 823,955 -86,86
100 b-pull-well case-b K zinc texture box -585,-581 861,917 -48,48
100 b-tape-1 case-b W tape texture flat 1140,1145 -438,-116 -216,-96 -221,-40 -443,-60
100 b-tape-2 case-b W tape texture flat 1140,1146 -358,-188 -302,-184 -314,34 -370,30
100 b-top-scratch case-b K ply texture pen -180,1142,180,20 -60,1142,20,0
100 c-floor case-c K ply body box 174,566 727,752 -266,266
100 c-wall case-c K ply body frame 739,900 170,570 -270,270 14
100 c-foam case-c L foam body box 183,557 751,790 -257,257
100 c-foam-shade case-c K foam texture flat 789,794 184,-256 222,-256 252,206 556,222 556,256 184,256
100 c-foam-press case-c D foam texture flat 789,794 300,-190 500,-190 500,80 454,140 346,140 300,80
100 c-foot-edge case-c W alu body frame 734.5,778.5 165,575 -275,275 44
100 c-post case-c W alu body posts 778.5,884 165,575 -275,275 44,17
100 c-rim case-c W alu body frame 878,907 161,579 -279,279 38
100 c-ball-low case-c W zinc body balls 754.5,32 186,554 -254,254
100 c-grip-dish case-c W zinc body box 284,456 764,884 -285,-269
100 c-grip-well case-c K zinc texture box 324,416 798,850 -289,-284
100 c-pull-dish case-c W zinc body box 284,456 764,884 269,285
100 c-pull-well case-c K zinc texture box 324,416 798,850 284,289
100 c-latch-dish-* case-c D zinc body box 569,584 836,907 -56,56
100 c-latch-well-* case-c K zinc texture box 583,588 852,894 -36,36
100 c-lid-rim lid-c W alu body frame 910,939 161,579 -279,279 38
100 c-lid-wall lid-c K ply body frame 920,986 170,570 -270,270 14
100 c-lid-roof lid-c K ply body box 174,566 976,986 -266,266
100 c-lid-foam lid-c L foam body box 183,557 938,977 -257,257
100 c-lid-foam-shade lid-c K foam texture flat 934,939 556,-256 556,256 184,256 184,210 446,196 488,-256
100 c-top lid-c D ply texture box 209,531 985,991 -231,231
100 c-lid-edge lid-c W alu body frame 948.5,992.5 165,575 -275,275 44
100 c-ball-high lid-c W zinc body balls 972.5,32 186,554 -254,254
100 c-latch-keeper-* lid-c D zinc body box 569,584 910,954 -56,56
100 c-top-label lid-c W tape texture flat 990,996 246,20 366,12 374,156 254,164
100 c-top-scratch lid-c K ply texture pen 410,992,-200,20 490,992,-70,0
200 a-core trunk K ply body box -600,600 122,728 -300,300
200 a-top trunk D ply texture box -549,549 726,736 -249,249
200 a-foot-edge trunk W alu body frame 120,180 -609,609 -309,309 60
200 a-lid-edge trunk W alu body frame 676,738 -609,609 -309,309 60
200 a-post trunk W alu body posts 180,676 -609,609 -309,309 60,60
200 a-band trunk W alu body frame 548,608 -613,613 -313,313 20
200 a-number trunk W paint texture sidetext 07 -190,206 2000,1750 -311,-299
200 a-glint trunk W ply texture side -311,-299 -549,290 -549,440 -487,548 -400,548
200 a-end-glint trunk W ply texture end 599,611 -249,290 -249,440 -187,548 -100,548
200 a-lit-end trunk W ply body box -611,-599 196,532 -234,234
200 castor-front-* trunk K zinc body side -36,36 560,122 540,60 470,60 440,122
200 castor-rear-* trunk K zinc body side -36,36 -460,122 -480,60 -550,60 -580,122
200 wheel-front-* wheels-front K pu body rod -20,20 475,50,50
200 wheel-rear-* wheels-rear K pu body rod -20,20 -545,50,50
200 b-base case-b K ply body box -556,30 737,1026 -246,246
200 b-lid case-b W alu body box -560,34 1026,1144 -250,250
200 b-top case-b D ply texture box -506,-20 1142,1146 -196,196
200 b-post case-b W alu body posts 737,1026 -562,36 -252,252 60,60
200 b-tape case-b W tape body flat 1145,1148 -289,-140 -202,-128 -214,-37 -124,-25 -137,62 -227,50 -239,140 -326,128 -314,37 -404,25 -391,-62 -301,-50
200 c-floor case-c K ply body box 172,556 737,766 -256,256
200 c-wall case-c K ply body frame 739,880 166,562 -262,262 24
200 c-foam case-c L foam body box 188,540 764,790 -240,240
200 c-foam-shade case-c K foam texture flat 789,798 190,-238 240,-238 280,180 538,196 538,238 190,238
200 c-rim case-c W alu body frame 868,908 160,568 -268,268 50
200 c-post case-c W alu body posts 737,868 160,568 -268,268 60,24
200 c-lid-wall lid-c W alu body frame 910,990 160,568 -268,268 50
200 c-lid-roof lid-c K ply body box 208,520 966,988 -220,220
200 c-lid-foam lid-c L foam body box 208,520 940,967 -220,220
200 c-top lid-c D ply texture box 212,516 987,994 -216,216
500 a-base trunk K ply body box -613,613 96,578 -313,313
500 a-lid trunk W alu body box -613,613 578,728 -313,313
500 castor-front-* trunk K zinc body box 445,555 60,96 -40,40
500 castor-rear-* trunk K zinc body box -580,-465 60,96 -40,40
500 wheel-front-* wheels-front K pu body rod -37,37 475,50,50
500 wheel-rear-* wheels-rear K pu body rod -37,37 -545,50,50
500 b-base case-b K ply body box -562,34 728,998 -248,248
500 b-lid case-b W alu body box -562,34 998,1138 -248,248
500 c-base case-c K ply body box 159,562 728,884 -258,258
500 c-foam case-c W foam texture box 222,500 880,888 -196,196
500 c-lid lid-c W alu body box 159,562 884,1000 -258,258
"""
SPOTS={"a-latch":(0,(-330,330)),"a-hinge":(0,(-420,0,420)),"a-grip":(2,(-140,140)),"a-pull":(2,(-140,140)),"b-latch":(0,(-420,-120)),"b-hinge":(0,(-420,-120)),"c-latch":(2,(-150,150)),"c-hinge":(2,(-170,170)),"castor":(2,(-220,220)),"fork":(2,(-220,220)),"wheel":(2,(-220,220))}
DIGITS={"0":["44,0 20,0 0,20 0,160 20,180 44,180 44,152 28,144 28,36 44,28","56,0 56,28 72,36 72,144 56,152 56,180 80,180 100,160 100,20 80,0"],"1":["40,0 68,0 68,180 46,180 14,150 14,122 40,140"],"2":["0,122 28,122 28,142 38,152 62,152 72,142 72,108 100,108 100,160 80,180 20,180 0,160","72,98 100,98 100,86 36,36 0,36 0,44","0,28 100,28 100,0 0,0"],"3":["0,180 80,180 100,160 100,96 72,96 72,152 0,152","24,104 62,104 62,76 24,76","0,28 72,28 72,84 100,84 100,20 80,0 0,0"],"7":["0,180 100,180 100,152 0,152","70,144 100,144 54,0 24,0"]}
FACETS={"50":28,"100":22,"200":16,"500":12}
BALL=((-.96,.28),(-.6,.8),(0,1),(.6,.8),(.96,.28))
def pairs(cells):
    return [tuple(float(v)/1000 for v in cell.split(",")) for cell in cells]
def round_about(ring):
    """🔄️ A closed ring in counter-clockwise order."""
    return ring if sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(ring,ring[1:]+ring[:1]))>0 else ring[::-1]
def fine(ring):
    return [[round(v,5) for v in p] for p in ring]
class Board:
    """🎛️ Pushes a typed outline into a solid and, in the frame of its bone, into the three views; paint order is the true nearest point, later rows win ties."""
    def __init__(self,k,s):
        self.k,self.n,self.row=k,FACETS[s],0
    def depth(self,world):
        self.row+=1
        return [round(d+self.row*1e-6,6) for d in (max(-p[2] for p in world),max(p[0] for p in world),max(p[1] for p in world))]
    def push(self,put,axis,low,high,ring):
        """🍪️ The outline in the two other room axes (`x`: y z, `y`: x z, `z`: x y), pushed along `axis` from `low` to `high`."""
        id,bone,ink,material,role=put
        plane,turn={0:("yz",ring),1:("zx",[(z,x) for x,z in ring]),2:("xy",ring)}[axis]
        if self.k.m:
            self.k.m.put(id,bone,SWATCH[ink],"extrude",{"profile":fine(round_about(turn)),"plane":plane,"from":round(low,5),"to":round(high,5)},centre=(0,0,0),rot=(),role=role,material=M[material])
        if self.k.a:
            others=[i for i in range(3) if i!=axis]
            world=[tuple(p[others.index(i)] if i!=axis else end for i in range(3)) for p in ring for end in (low,high)]
            local=[self.k.local(bone,p) for p in world]
            flat=round_about([(q[others[0]],q[others[1]]) for q in local[::2]])
            for view,z in zip(("elevation","front","plan"),self.depth(world)):
                self.k.a.views[view].append({"kind":"poly","points":fine(flat),"closed":True,"id":id,"bone":bone,"role":role,"z":z,"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],"solid":{"kind":"extruded","sweep":"uvw"[axis],"z0":local[0][axis],"z1":local[1][axis]}})
    def ball(self,put,x,y,z,r):
        """🔮️ A corner ball: a true sphere in the body, a round loft of five sections in the drawing."""
        id,bone,ink,material,role=put
        self.k.ball(id,bone,SWATCH[ink],(x,y,z),(r,r,r),material=M[material],role=role)
        self.k.loft(id,bone,SWATCH[ink],"y",[(x,y+r*h,z,r*w,r*w) for h,w in BALL],e=2,z=self.depth([(x+r,y+r,z-r)]),d3=False,role=role)
    def pen(self,put,a,b):
        """🖌️ A tapered wedge lying on the face whose room axis both ends share."""
        axis=next(i for i in (2,1,0) if a[i]==b[i])
        p,q=(i for i in range(3) if i!=axis)
        length=math.hypot(b[p]-a[p],b[q]-a[q])
        nx,ny=(a[q]-b[q])/length*a[3],(b[p]-a[p])/length*a[3]
        self.push(put,axis,a[axis]-.0015,a[axis]+.0015,[(a[p]+nx,a[q]+ny),(a[p]-nx,a[q]-ny),(b[p],b[q])])
    def part(self,put,kind,cells,shift):
        id,rest=put[0],put[1:]
        dx,_,dz=shift
        if kind in("sidetext","endtext"):
            (x,y),(kx,ky),(low,high)=pairs(cells[1:])
            for i,digit in enumerate(cells[0]):
                for j,outline in enumerate(DIGITS[digit]):
                    ring=[(x+(i*.13+p)*kx,y+q*ky) for p,q in pairs(outline.split())]
                    self.push((f"{id}-{i+1}-{j+1}",*rest),*((2,low,high,ring) if kind=="sidetext" else (0,low,high,[(q,p) for p,q in ring])))
            return
        rows=pairs(cells)
        rectangle=lambda a,b,c,d:[(a,c),(b,c),(b,d),(a,d)]
        if kind=="box":
            (a,b),(low,high),(c,d)=rows
            self.push(put,1,low,high,rectangle(a+dx,b+dx,c+dz,d+dz))
        elif kind=="frame":
            (low,high),(a,b),(c,d),(wall,)=rows
            for name,ring in (("right",(a,b,c,c+wall)),("left",(a,b,d-wall,d)),("rear",(a,a+wall,c+wall,d-wall)),("ahead",(b-wall,b,c+wall,d-wall))):
                self.push((f"{id}-{name}",*rest),1,low,high,rectangle(*ring))
        elif kind=="posts":
            (low,high),xs,zs,(leg,thick)=rows
            for i,(x,sx) in enumerate(zip(xs,(1,-1))):
                for j,(z,sz) in enumerate(zip(zs,(1,-1))):
                    corner=[(0,0),(leg,0),(leg,leg),(0,leg)] if leg==thick else [(0,0),(leg,0),(leg,thick),(thick,thick),(thick,leg),(0,leg)]
                    self.push((f"{id}-{2*i+j+1}",*rest),1,low,high,[(x+sx*p,z+sz*q) for p,q in corner])
        elif kind=="balls":
            (y,r),xs,zs=rows
            for i,x in enumerate(xs):
                for j,z in enumerate(zs):
                    self.ball((f"{id}-{2*i+j+1}",*rest),x,y,z,r)
        elif kind=="flat":
            self.push(put,1,*rows[0],rows[1:])
        elif kind=="side":
            self.push(put,2,rows[0][0]+dz,rows[0][1]+dz,[(x+dx,y) for x,y in rows[1:]])
        elif kind=="end":
            self.push(put,0,*rows[0],[(y,z+dz) for z,y in rows[1:]])
        elif kind=="rod":
            x,y,r=rows[1]
            count=self.n if r>.03 else 12
            self.push(put,2,rows[0][0]+dz,rows[0][1]+dz,[(x+r*math.cos(2*math.pi*i/count),y+r*math.sin(2*math.pi*i/count)) for i in range(count)])
        else:
            self.pen(put,*rows)
def figure(k,s):
    """🗂️ One row per part in millimetres of the rest pose: x ahead, y up, z left; a row with `*` is typed about its own middle and stands at every place of its group in `SPOTS`."""
    b=Board(k,s)
    for row in PARTS.strip().splitlines():
        scale,id,bone,ink,material,role,kind,rest=row.split(maxsplit=7)
        if scale!=s:
            continue
        axis,places=next(spot for name,spot in SPOTS.items() if id.startswith(name)) if "*" in id else (0,(0,))
        for i,place in enumerate(places):
            b.part((id.replace("*",str(i+1)),bone,ink,material,role),kind,rest.split(),tuple(place/1000*(a==axis) for a in range(3)))
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
