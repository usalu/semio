"""🎛️ A used 24-channel mixing desk stands in its open black flight case: white panel under a comb of black knobs, a zigzag of black faders with one white and one missing cap, the toned lid leaning back behind it with a white paper pocket, white steel corners with one torn off, and the supply between black cable rings."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-mixing-console"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M={"shell":"case-laminate","alu":"aluminium","zinc":"zinc-steel","rubber":"rubber","foam":"pe-foam","panel":"panel-steel","cheek":"cheek-abs","knob":"knob-abs","vinyl":"armrest-vinyl","psu":"psu-steel","fin":"psu-alu","cable":"cable-rubber","tape":"tape"}
NOTES=text("A used mixing desk stands in its open black flight case: a white panel under a comb of black knobs, black faders in a zigzag with one white and one missing cap, the toned foam lid behind it with a white paper pocket, white steel corners of which one is torn off.","Ein gebrauchtes Mischpult steht in seinem offenen schwarzen Flightcase: eine weiße Platte unter einem Kamm schwarzer Knöpfe, schwarze Fader im Zickzack mit einer weißen und einer fehlenden Kappe, dahinter der getönte Schaumstoffdeckel mit weißer Papiertasche, weiße Stahlecken, von denen eine abgerissen ist.")
DECISIONS=bilingual_decisions([
["Black laminate with white edge profiles, white light plane on the right end and a toned left end; white panel with seven rows of black knobs, 24 black fader slots with caps at uneven heights, channel 15 white, channel 7 bare, one knob missing; toned master field with white master caps; torn scribble strip on black; toned lid foam under a hard cast shadow with a white pocket; one corner missing, one latch rusted dark, tape and scratches on the front.","Schwarzes Laminat mit weißen Kantenprofilen, weiße Lichtfläche am rechten und Ton am linken Ende; weiße Platte mit sieben Reihen schwarzer Knöpfe, 24 schwarze Faderschlitze mit Kappen auf ungleicher Höhe, Kanal 15 weiß, Kanal 7 ohne Kappe, ein Knopf fehlt; getöntes Summenfeld mit weißen Summenkappen; abgerissener Beschriftungsstreifen auf Schwarz; getönter Deckelschaumstoff unter hartem Schlagschatten mit weißer Tasche; eine Ecke fehlt, ein Verschluss ist dunkel verrostet, Klebeband und Kratzer an der Front."],
["Twelve strips stand for 24: four rows of large black knobs, twelve slots with caps, one white and one missing; one white master cap on a toned field; corners, latches, handles, pocket, tape, supply and two cable rings stay.","Zwölf Züge stehen für 24: vier Reihen großer schwarzer Knöpfe, zwölf Schlitze mit Kappen, eine weiß und eine fehlend; eine weiße Summenkappe auf getöntem Feld; Ecken, Verschlüsse, Griffe, Tasche, Klebeband, Netzteil und zwei Kabelringe bleiben."],
["A white wedge with eight black stripes and a zigzag of eight black caps in an open black tray, the black supply on the white floor behind it, the lid one toned field in a black frame.","Ein weißer Keil mit acht schwarzen Streifen und einem Zickzack aus acht schwarzen Kappen in einer offenen schwarzen Wanne, dahinter das schwarze Netzteil auf weißem Boden, der Deckel ein getöntes Feld in schwarzem Rahmen."],
["A sign: black tray, white wedge with one knob band and one fader band, black lid with a white field.","Ein Zeichen: schwarze Wanne, weißer Keil mit einem Knopfband und einem Faderband, schwarzer Deckel mit weißem Feld."]],
["True case, lid angle, desk wedge and channel pitch; fader caps are 16 mm wide instead of 12 mm, at 1:100 knobs and caps are 33 mm; the ball corners are folded steel angles outside the shell.","Wahres Case, wahrer Deckelwinkel, wahrer Pultkeil und wahres Kanalraster; Faderkappen sind 16 statt 12 mm breit, bei 1:100 sind Knöpfe und Kappen 33 mm breit; die Kugelecken sind gekantete Stahlwinkel außen an der Schale."],
["Three of ten knob rows, mute buttons (one black line), hinges, dent, sticker ghosts, connectors and the lettering of the panel.","Drei von zehn Knopfreihen, Stummschalttasten (eine schwarze Linie), Scharniere, Delle, Aufkleberschatten, Anschlüsse und die Beschriftung der Platte."])
VOLUME_DECISIONS=DECISIONS
PARTS="""
50 tray-floor case K shell body box -470,470 12,22 -530,530
50 tray-front case K shell body box 460,470 22,142 -530,530
50 tray-rear case K shell body box -470,-460 22,142 -530,530
50 tray-end-r case K shell body box -460,460 22,142 -530,-520
50 tray-end-l case K shell body box -460,460 22,142 520,530
50 foot-1 case K rubber detail box -400,-360 0,12 -460,-420
50 foot-2 case K rubber detail box 360,400 0,12 -460,-420
50 foot-3 case K rubber detail box -400,-360 0,12 420,460
50 foot-4 case K rubber detail box 360,400 0,12 420,460
50 compartment-floor case L shell texture box -460,-178 22,24 -520,520
50 compartment-shadow case K shell texture flat 24,26 -460,-520 -178,-520 -178,-508 -204,-508 -204,-152 -412,-152 -424,-164 -440,-164 -440,-508 -460,-508
50 tray-light case W shell texture box -456,456 28,128 -531,-530
50 tray-tone case L shell texture box -456,456 28,128 530,531
50 edge-front-top case W alu texture box 470,472 112,138 -520,520
50 edge-front-low case W alu texture box 470,472 16,38 -484,484
50 edge-rear-top case W alu texture box -472,-470 112,138 -520,520
50 edge-rear-low case W alu texture box -472,-470 16,38 -484,484
50 corner-rear-r case W zinc detail flat 12,56 -478,-528 -468,-538 -432,-538 -432,-530 -470,-530 -470,-492 -478,-492
50 corner-rear-l case W zinc detail flat 12,56 -478,528 -468,538 -432,538 -432,530 -470,530 -470,492 -478,492
50 corner-front-r case W zinc detail flat 12,56 478,-528 468,-538 432,-538 432,-530 470,-530 470,-492 478,-492
50 corner-front-l case W zinc detail flat 12,56 478,528 468,538 432,538 432,530 470,530 470,492 478,492
50 latch-front-r case W zinc detail box 470,478 62,142 -350,-250
50 latch-front-l case D zinc detail box 470,478 62,142 250,350
50 latch-twist-r case K zinc texture pen 479,88,-322,8 479,116,-278,8
50 latch-twist-l case K zinc texture pen 479,84,300,8 479,120,300,8
50 latch-rust case K zinc texture pen 479,64,338,8 479,100,344,0
50 front-tape case W tape texture side -120,96 470,64 472,64 472,98 470,98
50 front-tape-tear case W tape texture side 96,112 470,76 472,76 472,98 470,98
50 front-scratch-1 case W shell texture pen 470,112,-196,6 470,48,-226,0
50 front-scratch-2 case W shell texture pen 470,104,-168,5 470,66,-186,0
50 front-scratch-3 case W shell texture pen 470,112,452,7 470,42,408,0
50 handle-r case K zinc detail box -80,80 32,132 -536,-530
50 handle-grip-r case W rubber texture box -56,56 72,92 -538,-536
50 handle-l case K zinc detail box -80,80 32,132 530,536
50 handle-grip-l case W rubber texture box -56,56 72,92 536,538
50 latch-end-r case K zinc detail box 250,350 62,142 -537,-530
50 latch-end-twist-r case W zinc texture pen 286,90,-537,7 314,114,-537,7
50 latch-end-l case K zinc detail box 250,350 62,142 530,537
50 latch-end-twist-l case W zinc texture pen 286,90,537,7 314,114,537,7
50 end-scratch-1 case K shell texture pen -330,118,-531,7 -210,48,-531,0
50 end-scratch-2 case K shell texture pen -300,120,-531,5 -222,76,-531,0
50 end-scuff case K shell texture pen 404,30,-531,9 180,34,-531,0
50 foam-plinth case D foam body box -170,460 22,62 -480,480
50 foam-end-r case L foam detail box -178,460 22,132 -520,-481
50 foam-end-l case L foam detail box -178,460 22,132 481,520
50 psu-box psu W psu body box -440,-220 24,110 -500,-180
50 psu-front psu K fin texture box -218,-216 34,100 -490,-190
50 psu-slot-1 psu K psu texture box -412,-300 110,112 -474,-464
50 psu-slot-2 psu K psu texture box -412,-300 110,112 -450,-440
50 psu-slot-3 psu K psu texture box -412,-300 110,112 -426,-416
50 psu-slot-4 psu K psu texture box -412,-300 110,112 -402,-392
50 psu-slot-5 psu K psu texture box -412,-300 110,112 -378,-368
50 psu-shade psu L psu texture box -440,-220 110,111 -224,-180
50 psu-plate psu K tape texture box -400,-340 110,112 -320,-260
50 link-cable case K cable texture pen -226,32,-190,6 -192,32,392,6
50 coil-link case K cable detail ring 24,52 -330,100,96,66
50 coil-link-turn case W cable texture ring 52,54 -330,100,84,77
50 coil-mains case K cable detail ring 24,48 -330,340,80,52
50 coil-mains-turn case W cable texture ring 48,50 -330,340,69,62
50 coil-tie case W tape texture box -430,-396 52,56 92,108
50 mains-plug case K cable detail box -432,-392 24,62 452,492
50 desk console W panel body side -450,450 -170,62 450,62 450,125 400,125 400,137 -170,227
50 cheek-r console K cheek body side -480,-450 -178,62 458,62 458,143 400,149 -178,240
50 cheek-l console K cheek body side 450,480 -178,62 458,62 458,143 400,149 -178,240
50 cheek-glint-r console W cheek texture pen -150,222,-481,6 210,166,-481,0
50 armrest console K vinyl body box 400,452 125,139 -450,450
50 armrest-polish console D vinyl texture box 408,444 139,140 60,240
50 armrest-glint console W vinyl texture pen 416,139,-420,6 416,139,-120,0
50 master-field console L panel texture slope 4,549 0,1 274,450
50 master-line console K panel texture slope 4,549 0,2 268,275
50 wear-1 console L panel texture slope 436,528 0,1 -449,-362
50 wear-2 console L panel texture slope 430,500 0,1 -212,-92
50 wear-master console W panel texture slope 420,547 0,2 383,440
50 mute-line console K knob texture slope 356,364 0,3 -440,262
50 strip-band console K panel texture slope 550,577 0,1 -450,450
50 strip-tape console W tape texture slope 554,573 1,2 -446,118
50 strip-tape-tear console W tape texture slope 554,564 1,2 118,142
50 lid-rear lid K shell body box 0,10 0,140 -530,530
50 lid-foam lid L foam body box 10,930 110,140 -520,520
50 lid-end-r lid K shell body box 10,930 0,140 -530,-520
50 lid-end-l lid K shell body box 10,930 0,140 520,530
50 lid-light lid W shell texture box 16,924 14,126 -531,-530
50 lid-tone lid L shell texture box 16,924 14,126 530,531
50 lid-shadow lid K foam texture flat 107,110 10,-520 930,-520 930,520 878,520 878,-470 10,-470
50 pocket-shadow lid K foam texture flat 106,110 588,-184 588,116 788,116 788,100 604,100 604,-184
50 pocket lid W tape texture box 604,800 104,110 -200,100
50 pocket-line-1 lid K tape texture pen 752,104,-172,5 752,104,58,3
50 pocket-line-2 lid K tape texture pen 716,104,-172,5 716,104,20,2
50 pocket-line-3 lid K tape texture pen 680,104,-172,5 680,104,-60,0
50 pocket-fold lid K tape texture pen 606,103,62,6 656,103,98,0
50 foam-tick-1 lid K foam texture pen 838,109,-430,7 800,109,-418,0
50 foam-tick-2 lid K foam texture pen 838,109,-370,7 800,109,-358,0
50 foam-tick-3 lid K foam texture pen 838,109,-310,7 806,109,-300,0
50 foam-tick-4 lid K foam texture pen 768,109,-430,7 730,109,-418,0
50 foam-tick-5 lid K foam texture pen 768,109,-370,7 736,109,-360,0
50 foam-tick-6 lid K foam texture pen 698,109,-430,7 664,109,-420,0
50 foam-tear lid K foam texture pen 300,109,330,8 420,109,452,0
50 foam-tear-2 lid K foam texture pen 318,109,300,6 372,109,352,0
50 lid-top lid K shell body box 0,940 140,150 -530,530
50 lid-edge-low lid W alu texture box 16,42 150,152 -484,484
50 lid-edge-high lid W alu texture box 898,924 150,152 -484,484
50 lid-edge-r lid W alu texture box 60,880 150,152 -518,-492
50 lid-edge-l lid W alu texture box 60,880 150,152 492,518
50 lid-glint-wide lid W shell texture flat 150,152 300,-250 300,-130 700,130 700,10
50 lid-glint-thin lid W shell texture flat 150,152 300,-90 300,-60 700,200 700,170
50 lid-ghost lid L tape texture box 640,800 150,152 260,420
50 lid-corner-rear-r lid W zinc detail flat 106,154 -8,-528 2,-538 38,-538 38,-530 0,-530 0,-492 -8,-492
50 lid-corner-rear-l lid W zinc detail flat 106,154 -8,528 2,538 38,538 38,530 0,530 0,492 -8,492
50 lid-corner-front-l lid W zinc detail flat 106,154 948,528 938,538 902,538 902,530 940,530 940,492 948,492
50 lid-corner-bare lid L shell texture box 900,936 114,146 -533,-531
50 lid-corner-hole lid K shell texture pen 914,136,-533,7 922,124,-533,5
50 lid-label lid K tape texture box 560,680 40,92 -533,-531
50 lid-end-scratch lid K shell texture pen 180,118,-531,8 330,40,-531,0
50 lid-end-scratch-2 lid K shell texture pen 230,118,-531,6 324,70,-531,0
50 lid-front lid K shell body box 930,940 0,140 -530,530
50 lid-front-light lid W shell texture box 940,941 14,134 -484,484
50 lid-catch-r lid K zinc detail box 940,948 0,28 -350,-250
50 lid-catch-l lid K zinc detail box 940,948 0,28 250,350
50 lid-front-scratch lid K shell texture pen 941,112,60,7 941,52,150,0
50 lid-catch-end-r lid K zinc detail box 720,820 0,28 -537,-530
50 lid-catch-end-l lid K zinc detail box 720,820 0,28 530,537
100 tray-floor case K shell body box -470,470 0,22 -530,530
100 tray-front case K shell body box 456,470 22,142 -530,530
100 tray-rear case K shell body box -470,-456 22,142 -530,530
100 tray-end-r case K shell body box -456,456 22,142 -530,-516
100 tray-end-l case K shell body box -456,456 22,142 516,530
100 compartment-floor case L shell texture box -456,-178 22,26 -516,516
100 compartment-shadow case K shell texture flat 26,30 -456,-516 -178,-516 -178,-160 -430,-160 -430,-496 -456,-496
100 tray-light case W shell texture box -450,450 26,120 -533,-530
100 tray-tone case L shell texture box -450,450 26,120 530,533
100 edge-front case W alu texture box 470,473 98,136 -510,510
100 edge-rear case W alu texture box -473,-470 62,104 -500,500
100 corner-rear-r case W zinc texture flat 6,60 -479,-539 -414,-539 -414,-533 -472,-533 -472,-474 -479,-474
100 corner-rear-l case W zinc texture flat 6,60 -479,539 -414,539 -414,533 -472,533 -472,474 -479,474
100 corner-front-r case W zinc texture flat 6,60 479,-539 414,-539 414,-533 472,-533 472,-474 479,-474
100 corner-front-l case W zinc texture flat 6,60 479,539 414,539 414,533 472,533 472,474 479,474
100 latch-front-r case W zinc texture box 470,480 54,142 -350,-250
100 latch-front-l case D zinc texture box 470,480 54,142 250,350
100 latch-twist-r case K zinc texture box 480,483 88,112 -326,-274
100 latch-twist-l case K zinc texture box 480,483 72,124 288,312
100 front-tape case W tape texture box 470,474 48,86 -110,110
100 front-scratch case W shell texture pen 470,86,462,13 470,20,410,0
100 handle-r case K zinc texture box -84,84 28,132 -537,-530
100 handle-grip-r case W rubber texture box -54,54 68,96 -540,-537
100 handle-l case K zinc texture box -84,84 28,132 530,537
100 handle-grip-l case W rubber texture box -54,54 68,96 537,540
100 latch-end-r case K zinc texture box 250,350 60,142 -537,-530
100 latch-end-l case K zinc texture box 250,350 60,142 530,537
100 end-scratch case K shell texture pen -340,112,-533,14 -190,40,-533,0
100 foam-plinth case K foam body box -170,456 22,62 -480,480
100 psu-box psu W psu body box -434,-220 26,110 -496,-184
100 psu-slot-1 psu K psu texture box -400,-260 110,114 -456,-430
100 psu-slot-2 psu K psu texture box -400,-260 110,114 -396,-370
100 psu-plate psu L psu texture box -434,-220 110,114 -290,-184
100 link-cable case K cable texture pen -222,40,-190,10 -196,40,400,10
100 coil-link case K cable texture ring 26,56 -326,90,100,56
100 coil-mains case K cable texture ring 26,52 -326,340,88,46
100 desk console W panel body side -450,450 -170,62 456,62 456,132 400,137 -170,227
100 cheek-r console K cheek body side -480,-450 -178,62 456,62 456,143 400,149 -178,240
100 cheek-l console K cheek body side 450,480 -178,62 456,62 456,143 400,149 -178,240
100 armrest console K vinyl texture side -450,450 392,136 456,130 456,143 392,146
100 master-field console L panel texture slope 6,560 0,3 282,450
100 master-line console K panel texture slope 6,560 0,4 264,284
100 strip-tape console K tape texture slope 548,566 0,4 -450,264
100 lid-rear lid K shell body box 0,14 0,136 -530,530
100 lid-foam lid L foam body box 14,926 108,136 -516,516
100 lid-end-r lid K shell body box 14,926 0,136 -530,-516
100 lid-end-l lid K shell body box 14,926 0,136 516,530
100 lid-light lid W shell texture box 24,916 22,120 -533,-530
100 lid-tone lid L shell texture box 24,916 22,120 530,533
100 lid-shadow lid K foam texture flat 102,108 14,-516 926,-516 926,516 862,516 862,-456 14,-456
100 pocket-shadow lid K foam texture flat 100,108 570,-180 570,130 780,130 780,100 604,100 604,-180
100 pocket lid W tape texture box 604,804 96,108 -204,100
100 pocket-line-1 lid K tape texture pen 740,95,-168,12 740,95,56,8
100 pocket-line-2 lid K tape texture pen 680,95,-168,12 680,95,-30,4
100 foam-tear lid K foam texture pen 260,106,300,14 420,106,450,0
100 lid-top lid K shell body box 0,940 136,150 -530,530
100 lid-edge-low lid W alu texture box 20,64 150,154 -470,470
100 lid-edge-high lid W alu texture box 876,920 150,154 -470,470
100 lid-glint-wide lid W shell texture flat 150,155 290,-260 290,-120 700,140 700,0
100 lid-glint-thin lid W shell texture flat 150,155 290,-60 290,-10 700,250 700,200
100 lid-corner-rear-r lid W zinc texture flat 96,154 -9,-539 56,-539 56,-533 -2,-533 -2,-474 -9,-474
100 lid-corner-rear-l lid W zinc texture flat 96,154 -9,539 56,539 56,533 -2,533 -2,474 -9,474
100 lid-corner-front-l lid W zinc texture flat 96,154 949,539 884,539 884,533 942,533 942,474 949,474
100 lid-corner-bare lid K shell texture box 868,940 76,140 -536,-533
100 lid-label lid K tape texture box 540,680 42,96 -536,-533
100 lid-end-scratch lid K shell texture pen 170,114,-533,15 330,36,-533,0
100 lid-front lid K shell body box 926,940 0,136 -530,530
100 lid-front-light lid W shell texture box 940,943 34,128 -470,470
100 lid-catch-r lid K zinc texture box 940,948 0,40 -350,-250
100 lid-catch-l lid K zinc texture box 940,948 0,40 250,350
200 tray-floor case K shell body box -470,470 0,24 -530,530
200 tray-front case K shell body box 450,470 24,142 -530,530
200 tray-rear case K shell body box -470,-450 24,142 -530,530
200 tray-end-r case K shell body box -450,450 24,142 -530,-510
200 tray-end-l case K shell body box -450,450 24,142 510,530
200 compartment-floor case W shell texture box -450,-178 24,32 -510,510
200 tray-light case W shell texture box -410,410 40,104 -538,-530
200 tray-tone case W shell texture box -410,410 40,104 530,538
200 edge-front case W alu texture box 470,478 50,96 -470,-60
200 edge-rear case W alu texture box -478,-470 44,92 -440,440
200 psu-box psu K psu texture box -406,-226 32,110 -464,-200
200 coil-link case K cable texture ring 32,60 -322,190,108,50
200 desk console W panel body side -470,470 -170,24 450,24 450,134 -170,227
200 cheek-r console K cheek texture side -500,-456 -178,60 450,60 450,150 -178,244
200 cheek-l console K cheek texture side 456,500 -178,60 450,60 450,150 -178,244
200 master-line console K panel texture slope 10,560 0,10 248,290
200 lid-rear lid K shell body box 0,20 0,130 -530,530
200 lid-foam lid L foam body box 20,920 100,130 -510,510
200 lid-end-r lid K shell body box 20,920 0,130 -530,-510
200 lid-end-l lid K shell body box 20,920 0,130 510,530
200 lid-light lid W shell texture box 60,880 34,110 -538,-530
200 lid-tone lid W shell texture box 60,880 34,110 530,538
200 lid-shadow lid K foam texture flat 90,100 20,-510 920,-510 920,510 810,510 810,-430 20,-430
200 pocket lid W tape texture box 520,730 84,100 -240,90
200 lid-top lid K shell body box 0,940 130,150 -530,530
200 lid-glint lid W shell texture flat 150,160 270,-300 270,-90 700,210 700,0
200 lid-front lid K shell body box 920,940 0,130 -530,530
200 lid-front-light lid W shell texture box 940,943 45,146 -440,440
500 tray case K shell body box -470,470 0,142 -530,530
500 compartment-light case W shell texture box -400,-190 142,152 -130,460
500 psu-block psu K psu texture box -430,-200 142,160 -480,-180
500 desk console W panel body side -480,480 -170,120 440,120 440,150 -170,230
500 knob-band console K knob texture side -400,170 -110,212 145,180 145,199 -110,232
500 fader-band console K knob texture side -400,170 255,164 345,153 345,173 255,184
500 master-band console K knob texture side 280,400 -110,212 345,153 345,173 -110,232
500 lid-slab lid K shell body box 0,920 0,150 -530,530
500 lid-field lid W foam texture box 130,820 -14,0 -410,410
500 lid-glint lid W shell texture flat 150,164 230,-330 230,-60 720,280 720,10
500 lid-edge lid K shell body box 920,940 0,150 -530,530
"""
ORIGIN={"case":(0,0,0),"lid":(0,0,0),"console":(-.17,.062,0),"psu":(-.44,.022,-.34),"master-faders":(.35845,.14356,.411)}
def pairs(cells):
    return [tuple(float(v)/1000 for v in cell.split(",")) for cell in cells]
def slope(s,n=0):
    """📐️ A point on the panel, `s` down from its rear edge and `n` proud of it."""
    return (-.17+.98776*s+.15596*n,.227-.15596*s+.98776*n)
def round_about(ring):
    """🔄️ A closed ring in counter-clockwise order."""
    return ring if sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(ring,ring[1:]+ring[:1]))>0 else ring[::-1]
def fine(ring):
    return [[round(v,5) for v in p] for p in ring]
def wheel(x,z,r,n=12):
    return [(x+r*math.cos(math.tau*(i+.5)/n),z+r*math.sin(math.tau*(i+.5)/n)) for i in range(n)]
class Board:
    """🎚️ Paint order: a row paints over the rows before it on the panel and on the open lid; everything else by its nearest point; seen from the front the inside of the lid covers its back."""
    def __init__(self,k):
        self.k,self.row=k,0
    def order(self,bone,role,points):
        k,step=self.k,self.row*2e-5
        world=[k.W(bone,p) for p in points]
        depth=[max(-p[2] for p in world),max(p[0] for p in world),max(p[1] for p in world)]
        if bone=="lid":
            leading=min(p[0] for p in points)>=.92
            return [depth[0]+step/100,(.5 if leading else -.45+(.16-min(p[1] for p in points))*.1)+step/20,1.2+step]
        if bone in ("console","master-faders") and role!="body":
            return [depth[0]+step/100,.4585+step,.25+step]
        return [d+step/100 for d in depth]
    def carve(self,id,bone,ink,material,role,kind,fields):
        if self.k.m:
            self.k.m.put(id,bone,SWATCH[ink],kind,fields,centre=self.k.W(bone,(0,0,0)),rot=(("z",100),) if bone=="lid" else (),role=role,material=material)
    def trace(self,id,bone,ink,role,geometry,solid,depth):
        if self.k.a:
            for view,z in zip(("elevation","front","plan"),depth):
                self.k.a.views[view].append({**geometry,"id":id,"bone":bone,"role":role,"z":round(z,6),"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],"solid":solid})
    def flat(self,id,bone,ink,material,role,low,high,rings,repeat=None,solid=True,drawn=True):
        """🍪️ An outline (u, w) with holes, pushed through along the normal of its bone."""
        outer,*holes=[round_about(r) for r in rings]
        turn=lambda ring:round_about([(w,u) for u,w in ring])
        if solid:
            self.carve(id,bone,ink,material,role,"extrude",{"profile":fine(turn(outer)),"plane":"zx","from":round(low,5),"to":round(high,5),**({"holes":[fine(turn(h)[::-1]) for h in holes]} if holes else {}),**({"repeat":repeat} if repeat else {})})
        if drawn:
            path=" ".join("M "+" L ".join(f"{round(u,5)} {round(w,5)}" for u,w in ring)+" Z" for ring in [outer,*(h[::-1] for h in holes)])
            self.trace(id,bone,ink,role,{"kind":"path","d":path} if holes else {"kind":"poly","points":fine(outer),"closed":True},{"kind":"extruded","sweep":"v","z0":round(low,5),"z1":round(high,5)},self.order(bone,role,[(u,v,w) for u,w in outer for v in (low,high)]))
    def side(self,id,bone,ink,material,role,low,high,ring):
        """🧇️ A side outline (u, v) pushed along the length of the desk."""
        ring=round_about(ring)
        self.carve(id,bone,ink,material,role,"extrude",{"profile":fine(ring),"plane":"xy","from":round(low,5),"to":round(high,5)})
        self.trace(id,bone,ink,role,{"kind":"poly","points":fine(ring),"closed":True},{"kind":"extruded","sweep":"w","z0":round(low+ORIGIN[bone][2],5),"z1":round(high+ORIGIN[bone][2],5)},self.order(bone,role,[(u,v,w) for u,v in ring for w in (low,high)]))
    def pen(self,id,bone,ink,material,role,a,b):
        depth=self.order(bone,role,[a[:3],b[:3]])
        self.k.cone(id,bone,SWATCH[ink],a[:3],b[:3],a[3],b[3],z=[d+max(a[3],b[3])*.01 for d in depth] if bone=="case" else depth,role=role,local=True,material=material)
    def plate(self,id,bone,ink,material,role,s0,s1,n0,n1,z0,z1):
        """🎛️ A block lying on the sloped panel."""
        x,y,z=ORIGIN[bone]
        self.row+=1
        self.side(id,bone,ink,material,role,z0-z,z1-z,[(p[0]-x,p[1]-y) for p in (slope(s0,n0),slope(s1,n0),slope(s1,n1),slope(s0,n1))])
    def knobs(self,id,s,radius,height,centres,ink="K"):
        """🔘️ A row of knobs on the panel, evenly spaced."""
        x,y=slope(s)
        x,y=x-ORIGIN["console"][0],y-ORIGIN["console"][1]
        self.row+=1
        pitch=centres[1]-centres[0] if len(centres)>1 else 0
        self.flat(id,"console",ink,M["knob"],"texture",y-.004,y+height,[wheel(x,centres[0],radius)],{"count":len(centres),"translation":[0,0,round(pitch,5)]} if pitch else None,drawn=False)
        for i,z in enumerate(centres):
            self.flat(f"{id}-{i+1}" if pitch else id,"console",ink,M["knob"],"texture",y-.004,y+height,[wheel(x,z,radius)],solid=False)
def controls(b,s):
    """🎹️ Knobs, faders and caps, typed per scale in metres down the panel and along the desk."""
    knob=M["knob"]
    if s=="50":
        channels=[-.435+.03*i for i in range(24)]
        for row,down in enumerate((.036,.080,.124,.168,.212,.262,.312)):
            if row==5:
                b.knobs("knobs-6-a",down,.0065,.006,channels[:18])
                b.knobs("knobs-6-b",down,.0065,.006,channels[19:])
            else:
                b.knobs(f"knobs-{row+1}",down,.0065,.006,channels)
        for i,down in enumerate((.440,.452,.446,.492,.470,.505,None,.462,.436,.448,.474,.458,.524,.486,.464,.526,.442,.478,.526,.522,.468,.454,.526,.520)):
            z=channels[i]
            b.plate(f"slot-{i+1}","console","K",knob,"texture",.396,.544,0,.001,z-.0025,z+.0025)
            if down is not None:
                b.plate(f"cap-{i+1}","console","W" if i==14 else "K",knob,"detail" if i==14 else "texture",down-.013,down+.013,0,.006,z-.008,z+.008)
        for row,down in enumerate((.050,.100,.150)):
            b.knobs(f"master-knobs-{row+1}",down,.010,.010,[.298+.043*i for i in range(4)])
        b.knobs("master-big",.232,.017,.012,[.322,.402])
        for i,(z,down) in enumerate(((.288,.452),(.313,.458),(.338,.476),(.363,.522))):
            b.plate(f"group-slot-{i+1}","console","K",knob,"texture",.396,.544,0,.001,z-.0025,z+.0025)
            b.plate(f"group-cap-{i+1}","console","K",knob,"texture",down-.013,down+.013,0,.006,z-.008,z+.008)
        for i,z in enumerate((.397,.425)):
            b.plate(f"master-slot-{i+1}","console","K",knob,"texture",.400,.546,.002,.003,z-.004,z+.004)
        for i,z in enumerate((.397,.425)):
            b.plate(f"master-cap-{i+1}","master-faders","W",knob,"detail",.518,.544,0,.010,z-.010,z+.010)
        for i,(z,up,lean) in enumerate(((-.434,.566,.008),(-.404,.568,-.006),(-.372,.565,.012),(-.312,.567,.004),(-.282,.566,.010),(-.222,.568,-.008),(-.190,.566,.006),(-.130,.565,.012),(-.070,.568,.006),(-.040,.566,-.008),(.020,.567,.010),(.080,.566,.004))):
            b.row+=1
            x,y=ORIGIN["console"][:2]
            p,q=slope(up+.004,.002),slope(up-.010,.002)
            b.pen(f"scribble-{i+1}","console","K",M["tape"],"texture",(p[0]-x,p[1]-y,z,.003),(q[0]-x,q[1]-y,z+lean,.002))
    if s=="100":
        strips=[-.420+.06*i for i in range(12)]
        for row,down in enumerate((.050,.126,.202,.278)):
            b.knobs(f"knobs-{row+1}",down,.0165,.010,strips)
        for i,down in enumerate((.418,.440,.484,None,.426,.462,.512,.450,.436,.505,.470,.500)):
            z=strips[i]
            b.plate(f"slot-{i+1}","console","K",knob,"texture",.350,.536,0,.005,z-.005,z+.005)
            if down is not None:
                b.plate(f"cap-{i+1}","console","W" if i==7 else "K",knob,"detail" if i==7 else "texture",down-.020,down+.020,0,.011,z-.017,z+.017)
        b.knobs("master-knobs",.080,.018,.011,[.316,.366,.416])
        b.knobs("master-big",.190,.027,.013,[.330,.405])
        b.plate("master-slot","console","K",knob,"texture",.330,.546,.003,.006,.360,.372)
        b.plate("master-cap","master-faders","W",knob,"detail",.500,.546,0,.014,.332,.400)
    if s=="200":
        for i,down in enumerate((.420,.470,.500,.410,.450,.510,.430,.490)):
            z=-.420+.088*i
            b.plate(f"strip-{i+1}","console","K",knob,"texture",.030,.320,0,.007,z-.022,z+.022)
            b.plate(f"cap-{i+1}","console","K",knob,"texture",down-.032,down+.032,0,.009,z-.026,z+.026)
        b.plate("master-block","console","K",knob,"texture",.030,.180,0,.007,.340,.410)
        b.plate("master-cap","console","K",knob,"texture",.460,.540,0,.010,.330,.420)
def figure(k,s):
    """🗂️ One row per part in millimetres: x ahead, y up, z along the desk in the rest pose, `slope` rows down the panel; lid rows in the frame of the lid (u from the hinge, v from the parting line)."""
    b=Board(k)
    for row in PARTS.strip().splitlines():
        scale,id,bone,ink,slot,role,kind,rest=row.split(maxsplit=7)
        if scale!=s:
            continue
        b.row+=1
        cells,material=rest.split(),M[slot]
        x,y,z=ORIGIN[bone]
        if kind=="box":
            (a0,a1),(b0,b1),(c0,c1)=pairs(cells)
            b.flat(id,bone,ink,material,role,b0-y,b1-y,[[(a0-x,c0-z),(a1-x,c0-z),(a1-x,c1-z),(a0-x,c1-z)]])
        elif kind=="flat":
            low,high=pairs(cells[:1])[0]
            b.flat(id,bone,ink,material,role,low-y,high-y,[[(u-x,w-z) for u,w in pairs(cells[1:])]])
        elif kind=="ring":
            (low,high),(u,w,r,hole)=pairs(cells)
            b.flat(id,bone,ink,material,role,low-y,high-y,[wheel(u-x,w-z,r,20),wheel(u-x,w-z,hole,20)])
        elif kind=="side":
            low,high=pairs(cells[:1])[0]
            b.side(id,bone,ink,material,role,low-z,high-z,[(u-x,v-y) for u,v in pairs(cells[1:])])
        elif kind=="slope":
            (s0,s1),(n0,n1),(z0,z1)=pairs(cells)
            b.plate(id,bone,ink,material,role,s0,s1,n0,n1,z0,z1)
        else:
            p,q=[(u-x,v-y,w-z,r) for u,v,w,r in pairs(cells)]
            b.pen(id,bone,ink,material,role,p,q)
    controls(b,s)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
