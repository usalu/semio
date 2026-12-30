"""🔊️ Two black speaker cabinets with white edge trims and toned grilles stand on splayed black tripods, the powered mixer with its knob field on the floor between them, cables coiled at the stand feet."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-pa-system"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["painted-plywood","grille-steel","corner-plastic","black-steel","stand-steel","pole-steel","collar-nylon","rubber","case-vinyl","panel-steel","knob-plastic","handle-rubber","cable-rubber","plug-metal","gaffer-tape"]
NOTES=text("Two black speaker cabinets with white edge trims and toned grilles stand on splayed black tripods, the powered mixer with its knob field on the floor between them, cables coiled at the stand feet.","Zwei schwarze Lautsprecherboxen mit weißen Kantenleisten und getönten Gittern stehen auf gespreizten schwarzen Dreibeinen, der Powermixer mit seinem Reglerfeld dazwischen am Boden, die Kabel an den Stativfüßen aufgerollt.")
DECISIONS=bilingual_decisions([["Black trapezoid cabinets between a white top and a white bottom trim, the lit side in light tone, the back in dark tone, bulged dark-toned grille with the black woofer ring, toned cone, black dust cap and black horn mouth with one glint; one black dent per grille in a different place, three white scratches, tape on the top, toned scuffed corners, handle dish, label and scrape on the side; black tripods with white collars, white pole, paint chips; black cables with twelve-sided coils; black mixer with white top, toned panel, forty black knobs, white scribble strip, worn white patch, black equaliser field with seven white caps, white fan plate with six slots.","Schwarze Trapezgehäuse zwischen weißer Deck- und weißer Bodenleiste, die Lichtseite im hellen, die Rückseite im dunklen Ton, gewölbtes dunkel getöntes Gitter mit schwarzem Tieftönerring, getönter Membran, schwarzer Kalotte und schwarzem Hornmund mit einem Glanzstrich; je Gitter eine schwarze Delle an anderer Stelle, drei weiße Kratzer, Klebeband auf dem Deckel, getönte abgestoßene Ecken, Griffschale, Etikett und Schramme an der Seite; schwarze Dreibeine mit weißen Muffen, weißes Rohr, Lackabplatzer; schwarze Kabel mit zwölfeckigen Ringen; schwarzer Mixer mit weißem Deckel, getönter Platte, vierzig schwarzen Knöpfen, weißem Beschriftungsstreifen, weißer Abriebstelle, schwarzem Equalizerfeld mit sieben weißen Kappen, weißer Lüfterplatte mit sechs Schlitzen."],["Cabinets with trims of 55 mm, toned lit side and grille, woofer ring with toned cone, horn mouth with glint, one dent, one scratch, tape; tripods without braces, white collars; cables with eight-sided coils; mixer with five knob bars, master bar, equaliser block, fan plate with three slots.","Gehäuse mit 55-mm-Leisten, getönter Lichtseite und Gitter, Tieftönerring mit getönter Membran, Hornmund mit Glanzstrich, eine Delle, ein Kratzer, Klebeband; Dreibeine ohne Streben, weiße Muffen; Kabel mit achteckigen Ringen; Mixer mit fünf Knopfbalken, Masterbalken, Equalizerblock, Lüfterplatte mit drei Schlitzen."],["Black cabinets under a white top with a white lit side, the grille as the one light tone with black woofer disc and horn band; black tripods at true section; cables without coils; black mixer with white top and white panel carrying two black fields, white fan plate.","Schwarze Gehäuse unter weißem Deckel mit weißer Lichtseite, das Gitter als einziger heller Ton mit schwarzer Tieftönerscheibe und Hornband; schwarze Dreibeine in wahrem Querschnitt; Kabel ohne Ringe; schwarzer Mixer mit weißem Deckel und weißer Platte mit zwei schwarzen Feldern, weiße Lüfterplatte."],["A sign: two white boxes with a black woofer dot and a black horn band on black tripods, a white block with a black panel between them.","Ein Zeichen: zwei weiße Kästen mit schwarzem Tieftönerpunkt und schwarzem Hornband auf schwarzen Dreibeinen, dazwischen ein weißer Block mit schwarzer Platte."]],["True cabinets of 385 and 245 by 335 by 615 mm at 1.06 m, tripods with a foot circle of 0.55 m, mixer of 480 by 280 by 300 mm; tubes, legs and cables at their true section.","Wahre Gehäuse von 385 und 245 auf 335 auf 615 mm in 1,06 m Höhe, Dreibeine mit 0,55 m Fußkreis, Mixer 480 auf 280 auf 300 mm; Rohre, Beine und Kabel in wahrem Querschnitt."],["Perforation, input sockets, knob pointers, level meter, horn throat, handle recess, the reclined panel.","Lochung, Eingangsbuchsen, Knopfzeiger, Pegelanzeige, Hornhals, Griffmulde, die geneigte Platte."])
VOLUME_DECISIONS=DECISIONS
SPEAKER="""
50 cabinet-* spk-* K z/12 0 body 0,307.5,-167.5,192.5,307.5 0,307.5,167.5,122.5,307.5
50 top-* spk-* W z/12 0 body 0,600,-169.5,194.5,15 0,600,169.5,124.5,15
50 bottom-* spk-* W z/12 0 body 0,15,-169.5,194.5,15 0,15,169.5,124.5,15
50 lit-side-* spk-* L z/12 0 body -191.9,307.5,-160,2,262 -125.1,307.5,160,2,262
50 back-* spk-* D z/12 0 body 0,307.5,167,112,262 0,307.5,170,112,262
50 dish-* spk-* K z/12 3 body -173.5,440,-67,3,80 -144.1,440,74,3,80
50 dish-bar-* spk-* W rod 3 texture -179,440,-58,5 -153.5,440,64,5
50 far-dish-* spk-* L z/12 3 body 173.5,440,-67,3,80 144.1,440,74,3,80
50 far-bar-* spk-* K rod 3 texture 179,440,-58,5 153.5,440,64,5
50 grille-* spk-* D y/3 1 body 0,35,-175,172.5,7.5 0,580,-175,172.5,7.5
50 woofer-* spk-* K z/2 1 body 0,215,-186,150,150 0,215,-172,150,150
50 cone-* spk-* D z/2 1 body 0,215,-188,112,112 0,215,-172,112,112
50 dust-cap-* spk-* K z/2 1 body 0,215,-190,50,50 0,215,-172,50,50
50 horn-* spk-* K z/12 1 body 0,500,-185.5,130,55 0,500,-172,130,55
50 horn-glint-* spk-* W rod 1 texture -95,470,-187,7 -30,535,-187,0
50 corner-fa-* spk-* L y/12 2 body -180.5,-2,-157,22,22 -180.5,36,-157,22,22
50 corner-fb-* spk-* L y/12 2 body 180.5,-2,-157,22,22 180.5,36,-157,22,22
50 corner-fc-* spk-* K y/12 2 body -180.5,579,-157,22,22 -180.5,617,-157,22,22
50 corner-fd-* spk-* L y/12 2 body 180.5,579,-157,22,22 180.5,617,-157,22,22
50 corner-ra-* spk-* K y/12 2 body -112.5,-2,157,22,22 -112.5,36,157,22,22
50 corner-rb-* spk-* K y/12 2 body 112.5,-2,157,22,22 112.5,36,157,22,22
50 corner-rc-* spk-* K y/12 2 body -112.5,579,157,22,22 -112.5,617,157,22,22
50 corner-rd-* spk-* K y/12 2 body 112.5,579,157,22,22 112.5,617,157,22,22
50 connector-* spk-* K z/12 3 body 0,200,169,50,70 0,200,176,50,70
50 plug-* spk-* W z/2 13 body 0,200,176,6.5,6.5 0,200,212.5,6.5,6.5
50 cable-end-* spk-* K rod 12 body 0,200,212.5,4 0,-460,212.5,4
50 foot-fa-* spk-* K y/2 7 body -130,-10,-117.5,19,19 -130,0,-117.5,19,19
50 foot-fb-* spk-* K y/2 7 body 130,-10,-117.5,19,19 130,0,-117.5,19,19
50 foot-ra-* spk-* K y/2 7 body -85,-10,117.5,19,19 -85,0,117.5,19,19
50 foot-rb-* spk-* K y/2 7 body 85,-10,117.5,19,19 85,0,117.5,19,19
50 flange-* spk-* K y/2 3 body 0,-8,0,50,50 0,0,0,50,50
100 cabinet-* spk-* K z/12 0 body 0,307.5,-167.5,192.5,307.5 0,307.5,167.5,122.5,307.5
100 top-* spk-* W z/12 0 body 0,587.5,-170.5,195.5,27.5 0,587.5,170.5,125.5,27.5
100 bottom-* spk-* W z/12 0 body 0,27.5,-170.5,195.5,27.5 0,27.5,170.5,125.5,27.5
100 lit-side-* spk-* L z/12 0 body -192,307.5,-160,3,240 -125,307.5,160,3,240
100 back-* spk-* D z/12 0 body 0,307.5,167,110,240 0,307.5,171,110,240
100 dish-* spk-* K z/12 3 body -174,440,-67,4,80 -144.6,440,74,4,80
100 far-dish-* spk-* L z/12 3 body 174,440,-67,4,80 144.6,440,74,4,80
100 grille-* spk-* D y/3 1 body 0,65,-175,165,7.5 0,550,-175,165,7.5
100 woofer-* spk-* K z/2 1 body 0,225,-187,150,150 0,225,-172,150,150
100 cone-* spk-* D z/2 1 body 0,225,-190,105,105 0,225,-172,105,105
100 horn-* spk-* K z/12 1 body 0,485,-187,130,50 0,485,-172,130,50
100 horn-glint-* spk-* W rod 1 texture -100,455,-189,10 -20,520,-189,0
100 cable-end-* spk-* K rod 12 body 0,200,167.5,4 0,-460,212.5,4
200 cabinet-* spk-* K z/12 0 body 0,307.5,-182.5,192.5,307.5 0,307.5,167.5,122.5,307.5
200 top-* spk-* W z/12 0 body 0,575,-188.5,198.5,46 0,575,173.5,128.5,46
200 lit-side-* spk-* W z/12 0 body -192,265,-170,6,255 -126.4,265,158,6,255
200 grille-* spk-* L z/12 1 body 0,272,-190,165,238 0,272,-182.5,165,238
200 woofer-* spk-* K z/2 1 body 0,200,-198,150,150 0,200,-185,150,150
200 horn-* spk-* K z/12 1 body 0,430,-198,130,50 0,430,-185,130,50
200 cable-end-* spk-* K rod 12 body 0,200,167.5,4 0,-460,212.5,4
500 cabinet-* spk-* W z/12 0 body 0,307.5,-182.5,190,307.5 0,307.5,167.5,125,307.5
500 woofer-* spk-* K z/2 1 body 0,215,-200,130,130 0,215,-182.5,130,130
500 horn-* spk-* K z/12 1 body 0,480,-200,120,55 0,480,-182.5,120,55
"""
STAND="""
50 mast-* stand-* K y/2 4 body 0,120,0,19,19 0,1020,0,19,19
50 pole-* pole-* W y/2 5 body 0,160,0,17.5,17.5 0,1140,0,17.5,17.5
50 leg-a-* stand-* K rod 4 body 0,600,-24,12.5 0,18,-550,12.5
50 leg-b-* stand-* K rod 4 body 20.8,600,12,12.5 476.3,18,275,12.5
50 leg-c-* stand-* K rod 4 body -20.8,600,12,12.5 -476.3,18,275,12.5
50 brace-a-* stand-* K rod 4 body 0,300,-20,5 0,309,-287,5
50 brace-b-* stand-* K rod 4 body 17.3,300,10,5 248.5,309,143.5,5
50 brace-c-* stand-* K rod 4 body -17.3,300,10,5 -248.5,309,143.5,5
50 cap-a-* stand-* K y/2 7 body 0,0,-550,18,18 0,36,-550,18,18
50 cap-b-* stand-* K y/2 7 body 476.3,0,275,18,18 476.3,36,275,18,18
50 cap-c-* stand-* K y/2 7 body -476.3,0,275,18,18 -476.3,36,275,18,18
50 hinge-* stand-* W y/2 6 body 0,575,0,36,36 0,625,0,36,36
50 slider-* stand-* W y/2 6 body 0,280,0,32,32 0,320,0,32,32
50 clamp-* stand-* K y/2 6 body 0,1000,0,27,27 0,1040,0,27,27
50 chip-a-* stand-* W rod 4 texture -3,430,-20,6 3,468,-20,0
50 chip-b-* stand-* W rod 4 texture -2,810,-20,5 2,836,-20,0
100 mast-* stand-* K y/2 4 body 0,120,0,19,19 0,1020,0,19,19
100 pole-* pole-* K y/2 5 body 0,160,0,17.5,17.5 0,1140,0,17.5,17.5
100 leg-a-* stand-* K rod 4 body 0,600,-24,12.5 0,18,-550,12.5
100 leg-b-* stand-* K rod 4 body 20.8,600,12,12.5 476.3,18,275,12.5
100 leg-c-* stand-* K rod 4 body -20.8,600,12,12.5 -476.3,18,275,12.5
100 cap-a-* stand-* K y/2 7 body 0,0,-550,18,18 0,36,-550,18,18
100 cap-b-* stand-* K y/2 7 body 476.3,0,275,18,18 476.3,36,275,18,18
100 cap-c-* stand-* K y/2 7 body -476.3,0,275,18,18 -476.3,36,275,18,18
100 hinge-* stand-* W y/2 6 body 0,570,0,38,38 0,630,0,38,38
100 slider-* stand-* W y/2 6 body 0,272,0,34,34 0,328,0,34,34
100 clamp-* stand-* K y/2 6 body 0,1000,0,27,27 0,1040,0,27,27
200 mast-* stand-* K y/2 4 body 0,120,0,19,19 0,1040,0,19,19
200 pole-* pole-* K y/2 5 body 0,160,0,17.5,17.5 0,1140,0,17.5,17.5
200 leg-a-* stand-* K rod 4 body 0,600,-24,12.5 0,12.5,-556,12.5
200 leg-b-* stand-* K rod 4 body 20.8,600,12,12.5 481.5,12.5,278,12.5
200 leg-c-* stand-* K rod 4 body -20.8,600,12,12.5 -481.5,12.5,278,12.5
200 hinge-* stand-* K y/2 6 body 0,570,0,38,38 0,630,0,38,38
200 clamp-* stand-* K y/2 6 body 0,990,0,28,28 0,1040,0,28,28
500 mast-* stand-* K y/2 4 body 0,120,0,19,19 0,1040,0,19,19
500 pole-* pole-* K y/2 5 body 0,160,0,17.5,17.5 0,1140,0,17.5,17.5
500 leg-a-* stand-* K rod 4 body 0,600,-24,12.5 0,12.5,-556,12.5
500 leg-b-* stand-* K rod 4 body 20.8,600,12,12.5 481.5,12.5,278,12.5
500 leg-c-* stand-* K rod 4 body -20.8,600,12,12.5 -481.5,12.5,278,12.5
"""
SINGLE="""
50 dent-l spk-l K x/3 1 texture -925,1338,-184,14,2 -845,1338,-184,38,2
50 dent-r spk-r K x/3 1 texture 900,1122,-183,10,2 970,1122,-183,24,2
50 scratch-a-l spk-l W rod 1 texture -990,1432,-191,4 -944,1498,-191,0
50 scratch-b-l spk-l W rod 1 texture -968,1426,-191,4 -922,1492,-191,0
50 scratch-c-l spk-l W rod 1 texture -946,1420,-191,4 -900,1486,-191,0
50 scratch-a-r spk-r W rod 1 texture 700,1262,-189,4 746,1328,-189,0
50 scratch-b-r spk-r W rod 1 texture 722,1256,-189,4 768,1322,-189,0
50 scratch-c-r spk-r W rod 1 texture 744,1250,-189,4 790,1316,-189,0
50 tape-l spk-l K y/12 14 texture -870,1675,-113.5,50,24 -870,1678,-113.5,50,24
50 tape-r spk-r K y/12 14 texture 930,1675,-113.5,50,24 930,1678,-113.5,50,24
50 tape-lip-l spk-l K z/12 14 texture -870,1664,-173,50,11 -870,1664,-169,50,11
50 tape-lip-r spk-r K z/12 14 texture 930,1664,-173,50,11 930,1664,-169,50,11
50 label-r spk-r W z/12 14 texture 991.7,1152.5,81,2,22.5 979.1,1152.5,140,2,22.5
50 scrape-a-r spk-r W rod 0 texture 1038,1270,-134,5 1022,1312,-57,0
50 scrape-b-r spk-r W rod 0 texture 1038,1250,-128,4 1024,1286,-66,0
50 knob-l stand-l K x/2 6 body -918,1020,0,12,12 -874,1020,0,12,12
50 knob-r stand-r K x/2 6 body 874,1020,0,12,12 918,1020,0,12,12
100 dent-l spk-l K x/3 1 texture -930,1360,-192,16,3 -840,1360,-192,42,3
100 dent-r spk-r K x/3 1 texture 890,1166,-189,14,3 975,1166,-189,28,3
100 scratch-l spk-l W rod 1 texture -990,1432,-193,10 -934,1512,-193,0
100 scratch-r spk-r W rod 1 texture 700,1130,-193,10 756,1210,-193,0
100 tape-l spk-l K y/12 14 texture -870,1675,-113.5,50,24 -870,1679,-113.5,50,24
100 tape-r spk-r K y/12 14 texture 930,1675,-113.5,50,24 930,1679,-113.5,50,24
50 foot-fa mixer K y/2 7 body -190,0,-100,16,16 -190,12,-100,16,16
50 foot-fb mixer K y/2 7 body 190,0,-100,16,16 190,12,-100,16,16
50 foot-ra mixer K y/2 7 body -190,0,100,16,16 -190,12,100,16,16
50 foot-rb mixer K y/2 7 body 190,0,100,16,16 190,12,100,16,16
50 case mixer K y/12 8 body 0,12,0,240,140 0,300,0,240,140
50 lid mixer W y/12 8 body 0,272,0,242,142 0,302,0,242,142
50 lit-side mixer L x/12 8 body -243,142,0,115,125 -239,142,0,115,125
50 back mixer D z/12 8 body 0,142,139,225,115 0,142,143,225,115
50 case-scuff mixer W rod 8 texture -244,24,-60,5 -244,112,-84,0
50 panel mixer L z/12 9 body 0,150,-142,225,110 0,150,-139,225,110
50 scribble-strip mixer W z/12 14 texture -70,88,-143.5,145,9 -70,88,-141,145,9
50 panel-wear mixer W z/12 9 texture 161,106,-143.5,50,24 161,106,-141,50,24
50 master-a mixer K z/2 10 body 125,106,-150,8,8 125,106,-141,8,8
50 master-b mixer K z/2 10 body 161,106,-150,8,8 161,106,-141,8,8
50 master-c mixer K z/2 10 body 197,106,-150,8,8 197,106,-141,8,8
50 eq-field mixer K z/12 9 body 158.5,206,-144,54,54 158.5,206,-141,54,54
50 eq-cap-1 mixer W z/12 10 body 112,206,-147,5,6 112,206,-143,5,6
50 eq-cap-2 mixer W z/12 10 body 127.5,232,-147,5,6 127.5,232,-143,5,6
50 eq-cap-3 mixer W z/12 10 body 143,238,-147,5,6 143,238,-143,5,6
50 eq-cap-4 mixer W z/12 10 body 158.5,214,-147,5,6 158.5,214,-143,5,6
50 eq-cap-5 mixer W z/12 10 body 174,182,-147,5,6 174,182,-143,5,6
50 eq-cap-6 mixer W z/12 10 body 189.5,176,-147,5,6 189.5,176,-143,5,6
50 eq-cap-7 mixer W z/12 10 body 205,200,-147,5,6 205,200,-143,5,6
50 handle mixer K x/12 11 body -80,314,0,12,15 80,314,0,12,15
50 sticker mixer D y/12 14 texture -155,302,60,45,30 -155,304,60,45,30
50 fan-plate mixer W x/12 9 body 239,170,20,70,70 243,170,20,70,70
50 fan-slot-1 mixer K z/12 9 texture 244,115,-40,1.5,5 244,115,80,1.5,5
50 fan-slot-2 mixer K z/12 9 texture 244,137,-40,1.5,5 244,137,80,1.5,5
50 fan-slot-3 mixer K z/12 9 texture 244,159,-40,1.5,5 244,159,80,1.5,5
50 fan-slot-4 mixer K z/12 9 texture 244,181,-40,1.5,5 244,181,80,1.5,5
50 fan-slot-5 mixer K z/12 9 texture 244,203,-40,1.5,5 244,203,80,1.5,5
50 fan-slot-6 mixer K z/12 9 texture 244,225,-40,1.5,5 244,225,80,1.5,5
50 inlet mixer K z/12 10 body 170,60,142,20,18 170,60,150,20,18
50 mains-drop mixer K rod 12 body 170,60,150,4 170,4,330,4
50 mains-run mixer K rod 12 body 170,4,330,4 520,4,400,4
50 mains-plug mixer K x/12 10 body 515,18,403,18,20 565,18,403,18,20
100 case mixer K y/12 8 body 0,0,0,240,140 0,300,0,240,140
100 lid mixer W y/12 8 body 0,245,0,243,143 0,303,0,243,143
100 lit-side mixer L x/12 8 body -244,125,0,110,125 -239,125,0,110,125
100 back mixer D z/12 8 body 0,125,139,225,110 0,125,144,225,110
100 panel mixer L z/12 9 body 0,128,-143,225,105 0,128,-139,225,105
100 knob-bar-1 mixer K z/12 10 body -74,60,-146,134,10 -74,60,-142,134,10
100 knob-bar-2 mixer K z/12 10 body -74,95,-146,134,10 -74,95,-142,134,10
100 knob-bar-3 mixer K z/12 10 body -74,130,-146,134,10 -74,130,-142,134,10
100 knob-bar-4 mixer K z/12 10 body -74,165,-146,134,10 -74,165,-142,134,10
100 knob-bar-5 mixer K z/12 10 body -74,200,-146,134,10 -74,200,-142,134,10
100 master-bar mixer K z/12 10 body 161,60,-146,46,10 161,60,-142,46,10
100 eq-field mixer K z/12 9 body 160,161,-146,53,61 160,161,-142,53,61
100 handle mixer K x/12 11 body -80,316,0,13,15 80,316,0,13,15
100 fan-plate mixer W x/12 9 body 239,170,20,70,70 244,170,20,70,70
100 fan-slot-1 mixer K z/12 9 texture 245,125,-40,2,10 245,125,80,2,10
100 fan-slot-2 mixer K z/12 9 texture 245,170,-40,2,10 245,170,80,2,10
100 fan-slot-3 mixer K z/12 9 texture 245,215,-40,2,10 245,215,80,2,10
100 mains-drop mixer K rod 12 body 170,60,140,4 170,4,330,4
100 mains-run mixer K rod 12 body 170,4,330,4 520,4,400,4
100 mains-plug mixer K x/12 10 body 515,18,403,18,20 565,18,403,18,20
200 case mixer K y/12 8 body 0,0,0,240,140 0,300,0,240,140
200 lid mixer W y/12 8 body 0,214,0,246,146 0,306,0,246,146
200 lit-side mixer W x/12 8 body -248,105,0,100,130 -240,105,0,100,130
200 panel mixer W z/12 9 body 0,105,-147,215,80 0,105,-140,215,80
200 knob-field mixer K z/12 10 body -70,105,-151,130,40 -70,105,-147,130,40
200 eq-field mixer K z/12 9 body 150,105,-151,45,55 150,105,-147,45,55
200 fan-plate mixer W x/12 9 body 239,150,20,60,70 246,150,20,60,70
200 mains-cord mixer K rod 12 body 170,60,140,4 520,4,419,4
500 case mixer W y/12 8 body 0,0,0,240,140 0,300,0,240,140
500 panel mixer K z/12 9 body 0,150,-158,190,105 0,150,-140,190,105
500 mains-cord mixer K rod 12 body 170,75,140,4 520,4,419,4
"""
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body",front=None):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1) if front is None else front,reach(1,1)),material=material,role=role)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture",front=None):
    """🖌️ As the library stroke, with the same true depth for the side elevation; with two equal radii it is a round rod."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t) if front is None else front,max(a[1]+r,b[1]+t)),material=material,role=role)
FAR={"far-dish":1,"far-bar":2,"label":1,"scrape-a":1,"scrape-b":1}
def moved(sections,dx,dy):
    """↔️ Sections typed about the foot of a stand or the socket of a cabinet, set where that one rests."""
    out=[]
    for section in sections.split():
        v=[float(n) for n in section.split(",")]
        out.append(",".join(f"{n:g}" for n in [v[0]+dx,v[1]+dy]+v[2:]))
    return " ".join(out)
def sheet(k,s,table,side="",dx=0,dy=0):
    """🗂️ One row per part: scales, id, bone, ink, loft axis and exponent or `rod`, material, role, sections in millimetres. A mark on the raked far side of a cabinet (`FAR`) is painted in the front view just above the widest edge of that cabinet, which its own largest x never reaches."""
    for row in table.strip().splitlines():
        limits,id,bone,ink,kind,slot,role,sections=row.split(maxsplit=7)
        if s not in limits.split("/"):
            continue
        id,bone,sections=id.replace("*",side),bone.replace("*",side),moved(sections,dx,dy)
        front=FAR.get(id[:-2])
        if front:
            front=({"l":-850,"r":850}[bone[-1]]+192.5+front)/1000
        if kind=="rod":
            stroke(k,id,bone,ink,M[int(slot)],sections,role=role,front=front)
        else:
            axis,_,exponent=kind.partition("/")
            profile(k,id,bone,ink,axis,M[int(slot)],sections,exp=float(exponent),role=role,front=front)
def ring(k,id,bone,cx,cz,count):
    """➰️ The spare cable as a flat ring of straight round pieces, 240 mm across, lying on the floor."""
    for i in range(count):
        a,b=(2*math.pi*j/count for j in (i,i+1))
        stroke(k,f"{id}-{i+1}",bone,"K",M[12],f"{cx+120*math.cos(a):.1f},12,{cz+120*math.sin(a):.1f},12 {cx+120*math.cos(b):.1f},12,{cz+120*math.sin(b):.1f},12",role="body")
def cable(k,s,side,x,to):
    """🔌️ One speaker cable: up behind the stand, along the floor to the mixer and up into its output; `to` is the side of the mixer it ends on."""
    bone="cable-"+side
    if s=="500":
        stroke(k,"drop-"+side,bone,"K",M[12],f"{x},4,212.5,4 {x},950,212.5,4",role="body")
        return
    stroke(k,"drop-"+side,bone,"K",M[12],f"{x},4,212.5,4 {x},1210,212.5,4",role="body")
    stroke(k,"run-"+side,bone,"K",M[12],f"{x},4,212.5,4 {to*100},4,212.5,4",role="body")
    if s=="50":
        stroke(k,"rise-"+side,bone,"K",M[12],f"{to*100},4,212.5,4 {to*200},150,185,4",role="body")
        profile(k,"mixer-plug-"+side,bone,"W","z",M[13],f"{to*200},150,140,6.5,6.5 {to*200},150,185,6.5,6.5",exp=2)
        ring(k,"coil-"+side,bone,x+to*120,212.5,12)
    else:
        stroke(k,"rise-"+side,bone,"K",M[12],f"{to*100},4,212.5,4 {to*200},150,140,4",role="body")
        if s=="100":
            ring(k,"coil-"+side,bone,x+to*120,212.5,8)
def figure(k,s):
    for side,x in (("l",-850),("r",850)):
        sheet(k,s,STAND,side,x,0)
        sheet(k,s,SPEAKER,side,x,1060)
        cable(k,s,side,x,1 if side=="l" else -1)
    sheet(k,s,SINGLE)
    if s=="50":
        for row,y in enumerate((112,147,182,217,252)):
            for column in range(8):
                x=-200+36*column
                profile(k,f"knob-{row+1}-{column+1}","mixer","K","z",M[10],f"{x},{y},-148,6.5,6.5 {x},{y},-141,6.5,6.5",exp=2)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
