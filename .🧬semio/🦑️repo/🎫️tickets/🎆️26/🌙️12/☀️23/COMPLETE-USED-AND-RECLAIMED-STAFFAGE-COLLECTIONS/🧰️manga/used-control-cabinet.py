"""🗄️ A tall shallow control cabinet stands on its black plinth between two chocks on a half pallet: white door with a black touch panel, three lamps, isolator and swing handle; behind it a black ladder of ducts over a toned plate with white rows of devices."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-control-cabinet"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["softwood","painted-steel","plinth-steel","galvanised-steel","pvc-duct","polymer","polyamide","pvc-cable","transformer-core"]
NOTES=text("A tall shallow control cabinet stands on its black plinth between two chocks on a half pallet: white door with a black touch panel, three lamps, isolator and swing handle; behind it a black ladder of ducts over a toned plate with white rows of devices.","Ein hoher, flacher Schaltschrank steht auf seinem schwarzen Sockel zwischen zwei Keilen auf einer Halbpalette: weiße Tür mit schwarzem Touchpanel, drei Leuchten, Trennschalter und Schwenkhebel; dahinter eine schwarze Leiter aus Kanälen über einer getönten Platte mit weißen Gerätereihen.")
DECISIONS=bilingual_decisions([["White shell with black linings, dark-toned far side, black plinth with the bare chip; white door with black touch panel and glint, white, black and toned lamp, toned isolator plate with black knob, black swing handle, toned ghosts of the removed labels with two rivet holes; five white glands with black cable stubs, four black eyes; toned mounting plate, nine black ducts, toned terminal strips, comb of white and toned modules, three white stations with black windows, black transformer, relays, main switch and contactors, white breakers with a black toggle bar; black pocket with a white sheet inside the door; two scuff strokes on the side; white pallet boards on toned blocks, one toned deck board, toned chocks.","Weißes Gehäuse mit schwarzen Laibungen, dunkel getönte Rückseite, schwarzer Sockel mit blanker Abplatzung; weiße Tür mit schwarzem Touchpanel und Glanzstrich, weißer, schwarzer und getönter Leuchte, getönter Trennschalterplatte mit schwarzem Knauf, schwarzem Schwenkhebel, getönten Schatten der entfernten Schilder mit zwei Nietlöchern; fünf weiße Verschraubungen mit schwarzen Kabelstummeln, vier schwarze Ösen; getönte Montageplatte, neun schwarze Kanäle, getönte Klemmenleisten, Kamm aus weißen und getönten Modulen, drei weiße Stationen mit schwarzen Fenstern, Transformator, Relais, Hauptschalter und Schütze schwarz, weiße Automaten mit schwarzem Hebelbalken; schwarze Tasche mit weißem Blatt innen an der Tür; zwei Schrammen an der Seite; weiße Palettenbretter auf getönten Klötzen, ein getöntes Deckbrett, getönte Keile."],["Shell, plinth, far side; door with touch panel and glint, lamp bar, isolator, handle; glands and eyes black; ducts, one block per device row; black pocket; one scuff; pallet as a white deck with a black edge on toned blocks.","Gehäuse, Sockel, Rückseite; Tür mit Touchpanel und Glanzstrich, Leuchtenbalken, Trennschalter, Hebel; Verschraubungen und Ösen schwarz; Kanäle, ein Block je Gerätereihe; schwarze Tasche; eine Schramme; Palette als weißes Deck mit schwarzer Kante auf getönten Klötzen."],["White cabinet on a black plinth with a black far side, the mounting plate as the one tone under two black ducts and five bands; white door with black panel, glint and isolator; black gland row; white deck with a black edge on white blocks.","Weißer Schrank auf schwarzem Sockel mit schwarzer Rückseite, die Montageplatte als einziger Ton unter zwei schwarzen Kanälen und fünf Bändern; weiße Tür mit schwarzem Panel, Glanzstrich und Trennschalter; schwarze Verschraubungsreihe; weißes Deck mit schwarzer Kante auf weißen Klötzen."],["A sign: white slab with a black panel on a black plinth, black gland row, white deck on three black runners.","Ein Zeichen: weiße Scheibe mit schwarzem Panel auf schwarzem Sockel, schwarze Verschraubungsreihe, weißes Deck auf drei schwarzen Kufen."]],["True 800 by 300 by 1800 mm enclosure on a 100 mm plinth, half pallet of 600 by 800 by 144 mm; walls drawn 15 to 30 mm thick, the door 25 to 50 mm.","Wahres Gehäuse von 800 auf 300 auf 1800 mm auf 100 mm Sockel, Halbpalette 600 auf 800 auf 144 mm; Wände 15 bis 30 mm stark gezeichnet, die Tür 25 bis 50 mm."],["DIN rails, plate rails, wiring, earthing straps, hinges, folds of the sheet, grain and nails of the pallet.","Hutschienen, Plattenschienen, Verdrahtung, Erdungsbänder, Scharniere, Blechkanten, Maserung und Nägel der Palette."])
VOLUME_DECISIONS=DECISIONS
PARTS="""
50 bottom-board-0 pallet W z/12 0 body -250,11,-400,50,11 -250,11,400,50,11
50 bottom-board-1 pallet W z/12 0 body 0,11,-400,50,11 0,11,400,50,11
50 bottom-board-2 pallet W z/12 0 body 250,11,-400,50,11 250,11,400,50,11
50 block-0-0 pallet L y/12 0 body -250,22,-350,50,50 -250,100,-350,50,50
50 block-0-1 pallet L y/12 0 body -250,22,0,50,50 -250,100,0,50,50
50 block-0-2 pallet L y/12 0 body -250,22,350,50,50 -250,100,350,50,50
50 block-1-0 pallet L y/12 0 body 0,22,-350,50,50 0,100,-350,50,50
50 block-1-1 pallet L y/12 0 body 0,22,0,50,50 0,100,0,50,50
50 block-1-2 pallet L y/12 0 body 0,22,350,50,50 0,100,350,50,50
50 block-2-0 pallet L y/12 0 body 250,22,-350,50,50 250,100,-350,50,50
50 block-2-1 pallet L y/12 0 body 250,22,0,50,50 250,100,0,50,50
50 block-2-2 pallet L y/12 0 body 250,22,350,50,50 250,100,350,50,50
50 cross-board-0 pallet W x/12 0 body -300,111,-350,11,50 300,111,-350,11,50
50 cross-board-1 pallet W x/12 0 body -300,111,0,11,50 300,111,0,11,50
50 cross-board-2 pallet W x/12 0 body -300,111,350,11,50 300,111,350,11,50
50 deck-board-0 pallet W z/12 0 body -250,133,-400,50,11 -250,133,400,50,11
50 deck-board-1 pallet L z/12 0 body -125,133,-400,50,11 -125,133,400,50,11
50 deck-board-2 pallet W z/12 0 body 0,133,-400,50,11 0,133,400,50,11
50 deck-board-3 pallet W z/12 0 body 125,133,-400,50,11 125,133,400,50,11
50 deck-board-4 pallet W z/12 0 body 250,133,-400,50,11 250,133,400,50,11
50 chock-front pallet L z/12 0 body 170,164,-380,20,20 170,164,380,20,20
50 chock-back pallet L z/12 0 body -170,164,-380,20,20 -170,164,380,20,20
50 plinth cabinet K y/12 2 body 0,144,0,150,400 0,244,0,150,400
50 plinth-chip cabinet W y/12 3 texture 150.7,144,-340,0.7,20 150.7,166,-340,0.7,20
50 back cabinet W y/12 1 body -135,244,0,15,400 -135,2044,0,15,400
50 side-right cabinet W y/12 1 body 2.5,244,-392.5,122.5,7.5 2.5,2044,-392.5,122.5,7.5
50 side-left cabinet W y/12 1 body 2.5,244,392.5,122.5,7.5 2.5,2044,392.5,122.5,7.5
50 lining-right cabinet K y/12 1 body 2.5,259,-382.5,122.5,2.5 2.5,2029,-382.5,122.5,2.5
50 lining-left cabinet K y/12 1 body 2.5,259,382.5,122.5,2.5 2.5,2029,382.5,122.5,2.5
50 far-side cabinet D y/12 1 body -12.5,248,401.5,133,1.5 -12.5,2040,401.5,133,1.5
50 floor cabinet W z/12 1 body 2.5,251.5,-385,122.5,7.5 2.5,251.5,385,122.5,7.5
50 roof cabinet W z/12 1 body 2.5,2036.5,-385,122.5,7.5 2.5,2036.5,385,122.5,7.5
50 lining-floor cabinet K z/12 1 body 2.5,261.5,-380,122.5,2.5 2.5,261.5,380,122.5,2.5
50 lining-roof cabinet K z/12 1 body 2.5,2026.5,-380,122.5,2.5 2.5,2026.5,380,122.5,2.5
50 gland-0 cabinet W y/2 6 body -70,2044,-200,16.5,16.5 -70,2069,-200,16.5,16.5
50 gland-1 cabinet W y/2 6 body -70,2044,-100,16.5,16.5 -70,2069,-100,16.5,16.5
50 gland-2 cabinet W y/2 6 body -70,2044,0,16.5,16.5 -70,2069,0,16.5,16.5
50 gland-3 cabinet W y/2 6 body -70,2044,100,16.5,16.5 -70,2069,100,16.5,16.5
50 gland-4 cabinet W y/2 6 body -70,2044,200,16.5,16.5 -70,2069,200,16.5,16.5
50 cable-stub-0 cabinet K y/2 7 body -70,2069,-200,7,7 -70,2104,-200,7,7
50 cable-stub-1 cabinet K y/2 7 body -70,2069,-100,7,7 -70,2096,-100,7,7
50 cable-stub-2 cabinet K y/2 7 body -70,2069,0,7,7 -70,2104,0,7,7
50 cable-stub-3 cabinet K y/2 7 body -70,2069,100,7,7 -70,2090,100,7,7
50 cable-stub-4 cabinet K y/2 7 body -70,2069,200,7,7 -70,2100,200,7,7
50 eyebolt-0 cabinet K z/2 3 body 85,2063.3,355,20,20 85,2063.3,365,20,20
50 eyebolt-1 cabinet K z/2 3 body 85,2063.3,-365,20,20 85,2063.3,-355,20,20
50 eyebolt-2 cabinet K z/2 3 body -85,2063.3,355,20,20 -85,2063.3,365,20,20
50 eyebolt-3 cabinet K z/2 3 body -85,2063.3,-365,20,20 -85,2063.3,-355,20,20
50 eye-0 cabinet W z/2 3 texture 85,2063.3,354.5,9,9 85,2063.3,365.5,9,9
50 eye-1 cabinet W z/2 3 texture 85,2063.3,-365.5,9,9 85,2063.3,-354.5,9,9
50 eye-2 cabinet W z/2 3 texture -85,2063.3,354.5,9,9 -85,2063.3,365.5,9,9
50 eye-3 cabinet W z/2 3 texture -85,2063.3,-365.5,9,9 -85,2063.3,-354.5,9,9
50 mounting-plate cabinet L y/12 3 body -118.5,294,0,1.5,350 -118.5,1994,0,1.5,350
50 duct-right cabinet K y/12 4 body -87,344,-330,30,20 -87,1964,-330,30,20
50 duct-left cabinet K y/12 4 body -87,344,330,30,20 -87,1964,330,30,20
50 duct-0 cabinet K z/12 4 body -87,364,-310,30,20 -87,364,310,30,20
50 duct-1 cabinet K z/12 4 body -87,624,-310,30,20 -87,624,310,30,20
50 duct-2 cabinet K z/12 4 body -87,904,-310,30,20 -87,904,310,30,20
50 duct-3 cabinet K z/12 4 body -87,1164,-310,30,20 -87,1164,310,30,20
50 duct-4 cabinet K z/12 4 body -87,1424,-310,30,20 -87,1424,310,30,20
50 duct-5 cabinet K z/12 4 body -87,1684,-310,30,20 -87,1684,310,30,20
50 duct-6 cabinet K z/12 4 body -87,1944,-310,30,20 -87,1944,310,30,20
50 terminals-lower cabinet L z/12 5 body -87,494,-290,22.5,22.5 -87,494,290,22.5,22.5
50 terminals-upper cabinet L z/12 5 body -87,764,-290,22.5,22.5 -87,764,290,22.5,22.5
50 terminal-line-lower cabinet K z/12 5 texture -64,494,-290,1,3 -64,494,290,1,3
50 terminal-line-upper cabinet K z/12 5 texture -64,764,-290,1,3 -64,764,290,1,3
50 io-module-0 cabinet W y/12 5 body -79.5,984,-267.5,30,22.5 -79.5,1084,-267.5,30,22.5
50 io-module-1 cabinet L y/12 5 body -79.5,984,-222.5,30,22.5 -79.5,1084,-222.5,30,22.5
50 io-module-2 cabinet W y/12 5 body -79.5,984,-177.5,30,22.5 -79.5,1084,-177.5,30,22.5
50 io-module-3 cabinet L y/12 5 body -79.5,984,-132.5,30,22.5 -79.5,1084,-132.5,30,22.5
50 io-module-4 cabinet W y/12 5 body -79.5,984,-87.5,30,22.5 -79.5,1084,-87.5,30,22.5
50 io-module-5 cabinet L y/12 5 body -79.5,984,-42.5,30,22.5 -79.5,1084,-42.5,30,22.5
50 io-module-6 cabinet W y/12 5 body -79.5,984,2.5,30,22.5 -79.5,1084,2.5,30,22.5
50 io-module-7 cabinet L y/12 5 body -79.5,984,47.5,30,22.5 -79.5,1084,47.5,30,22.5
50 io-module-8 cabinet W y/12 5 body -79.5,984,92.5,30,22.5 -79.5,1084,92.5,30,22.5
50 io-module-9 cabinet L y/12 5 body -79.5,984,137.5,30,22.5 -79.5,1084,137.5,30,22.5
50 coupling-relays cabinet K y/12 5 body -74.5,994,235,35,55 -74.5,1074,235,35,55
50 controller-0 cabinet W y/12 5 body -77,1239,-200,32.5,90 -77,1349,-200,32.5,90
50 controller-1 cabinet W y/12 5 body -77,1239,0,32.5,90 -77,1349,0,32.5,90
50 controller-2 cabinet W y/12 5 body -77,1239,200,32.5,90 -77,1349,200,32.5,90
50 window-0 cabinet K y/12 5 texture -44,1296,-225,1.5,40 -44,1326,-225,1.5,40
50 window-1 cabinet K y/12 5 texture -44,1296,-25,1.5,40 -44,1326,-25,1.5,40
50 window-2 cabinet K y/12 5 texture -44,1296,175,1.5,40 -44,1326,175,1.5,40
50 transformer cabinet K y/12 8 body -57,1489,215,60,75 -57,1619,215,60,75
50 power-supply-unit cabinet W y/12 5 body -54.5,1491.5,90,55,30 -54.5,1616.5,90,55,30
50 fuse-terminals cabinet L y/12 5 body -79.5,1519,-140,30,140 -79.5,1589,-140,30,140
50 main-switch cabinet K y/12 5 body -74.5,1769,-265,35,35 -74.5,1859,-265,35,35
50 residual-current-device cabinet W y/12 5 body -74.5,1769,-174,35,36 -74.5,1859,-174,35,36
50 circuit-breakers cabinet W y/12 5 body -74.5,1769,-48,35,72 -74.5,1859,-48,35,72
50 breaker-toggles cabinet K z/12 5 texture -38,1814,-112,1.5,7 -38,1814,16,1.5,7
50 contactors cabinet K y/12 5 body -69.5,1774,95,40,45 -69.5,1854,95,40,45
50 fuse-holders cabinet L y/12 5 body -74.5,1769,187,35,27 -74.5,1859,187,35,27
50 door-leaf door W y/12 1 body 137.5,248,0,12.5,396 137.5,2040,0,12.5,396
50 document-pocket door-inside K y/12 5 body 110,1064,0,15,150 110,1394,0,15,150
50 pocket-sheet door-inside W y/12 5 body 112,1394,10,2,105 112,1432,10,2,105
50 touch-panel door-face K y/12 5 body 156,1644,0,6,100 156,1784,0,6,100
50 touch-glint door-face W rod 5 texture 163,1680,45,7 163,1750,-25,0
50 lamp-0 door-face W x/2 5 body 150,1544,-85,15,15 162,1544,-85,15,15
50 lamp-1 door-face K x/2 5 body 150,1544,-35,15,15 162,1544,-35,15,15
50 lamp-2 door-face L x/2 5 body 150,1544,15,15,15 162,1544,15,15,15
50 label-ghost-0 door-face L y/12 1 texture 150.5,1486,-85,0.7,22 150.5,1504,-85,0.7,22
50 label-ghost-1 door-face L y/12 1 texture 150.5,1486,-35,0.7,22 150.5,1504,-35,0.7,22
50 label-ghost-2 door-face L y/12 1 texture 150.5,1486,15,0.7,22 150.5,1504,15,0.7,22
50 label-ghost-plant door-face L y/12 1 texture 150.5,1884,-30,0.7,75 150.5,1924,-30,0.7,75
50 rivet-hole-0 door-face K x/2 1 texture 150,1904,-70,5,5 151.6,1904,-70,5,5
50 rivet-hole-1 door-face K x/2 1 texture 150,1904,10,5,5 151.6,1904,10,5,5
50 isolator-plate door-face L y/12 5 body 156,1794,-265,6,35 156,1864,-265,6,35
50 isolator-knob door-face K x/2 5 body 162,1829,-265,22,22 195,1829,-265,22,22
50 swing-handle door-face K y/12 5 body 160,1074,-360,10,15 160,1224,-360,10,15
50 side-scuff-0 cabinet K rod 1 texture -90,564,-401,5 20,614,-401,0
50 side-scuff-1 cabinet K rod 1 texture -60,524,-401,4 50,584,-401,0
100 bottom-board-0 pallet K z/12 0 body -250,11,-400,50,11 -250,11,400,50,11
100 bottom-board-1 pallet K z/12 0 body 0,11,-400,50,11 0,11,400,50,11
100 bottom-board-2 pallet K z/12 0 body 250,11,-400,50,11 250,11,400,50,11
100 block-0-0 pallet L y/12 0 body -250,22,-350,50,50 -250,100,-350,50,50
100 block-0-1 pallet L y/12 0 body -250,22,0,50,50 -250,100,0,50,50
100 block-0-2 pallet L y/12 0 body -250,22,350,50,50 -250,100,350,50,50
100 block-1-0 pallet L y/12 0 body 0,22,-350,50,50 0,100,-350,50,50
100 block-1-1 pallet L y/12 0 body 0,22,0,50,50 0,100,0,50,50
100 block-1-2 pallet L y/12 0 body 0,22,350,50,50 0,100,350,50,50
100 block-2-0 pallet L y/12 0 body 250,22,-350,50,50 250,100,-350,50,50
100 block-2-1 pallet L y/12 0 body 250,22,0,50,50 250,100,0,50,50
100 block-2-2 pallet L y/12 0 body 250,22,350,50,50 250,100,350,50,50
100 deck pallet K z/12 0 body 0,116,-400,300,16 0,116,400,300,16
100 deck-top pallet W z/12 0 body 0,138,-400,300,6 0,138,400,300,6
100 chock-front pallet K z/12 0 body 170,164,-380,20,20 170,164,380,20,20
100 chock-back pallet K z/12 0 body -170,164,-380,20,20 -170,164,380,20,20
100 plinth cabinet K y/12 2 body 0,144,0,150,400 0,244,0,150,400
100 back cabinet W y/12 1 body -135,244,0,15,400 -135,2044,0,15,400
100 side-right cabinet W y/12 1 body 2.5,244,-390,122.5,10 2.5,2044,-390,122.5,10
100 side-left cabinet W y/12 1 body 2.5,244,390,122.5,10 2.5,2044,390,122.5,10
100 lining-right cabinet K y/12 1 body 2.5,264,-375,122.5,5 2.5,2024,-375,122.5,5
100 lining-left cabinet K y/12 1 body 2.5,264,375,122.5,5 2.5,2024,375,122.5,5
100 far-side cabinet D y/12 1 body -12.5,250,402.5,130,2.5 -12.5,2038,402.5,130,2.5
100 floor cabinet W z/12 1 body 2.5,254,-380,122.5,10 2.5,254,380,122.5,10
100 roof cabinet W z/12 1 body 2.5,2034,-380,122.5,10 2.5,2034,380,122.5,10
100 gland-0 cabinet K y/2 6 body -70,2044,-200,16.5,16.5 -70,2104,-200,16.5,16.5
100 gland-1 cabinet K y/2 6 body -70,2044,-100,16.5,16.5 -70,2104,-100,16.5,16.5
100 gland-2 cabinet K y/2 6 body -70,2044,0,16.5,16.5 -70,2104,0,16.5,16.5
100 gland-3 cabinet K y/2 6 body -70,2044,100,16.5,16.5 -70,2104,100,16.5,16.5
100 gland-4 cabinet K y/2 6 body -70,2044,200,16.5,16.5 -70,2104,200,16.5,16.5
100 eyebolt-0 cabinet K z/2 3 body 85,2063.5,352,20,19.5 85,2063.5,368,20,19.5
100 eyebolt-1 cabinet K z/2 3 body 85,2063.5,-368,20,19.5 85,2063.5,-352,20,19.5
100 eyebolt-2 cabinet K z/2 3 body -85,2063.5,352,20,19.5 -85,2063.5,368,20,19.5
100 eyebolt-3 cabinet K z/2 3 body -85,2063.5,-368,20,19.5 -85,2063.5,-352,20,19.5
100 mounting-plate cabinet L y/12 3 body -118.5,294,0,1.5,350 -118.5,1994,0,1.5,350
100 duct-right cabinet K y/12 4 body -87,344,-330,30,20 -87,1964,-330,30,20
100 duct-left cabinet K y/12 4 body -87,344,330,30,20 -87,1964,330,30,20
100 duct-0 cabinet K z/12 4 body -87,364,-310,30,20 -87,364,310,30,20
100 duct-1 cabinet K z/12 4 body -87,624,-310,30,20 -87,624,310,30,20
100 duct-2 cabinet K z/12 4 body -87,904,-310,30,20 -87,904,310,30,20
100 duct-3 cabinet K z/12 4 body -87,1164,-310,30,20 -87,1164,310,30,20
100 duct-4 cabinet K z/12 4 body -87,1424,-310,30,20 -87,1424,310,30,20
100 duct-5 cabinet K z/12 4 body -87,1684,-310,30,20 -87,1684,310,30,20
100 duct-6 cabinet K z/12 4 body -87,1944,-310,30,20 -87,1944,310,30,20
100 terminals-lower cabinet W z/12 5 body -90,494,-290,27,25 -90,494,290,27,25
100 terminals-upper cabinet W z/12 5 body -90,764,-290,27,25 -90,764,290,27,25
100 io-row cabinet W y/12 5 body -83,984,-65,34,225 -83,1084,-65,34,225
100 coupling-relays cabinet K y/12 5 body -78,994,235,39,55 -78,1074,235,39,55
100 controller-0 cabinet W y/12 5 body -80.5,1239,-200,36.5,90 -80.5,1349,-200,36.5,90
100 controller-1 cabinet W y/12 5 body -80.5,1239,0,36.5,90 -80.5,1349,0,36.5,90
100 controller-2 cabinet W y/12 5 body -80.5,1239,200,36.5,90 -80.5,1349,200,36.5,90
100 transformer cabinet K y/12 8 body -57,1489,215,60,75 -57,1619,215,60,75
100 power-supply-unit cabinet W y/12 5 body -58,1491.5,90,59,30 -58,1616.5,90,59,30
100 fuse-terminals cabinet L y/12 5 body -83,1519,-140,34,140 -83,1589,-140,34,140
100 main-switch cabinet K y/12 5 body -76,1769,-265,41,35 -76,1859,-265,41,35
100 switch-row cabinet W y/12 5 body -78,1769,-103,39,127 -78,1859,-103,39,127
100 contactor-row cabinet K y/12 5 body -76,1769,132,41,82 -76,1859,132,41,82
100 door-leaf door W y/12 1 body 137.5,248,0,12.5,396 137.5,2040,0,12.5,396
100 document-pocket door-inside K y/12 5 body 110,1064,0,15,150 110,1394,0,15,150
100 touch-panel door-face K y/12 5 body 156,1644,0,6,100 156,1784,0,6,100
100 touch-glint door-face W rod 5 texture 163,1672,50,10 163,1756,-34,0
100 lamp-strip door-face K y/12 5 body 152,1527,0,2,100 152,1561,0,2,100
100 isolator door-face K y/12 5 body 172.5,1794,-265,22.5,35 172.5,1864,-265,22.5,35
100 swing-handle door-face K y/12 5 body 160,1074,-360,10,15 160,1224,-360,10,15
100 side-scuff cabinet K rod 1 texture -90,544,-401,10 40,614,-401,0
200 block-0-0 pallet W y/12 0 body -250,0,-350,50,50 -250,100,-350,50,50
200 block-0-1 pallet W y/12 0 body -250,0,0,50,50 -250,100,0,50,50
200 block-0-2 pallet W y/12 0 body -250,0,350,50,50 -250,100,350,50,50
200 block-1-0 pallet W y/12 0 body 0,0,-350,50,50 0,100,-350,50,50
200 block-1-1 pallet W y/12 0 body 0,0,0,50,50 0,100,0,50,50
200 block-1-2 pallet W y/12 0 body 0,0,350,50,50 0,100,350,50,50
200 block-2-0 pallet W y/12 0 body 250,0,-350,50,50 250,100,-350,50,50
200 block-2-1 pallet W y/12 0 body 250,0,0,50,50 250,100,0,50,50
200 block-2-2 pallet W y/12 0 body 250,0,350,50,50 250,100,350,50,50
200 deck pallet K z/12 0 body 0,116,-400,300,16 0,116,400,300,16
200 deck-top pallet W z/12 0 body 0,138,-400,300,6 0,138,400,300,6
200 chock-front pallet K z/12 0 body 170,164,-380,20,20 170,164,380,20,20
200 chock-back pallet K z/12 0 body -170,164,-380,20,20 -170,164,380,20,20
200 plinth cabinet K y/12 2 body 0,144,0,150,400 0,244,0,150,400
200 back cabinet W y/12 1 body -135,244,0,15,400 -135,2044,0,15,400
200 side-right cabinet W y/12 1 body 0,244,-385,120,15 0,2044,-385,120,15
200 side-left cabinet W y/12 1 body 0,244,385,120,15 0,2044,385,120,15
200 far-side cabinet K y/12 1 body -15,244,403,135,3 -15,2044,403,135,3
200 floor cabinet W z/12 1 body 0,259,-370,120,15 0,259,370,120,15
200 roof cabinet W z/12 1 body 0,2029,-370,120,15 0,2029,370,120,15
200 gland-row cabinet K z/12 6 body -70,2074,-230,16.5,30 -70,2074,230,16.5,30
200 mounting-plate cabinet L y/12 3 body -118.5,294,0,1.5,350 -118.5,1994,0,1.5,350
200 duct-right cabinet K y/12 4 body -87,344,-330,30,20 -87,1964,-330,30,20
200 duct-left cabinet K y/12 4 body -87,344,330,30,20 -87,1964,330,30,20
200 terminal-band-lower cabinet K z/12 5 body -88.5,494,-290,28.5,22.5 -88.5,494,290,28.5,22.5
200 terminal-band-upper cabinet K z/12 5 body -88.5,764,-290,28.5,22.5 -88.5,764,290,28.5,22.5
200 io-band cabinet W y/12 5 body -83.5,984,0,33.5,290 -83.5,1084,0,33.5,290
200 controller-band cabinet W y/12 5 body -81,1239,0,36,290 -81,1349,0,36,290
200 power-block cabinet K y/12 8 body -58.5,1489,175,58.5,115 -58.5,1619,175,58.5,115
200 switchgear-band cabinet W y/12 5 body -78.5,1764,-43,38.5,257 -78.5,1864,-43,38.5,257
200 door-leaf door W y/12 1 body 135,248,0,15,396 135,2040,0,15,396
200 touch-panel door-face K y/12 5 body 156,1614,0,6,100 156,1774,0,6,100
200 touch-glint door-face W rod 5 texture 163,1640,55,20 163,1750,-55,0
200 isolator door-face K y/12 5 body 172.5,1794,-265,22.5,35 172.5,1864,-265,22.5,35
500 runner-0 pallet K z/12 0 body -250,50,-400,50,50 -250,50,400,50,50
500 runner-1 pallet K z/12 0 body 0,50,-400,50,50 0,50,400,50,50
500 runner-2 pallet K z/12 0 body 250,50,-400,50,50 250,50,400,50,50
500 deck pallet W z/12 0 body 0,122,-400,300,22 0,122,400,300,22
500 plinth cabinet K y/12 2 body 0,144,0,150,400 0,264,0,150,400
500 cabinet-block cabinet W y/12 1 body -25,264,0,125,400 -25,2044,0,125,400
500 far-side cabinet K y/12 1 body -25,264,407.5,125,7.5 -25,2044,407.5,125,7.5
500 gland-row cabinet K z/12 6 body -70,2074,-230,37.5,30 -70,2074,230,37.5,30
500 door-leaf door W y/12 1 body 125,264,0,25,400 125,2044,0,25,400
500 device-patch door-face K y/12 5 body 157.5,1624,0,7.5,100 157.5,1784,0,7.5,100
"""
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body",front=None):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top; `front` moves the part back in the front view."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1)+(front or 0),reach(1,1)),material=material,role=role)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture"):
    """🖌️ As the library stroke, with the same true depth for the side elevation."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def figure(k,s):
    """🗂️ One row per part: scale, id, bone, ink, loft axis and exponent or `rod`, material, role, sections in millimetres. The pallet lies two metres back in the front view, as in the realistic drawing: the reinstalled cabinet stands a metre in front of it."""
    for row in PARTS.strip().splitlines():
        limits,id,bone,ink,kind,slot,role,sections=row.split(maxsplit=7)
        if s not in limits.split("/"):
            continue
        if kind=="rod":
            stroke(k,id,bone,ink,M[int(slot)],sections,role=role)
        else:
            axis,_,exponent=kind.partition("/")
            profile(k,id,bone,ink,axis,M[int(slot)],sections,exp=float(exponent),role=role,front=-2 if bone=="pallet" and not id.startswith("chock") else None)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
