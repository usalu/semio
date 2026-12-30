"""🎧️ Two white turntables with big black discs flank a black mixer with white knobs in a low black coffin case; the lid lies behind as a toned field in a black frame and carries the folded black X stand; light cuts across the laminate as hard white diagonals.
"""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-turntable-dj-setup"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M={"shell":"case-laminate","alu":"alu-profile","zinc":"zinc-steel","foam":"case-foam","deck":"deck-alu","base":"deck-rubber","disc":"platter-alu","felt":"felt","arm":"tonearm-alu","mix":"mixer-steel","knob":"knob-plastic","cup":"phones-plastic","skin":"leatherette","cable":"cable-pvc","steel":"stand-steel","rubber":"rubber","tape":"gaffer-tape"}
NOTES=text("Two used turntables and a mixer sit in the open base of a coffin case, the lid behind them carries the folded X stand. Every outline and solid was typed by hand for this style and each scale.","Zwei gebrauchte Plattenspieler und ein Mischpult sitzen im offenen Unterteil eines Coffin-Cases, der Deckel dahinter trägt den zusammengelegten X-Ständer. Jeder Umriss und jeder Körper wurde für diesen Stil und jeden Maßstab von Hand eingegeben.")
DECISIONS=bilingual_decisions([
["Black slipmats with a white glint on ticked white platters, white decks, black mixer with white knobs, a thin bare shaft in the place of the lost one and one odd round crossfader knob, white headphones; black laminate cut by white diagonals; black X stand on the toned lid.","Schwarze Slipmats mit weißem Glanzkeil auf weißen Tellern mit Strichkranz, weiße Gehäuse, schwarzes Mischpult mit weißen Knöpfen, einer dünnen blanken Achse am Platz des verlorenen und einem fremden runden Crossfader-Knopf, weiße Kopfhörer; schwarzes Laminat mit weißen Diagonalen; schwarzer X-Ständer auf dem getönten Deckel."],
["Platters without ticks, three knob rows with one empty place where a knob is lost, white fader caps, one glint per disc; latches, corners, handles, tape, torn sticker and one scratch per face stay.","Teller ohne Strichkranz, drei Knopfreihen mit einem leeren Platz, wo ein Knopf fehlt, weiße Faderkappen, ein Glanz je Scheibe; Verschlüsse, Ecken, Griffe, Klebeband, abgerissener Aufkleber und ein Kratzer je Fläche bleiben."],
["Two black discs in white squares, a black mixer with three white bars, white caps and white headphones; the lid is a toned field in a black frame under the black stand.","Zwei schwarze Scheiben in weißen Quadraten, ein schwarzes Mischpult mit drei weißen Balken, weißen Kappen und weißen Kopfhörern; der Deckel ist ein getöntes Feld im schwarzen Rahmen unter dem schwarzen Ständer."],
["A sign: two black discs on white squares in a black tray, the white headphones between them, the black stand on a white field.","Ein Zeichen: zwei schwarze Scheiben auf weißen Quadraten in einer schwarzen Wanne, dazwischen die weißen Kopfhörer, der schwarze Ständer auf weißem Feld."]],
["True case, deck pitch, platter, lid and stand angles; the tonearm is a white line on a black one, 18, 28, 48 and 100 mm wide instead of 10 mm, so it stays readable over the black discs; ball corners are folded steel caps.","Wahres Case, wahrer Abstand der Plattenspieler, wahre Teller, wahrer Deckel und wahre Ständerwinkel; der Tonarm ist eine weiße Linie auf einer schwarzen, 18, 28, 48 und 100 mm statt 10 mm breit, damit er über den schwarzen Scheiben lesbar bleibt; Kugelecken sind gefaltete Stahlkappen."],
["Feet of the decks, hidden under them; from 1:100 the arm rest, target light, knob rows and labels of the panel, from 1:200 latches of the lid, corners and rim profile, at 1:500 all controls.","Füße der Plattenspieler, unter ihnen verborgen; ab 1:100 Armstütze, Stroboskoplampe, Knopfreihen und Beschriftung, ab 1:200 Deckelverschlüsse, Ecken und Kantenprofil, bei 1:500 alle Bedienelemente."])
VOLUME_DECISIONS=DECISIONS
PARTS="""
50 case-floor case K shell body box -635,635 8,18 -500,-60
50 case-walls case K shell body frame 8,133 -645,645 -510,-50 10,0
50 case-pad case L foam texture box -635,635 18,28 -500,-60
50 case-divider-l case K shell texture box -177,-162 28,125 -500,-141
50 case-divider-r case K shell texture box 162,177 28,125 -500,-141
50 case-lead-l case K cable texture pen -470,33,-104,6 -52,33,-86,5
50 case-lead-r case K cable texture pen 470,33,-90,6 60,33,-106,5
50 case-rim-front case W alu texture box -608,608 117,128 -511,-510
50 case-rim-rear case W alu texture box -608,608 117,128 -50,-49
50 case-rim-ahead case W alu texture box 645,646 117,128 -474,-86
50 case-rim-behind case W alu texture box -646,-645 117,128 -474,-86
50 case-rim-dent case K alu texture side -512,-510 -108,131 -44,131 -66,108 -80,115
50 case-light-wide case W shell texture side -511,-510 -606,18 -606,106 104,106 52,18
50 case-light-thin case W shell texture side -511,-510 80,18 132,106 166,106 114,18
50 case-ghost case L tape texture side -512,-511 -306,34 -300,92 -176,88 -180,30
50 case-scratch-1 case K shell texture pen -560,98,-511,6 -476,38,-511,0
50 case-scratch-2 case K shell texture pen -522,98,-511,5 -462,56,-511,0
50 case-scuff-1 case K shell texture pen -440,22,-511,8 -330,24,-511,0
50 case-scuff-2 case W shell texture pen 596,28,-511,8 440,22,-511,0
50 case-scratch-3 case W shell texture pen 500,98,-511,6 584,46,-511,0
50 case-label case W tape texture box 212,310 38,92 -512,-510
50 case-label-line-1 case K tape texture pen 226,76,-512,5 294,76,-512,5
50 case-label-line-2 case K tape texture pen 226,56,-512,5 270,56,-512,3
50 case-latch-front-l case W zinc detail box -450,-350 78,130 -518,-510
50 case-latch-front-r case W zinc detail box 350,450 78,130 -518,-510
50 case-twist-front-l case K zinc texture pen -424,94,-518,8 -376,114,-518,8
50 case-twist-front-r case K zinc texture pen 376,104,-518,8 424,104,-518,8
50 case-latch-rear-l case W zinc detail box -450,-350 78,130 -50,-42
50 case-latch-rear-r case W zinc detail box 350,450 78,130 -50,-42
50 case-twist-rear-l case K zinc texture pen -424,104,-42,8 -376,104,-42,8
50 case-twist-rear-r case K zinc texture pen 376,104,-42,8 424,104,-42,8
50 case-tone-rear case L shell texture box -604,604 20,106 -50,-49
50 case-light-behind-r case W shell texture box -646,-645 20,106 -468,-370
50 case-light-behind-l case W shell texture box -646,-645 20,106 -190,-92
50 case-handle-ahead case W zinc detail box 645,653 22,122 -355,-205
50 case-recess-ahead case K zinc texture box 653,654 42,106 -338,-222
50 case-grip-ahead case W rubber texture box 654,655 74,90 -324,-236
50 case-handle-behind case W zinc detail box -653,-645 22,122 -355,-205
50 case-recess-behind case K zinc texture box -654,-653 42,106 -338,-222
50 case-grip-behind case W rubber texture box -655,-654 74,90 -324,-236
50 case-scratch-ahead case W shell texture pen 646,98,-160,7 646,36,-104,0
50 case-corner-ahead-r case W zinc detail flat 0,40 653,-506 641,-518 613,-518 613,-478 653,-478
50 case-corner-ahead-l case W zinc detail flat 0,40 653,-54 641,-42 613,-42 613,-82 653,-82
50 case-corner-behind-r case W zinc detail flat 0,40 -653,-506 -641,-518 -613,-518 -613,-478 -653,-478
50 case-corner-behind-l case W zinc detail flat 0,40 -653,-54 -641,-42 -613,-42 -613,-82 -653,-82
50 base deck-* K base body box -631.5,-178.5 28,95 -496.5,-143.5
50 cabinet deck-* W deck body box -631.5,-178.5 95,133 -496.5,-143.5
50 cast deck-* K deck texture disc 133,135 -435,-317,166
50 bare deck-* L deck texture flat 133,134 -624,-490 -556,-492 -546,-466 -560,-452 -618,-456
50 start deck-* K knob texture box -612,-572 133,138 -486,-462
50 dial deck-* W deck detail disc 133,149 -593.5,-430,20
50 dial-top deck-* K deck texture disc 149,150 -593.5,-430,8
50 hinge-1 deck-* K deck texture box -536,-500 133,134 -159,-148
50 hinge-2 deck-* K deck texture box -330,-294 133,134 -159,-148
50 arm-base deck-* W deck detail disc 133,141 -245.5,-209.5,36
50 arm-tower deck-* K arm body disc 141,177 -245.5,-209.5,22
50 arm-rest deck-* K arm texture disc 133,179 -245.5,-309.5,7
50 target deck-* K deck texture disc 133,163 -278,-466,9
50 pitch-slot deck-* K deck texture box -212,-203 133,134 -440,-286
50 pitch-cap-l deck-l K knob texture box -221,-194 133,143 -400,-383
50 pitch-cap-r deck-r K knob texture box 589,616 133,143 -364,-347
50 adapter deck-l W disc detail disc 133,141 -595.5,-178.5,19
50 adapter-hole deck-l K disc texture disc 141,142 -595.5,-178.5,7
50 adapter-seat deck-r K deck texture disc 133,134 214.5,-178.5,19
50 cabinet-scratch-1 deck-r K deck texture pen 452,133,-488,6 574,133,-479,0
50 cabinet-scratch-2 deck-r K deck texture pen 500,133,-476,5 560,133,-470,0
50 disc platter-* W disc body disc 133,149 -445.5,-310.5,166
50 mat platter-* K felt texture disc 149,152 -445.5,-310.5,146
50 shine-1 platter-* W felt texture fan 152,153 -445.5,-310.5,34,140 112,134
50 shine-2 platter-* W felt texture fan 152,153 -445.5,-310.5,34,140 292,314
50 worn-l platter-l W felt texture cres 152,153 -445.5,-310.5,112,11 14,86
50 worn-r platter-r W felt texture cres 152,153 364.5,-310.5,96,11 196,268
50 worn-r-2 platter-r W felt texture cres 152,153 364.5,-310.5,126,10 210,250
50 print platter-* W felt texture disc 152,153 -445.5,-310.5,18
50 spindle platter-* K disc texture disc 152,164 -445.5,-310.5,6
50 pivot arm-* K arm detail disc 177,199 -245.5,-209.5,13
50 beam arm-* K arm texture box -254.5,-236.5 179,187 -424,-134
50 weight arm-* K arm detail rod -181,-138 -245.5,188,15.5
50 shell arm-* K arm texture box -257.5,-233.5 182,191 -470,-412
50 cartridge arm-* K knob texture box -253.5,-237.5 157,182 -461,-439
50 tube arm-* W arm texture box -250.5,-240.5 187,194 -416,-226
50 shell-light arm-* W arm texture box -250.5,-240.5 191,194 -462,-424
50 pivot-light arm-* W arm texture disc 199,200 -245.5,-209.5,7
50 weight-light arm-* W arm texture box -250.5,-240.5 203,205 -174,-145
50 chassis mixer K mix body box -160,160 28,130 -496.5,-126.5
50 face mixer K mix texture box -152,152 130,132 -488,-134
50 face-edge-front mixer W mix texture box -146,146 132,133 -484,-477
50 face-edge-rear mixer W mix texture box -146,146 132,133 -145,-138
50 meter mixer W mix texture box 62,72 132,134 -372,-242
50 bare-shaft mixer W mix texture disc 132,144 25,-320,5
50 worn mixer D mix texture flat 132,133 -72,-474 -60,-484 74,-480 92,-466 84,-446 -58,-444
50 cross-slot mixer K knob texture box -52,68 133,134 -469,-461
50 cross-knob mixer W knob detail disc 134,148 12,-465,14
50 cross-knob-top mixer K knob texture disc 148,149 12,-465,5
50 tape mixer W tape texture flat 132,133 -118,-440 42,-442 48,-426 -116,-424
50 tape-word-1 mixer K tape texture pen -106,133,-434,4 -84,133,-431,3
50 tape-word-2 mixer K tape texture pen -46,133,-432,4 -20,133,-435,3
50 tape-word-3 mixer K tape texture pen 14,133,-435,4 34,133,-432,2
50 phones-pad-l phones K skin detail disc 132,150 -75,-175,43
50 phones-pad-r phones K skin detail disc 132,150 75,-175,43
50 phones-shell-l phones W cup body disc 150,171 -75,-175,38
50 phones-shell-r phones W cup body disc 150,171 75,-175,38
50 phones-plate-l phones K cup texture disc 171,172 -75,-175,17
50 phones-plate-r phones K cup texture disc 171,172 75,-175,17
50 phones-shine-l phones K cup texture cres 171,172 -75,-175,38,12 -70,40
50 phones-shine-r phones K cup texture cres 171,172 75,-175,38,12 -70,40
50 phones-band phones W skin detail band 150,173 0,-175,84,113 13,14
50 phones-lead-1 phones W cable texture pen -116,137,-190,5 -142,137,-320,5
50 phones-lead-2 phones W cable texture pen -142,137,-320,5 -134,137,-420,4
50 lid-walls lid K shell body frame 0,105 -645,645 50,510 10,0
50 lid-lining lid L foam texture box -635,635 85,105 60,500
50 lid-top lid K shell body box -645,645 105,115 50,510
50 lid-field lid L shell texture box -619,619 115,116 76,484
50 lid-shine-wide lid W shell texture flat 116,117 -410,80 -300,80 -96,480 -206,480
50 lid-shine-thin lid W shell texture flat 116,117 -258,80 -226,80 -22,480 -54,480
50 lid-ghost lid D tape texture disc 116,117 206,170,46
50 lid-sticker lid W tape detail flat 116,118 60,386 176,398 158,424 180,452 146,470 64,456
50 lid-sticker-mark lid K tape texture pen 82,118,410,7 140,118,440,4
50 lid-tape lid W tape detail flat 116,118 296,104 512,98 524,116 508,146 300,150
50 lid-tape-word-1 lid K tape texture pen 316,118,132,6 372,118,116,4
50 lid-tape-word-2 lid K tape texture pen 392,118,130,6 440,118,118,4
50 lid-scratch-1 lid K shell texture pen 272,117,470,8 410,117,372,0
50 lid-scratch-2 lid K shell texture pen 330,117,472,6 424,117,404,0
50 lid-scratch-3 lid K shell texture pen -600,117,196,8 -512,117,92,0
50 lid-rim-front lid W alu texture box -608,608 3,14 49,50
50 lid-rim-rear lid W alu texture box -608,608 3,14 510,511
50 lid-rim-ahead lid W alu texture box 645,646 3,14 60,500
50 lid-rim-behind lid W alu texture box -646,-645 3,14 60,500
50 lid-light-wide lid W shell texture side 49,50 -334,24 -286,102 262,102 214,24
50 lid-light-thin lid W shell texture side 49,50 244,24 292,102 324,102 276,24
50 lid-tone-rear lid L shell texture box -604,604 26,100 510,511
50 lid-rear-scratch lid K shell texture pen 180,92,511,8 60,36,511,0
50 lid-light-behind lid W shell texture box -646,-645 26,100 98,340
50 lid-label lid W tape texture box 645,646 34,86 250,370
50 lid-label-line-1 lid K tape texture pen 646,70,264,5 646,70,354,5
50 lid-label-line-2 lid K tape texture pen 646,51,264,5 646,51,320,3
50 lid-scratch-ahead lid W shell texture pen 646,96,160,7 646,34,210,0
50 lid-latch-front-l lid W zinc detail box -450,-350 3,50 42,50
50 lid-latch-front-r lid W zinc detail box 350,450 3,50 42,50
50 lid-hook-front-l lid K zinc texture box -422,-378 18,36 41,42
50 lid-hook-front-r lid K zinc texture box 378,422 18,36 41,42
50 lid-latch-rear-l lid W zinc detail box -450,-350 3,50 510,518
50 lid-latch-rear-r lid W zinc detail box 350,450 3,50 510,518
50 lid-hook-rear-l lid K zinc texture box -422,-378 18,36 518,519
50 lid-hook-rear-r lid K zinc texture box 378,422 18,36 518,519
50 lid-corner-ahead-r lid W zinc detail flat 83,123 653,54 641,42 613,42 613,82 653,82
50 lid-corner-ahead-l lid W zinc detail flat 83,123 653,506 641,518 613,518 613,478 653,478
50 lid-corner-behind-r lid W zinc detail flat 83,123 -653,54 -641,42 -613,42 -613,82 -653,82
50 lid-corner-behind-l lid W zinc detail flat 83,123 -653,506 -641,518 -613,518 -613,478 -653,478
50 axle stand K steel detail rod 235,325 0,182,7
50 notch-disc stand W steel body rod 310,322 0,182,50
50 notch-1 stand K steel texture rod 309,323 -30,196,8
50 notch-2 stand K steel texture rod 309,323 30,196,8
50 notch-3 stand K steel texture rod 309,323 0,216,8
50 disc-core stand K steel texture rod 309,323 0,182,16
50 pull-knob stand K knob detail rod 225,250 0,182,14
50 pull-light stand W knob texture rod 224,225 -3,185,6
50 tube-a x-a K steel body arm -480,480 -12.5,12.5 250,275
50 tube-b x-b K steel body arm -480,480 -12.5,12.5 285,310
50 foot-a x-a K steel body axle -480,0,12.5 100,460
50 foot-b x-b K steel body axle -480,0,12.5 100,460
50 rest-a x-a K steel body axle 480,0,12.5 100,460
50 rest-b x-b K steel body axle 480,0,12.5 100,460
50 cap-a-r x-a K rubber detail axle -480,0,17 95,130
50 cap-a-l x-a K rubber detail axle -480,0,17 430,465
50 cap-b-r x-b K rubber detail axle -480,0,17 95,130
50 cap-b-l x-b K rubber detail axle -480,0,17 430,465
50 sleeve-a-r x-a K rubber detail axle 480,0,16 120,220
50 sleeve-a-l x-a K rubber detail axle 480,0,16 340,440
50 sleeve-b-r x-b K rubber detail axle 480,0,16 120,220
50 sleeve-b-l x-b K rubber detail axle 480,0,16 340,440
50 cuff-a-r x-a W rubber texture axle 480,0,17 222,234
50 cuff-a-l x-a W rubber texture axle 480,0,17 326,338
50 cuff-b-r x-b W rubber texture axle 480,0,17 222,234
50 cuff-b-l x-b W rubber texture axle 480,0,17 326,338
50 ray-a x-a W steel texture arm 70,430 0,7 249,250
50 ray-b x-b W steel texture arm 110,430 -7,0 284,285
50 chip-a x-a W steel texture arm 180,300 12.5,13.5 257,267
50 chip-b x-b W steel texture arm 240,330 -13.5,-12.5 292,302
100 case-floor case K shell body box -631,631 0,16 -496,-64
100 case-walls case K shell body frame 0,133 -645,645 -510,-50 14,0
100 case-channel case L foam texture box -631,631 16,28 -496,-64
100 case-divider-l case K shell texture box -180,-159 28,125 -496,-142
100 case-divider-r case K shell texture box 159,180 28,125 -496,-142
100 case-lead-l case K cable texture pen -480,38,-104,10 -60,38,-88,10
100 case-lead-r case K cable texture pen 480,38,-90,10 70,38,-104,10
100 case-rim-front case W alu texture box -590,590 106,126 -513,-510
100 case-rim-rear case W alu texture box -590,590 106,126 -50,-47
100 case-light-wide case W shell texture side -513,-510 -590,20 -590,86 92,86 52,20
100 case-light-thin case W shell texture side -513,-510 96,20 136,86 180,86 140,20
100 case-ghost case L tape texture side -515,-513 -306,28 -300,86 -190,86 -186,24
100 case-scratch case W shell texture pen 478,80,-513,10 584,26,-513,0
100 case-scuff case K shell texture pen -560,84,-513,10 -470,30,-513,0
100 case-label case W tape texture box 226,310 28,86 -513,-510
100 case-latch-front-l case W zinc detail box -450,-350 74,128 -518,-510
100 case-latch-front-r case W zinc detail box 350,450 74,128 -518,-510
100 case-twist-front-l case K zinc texture pen -418,101,-518,12 -382,101,-518,12
100 case-twist-front-r case K zinc texture pen 382,101,-518,12 418,101,-518,12
100 case-tone-rear case L shell texture box -590,590 20,86 -50,-47
100 case-light-behind-r case W shell texture box -648,-645 22,110 -466,-382
100 case-light-behind-l case W shell texture box -648,-645 22,110 -178,-94
100 case-handle-ahead case W zinc detail box 645,651 22,122 -355,-205
100 case-recess-ahead case K zinc texture box 651,654 48,102 -326,-234
100 case-handle-behind case W zinc detail box -651,-645 22,122 -355,-205
100 case-recess-behind case K zinc texture box -654,-651 48,102 -326,-234
100 case-corner-ahead-r case W zinc detail flat 0,48 651,-502 637,-516 599,-516 599,-464 651,-464
100 case-corner-ahead-l case W zinc detail flat 0,48 651,-58 637,-44 599,-44 599,-96 651,-96
100 case-corner-behind-r case W zinc detail flat 0,48 -651,-502 -637,-516 -599,-516 -599,-464 -651,-464
100 case-corner-behind-l case W zinc detail flat 0,48 -651,-58 -637,-44 -599,-44 -599,-96 -651,-96
100 cabinet deck-* W deck body box -631.5,-178.5 28,133 -496.5,-143.5
100 cast deck-* K deck texture disc 133,138 -431,-320,166
100 start deck-* K knob texture box -616,-568 133,140 -484,-456
100 dial deck-* K deck texture disc 133,149 -594,-414,16
100 arm-tower deck-* K arm body disc 133,177 -245.5,-209.5,26
100 pitch-slot deck-* K deck texture box -211,-199 133,137 -440,-286
100 pitch-cap-l deck-l K knob texture box -222,-188 133,143 -404,-380
100 pitch-cap-r deck-r K knob texture box 588,622 133,143 -366,-342
100 adapter deck-l W disc detail disc 133,143 -594,-180,22
100 adapter-seat deck-r K deck texture disc 133,137 216,-180,20
100 disc platter-* W disc body disc 133,149 -445.5,-310.5,166
100 mat platter-* K felt texture disc 149,153 -445.5,-310.5,138
100 shine-1 platter-* W felt texture fan 153,157 -445.5,-310.5,44,130 108,136
100 shine-2 platter-* W felt texture fan 153,157 -445.5,-310.5,44,130 288,316
100 worn-l platter-l W felt texture cres 153,157 -445.5,-310.5,104,22 10,86
100 worn-r platter-r W felt texture cres 153,157 364.5,-310.5,104,22 190,266
100 print platter-* W felt texture disc 153,157 -445.5,-310.5,20
100 beam arm-* K arm texture box -260,-231 176,192 -430,-134
100 weight arm-* K arm detail rod -184,-136 -245.5,186,18
100 shell arm-* K arm texture box -261,-230 157,192 -470,-412
100 tube arm-* W arm texture box -252,-239 192,196 -462,-150
100 chassis mixer K mix body box -160,160 28,128 -496.5,-126.5
100 face mixer K mix texture box -146,146 128,132 -482,-140
100 cross-slot mixer W knob texture box -64,88 132,136 -469,-457
100 cross-knob mixer W knob detail disc 137,150 12,-463,19
100 cross-knob-top mixer K knob texture disc 150,153 12,-463,8
100 phones-cup-l phones W cup body disc 132,172 -75,-175,41
100 phones-cup-r phones W cup body disc 132,172 75,-175,41
100 phones-core-l phones K cup texture disc 172,175 -75,-175,20
100 phones-core-r phones K cup texture disc 172,175 75,-175,20
100 phones-band phones W skin detail band 144,174 0,-175,87,114 21,10
100 lid-walls lid K shell body frame 0,101 -645,645 50,510 14,0
100 lid-lining lid L foam texture box -631,631 81,101 64,496
100 lid-top lid K shell body box -645,645 101,115 50,510
100 lid-field lid L shell texture box -611,611 115,118 84,476
100 lid-shine-wide lid W shell texture flat 118,121 -400,88 -270,88 -76,472 -206,472
100 lid-shine-thin lid W shell texture flat 118,121 -222,88 -178,88 16,472 -28,472
100 lid-sticker lid W tape detail flat 118,122 60,380 184,390 162,420 186,452 146,470 64,458
100 lid-tape lid W tape detail flat 118,122 290,98 516,92 528,112 510,152 294,156
100 lid-tape-word lid K tape texture pen 322,122,130,10 436,122,118,8
100 lid-scratch lid K shell texture pen 262,121,460,13 420,121,360,0
100 lid-rim-front lid W alu texture box -590,590 4,24 47,50
100 lid-light-wide lid W shell texture side 47,50 -330,38 -292,100 262,100 224,38
100 lid-light-thin lid W shell texture side 47,50 262,38 300,100 340,100 302,38
100 lid-tone-rear lid L shell texture box -590,590 20,96 510,513
100 lid-light-behind lid W shell texture box -648,-645 20,96 98,340
100 lid-label lid W tape texture box 645,648 30,86 240,370
100 lid-label-line lid K tape texture pen 648,58,262,10 648,58,344,8
100 lid-corner-ahead-r lid W zinc detail flat 72,120 651,58 637,44 599,44 599,96 651,96
100 lid-corner-ahead-l lid W zinc detail flat 72,120 651,502 637,516 599,516 599,464 651,464
100 lid-corner-behind-r lid W zinc detail flat 72,120 -651,58 -637,44 -599,44 -599,96 -651,96
100 lid-corner-behind-l lid W zinc detail flat 72,120 -651,502 -637,516 -599,516 -599,464 -651,464
100 notch-disc stand W steel body rod 310,325 0,182,50
100 disc-core stand K steel texture rod 306,329 0,182,22
100 axle stand K steel detail rod 226,325 0,182,14
100 tube-a x-a K steel body arm -480,480 -12.5,12.5 250,275
100 tube-b x-b K steel body arm -480,480 -12.5,12.5 285,310
100 foot-a x-a K steel body axle -480,0,17 96,464
100 foot-b x-b K steel body axle -480,0,17 96,464
100 rest-a x-a K steel body axle 480,0,16 100,460
100 rest-b x-b K steel body axle 480,0,16 100,460
100 cuff-a-r x-a W rubber texture axle 480,0,17 210,232
100 cuff-a-l x-a W rubber texture axle 480,0,17 328,350
100 cuff-b-r x-b W rubber texture axle 480,0,17 210,232
100 cuff-b-l x-b W rubber texture axle 480,0,17 328,350
200 case-floor case K shell body box -625,625 0,30 -490,-70
200 case-walls case K shell body frame 0,133 -645,645 -510,-50 20,0
200 case-channel case K shell texture box -600,600 30,36 -490,-74
200 case-divider-l case K shell texture box -190,-150 36,124 -490,-140
200 case-divider-r case K shell texture box 150,190 36,124 -490,-140
200 case-lead-l case W cable texture box -520,-190 36,46 -118,-94
200 case-lead-r case W cable texture box 190,520 36,46 -118,-94
200 case-light case W shell texture side -516,-510 -596,32 -596,100 128,100 86,32
200 case-latch-l case K zinc texture box -444,-356 66,118 -522,-516
200 case-latch-r case W zinc texture box 356,444 50,100 -516,-510
200 case-light-rear case W shell texture box -590,590 34,98 -50,-44
200 case-handle-ahead case W zinc texture box 645,651 38,104 -430,-130
200 case-light-behind case W shell texture box -651,-645 38,100 -460,-100
200 cabinet deck-* W deck body box -631.5,-178.5 30,133 -496.5,-143.5
200 dial deck-* K deck texture disc 133,150 -590,-450,22
200 arm-tower deck-* K arm texture disc 133,177 -245.5,-209.5,32
200 disc platter-* W disc body disc 133,150 -445.5,-310.5,166
200 mat platter-* K felt texture disc 150,153 -445.5,-310.5,134
200 shine-1 platter-* W felt texture fan 153,156 -445.5,-310.5,30,124 104,140
200 shine-2 platter-* W felt texture fan 153,156 -445.5,-310.5,30,124 284,320
200 beam arm-* K arm texture box -258,-214 174,194 -468,-134
200 weight arm-* K arm texture rod -190,-134 -238,184,24
200 tube arm-* W arm texture box -262,-238 194,197 -462,-196
200 chassis mixer K mix body box -160,160 30,126 -496.5,-126.5
200 face mixer K mix texture box -146,146 126,132 -484,-138
200 knobs-1 mixer W knob texture box -112,-80 132,140 -368,-240
200 knobs-2 mixer W knob texture box -32,0 132,140 -368,-240
200 knobs-3 mixer W knob texture box 48,80 132,140 -368,-300
200 cap-1 mixer W knob texture box -117,-73 132,146 -420,-378
200 cap-2 mixer W knob texture box -37,7 132,146 -444,-402
200 cap-3 mixer W knob texture box 43,87 132,146 -428,-386
200 phones-cup-l phones W cup detail disc 132,172 -75,-178,44
200 phones-core-l phones K cup texture disc 172,176 -75,-178,20
200 phones-cup-r phones W cup detail disc 132,172 75,-178,44
200 phones-core-r phones K cup texture disc 172,176 75,-178,20
200 phones-band phones W skin detail band 140,174 0,-178,92,112 30,8
200 lid-walls lid K shell body frame 0,95 -645,645 50,510 20,0
200 lid-lining lid W foam texture box -625,625 75,95 70,490
200 lid-top lid K shell body box -645,645 95,115 50,510
200 lid-field lid L shell texture box -604,604 115,121 92,468
200 lid-tape lid K tape texture box 270,424 121,127 112,160
200 lid-scratch lid K shell texture pen -330,121,440,24 -160,121,350,0
200 lid-light lid W shell texture side 44,50 -320,26 -280,90 270,90 230,26
200 lid-light-rear lid W shell texture box -590,590 26,90 510,516
200 lid-label lid W tape texture box 645,651 26,90 130,430
200 lid-light-behind lid W shell texture box -651,-645 26,90 100,460
200 notch-disc stand K steel body rod 235,325 0,182,40
200 tube-a x-a K steel body arm -480,480 -12.5,12.5 250,275
200 tube-b x-b K steel body arm -480,480 -12.5,12.5 285,310
200 foot-a x-a K steel body axle -480,0,17 96,464
200 foot-b x-b K steel body axle -480,0,17 96,464
200 rest-a x-a K steel body axle 480,0,16 100,460
200 rest-b x-b K steel body axle 480,0,16 100,460
500 case-walls case K shell texture frame 0,133 -653,653 -518,-42 30,0
500 case-floor case K shell texture box -623,623 0,75 -488,-72
500 case-light case W shell texture box -590,150 36,100 -532,-518
500 case-light-behind case W shell texture box -660,-653 36,100 -450,-110
500 case-light-ahead case W shell texture box 653,660 36,100 -450,-110
500 cabinet deck-* W deck detail box -620,-190 75,160 -492,-140
500 disc platter-* K felt texture disc 160,168 -445.5,-310.5,140
500 line-tower deck-* K arm texture disc 160,170 -245.5,-209.5,30
500 line-beam arm-* K arm texture box -270,-212 170,178 -470,-140
500 tube arm-* W arm texture box -312,-262 170,181 -462,-200
500 chassis mixer K mix texture box -170,170 75,133 -492,-124
500 faders mixer W knob texture box -112,112 133,137 -436,-380
500 phones-block phones K cup texture box -128,128 133,164 -236,-126
500 phones-light phones W cup texture box -110,110 164,174 -222,-140
500 lid-walls lid K shell texture frame 0,75 -653,653 42,518 30,0
500 lid-top lid K shell texture box -653,653 75,115 42,518
500 lid-field lid W shell texture box -596,596 115,129 100,460
500 lid-light-rear lid W shell texture box -590,590 26,90 518,526
500 lid-light-behind lid W shell texture box -660,-653 26,90 110,450
500 lid-light-ahead lid W shell texture box 653,660 26,90 110,450
500 notch-disc stand K steel body rod 240,320 0,182,38
500 tube-a x-a K steel body arm -480,480 -12.5,12.5 246,276
500 tube-b x-b K steel body arm -480,480 -12.5,12.5 284,314
500 foot-a x-a K steel body axle -480,0,18 100,460
500 foot-b x-b K steel body axle -480,0,18 100,460
500 rest-a x-a K steel body axle 480,0,18 100,460
500 rest-b x-b K steel body axle 480,0,18 100,460
"""
KNOBS={"50":(9,15,((-95,-250),(-35,-250),(25,-250),(-95,-285),(-35,-285),(25,-285),(-95,-320),(-35,-320),(-95,-355),(-35,-355),(25,-355),(112,-250),(112,-285),(112,-320))),
"100":(13,18,((-92,-252),(-32,-252),(28,-252),(-92,-298),(-32,-298),(-92,-344),(-32,-344),(28,-344),(104,-252),(104,-298),(104,-344)))}
FADERS={"50":(4,(9,10),(-418,-372),((-95,-388),(-35,-406),(25,-394))),"100":(6,(16,14),(-436,-370),((-92,-392),(-32,-418),(28,-402)))}
TICKS={"l":(8,38,68,98,128,158,188,248,278,308,338),"r":(16,46,76,106,166,196,226,256,286,316,346)}
FACETS={"50":36,"100":28,"200":20,"500":16}
TILT={"x-a":6,"x-b":174}
SHIFT=810
RIM=.133
def pairs(cells):
    return [tuple(float(v)/1000 for v in cell.split(",")) for cell in cells]
def round_about(ring):
    """🔄️ A closed ring in counter-clockwise order."""
    return ring if sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(ring,ring[1:]+ring[:1]))>0 else ring[::-1]
def fine(ring):
    return [[round(v,5) for v in p] for p in ring]
def arc(x,z,r,a,b,n):
    return [(x+r*math.cos(math.radians(a+(b-a)*i/n)),z+r*math.sin(math.radians(a+(b-a)*i/n))) for i in range(n+1)]
def rectangle(x0,x1,z0,z1):
    return [(x0,z0),(x1,z0),(x1,z1),(x0,z1)]
class Board:
    """🎛️ Places a typed part in the body and, in the frame of its bone, in the three views; paint order is the true nearest point, later rows win ties."""
    def __init__(self,k,s):
        self.k,self.n,self.row=k,FACETS[s],0
    def depth(self,bone,world):
        """🪜️ Paint keys (elevation, front, plan) of a part: its nearest point, later rows win ties. The engine ranks a shape in the elevation by the plane of its bone and an extrusion in the plan by the middle of its sweep, and swaps two bones only when that measure reverses against rest. So the lid, which rests behind the base and closes over it, keeps its own order but lies in the plan above every base part that ends at the rim, and in the elevation above every base part that rises over the rim and under the rest of the base; the stand stays below both."""
        self.row+=1
        side,ahead,up=(max(v)+self.row*1e-6 for v in ([-p[2] for p in world],[p[0] for p in world],[p[1] for p in world]))
        if bone=="lid":
            side,up=-.045+.03*side,RIM+.0005+.05*up
        elif bone[:5]!="stand" and bone[:2]!="x-":
            if up>RIM+.0005:
                side=-.09+.05*side
            if min(p[1] for p in world)+up<.25:
                up=min(up,RIM+.0003+self.row*1e-6)
        return [side,ahead,up]
    def carve(self,id,bone,ink,material,role,fields,centre=(0,0,0),rot=()):
        if self.k.m and not id.startswith("line-"):
            self.k.m.put(id,bone,SWATCH[ink],"extrude",fields,centre=centre,rot=rot,role=role,material=material)
    def trace(self,id,bone,ink,role,ring,sweep,span,world):
        if not self.k.a:
            return
        for view,z in zip(("elevation","front","plan"),self.depth(bone,world)):
            if view=="plan" and id[:3]=="ray" or view=="elevation" and id[:4]=="chip":
                continue
            self.k.a.views[view].append({"kind":"poly","points":fine(ring),"closed":True,"id":id,"bone":bone,"role":role,"z":round(z,9),"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],"solid":{"kind":"extruded","sweep":sweep,"z0":round(span[0],5),"z1":round(span[1],5)}})
    def flat(self,id,bone,ink,material,role,low,high,ring):
        """🍪️ A plan outline (x, z), pushed up from `low` to `high`."""
        turn=lambda r:round_about([(z,x) for x,z in r])
        self.carve(id,bone,ink,material,role,{"profile":fine(turn(ring)),"plane":"zx","from":round(low,5),"to":round(high,5)})
        sweep,across=("u",1) if bone[:7]=="platter" or bone[:4]=="arm-" else ("v",0)
        local=lambda r:[(q[across],q[2]) for q in (self.k.local(bone,(x,low,z)) for x,z in r)]
        up=[self.k.local(bone,(*[ring[0][0],y],ring[0][1]))[1-across] for y in (low,high)]
        self.trace(id,bone,ink,role,round_about(local(ring)),sweep,up,[(x,y,z) for x,z in ring for y in (low,high)])
    def side(self,id,bone,ink,material,role,low,high,ring):
        """🧇️ A side outline (x, y), pushed sideways from `low` to `high`."""
        self.carve(id,bone,ink,material,role,{"profile":fine(round_about(ring)),"plane":"xy","from":round(low,5),"to":round(high,5)})
        self.trace(id,bone,ink,role,round_about([tuple(self.k.local(bone,(x,y,low))[:2]) for x,y in ring]),"w",(low,high),[(x,y,z) for x,y in ring for z in (low,high)])
    def inclined(self,id,bone,ink,material,role,low,high,ring):
        """❌️ The same in the leaning frame of a stand arm: outline (u, v) of the bone, sideways span in the room."""
        x,y,z=self.k.W(bone,(0,0,0))
        self.carve(id,bone,ink,material,role,{"profile":fine(round_about(ring)),"plane":"xy","from":round(low-z,5),"to":round(high-z,5)},(x,y,z),(("z",TILT[bone]),))
        self.trace(id,bone,ink,role,round_about(ring),"w",(low,high),[self.k.W(bone,(u,v,w-z)) for u,v in ring for w in (low,high)])
    def pen(self,id,bone,ink,material,role,a,b):
        """🖌️ A tapered stroke: a thin wedge where it lies on a level or a long face, a cone for cords and on the ends."""
        plane=next((i for i in (0,2,1) if a[i]==b[i]),None)
        if plane and material!=M["cable"]:
            across=3-plane
            length=math.hypot(b[0]-a[0],b[across]-a[across])
            nx,ny=(a[across]-b[across])/length,(b[0]-a[0])/length
            wedge=[(q[0]+s*q[3]*nx,q[across]+s*q[3]*ny) for q,s in ((a,1),(a,-1),(b,-1),(b,1))][:4 if b[3] else 3]
            return (self.flat if plane==1 else self.side)(id,bone,ink,material,role,a[plane]-.0015,a[plane]+.0015,wedge)
        world=[tuple(p[i]+s*p[3]*(i==j) for i in range(3)) for p in (a,b) for j in range(3) for s in (-1,1)]
        self.k.cone(id,bone,SWATCH[ink],a[:3],b[:3],a[3],b[3],z=[round(d,9) for d in self.depth(bone,world)],role=role,material=material)
    def part(self,id,bone,ink,material,role,kind,cells,dx):
        n=self.n
        rows=pairs(cells)
        put=(id,bone,ink,material,role)
        if kind=="box":
            (a,b),(low,high),(c,d)=rows
            self.flat(*put,low,high,rectangle(a+dx,b+dx,c,d))
        elif kind=="frame":
            (low,high),(a,b),(c,d),(wall,_)=rows
            for name,ring in (("front",(a,b,c,c+wall)),("rear",(a,b,d-wall,d)),("behind",(a,a+wall,c+wall,d-wall)),("ahead",(b-wall,b,c+wall,d-wall))):
                self.flat(f"{id}-{name}",*put[1:],low,high,rectangle(*ring))
        elif kind=="flat":
            self.flat(*put,*rows[0],[(x+dx,z) for x,z in rows[1:]])
        elif kind=="disc":
            x,z,r=rows[1]
            count=n if r>.06 else max(10,n//2)
            self.flat(*put,*rows[0],arc(x+dx,z,r,180/count,360-180/count,count-1))
        elif kind=="fan":
            x,z,inner,outer=rows[1]
            a,b=[1000*v for v in rows[2]]
            self.flat(*put,*rows[0],arc(x+dx,z,outer,a,b,4)+arc(x+dx,z,inner,b,a,2))
        elif kind=="cres":
            x,z,r,t=rows[1]
            a,b=[1000*v for v in rows[2]]
            self.flat(*put,*rows[0],arc(x+dx,z,r,a,b,8)+[(x+dx+(r-t*math.sin(math.pi*i/8))*math.cos(math.radians(a+(b-a)*i/8)),z+(r-t*math.sin(math.pi*i/8))*math.sin(math.radians(a+(b-a)*i/8))) for i in range(7,0,-1)])
        elif kind=="band":
            x,z,rx,rz=rows[1]
            t,m=rows[2][0],round(rows[2][1]*1000)
            half=lambda p,q,order:[(x+p*math.cos(math.pi*i/m),z+q*math.sin(math.pi*i/m)) for i in order]
            self.flat(*put,*rows[0],half(rx,rz,range(m+1))+half(rx-t,rz-t,range(m,-1,-1)))
        elif kind=="rod":
            x,y,r=rows[1]
            self.side(*put,*rows[0],arc(x+dx,y,r,0,360-360/n,n-1) if r>.03 else arc(x+dx,y,r,0,330,11))
        elif kind=="side":
            self.side(*put,*rows[0],rows[1:])
        elif kind=="arm":
            (a,b),(c,d),(low,high)=rows
            self.inclined(*put,low,high,rectangle(a,b,c,d))
        elif kind=="axle":
            u,v,r=rows[0]
            self.inclined(*put,*rows[1],arc(u,v,r,0,330,11))
        else:
            self.pen(*put,*[(x+dx,*rest) for x,*rest in rows])
def controls(b,s):
    """🎚️ Knobs, fader slots and caps of the mixer and the strobe ticks of the platters; the bare shaft and the odd crossfader knob stand in the table."""
    if s in KNOBS:
        r,h,places=KNOBS[s]
        for i,(x,z) in enumerate(places):
            b.flat(f"knob-{i+1}","mixer","W",M["knob"],"texture",.132,.132+h/1000,arc(x/1000,z/1000,r/1000,0,330,11))
        half,(hx,hz),(z0,z1),caps=FADERS[s]
        for i,(x,z) in enumerate(caps):
            b.part(f"fader-slot-{i+1}","mixer","W",M["knob"],"texture","box",(f"{x-half},{x+half}","132,134",f"{z0},{z1}"),0)
            b.part(f"fader-cap-{i+1}","mixer","W",M["knob"],"detail","box",(f"{x-hx},{x+hx}","134,146",f"{z-hz},{z+hz}"),0)
    if s=="50":
        for side,angles in TICKS.items():
            for i,a in enumerate(angles):
                b.part(f"tick-{side}-{i+1}",f"platter-{side}","K",M["disc"],"texture","fan",("136,150",f"{-445.5 if side=='l' else 364.5},-310.5,152,167",f"{a-2.6},{a+2.6}"),0)
def figure(k,s):
    """🗂️ One row per part in millimetres of the rest pose: x ahead, y up, z left; `deck-*`, `platter-*` and `arm-*` rows are typed on the left turntable and stand again 810 mm ahead."""
    b=Board(k,s)
    for row in PARTS.strip().splitlines():
        scale,id,bone,ink,slot,role,kind,rest=row.split(maxsplit=7)
        if scale!=s:
            continue
        for side,dx in (("l",0),("r",SHIFT/1000)) if "*" in bone else (("",0),):
            b.part(f"{id}-{side}" if side else id,bone.replace("*",side),ink,M[slot],role,kind,rest.split(),dx)
    controls(b,s)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
