"""🪈️ A used silver flute in three pale joints and a piccolo in two lie on black plush in two open black cases with toned lids; beside them stands a thin black tripod with a big tilted desk, white to the player, black behind."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-flute-and-piccolo"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M={"plate":"silver-plate-tarnished","worn":"plating-worn","case":"leatherette","plush":"plush-lining","steel":"steel-painted","bare":"steel-bare","nickel":"steel-nickel","rubber":"rubber","paper":"paper-label"}
NOTES=text("A used silver flute in three pale joints and a piccolo in two lie on black plush in two open black cases with toned lids; beside them stands a thin black tripod with a big tilted desk, white to the player and black behind.","Eine gebrauchte Silberquerflöte in drei hellen Teilen und ein Piccolo in zweien liegen auf schwarzem Plüsch in zwei offenen schwarzen Koffern mit getönten Deckeln; daneben steht ein dünnes schwarzes Dreibein mit großem geneigtem Pult, zum Spieler weiß und hinten schwarz.")
DECISIONS=bilingual_decisions([
["White joints with a row of outlined round cups, black rod and black mouth hole in a toned lip plate, on plain black plush, so that an emptied bed is a black field; black shells with a white light plane on lid edge and left end, toned right end and toned lining; black stand, desk white in front with one toned shadow plane and a black band behind the ledge, black behind with a white gleam. Traces: dark tarnish on the joints, toned scuffs at the case corners, white label with pen lines, white paint chips on the tube, toned worn patch on the desk back.","Weiße Teile mit einer Reihe umrandeter runder Deckel, schwarzer Achse und schwarzem Mundloch in getönter Mundlochplatte, auf glattem schwarzem Plüsch, damit ein geleertes Bett ein schwarzes Feld ist; schwarze Schalen mit weißer Lichtfläche an Deckelkante und linkem Ende, rechtes Ende und Futter getönt; schwarzer Ständer, das Pult vorn weiß mit einer getönten Schattenfläche und einem schwarzen Band hinter der Ablage, hinten schwarz mit weißem Glanz. Spuren: dunkler Anlauf auf den Teilen, getönte Scheuerstellen an den Kofferecken, weißes Etikett mit Federstrichen, weiße Lackplatzer am Rohr, getönte abgewetzte Stelle hinten am Pult."],
["Joints as white bars 26 mm across with four large black cups on the middle joint and two on the foot, black mouth hole on a white lip plate; label, scuffs, one paint chip and the worn patch stay; latches merge into one white plate per case.","Teile als weiße Stäbe von 26 mm mit vier großen schwarzen Deckeln am Mittelstück und zweien am Fuß, schwarzes Mundloch auf weißer Mundlochplatte; Etikett, Scheuerstellen, ein Lackplatzer und die abgewetzte Stelle bleiben; die Schlösser werden zu je einem weißen Blech."],
["Hollow black trays with plain white bars in them, white field in each black lid, black strokes for the stand, desk white in front and black behind with one white gleam.","Hohle schwarze Schalen mit einfachen weißen Stäben darin, weißes Feld in jedem schwarzen Deckel, schwarze Striche für den Ständer, das Pult vorn weiß und hinten schwarz mit einem weißen Glanz."],
["A sign: black tripod under a tilted slab, half white and half black, beside it two black blocks, the larger with a white field.","Ein Zeichen: schwarzes Dreibein unter einer geneigten Platte, halb weiß und halb schwarz, daneben zwei schwarze Blöcke, der größere mit weißem Feld."]],
["True lengths, lid angle, desk size and tilt. The joints are 20 mm across at 1:50, drawn 26 mm at 1:100 and 36 mm at 1:200 (piccolo 14, 20 and 30 mm) so that they stay white; the desk sheet is 6, 8, 30 and 75 mm thick instead of 1 mm, the ledge 5, 8 and 30 mm, kept below the top of the piccolo that lies on it; at 1:500 the cases are blocks 75 mm high.","Wahre Längen, Deckelwinkel, Pultgröße und Neigung. Die Teile sind bei 1:50 20 mm dick, bei 1:100 mit 26 mm und bei 1:200 mit 36 mm gezeichnet (Piccolo 14, 20 und 30 mm), damit sie weiß bleiben; das Pultblech ist 6, 8, 30 und 75 mm statt 1 mm dick, die Ablage 5, 8 und 30 mm und bleibt unter der Oberkante des Piccolos, das auf ihr liegt; bei 1:500 sind die Koffer 75 mm hohe Blöcke."],
["Key arms, posts, springs and chimneys, hinges, and the tarnish on the piccolo; the lids are left out at 1:500.","Klappenarme, Böckchen, Federn und Kamine, Scharniere und der Anlauf am Piccolo; bei 1:500 entfallen die Deckel."])
VOLUME_DECISIONS=DECISIONS
PARTS="""
50 lower-tube stand K steel body turn 100,9.5 720,9.5
50 upper-tube stand K steel body turn 720,6.5 1155,6.5
50 collar stand K steel body turn 128,14 152,14
50 hub stand K steel body turn 284,16.5 316,16.5
50 clamp stand K steel body turn 700,14 730,14
50 wing-screw stand W nickel detail box 707,723 -34,-13 -5,5
50 leg-ahead stand K steel body tube 300,-10,0,6 6,-250,0,6
50 leg-left stand K steel body tube 300,5,8.7,6 6,125,216.5,6
50 leg-right stand K steel body tube 300,5,-8.7,6 6,125,-216.5,6
50 strut-ahead stand K steel detail tube 140,-12,0,3 138,-142,0,3
50 strut-left stand K steel detail tube 140,6,10.4,3 138,71,123,3
50 strut-right stand K steel detail tube 140,6,-10.4,3 138,71,-123,3
50 foot-ahead stand K rubber body box 0,17 -259,-241 -9,9
50 foot-left stand K rubber body box 0,17 116,134 207.5,225.5
50 foot-right stand K rubber body box 0,17 116,134 -225.5,-207.5
50 chip-low-side stand W bare texture tube 333,2,-7,4 378,-1,-9.2,0.8
50 chip-low-front stand W bare texture tube 340,-7,-2,4 372,-9.2,2,0.8
50 chip-mid-side stand W bare texture tube 588,-1,-7,4.5 520,2,-9.2,0.8
50 chip-mid-front stand W bare texture tube 580,-7,2,4.5 526,-9.2,-1,0.8
50 desk-face stand-desk W steel body box -100,220 7,10 -240,240
50 desk-shade stand-desk L steel texture top 10,11.5 216,-236 216,96 -106,-236
50 desk-back stand-desk K steel body box -100,220 4,7 -240,240
50 desk-rail stand-desk K steel body box -120,-100 4,10 -240,240
50 desk-ledge stand-desk K steel body box -120,-115 8,53 -240,240
50 desk-lip stand-desk K steel body box -115,-100 48,53 -240,240
50 desk-block stand-desk K steel body box -16,16 -14,4 -12,12
50 desk-stem-gleam stand-desk W steel texture box -114,-22 3,4 -21,21
50 desk-bead-low stand-desk W steel texture box 20,28 1,4 -218,218
50 desk-bead-high stand-desk W steel texture box 128,136 1,4 -218,218
50 desk-gleam-wide stand-desk W steel texture top 2,4 206,-120 206,-70 146,-150 146,-200
50 desk-gleam-thin stand-desk W steel texture top 2,4 206,-52 206,-38 146,-118 146,-132
50 desk-wear stand-desk L bare texture top 2,4 150,152 178,138 188,150 206,142 212,170 200,192 210,216 176,224 168,206 148,212 142,184
50 flute-floor flute-case K case body box 0,400 0,4 -55,55
50 flute-wall-latch flute-case K case body box 0,400 4,30 -55,-49
50 flute-wall-hinge flute-case K case body box 0,400 4,30 49,55
50 flute-wall-left flute-case K case body box 0,6 4,30 -49,49
50 flute-wall-right flute-case K case body box 394,400 4,30 -49,49
50 flute-bed flute-case K plush texture box 6,394 4,11.5 -49,49
50 flute-end-light flute-case W case texture box -1,0 5,26 -48,48
50 flute-end-shade flute-case L case texture box 400,401 7,27 -50,50
50 flute-latch-left flute-case W nickel texture box 84,111 14,30 -59,-55
50 flute-latch-right flute-case W nickel texture box 289,316 14,30 -59,-55
50 flute-handle-left flute-case K case body tube 160,15,-54,5 180,15,-76,5
50 flute-handle-grip flute-case K case body tube 178,15,-76,5 222,15,-76,5
50 flute-handle-right flute-case K case body tube 220,15,-76,5 240,15,-54,5
50 flute-scuff-left flute-case L case texture face -56,-55 1,2 40,2 32,8 22,6 16,14 6,12 1,18
50 flute-scuff-right flute-case L case texture face -56,-55 352,2 399,2 399,20 390,12 380,15 370,7
50 flute-lid-top flute-lid K case body box 0,400 16,20 -110,0
50 flute-lid-front flute-lid K case body box 0,400 0,16 -110,-104
50 flute-lid-hinge flute-lid K case body box 0,400 0,16 -6,0
50 flute-lid-left flute-lid K case body box 0,6 0,16 -104,-6
50 flute-lid-right flute-lid K case body box 394,400 0,16 -104,-6
50 flute-lid-lining flute-lid L plush texture box 6,394 14,16 -104,-6
50 flute-lid-shadow flute-lid K plush texture top 12,14 6,-104 394,-104 394,-95 18,-95 18,-6 6,-6
50 flute-label flute-lid W paper detail box 150,252 12,14 -86,-30
50 flute-label-line-1 flute-lid K paper texture tube 162,12,-70,3 236,12,-71,1.5
50 flute-label-line-2 flute-lid K paper texture tube 162,12,-54,3 208,12,-53,1
50 flute-lid-light flute-lid W case texture box 5,395 3,17 -111,-110 @100,150
50 flute-lid-end-light flute-lid W case texture box -1,0 3,17 -104,-6
50 flute-lid-end-shade flute-lid L case texture box 400,401 3,17 -104,-6
50 flute-lid-gleam flute-lid W case texture back 20,21 250,-14 280,-14 330,-96 300,-96
50 flute-lid-gleam-thin flute-lid W case texture back 20,21 292,-14 302,-14 352,-96 342,-96
50 picc-floor picc-case K case body box 0,200 0,3 -37.5,37.5
50 picc-wall-latch picc-case K case body box 0,200 3,24 -37.5,-32.5
50 picc-wall-hinge picc-case K case body box 0,200 3,24 32.5,37.5
50 picc-wall-left picc-case K case body box 0,5 3,24 -32.5,32.5
50 picc-wall-right picc-case K case body box 195,200 3,24 -32.5,32.5
50 picc-bed picc-case K plush texture box 5,195 3,8.5 -32.5,32.5
50 picc-end-light picc-case W case texture box -1,0 4,21 -32,32
50 picc-end-shade picc-case L case texture box 200,201 5,22 -34,34
50 picc-latch picc-case W nickel texture box 86,114 10,24 -41.5,-37.5
50 picc-scuff-left picc-case L case texture face -38.5,-37.5 1,2 34,2 24,7 14,6 8,13 1,16
50 picc-scuff-right picc-case L case texture face -38.5,-37.5 164,2 199,2 199,17 188,10 176,9
50 picc-lid-top picc-lid K case body box 0,200 13,16 -75,0
50 picc-lid-front picc-lid K case body box 0,200 0,13 -75,-70
50 picc-lid-hinge picc-lid K case body box 0,200 0,13 -5,0
50 picc-lid-left picc-lid K case body box 0,5 0,13 -70,-5
50 picc-lid-right picc-lid K case body box 195,200 0,13 -70,-5
50 picc-lid-lining picc-lid L plush texture box 5,195 11,13 -70,-5
50 picc-lid-shadow picc-lid K plush texture top 9,11 5,-70 195,-70 195,-62 15,-62 15,-5 5,-5
50 picc-lid-light picc-lid W case texture box 4,196 2,14 -76,-75 @300,110
50 picc-lid-end-light picc-lid W case texture box -1,0 2,14 -70,-5
50 picc-lid-end-shade picc-lid L case texture box 200,201 2,14 -70,-5
50 picc-lid-gleam picc-lid W case texture back 16,17 110,-10 130,-10 164,-66 144,-66
50 head-tube head W plate detail turn -25,9.4 0,9.4 0,9.9 187,8.8 | 187,7 -25,7.6
50 head-bore head K plate texture bore -25.4,7.6 -25.2,7.6
50 head-crown head W plate detail turn 184,9.8 195,9.4
50 head-crown-line head K plate texture turn 181,9.4 184,9.4
50 head-tarnish head D plate texture top 6,10.4 18,-5 52,-8 92,-4 104,4 66,8 30,6
50 head-lip-plate head L worn detail oval 8,15 145,0,24,13.5
50 head-mouth-hole head K worn texture oval 13,15.6 145,0,7.5,5.5
50 body-tube body W plate detail turn -12,9.5 0,9.9 306,9.9 308,10.8 338,10.8 | 338,8 -12,8
50 body-bore body K plate texture bore 338.2,9 338.4,9
50 body-barrel-line body K plate texture turn 304,10.6 308,10.6
50 body-rod body K plate texture tube 28,8.5,-12.5,2.4 287,8.5,-12.5,2.4
50 body-tarnish-high body D plate texture top 6,11.2 312,-7 326,-8 334,-2 330,7 316,5
50 body-tarnish-low body D plate texture top 6,11.2 2,-7 26,-6 32,3 14,8 4,5
50 cup-c body W plate detail disc 9,16 272,0,7.5
50 cup-b body W plate detail disc 9,16 247,0,9.5
50 cup-a body W plate detail disc 9,16 222,0,9.5
50 cup-g1 body W plate detail disc 9,16 197,0,9.5
50 cup-g2 body W plate detail disc 9,16 172,1,9.5
50 trill body K plate texture box 130,154 9,14 -9,-3
50 cup-fs body W plate detail disc 9,16 118,0,9.5
50 thumb-key body W plate detail disc -15.5,-9 250,0,8
50 g-sharp body K plate texture box 148,188 1,6 9,16
50 rh-rod rh-keys K plate texture tube 0,0,6,2.8 0,0,-78,2.8
50 cup-f rh-keys W plate detail disc 3,10.2 12.5,-64,9.5
50 cup-e rh-keys W plate detail disc 3,10.2 12.5,-39,9.5
50 cup-d rh-keys W plate detail disc 3,10.2 12.5,-14,9.5
50 foot-tube foot W plate detail turn 0,10.4 5,9.9 121,9.9 123,10.8 137,10.8 | 137,8 0,8
50 foot-bore foot K plate texture bore -0.4,8 -0.2,8
50 foot-rod foot K plate texture tube 14,8.5,-12.5,2.4 116,8.5,-12.5,2.4
50 foot-tarnish foot D plate texture top 6,10.8 4,-6 18,-8 22,4 8,7
50 cup-ds foot W plate detail disc 9,16 95,2,9.5
50 cup-cs foot W plate detail disc 9,16 64,0,10
50 cup-low-c foot W plate detail disc 9,16 36,0,10
50 foot-touch foot K plate texture box 108,126 4,12 6,17
50 picc-tube picc-body W plate detail turn 0,5.6 160,6.6 162,7.4 185,7.4 | 185,5 0,4
50 picc-bore picc-body K plate texture bore -0.4,4 -0.2,4
50 picc-socket-line picc-body K plate texture turn 158,7 161,7
50 picc-rod picc-body K plate texture tube 28,5,-7.5,2 148,5,-7.5,2
50 picc-cup-1 picc-body W plate detail disc 4.5,9.5 38,0,6
50 picc-cup-2 picc-body W plate detail disc 4.5,9.5 57,0,6
50 picc-cup-3 picc-body W plate detail disc 4.5,9.5 76,0,6
50 picc-cup-4 picc-body W plate detail disc 4.5,9.5 100,0,6
50 picc-cup-5 picc-body W plate detail disc 4.5,9.5 119,0,6
50 picc-cup-6 picc-body W plate detail disc 4.5,9.5 138,0,6
50 picc-touch picc-body K plate texture box 11,27 2,7.5 4,11
50 picc-head-tube picc-head W plate detail turn -15,6.2 0,6.8 127,6.8 128,7.2 135,6.6
50 picc-crown-line picc-head K plate texture turn 123,7.1 126,7.1
50 picc-lip-plate picc-head L worn detail oval 5,10.5 100,0,13,8
50 picc-mouth-hole picc-head K worn texture oval 9,11 100,0,5.5,4.2
100 lower-tube stand K steel body turn 100,9.5 720,9.5
100 upper-tube stand K steel body turn 720,6.5 1160,6.5
100 hub stand K steel body turn 280,17 320,17
100 clamp stand K steel body turn 692,15 732,15
100 leg-ahead stand K steel body tube 300,-10,0,6 6,-250,0,6
100 leg-left stand K steel body tube 300,5,8.7,6 6,125,216.5,6
100 leg-right stand K steel body tube 300,5,-8.7,6 6,125,-216.5,6
100 chip-side stand W bare texture tube 590,2,-7,6 505,-1,-9.5,1.5
100 chip-front stand W bare texture tube 585,-7,-2,6 512,-9.5,1,1.5
100 desk-face stand-desk W steel body box -98,220 4,8 -240,240
100 desk-shade stand-desk L steel texture top 8,11 212,-232 212,96 -96,-232
100 desk-back stand-desk K steel body box -98,220 0,4 -240,240
100 desk-rail stand-desk K steel body box -120,-98 0,8 -240,240
100 desk-ledge stand-desk K steel body box -120,-112 8,53 -240,240
100 desk-block stand-desk K steel body box -20,20 -16,0 -14,14
100 desk-stem-gleam stand-desk W steel texture box -108,-26 -3,0 -30,30
100 desk-bead stand-desk W steel texture box 74,90 -3,0 -212,212
100 desk-gleam stand-desk W steel texture top -3,0 202,-120 202,-60 118,-150 118,-210
100 desk-wear stand-desk L bare texture top -3,0 128,140 204,130 192,168 208,214 166,206 126,216
100 flute-floor flute-case K case body box 0,400 0,4 -55,55
100 flute-wall-latch flute-case K case body box 0,400 4,30 -55,-49
100 flute-wall-hinge flute-case K case body box 0,400 4,30 49,55
100 flute-wall-left flute-case K case body box 0,6 4,30 -49,49
100 flute-wall-right flute-case K case body box 394,400 4,30 -49,49
100 flute-bed flute-case K plush texture box 6,394 4,9 -49,49
100 flute-end-light flute-case W case texture box -3,0 6,26 -46,46
100 flute-end-shade flute-case L case texture box 400,403 6,27 -50,50
100 flute-latch flute-case W nickel texture box 276,322 8,28 -59,-55
100 flute-handle flute-case K case body box 158,242 9,21 -78,-55
100 flute-scuff flute-case L case texture face -58,-55 2,3 62,3 44,12 30,9 18,22 2,26
100 flute-lid-top flute-lid K case body box 0,400 16,20 -110,0
100 flute-lid-front flute-lid K case body box 0,400 0,16 -110,-104
100 flute-lid-hinge flute-lid K case body box 0,400 0,16 -6,0
100 flute-lid-left flute-lid K case body box 0,6 0,16 -104,-6
100 flute-lid-right flute-lid K case body box 394,400 0,16 -104,-6
100 flute-lid-lining flute-lid L plush texture box 6,394 13,16 -104,-6
100 flute-label flute-lid W paper detail box 140,260 10,13 -88,-32
100 flute-label-line flute-lid K paper texture box 164,236 7,10 -66,-54
100 flute-lid-light flute-lid W case texture box 6,394 2,18 -113,-110 @100,150
100 flute-lid-gleam flute-lid W case texture back 20,23 240,-14 290,-14 340,-96 290,-96
100 picc-floor picc-case K case body box 0,200 0,3 -37.5,37.5
100 picc-wall-latch picc-case K case body box 0,200 3,24 -37.5,-32.5
100 picc-wall-hinge picc-case K case body box 0,200 3,24 32.5,37.5
100 picc-wall-left picc-case K case body box 0,5 3,24 -32.5,32.5
100 picc-wall-right picc-case K case body box 195,200 3,24 -32.5,32.5
100 picc-bed picc-case K plush texture box 5,195 3,7 -32.5,32.5
100 picc-end-light picc-case W case texture box -3,0 4,21 -30,30
100 picc-end-shade picc-case L case texture box 200,203 4,22 -34,34
100 picc-latch picc-case W nickel texture box 80,120 5,23 -41.5,-37.5
100 picc-lid-top picc-lid K case body box 0,200 13,16 -75,0
100 picc-lid-front picc-lid K case body box 0,200 0,13 -75,-70
100 picc-lid-hinge picc-lid K case body box 0,200 0,13 -5,0
100 picc-lid-left picc-lid K case body box 0,5 0,13 -70,-5
100 picc-lid-right picc-lid K case body box 195,200 0,13 -70,-5
100 picc-lid-lining picc-lid L plush texture box 5,195 10,13 -70,-5
100 picc-lid-light picc-lid W case texture box 6,194 1,15 -78,-75 @300,110
100 head-tube head W plate detail turn -25,12 0,13 195,12
100 head-lip-plate head W worn detail oval 9,18 145,0,27,18
100 head-mouth-hole head K worn texture oval 15,20 145,0,12,9
100 body-tube body W plate detail turn -12,13 338,13
100 body-cup-1 body K plate texture disc 9,19 262,0,10
100 body-cup-2 body K plate texture disc 9,19 228,0,10
100 body-cup-3 body K plate texture disc 9,19 194,0,10
100 body-cup-4 body K plate texture disc 9,19 118,0,10
100 body-cup-5 body K plate texture disc 9,19 84,0,10
100 body-cup-6 body K plate texture disc 9,19 50,0,10
100 foot-tube foot W plate detail turn 0,13 137,13
100 foot-cup-1 foot K plate texture disc 9,19 84,0,10
100 foot-cup-2 foot K plate texture disc 9,19 48,0,10
100 picc-tube picc-body W plate detail turn 0,9 185,10
100 picc-cup-1 picc-body K plate texture disc 6,13 44,0,7.5
100 picc-cup-2 picc-body K plate texture disc 6,13 76,0,7.5
100 picc-cup-3 picc-body K plate texture disc 6,13 128,0,7.5
100 picc-head-tube picc-head W plate detail turn -15,9 135,10
100 picc-mouth-hole picc-head K worn texture oval 6,13 100,0,10,7
200 lower-tube stand K steel body turn 50,9.5 720,9.5
200 upper-tube stand K steel body turn 720,6.5 1150,6.5
200 leg-ahead stand K steel body tube 300,-10,0,6 6,-250,0,6
200 leg-left stand K steel body tube 300,5,8.7,6 6,125,216.5,6
200 leg-right stand K steel body tube 300,5,-8.7,6 6,125,-216.5,6
200 desk-face stand-desk W steel body box -92,220 -7,8 -240,240
200 desk-back stand-desk K steel body box -92,220 -22,-7 -240,240
200 desk-rail stand-desk K steel body box -120,-92 -22,8 -240,240
200 desk-ledge stand-desk K steel body box -138,-108 8,53 -240,240
200 desk-gleam stand-desk W steel texture top -28,-22 180,-90 180,20 -40,-120 -40,-200
200 flute-floor flute-case K case body box 0,400 0,4 -55,55
200 flute-wall-latch flute-case K case body box 0,400 4,30 -55,-49
200 flute-wall-hinge flute-case K case body box 0,400 4,30 49,55
200 flute-wall-left flute-case K case body box 0,6 4,30 -49,49
200 flute-wall-right flute-case K case body box 394,400 4,30 -49,49
200 flute-lid-top flute-lid K case body box 0,400 15,20 -110,0
200 flute-lid-front flute-lid K case body box 0,400 0,15 -110,-104
200 flute-lid-hinge flute-lid K case body box 0,400 0,15 -6,0
200 flute-lid-left flute-lid K case body box 0,6 0,15 -104,-6
200 flute-lid-right flute-lid K case body box 394,400 0,15 -104,-6
200 flute-lid-field flute-lid W plush texture box 14,386 9,15 -100,-10
200 picc-floor picc-case K case body box 0,200 0,3 -37.5,37.5
200 picc-wall-latch picc-case K case body box 0,200 3,24 -37.5,-32.5
200 picc-wall-hinge picc-case K case body box 0,200 3,24 32.5,37.5
200 picc-wall-left picc-case K case body box 0,5 3,24 -32.5,32.5
200 picc-wall-right picc-case K case body box 195,200 3,24 -32.5,32.5
200 picc-lid-top picc-lid K case body box 0,200 12,16 -75,0
200 picc-lid-front picc-lid K case body box 0,200 0,12 -75,-70
200 picc-lid-hinge picc-lid K case body box 0,200 0,12 -5,0
200 picc-lid-left picc-lid K case body box 0,5 0,12 -70,-5
200 picc-lid-right picc-lid K case body box 195,200 0,12 -70,-5
200 picc-lid-field picc-lid W plush texture box 12,188 6,12 -66,-9
200 head-bar head W plate detail turn -25,18 195,18
200 body-bar body W plate detail turn -12,18 338,18
200 foot-bar foot W plate detail turn 0,18 137,18
200 picc-bar picc-body W plate detail turn 0,14 185,14
200 picc-head-bar picc-head W plate detail turn -15,14 135,14
500 mast stand K steel body turn 0,9.5 1130,9.5
500 leg-ahead stand K steel body tube 300,-10,0,6 6,-250,0,6
500 leg-left stand K steel body tube 300,5,8.7,6 6,125,216.5,6
500 leg-right stand K steel body tube 300,5,-8.7,6 6,125,-216.5,6
500 desk-face stand-desk W steel body box -120,220 -30,8 -240,240
500 desk-back stand-desk K steel body box -120,220 -67,-30 -240,240
500 flute-block flute-case K case body box 0,400 0,70 -55,55
500 flute-field flute-case W plush texture box 28,372 70,75 -30,30
500 picc-block picc-case K case body box 0,200 0,75 -37.5,37.5
500 head-bar head K plate body turn -25,15 195,15
500 body-bar body K plate body turn -12,15 338,15
500 foot-bar foot K plate body turn 0,15 137,15
500 picc-bar picc-body K plate body turn 0,10 185,10
500 picc-head-bar picc-head K plate body turn -15,10 135,10
"""
TURN={"stand":(("z",90),),"stand-desk":(("z",70),),"flute-lid":(("x",100),),"picc-lid":(("x",100),),"rh-keys":(("y",-90),)}
TRAYS=("flute-case","picc-case")
LEAN={"flute-lid":((None,None,-.055),None,None),"picc-lid":((None,None,-.0375),None,None),"stand-desk":(None,(-.06,None,None),(.12,None,None))}
def pairs(cells):
    return [tuple(float(v)/1000 for v in cell.split(",")) for cell in cells]
def fine(ring):
    return [[round(v,5) for v in p] for p in ring]
def round_about(ring):
    """🔄️ A closed ring in counter-clockwise order."""
    return ring if sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(ring,ring[1:]+ring[:1]))>0 else ring[::-1]
def order(k,bone,points,flat=False):
    """🎚️ Nearest point to elevation, front and plan in rest-pose metres; the sheets of a leaning lid or desk are layered by their thickness at one common place."""
    out=[]
    for axis,sign,fix in zip((2,0,1),(-1,1,1),LEAN.get(bone,(None,)*3) if flat else (None,)*3):
        seen=points if fix is None else [tuple(p[i] if fix[i] is None else fix[i] for i in range(3)) for p in points]
        out.append(max(sign*k.W(bone,p)[axis] for p in seen))
    return out
def carve(k,id,bone,ink,material,role,kind,fields):
    """🧊️ One solid typed in the frame of its bone."""
    if k.m:
        k.m.put(id,bone,SWATCH[ink],kind,fields,centre=k.W(bone,(0,0,0)),rot=TURN.get(bone,()),role=role,material=material)
def trace(k,id,bone,ink,role,ring,solid,depth):
    """🖊️ The same part as an outline in the frame of its bone with its placement, in all three views."""
    if k.a:
        for view,z in zip(("elevation","front","plan"),depth):
            k.a.views[view].append({"kind":"poly","points":fine(ring),"closed":True,"id":id,"bone":bone,"role":role,"z":round(z,5),"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],"solid":solid})
def sheet(k,id,bone,ink,material,role,low,high,ring,near,drawn=True):
    """🍪️ An outline (u, w) pushed through along the normal of its bone; a tray part is ranked in the plan at the middle of its height, where the painter reads it, so an instrument that leaves its bed is ranked against the trays as it was at rest."""
    ring=round_about(ring)
    carve(k,id,bone,ink,material,role,"extrude",{"profile":fine(round_about([(w,u) for u,w in ring])),"plane":"zx","from":round(low,5),"to":round(high,5)})
    if drawn:
        thin=bone!="stand-desk" or max(u for u,w in ring)-min(u for u,w in ring)>.05 or role=="texture"
        depth=order(k,bone,[(u,v,w) for u,w in ring for v in (low,high)],thin)
        if bone in TRAYS:
            depth[2]=order(k,bone,[(u,(low+high)/2,w) for u,w in ring])[2]
        if near:
            depth[0],depth[2]=near
        trace(k,id,bone,ink,role,ring,{"kind":"extruded","sweep":"v","z0":round(low,5),"z1":round(high,5)},depth)
def turned(k,id,bone,ink,material,role,outer,inner,drawn=True):
    """🏺️ A part turned about its bone; with an inner profile it is an open tube."""
    closed=[(outer[0][0],0),*outer,(outer[-1][0],0)]
    carve(k,id,bone,ink,material,role,"revolve",{"profile":fine([*outer,*inner,outer[0]] if inner else closed),"axis":[1,0,0],"origin":[0,0,0]})
    if drawn:
        trace(k,id,bone,ink,role,closed,{"kind":"revolved","axisBone":bone,"axis":"u","axisX":0,"axisZ":0,"mirror":True},order(k,bone,[(u,a*r,b*r) for u,r in outer for a,b in ((1,0),(-1,0),(0,1),(0,-1))]))
def figure(k,s):
    """🗂️ One row per part in millimetres, in the frame of its bone: u along it, v along its normal, w across."""
    for row in PARTS.strip().splitlines():
        scale,id,bone,ink,slot,role,kind,rest=row.split(maxsplit=7)
        if scale!=s:
            continue
        cells,near,material=rest.split(),None,M[slot]
        if cells[-1][0]=="@":
            near=pairs([cells.pop()[1:]])[0]
        part=(k,id,bone,ink,material,role)
        if kind=="box":
            (a,b),(c,d),(e,f)=pairs(cells)
            sheet(*part,c,d,[(a,e),(b,e),(b,f),(a,f)],near)
        elif kind in ("top","back"):
            sheet(*part,*pairs(cells[:1])[0],pairs(cells[1:]),near,kind=="top")
        elif kind in ("disc","oval"):
            (low,high),(u,w,*r)=pairs(cells)
            sheet(*part,low,high,[(u+r[0]*math.cos(math.tau*n/16),w+r[-1]*math.sin(math.tau*n/16)) for n in range(16)],near)
        elif kind=="face":
            low,high=pairs(cells[:1])[0]
            ring=round_about(pairs(cells[1:]))
            carve(*part,"extrude",{"profile":fine(ring),"plane":"xy","from":low,"to":high})
            trace(k,id,bone,ink,role,ring,{"kind":"extruded","sweep":"w","z0":round(k.W(bone,(0,0,low))[2],5),"z1":round(k.W(bone,(0,0,high))[2],5)},order(k,bone,[(u,v,w) for u,v in ring for w in (low,high)]))
        elif kind in ("turn","bore"):
            outer,_,inner=" ".join(cells).partition("|")
            turned(*part,pairs(outer.split()),pairs(inner.split()),kind=="turn")
        else:
            ends=pairs(cells)
            reach=max(e[3] for e in ends)
            k.limb(id,bone,SWATCH[ink],[(u,v,w,r,r) for u,v,w,r in ends],e=2,z=[round(z+reach,5) for z in order(k,bone,[e[:3] for e in ends],True)],role=role,material=material,turn=False)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
