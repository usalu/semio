"""🎶️ A used bassoon lies in four black joints with white keys in its open black case: toned plush with white ridges, the thumb-worn varnish as ragged white patches, white boot cap, socket band and bell ring, the thin black crook alone in its empty corner under a hard cast shadow, the seat strap folded along the front."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-bassoon"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M={"shell":"leathercloth-plywood","scuff":"leathercloth-scuffed","plush":"plush-lining","steel":"nickel-steel","leather":"leather-worn","tape":"cloth-tape","maple":"maple-varnished","worn":"maple-worn","silver":"nickel-silver-tarnished","ivory":"plastic-ring-yellowed","paper":"paper-label"}
NOTES=text("A used bassoon lies in four black joints with white keys in its open black case: toned plush with white ridges, the worn varnish as ragged white patches, white boot cap, socket band and bell ring, the thin black crook alone in its corner under a hard cast shadow, the seat strap folded along the front.","Ein gebrauchtes Fagott liegt in vier schwarzen Stücken mit weißen Klappen in seinem offenen schwarzen Koffer: getönter Plüsch mit weißen Stegen, der abgegriffene Lack als ausgefranste weiße Flecken, weiße Stiefelkappe, Stiefelzwinge und weißer Becherring, der dünne schwarze S-Bogen allein in seiner Ecke unter hartem Schlagschatten, der Sitzgurt gefaltet an der Vorderwand.")
DECISIONS=bilingual_decisions([
["Black leathercloth with white light planes on the lid edges and one end, the other end toned; toned plush, white ridges and a black cast shadow only in the empty corner of the crook; black maple with white cups, plates and rods, ragged white where thumb and fingers wore the varnish, a slim white glint along the lit flank, white cap, band and bell ring, the bell an open shell; dark toned strap with a white polished seat patch, white tape on the handle, sticker, ghost and scuffed corners.","Schwarzes Kunstleder mit weißen Lichtflächen an den Deckelkanten und einem Ende, das andere Ende getönt; getönter Plüsch, weiße Stege und ein schwarzer Schlagschatten nur in der leeren Ecke des S-Bogens; schwarzer Ahorn mit weißen Deckeln, Platten und Stangen, ausgefranstes Weiß, wo Daumen und Finger den Lack abgerieben haben, ein schmales weißes Glanzlicht entlang der belichteten Flanke, weiße Kappe, Zwinge und weißer Becherring, der Becher eine offene Schale; dunkel getönter Gurt mit weiß polierter Sitzstelle, weißes Band am Griff, Aufkleber, Aufkleberschatten und abgestoßene Ecken."],
["One stepped white ridge parts the joints from the empty corner; one to three white cups and one worn patch per joint; cap, band, bell ring, handle tape and sticker stay, rods and small plates merge into the black, the strap is white.","Ein abgetreppter weißer Steg trennt die Stücke von der leeren Ecke; je Stück ein bis drei weiße Deckel und ein abgegriffener Fleck; Kappe, Zwinge, Becherring, Griffband und Aufkleber bleiben, Stangen und kleine Platten gehen im Schwarz auf, der Gurt ist weiß."],
["An open black tray with a white floor and four black joints of staggered length, white boot cap and white bell ring, the crook a black line, the lid a toned field in a black frame.","Eine offene schwarze Schale mit weißem Boden und vier schwarzen Stücken gestaffelter Länge, weiße Stiefelkappe und weißer Becherring, der S-Bogen eine schwarze Linie, der Deckel ein getöntes Feld in schwarzem Rahmen."],
["A sign: four black bars end in steps on the white field of the black case, the black lid stands behind with its own white field.","Ein Zeichen: vier schwarze Balken enden gestaffelt auf dem weißen Feld des schwarzen Koffers, dahinter steht der schwarze Deckel mit eigenem weißem Feld."]],
["True case, lid angle, joint lengths and sections; rods are drawn 6 mm instead of 4 mm and small cups 1 to 2 mm larger; at 1:500 every joint is a bar 26 mm across without a contour, slimmer than the wood, so the white bed shows between the four, the long joint lies 8 mm nearer the wing, the case walls are 20 mm and the lid is a slab of 50 mm.","Wahrer Koffer, Deckelwinkel sowie wahre Längen und Querschnitte der Stücke; Stangen sind 6 statt 4 mm dick und kleine Deckel 1 bis 2 mm größer; bei 1:500 ist jedes Stück ein Balken von 26 mm Breite ohne Kontur, schmaler als das Holz, damit das weiße Bett zwischen den vieren sichtbar bleibt, die Bassröhre liegt 8 mm näher am Flügel, die Kofferwände sind 20 mm und der Deckel eine Platte von 50 mm."],
["Posts, saddles, springs, the socket mouths and bores of boot, wing and long joint, the reed; tarnish is not toned, because the keys must stay white on the black wood.","Böckchen, Sättel, Federn, die Zapfenlöcher und Bohrungen von Stiefel, Flügel und Bassröhre, das Rohrblatt; das Anlaufen ist nicht getönt, weil die Klappen auf dem schwarzen Holz weiß bleiben müssen."])
VOLUME_DECISIONS=DECISIONS
PARTS="""
50 bottom case K shell body box -350,350 0,8 -170,170
50 wall-front case K shell body box -350,350 8,90 -170,-162
50 wall-back case K shell body box -350,350 8,90 162,170
50 wall-left case K shell body box -350,-342 8,90 -162,162
50 wall-right case K shell body box 342,350 8,90 -162,162
50 end-light case W shell texture box -351.2,-350 13,80 -160,160
50 end-shade case L shell texture box 350,351.2 24,82 -161,161
50 pad case L plush texture box -342,342 8,18 -162,162
50 ridge-long case W plush texture box -342,342 18,58 96,106
50 ridge-wing case W plush texture box -342,342 18,58 42,52
50 ridge-boot case W plush texture box -342,140 18,58 -42,-32
50 ridge-bell case W plush texture box -342,17 18,58 -116,-107
50 partition-bell case W plush texture box 8,17 18,58 -107,-42
50 partition-boot case W plush texture box 130,140 18,58 -32,42
50 corner-shadow case K plush texture top 18,20 17,-116 17,-42 140,-42 140,42 222,42 156,24 156,-58 33,-58 33,-104
50 latch-1 case W steel detail box -218,-182 58,90 -177,-170
50 latch-2 case W steel detail box 182,218 58,90 -177,-170
50 hinge-1 hinge W steel detail bent -230,0,6 -170,0,6
50 hinge-2 hinge W steel detail bent 170,0,6 230,0,6
50 handle-grip handle K leather body bent -64,1,7 -58,-16,7 -44,-23,7 44,-23,7 58,-16,7 64,1,7
50 handle-tape handle W tape detail bent -31,-23,9.2 13,-23,9.2
50 scuff-corner-1 case L scuff texture face -171.2,-170 -350,0 -291,0 -302,9 -314,8 -318,22 -331,20 -335,39 -350,43
50 scuff-corner-2 case L scuff texture face -171.2,-170 296,0 350,0 350,34 338,27 330,31 322,14 307,11
50 scuff-edge case W scuff texture pen -272,7,-168,5 -120,7,-169,0
50 scuff-end case W scuff texture pen 346,10,-120,5 349,12,40,0
50 sticker-ghost case L scuff texture face -171.2,-170 -138,33 -78,30 -75,70 -121,74 -127,66 -136,68
50 sticker case W paper texture face -171.6,-170 80,27 158,29 156,73 90,72 88,63 79,62
50 sticker-line-1 case K paper texture pen 92,55,-171.4,4 144,56,-171.4,3
50 sticker-line-2 case K paper texture pen 92,41,-171.4,4 126,41,-171.4,0
50 lid-top lid K shell body box 0,340 42,50 -350,350
50 lid-rim-front lid K shell body box 332,340 0,42 -350,350
50 lid-rim-back lid K shell body box 0,8 0,42 -350,350
50 lid-rim-left lid K shell body box 8,332 0,42 -350,-342
50 lid-rim-right lid K shell body box 8,332 0,42 342,350
50 lid-light-front lid W shell texture box 340,341.2 9,42 -340,340 @-300,426.5
50 lid-light-right lid W shell texture box 10,330 9,42 350,351.2
50 lid-light-left lid W shell texture box 10,330 9,42 -351.2,-350
50 lid-scuff-1 lid L scuff texture box 340,341.8 5,46 -348,-302 @-300,427
50 lid-scuff-2 lid L scuff texture box 340,341.8 5,46 296,348 @-300,427
50 lid-glint-wide lid W shell texture back 50,51.2 70,-230 70,-160 260,-10 260,-80 @0,420
50 lid-glint-thin lid W shell texture back 50,51.2 70,-126 70,-98 260,52 260,24 @0,420
50 lid-lining lid L plush texture box 8,332 30,42 -342,342
50 lid-shadow lid K plush texture top 28,30 332,-342 332,342 317,342 317,-327 8,-327 8,-342
50 lid-crease-1 lid K plush texture pen 66,29,-262,4.5 92,29,-60,0
50 lid-crease-2 lid K plush texture pen 48,29,-236,4 60,29,-120,0
50 lid-crease-3 lid K plush texture pen 236,29,300,4 190,29,190,0
50 hasp-1 lid K steel body box 340,347 0,22 -218,-182
50 hasp-2 lid K steel body box 340,347 0,22 182,218
50 boot-cap boot W silver detail oval 0,0,0,17,26 8,0,0,24.5,33.5 42,0,0,24.5,33.5
50 boot-body boot K maple detail oval 41,0,0,23,32 424,0,0,23,32
50 boot-band boot W silver detail oval 422,0,0,24.5,33.5 445,0,0,24.5,33.5
50 boot-eye boot K silver texture disc -5,0,8 -2,2
50 boot-cup-b-flat boot W silver texture disc 196,-11,10 20,27.5
50 boot-cup-f-sharp boot W silver texture disc 243,8,10.5 20,27.5
50 boot-rod-thumb boot W silver texture pen 66,22,22,3 336,22,22,3
50 boot-worn-thumb boot W worn texture top 21.5,24 282,-15 306,-19 318,-14 352,-17 366,-10 398,-12 384,-3 402,4 372,7 350,3 330,9 312,4 290,8 296,-4
50 boot-cup-f boot W silver texture disc 85,4,13 -27.5,-20 @f
50 boot-cup-a-flat boot W silver texture disc 124,-14,9 -27.5,-19 @f
50 boot-cup-g boot W silver texture disc 304,8,11 -27.5,-20 @f
50 boot-rod-finger boot W silver texture pen 66,-21,-23,3 336,-21,-23,3 @f
50 boot-worn-fingers boot W worn texture top -24.2,-21.5 150,-9 172,-14 196,-10 224,-15 262,-11 252,0 274,9 238,12 214,18 190,12 160,16 168,3 @f
50 boot-light boot W maple texture oval 96,0,-31,3,2.5 398,0,-31,8,2.5
50 pancake-cup boot-key W silver texture disc -35,0,14.5 -8,3
50 pancake-lever boot-key W silver texture box -35,6 -1,4 -4,4
50 pancake-touch boot-key W silver texture box -1,12 -1,5 -8,8
50 wing-body wing K maple detail turn -35,12.5 0,12.5 0,17.5 100,17.2 400,15 455,13.5
50 wing-swelling wing K maple detail oval 158,-4,0,10,12 215,-11.5,0,14.5,17 335,-11.5,0,14.5,17 410,-4,0,10,12
50 wing-ring wing W silver detail turn 453,16 480,16
50 wing-hole-1 wing W worn texture disc 238,-4,6 -27,-22 @f
50 wing-hole-2 wing W worn texture disc 281,0,6 -27,-22 @f
50 wing-hole-3 wing W worn texture disc 324,4,6 -27,-22 @f
50 wing-plate-a wing W silver texture disc 88,-8,8 13,21
50 wing-plate-c wing W silver texture disc 114,1,8 14,21
50 wing-plate-d wing W silver texture disc 141,9,8 13,21
50 wing-rod wing W silver texture pen 146,18,8,3 460,16,6,3
50 wing-whisper wing K silver texture disc 464,4,7 13,20
50 wing-worn wing W worn texture top 16.4,18.6 16,-7 34,-11 52,-7 70,-10 63,0 74,6 48,5 36,10 20,6 26,0
50 long-body long K maple detail turn -35,14.5 0,14.5 0,18.5 555,21.5 555,15.5 585,15.5
50 long-cup-b long W silver texture disc 74,-8,10 15,23
50 long-cup-c long W silver texture disc 106,9,11 15,23
50 long-cup-low-c long W silver texture disc 400,1,12.5 18,26
50 long-cup-low-b long W silver texture disc 500,-1,13.5 18,26
50 long-rod-1 long W silver texture pen 74,17,-15,3 500,18,-15,3
50 long-rod-2 long W silver texture pen 106,17,16,3 400,18,16,3
50 long-worn-thumb long W worn texture top 19,21.6 318,-8 338,-11 352,-7 372,-9 366,0 380,5 350,8 334,4 314,7 322,0
50 long-worn-palm long W worn texture top -21.4,-18 146,-9 178,-13 204,-9 252,-12 242,-1 256,6 220,9 196,4 154,8 164,-1 @f
50 long-light long W maple texture oval 70,0,-17.5,2,2.5 536,0,-20.5,6,2.5
50 low-d-cup long-key W silver texture disc -50,0,11.5 -8,2
50 low-d-lever long-key W silver texture box -140,6 0,4 -4,4
50 low-d-touch long-key W silver texture disc -140,0,10 0,5
50 bell-body bell K maple detail turn 0,23.5 20,24.5 100,23.5 280,27.5 316,28.5 | 316,19.5 0,15.5
50 bell-ring bell W ivory detail turn 314,31 335,31 340,29.5 | 340,20 314,19.5
50 bell-bore bell K maple texture bore 340.1,20 340.2,20
50 bell-cup bell W silver texture disc 105,0,14.5 20,29
50 bell-rod bell W silver texture pen 4,25,0,3 105,26,0,3
50 bell-glint-top bell W maple texture pen 146,23,9,4.5 298,26,9,0
50 bell-light bell W maple texture oval 30,0,-23,3,2.5 294,0,-26.5,8,2.5
50 bocal-tube bocal K silver texture bent -20,0,5.5 48,1,5 92,13,4.7 125,42,4.3 137,80,4 127,116,3.7 99,148,3.4 40,183,3
50 bocal-cork bocal W silver detail bent -20,0,7 4,0,7
50 strap-lower strap D leather detail box 0,250 0,2 -22.5,22.5 @-320,20
50 strap-upper strap-end D leather detail box 0,250 -2,0 -22.5,22.5 @-320,22
50 strap-polish strap-end W scuff texture top -3.4,-2 34,-14 62,-17 96,-13 142,-16 128,-3 148,10 104,13 80,17 40,12 52,-1 @-319,23.4
50 strap-hook-shank strap-end K steel texture pen 246,-1,0,3 270,-1,0,3 @-319,24
50 strap-hook-bend strap-end K steel texture pen 270,-1,0,3 266,-1,13,3 @-319,24
100 bottom case K shell body box -350,350 0,8 -170,170
100 wall-front case K shell body box -350,350 8,90 -170,-162
100 wall-back case K shell body box -350,350 8,90 162,170
100 wall-left case K shell body box -350,-342 8,90 -162,162
100 wall-right case K shell body box 342,350 8,90 -162,162
100 end-light case W shell texture box -351.5,-350 18,75 -154,154
100 end-shade case L shell texture box 350,351.5 28,80 -156,156
100 pad case L plush texture box -342,342 8,18 -162,162
100 ridge-step case W plush texture top 18,56 8,-114 28,-114 28,-48 154,-48 154,46 134,46 134,-30 8,-30
100 corner-shadow case K plush texture top 18,22 28,-114 28,-48 154,-48 154,46 196,46 176,22 176,-72 52,-72 52,-98
100 latch-1 case W steel texture box -224,-176 54,88 -175,-170
100 latch-2 case W steel texture box 176,224 54,88 -175,-170
100 handle-grip handle K leather body bent -62,1,7.5 -52,-22.5,7.5 52,-22.5,7.5 62,1,7.5
100 handle-tape handle W tape detail bent -34,-22.5,9 16,-22.5,9
100 scuff-corner case W scuff texture face -172,-170 -342,8 -286,8 -300,20 -316,20 -320,38 -334,36 -342,52
100 scuff-end case W scuff texture pen 340,14,-140,10 348,14,40,0
100 sticker case W paper texture face -172,-170 82,24 166,26 164,72 94,72 92,60 80,58
100 sticker-line case K paper texture pen 100,46,-170,10 146,46,-170,6
100 lid-top lid K shell body box 0,340 42,50 -350,350
100 lid-rim-front lid K shell body box 332,340 0,42 -350,350
100 lid-rim-back lid K shell body box 0,8 0,42 -350,350
100 lid-rim-left lid K shell body box 8,332 0,42 -350,-342
100 lid-rim-right lid K shell body box 8,332 0,42 342,350
100 lid-light-front lid W shell texture box 340,341.5 9,41 -334,334 @-300,426.5
100 lid-light-right lid W shell texture box 14,326 9,41 350,351.5
100 lid-light-left lid W shell texture box 14,326 9,41 -351.5,-350
100 lid-glint lid W shell texture back 50,53 60,-210 60,-120 270,50 270,-40 @0,420
100 lid-lining lid L plush texture box 8,332 30,42 -342,342
100 lid-shadow lid K plush texture top 26,30 332,-342 332,342 310,342 310,-320 8,-320 8,-342
100 lid-crease lid K plush texture pen 62,27,-250,10 96,27,-20,0
100 hasp-1 lid K steel body box 340,346 0,22 -220,-180
100 hasp-2 lid K steel body box 340,346 0,22 180,220
100 boot-cap boot W silver detail oval 0,0,0,18,27 9,0,0,24.5,34 46,0,0,24.5,34
100 boot-body boot K maple detail oval 45,0,0,23,32 422,0,0,23,32
100 boot-band boot W silver detail oval 418,0,0,24.5,34 445,0,0,24.5,34
100 boot-cup boot W silver texture disc 222,2,13 19,30
100 boot-worn-thumb boot W worn texture top 20,27 284,-16 330,-20 352,-14 398,-17 384,0 400,14 346,18 326,11 288,16 300,0
100 boot-cup-finger boot W silver texture disc 96,2,14 -30,-19 @f
100 boot-worn-fingers boot W worn texture top -27,-20 150,-14 198,-18 232,-12 282,-16 266,0 286,14 230,18 204,11 154,16 168,0 @f
100 pancake-cup boot-key W silver texture disc -30,0,16 -9,4
100 wing-body wing K maple detail turn -35,12.5 0,12.5 0,17.5 455,14
100 wing-swelling wing K maple detail oval 165,-4,0,10,12 275,-11.5,0,14.5,17 405,-4,0,10,12
100 wing-ring wing W silver detail turn 450,16 480,16
100 wing-cup wing W silver texture disc 116,0,11 13,24
100 wing-worn-fingers wing W worn texture top -30,-23 226,-9 268,-13 300,-8 340,-11 328,2 342,11 290,13 262,8 230,11 240,0 @f
100 long-body long K maple detail turn -35,14.5 0,14.5 0,18.5 555,21.5 555,15.5 585,15.5
100 long-cup-1 long W silver texture disc 88,0,13 15,26
100 long-cup-2 long W silver texture disc 402,0,13 18,28
100 long-cup-3 long W silver texture disc 502,0,14 18,28
100 long-worn-palm long W worn texture top -25,-17 146,-12 196,-15 252,-11 240,1 256,12 204,14 180,9 148,12 160,0 @f
100 low-d-cup long-key W silver texture disc -50,0,13 -9,3
100 bell-body bell K maple detail turn 0,24 100,24 312,28.5 | 312,19.5 0,15.5
100 bell-ring bell W ivory detail turn 308,31 340,31 | 340,20 308,19.5
100 bell-bore bell K maple texture bore 340.1,20 340.2,20
100 bell-cup bell W silver texture disc 104,0,15 19,31
100 bell-glint bell W maple texture pen 150,20,4,10 296,22,4,0
100 bocal-tube bocal K silver detail bent -20,0,5.5 58,3,5 114,30,4.5 137,80,4 117,129,3.6 40,183,3
100 strap-lower strap W leather detail box 0,250 0,2 -22.5,22.5 @-320,20
100 strap-upper strap-end W leather detail box 0,250 -2,0 -22.5,22.5 @-320,22
200 bottom case K shell body box -350,350 0,8 -170,170
200 wall-front case K shell body box -350,350 8,90 -170,-162
200 wall-back case K shell body box -350,350 8,90 162,170
200 wall-left case K shell body box -350,-342 8,90 -162,162
200 wall-right case K shell body box 342,350 8,90 -162,162
200 pad case W plush texture box -342,342 8,18 -162,162
200 end-band-left case W shell texture box -354,-350 24,70 -136,136
200 end-band-right case W shell texture box 350,354 24,70 -136,136
200 handle-lug handle K leather body box -60,60 -15,15 -30,0
200 lid-top lid K shell body box 0,340 42,50 -350,350
200 lid-rim-front lid K shell body box 332,340 0,42 -350,350
200 lid-rim-back lid K shell body box 0,8 0,42 -350,350
200 lid-rim-left lid K shell body box 8,332 0,42 -350,-342
200 lid-rim-right lid K shell body box 8,332 0,42 342,350
200 lid-lining lid L plush texture box 8,332 28,42 -342,342
200 lid-glint lid W shell texture back 50,56 60,-190 60,-70 280,100 280,-20 @0,420
200 boot-body boot K maple detail oval 0,0,0,23.5,33 445,0,0,24.5,33.5
200 boot-cap boot W silver texture box 8,56 -28,28 -21,21
200 wing-body wing K maple detail turn 0,18 170,18 212,22.5 350,22.5 402,16 480,15
200 long-body long K maple detail turn 0,18.5 585,21.5
200 bell-body bell K maple detail turn 0,24 100,24 340,31 | 340,21 0,15.5
200 bell-ring bell W ivory texture box 288,334 -34,34 -20,20
200 bocal-tube bocal K silver detail bent -20,0,5.5 66,4,4.8 131,58,4 119,127,3.6 40,183,3
200 strap-lower strap K leather detail box 0,250 0,2 -22.5,22.5 @-320,20
200 strap-upper strap-end K leather detail box 0,250 -2,0 -22.5,22.5 @-320,22
500 bottom case K shell body box -350,350 0,10 -170,170
500 wall-front case K shell texture box -350,350 10,90 -170,-150
500 wall-back case K shell texture box -350,350 10,90 150,170
500 wall-left case K shell texture box -350,-330 10,90 -150,150
500 wall-right case K shell texture box 330,350 10,90 -150,150
500 floor-light case W plush texture box -330,330 10,16 -150,150
500 handle-lug handle K leather body box -60,60 -50,25 -30,0
500 lid-slab lid K shell body box 0,340 0,50 -350,350
500 lid-light lid W plush texture box 30,310 -8,0 -320,320 @-162,427
500 lid-glint lid W shell texture back 50,58 50,-220 50,-40 290,150 290,-30 @0,420
500 boot-bar boot K maple texture box 0,445 -20,20 -13,13
500 wing-bar wing K maple texture box -35,480 -20,20 -13,13
500 long-bar long K maple texture box -35,585 -20,20 -21,5
500 bell-bar bell K maple texture box 0,340 -20,20 -13,13
500 bocal-tube bocal K silver detail bent -20,0,5.5 62,3,4.8 126,46,4.2 124,120,3.6 40,183,3
"""
CASE=(-.35,0,0)
TURN={"lid":(("z",90),("y",90),("x",10)),"strap-end":(("z",180),)}
FINGERS={"boot":.1262,"wing":.1815,"long":.2865,"bell":.0065}
def pairs(cells):
    return [tuple(float(v)/1000 for v in cell.split(",")) for cell in cells]
def round_about(ring):
    """🔄️ A closed ring in counter-clockwise order."""
    return ring if sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(ring,ring[1:]+ring[:1]))>0 else ring[::-1]
def fine(ring):
    return [[round(v,5) for v in p] for p in ring]
def poly(ring):
    return {"kind":"poly","points":fine(ring),"closed":True}
def order(k,bone,points,near):
    """🎚️ Nearest point to each view in rest-pose metres; the open lid is layered by its thickness in the side elevation, because its surfaces lean, and marks on the finger side of a joint lie on top in the front view, where the played bassoon shows them. A row may type its own order for elevation and plan: the strap lies under the lid in the elevation, because the front wall hides it at rest and the played strap hangs behind the case."""
    seen=[k.W(bone,(.17,*p[1:]) if bone=="lid" else p) for p in points]
    world=[k.W(bone,p) for p in points]
    depth=[max(-p[2] for p in seen),max(p[0] for p in world),max(p[1] for p in world)]
    if near=="f":
        depth[1]=FINGERS[bone]
    elif near:
        depth[0],depth[2]=pairs([near])[0]
    return depth
def carve(k,id,bone,ink,material,role,kind,fields):
    """🧊️ One solid typed in the frame of its bone."""
    if k.m:
        k.m.put(id,bone,SWATCH[ink],kind,fields,centre=k.W(bone,(0,0,0)),rot=TURN.get(bone,()),role=role,material=material)
def trace(k,id,bone,ink,role,geometry,depth,solid=None):
    """🖊️ The same part as an outline in the frame of its bone with its placement, in the views that have a depth."""
    if k.a:
        for view,z in zip(("elevation","front","plan"),depth):
            if z is not None:
                k.a.views[view].append({**geometry,"id":id,"bone":bone,"role":role,"z":round(z,5),"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],**({"solid":solid} if solid else {})})
def sheet(k,id,bone,ink,material,role,low,high,rings,near,only=False):
    """🍪️ An outline (u, w) with holes, pushed through along the normal of its bone; the glint on the back of the open lid is drawn in the plan only, where the front edge of the lid covers it until the lid closes."""
    outer,*holes=[round_about(r) for r in rings]
    flip=lambda ring:round_about([(w,u) for u,w in ring])
    carve(k,id,bone,ink,material,role,"extrude",{"profile":fine(flip(outer)),"plane":"zx","from":round(low,5),"to":round(high,5),**({"holes":[fine(flip(h)[::-1]) for h in holes]} if holes else {})})
    depth=order(k,bone,[(u,v,w) for u,w in outer for v in (low,high)],near)
    if only:
        depth[0]=depth[1]=None
    path=" ".join("M "+" L ".join(f"{round(u,5)} {round(w,5)}" for u,w in ring)+" Z" for ring in [outer,*(h[::-1] for h in holes)])
    trace(k,id,bone,ink,role,{"kind":"path","d":path} if holes else poly(outer),depth,{"kind":"extruded","sweep":"v","z0":round(low,5),"z1":round(high,5)})
def turned(k,id,bone,ink,material,role,outer,inner,near,solid=True):
    """🏺️ A part turned about its bone; with an inner profile it is an open shell."""
    if solid:
        loop=[*outer,*inner,outer[0]] if inner else [(outer[0][0],0),*outer,(outer[-1][0],0)]
        carve(k,id,bone,ink,material,role,"revolve",{"profile":fine(loop),"axis":[1,0,0],"origin":[0,0,0]})
    depth=order(k,bone,[(u,a*r,b*r) for u,r in outer for a,b in ((1,0),(-1,0),(0,1),(0,-1))],near)
    trace(k,id,bone,ink,role,poly([(outer[0][0],0),*outer,(outer[-1][0],0)]),depth,{"kind":"revolved","axisBone":bone,"axis":"u","axisX":0,"axisZ":0,"mirror":True})
def bent(k,id,bone,ink,material,role,path,near):
    """🪝️ A round tube along a flat path (u, w, radius), every section turned into the mitre of its bend, so the tube keeps its full round."""
    turns=[math.atan2(b[1]-a[1],b[0]-a[0]) for a,b in zip(path,path[1:])]
    sections=[]
    for (u,w,r),before,after in zip(path,turns[:1]+turns,turns+turns[-1:]):
        half=math.remainder(after-before,math.tau)/2
        c,s=math.cos((before+half)/2)/2,-math.sin((before+half)/2)/2
        sections.append({"at":[round(u,5),0,round(w,5)],"rx":r,"ry":round(r/math.cos(half),5),"rotation":[round(q,5) for q in (c+s,c+s,c-s,c-s)]})
    carve(k,id,bone,ink,material,role,"loft",{"sections":sections,"capStart":True,"capEnd":True})
    trace(k,id,bone,ink,role,{"kind":"loft","sections":sections},order(k,bone,[(u+a,b,w+c) for u,w,r in path for a,b,c in ((0,r,0),(0,0,-r),(r,0,0))],near))
def figure(k,s):
    """🗂️ One row per part in millimetres: `case` rows stand in the rest pose of the room, all others in the frame of their bone (u along it, v up from the keys, w across)."""
    for row in PARTS.strip().splitlines():
        scale,id,bone,ink,slot,role,kind,rest=row.split(maxsplit=7)
        if scale!=s:
            continue
        cells,near,material=rest.split(),None,M[slot]
        if cells[-1][0]=="@":
            near=cells.pop()[1:]
        x,y,z=CASE if bone=="case" else (0,0,0)
        if kind=="box":
            (a,b),(c,d),(e,f)=pairs(cells)
            sheet(k,id,bone,ink,material,role,c-y,d-y,[[(a-x,e-z),(b-x,e-z),(b-x,f-z),(a-x,f-z)]],near)
        elif kind in ("top","back"):
            rings=[pairs(part.split()) for part in " ".join(cells[1:]).split("|")]
            low,high=pairs(cells[:1])[0]
            sheet(k,id,bone,ink,material,role,low-y,high-y,[[(u-x,w-z) for u,w in ring] for ring in rings],near,kind=="back")
        elif kind=="disc":
            (u,w,r),(low,high)=pairs(cells)
            sheet(k,id,bone,ink,material,role,low,high,[[(u+r*math.cos(math.tau*n/16),w+r*math.sin(math.tau*n/16)) for n in range(16)]],near)
        elif kind=="face":
            low,high=pairs(cells[:1])[0]
            ring=round_about([(u-x,v-y) for u,v in pairs(cells[1:])])
            carve(k,id,bone,ink,material,role,"extrude",{"profile":fine(ring),"plane":"xy","from":round(low-z,5),"to":round(high-z,5)})
            trace(k,id,bone,ink,role,poly(ring),order(k,bone,[(u,v,w-z) for u,v in ring for w in (low,high)],near),{"kind":"extruded","sweep":"w","z0":low,"z1":high})
        elif kind in ("turn","bore"):
            outer,_,inner=" ".join(cells).partition("|")
            turned(k,id,bone,ink,material,role,pairs(outer.split()),pairs(inner.split()),near,kind=="turn")
        elif kind=="oval":
            rows=pairs(cells)
            k.limb(id,bone,SWATCH[ink],rows,e=2,z=order(k,bone,[p for u,v,w,h,b in rows for p in ((u,v+h,w),(u,v,w-b))],near),role=role,material=material)
        elif kind=="bent":
            bent(k,id,bone,ink,material,role,pairs(cells),near)
        else:
            a,b=[(u-x,v-y,w-z,r) for u,v,w,r in pairs(cells)]
            k.cone(id,bone,SWATCH[ink],a[:3],b[:3],a[3],b[3],z=order(k,bone,[p for u,v,w,r in (a,b) for p in ((u,v+r,w),(u,v,w-r))],near),role=role,local=True,material=material)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
