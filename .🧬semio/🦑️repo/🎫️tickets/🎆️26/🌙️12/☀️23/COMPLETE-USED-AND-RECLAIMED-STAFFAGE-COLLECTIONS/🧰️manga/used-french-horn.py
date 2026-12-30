"""📯️ A double horn lies in its open black case: a white coil on a toned bed, four black valve drums under a fan of white paddles, the big white bell with its black throat standing half above the rim."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-french-horn"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["case-ply-tolex","tolex-torn","foam-plush","nickel-steel","handle-pvc","brass-lacquer","brass-worn","nickel-silver","silver-plate","pe-bottle","microfibre"]
NOTES=text("A double horn lies in its open black case: a white coil on a toned bed, four black valve drums under a fan of white paddles, the big white bell with its black throat standing half above the rim.","Ein Doppelhorn liegt im offenen schwarzen Koffer: weiße Windung auf getöntem Bett, vier schwarze Ventiltrommeln unter einem Fächer weißer Drücker, der große weiße Schallbecher mit schwarzem Schlund ragt halb über den Rand.")
DECISIONS=bilingual_decisions([["White tubes with a black lower ring as the shadow between them, black drums with white bearing plates and black stop arms, white paddles on black arms, white crooks in black stockings, white bell with a black throat; bare brass as black bands on leadpipe and bell; black case with white rim trims on case and lid, black latches, white corners, torn tolex, scuffed edge and sticker, toned plush.","Weiße Rohre mit schwarzem unterem Ring als Schatten dazwischen, schwarze Trommeln mit weißen Lagerplatten und schwarzen Anschlagarmen, weiße Drücker an schwarzen Armen, weiße Bögen in schwarzen Hülsen, weißer Becher mit schwarzem Schlund; blankes Messing als schwarze Bänder an Mundrohr und Becher; schwarzer Koffer mit weißen Randleisten an Korpus und Deckel, schwarzen Schlössern, weißen Ecken, gerissenem Bezug, Scheuerkante und Aufkleber, getönter Plüsch."],["The tubing is a black line drawing at true width: one coil band, crooks, leadpipe, drums and levers; the white bell with black throat and wear band; case with white rim trims, torn tolex and sticker.","Das Rohrwerk ist eine schwarze Strichzeichnung in wahrer Breite: ein Windungsband, Bögen, Mundrohr, Trommeln und Hebel; der weiße Becher mit schwarzem Schlund und Scheuerband; Koffer mit weißen Randleisten, Riss und Aufkleber."],["Black box and lid with white rim bands, the bed as the one tone, a black coil ring, valve block, lever plate and slide deck, the white bell.","Schwarzer Kasten und Deckel mit weißen Randbändern, das Bett als einziger Ton, schwarzer Windungsring, Ventilblock, Hebelplatte und Zugdeck, der weiße Becher."],["A sign: black box and lid with white insides, a black ring with a block and the white flare with its black throat.","Ein Zeichen: schwarzer Kasten und Deckel mit weißem Inneren, ein schwarzer Ring mit Block und der weiße Trichter mit schwarzem Schlund."]],["True 0.63 by 0.43 m case with the lid open at 105 degrees, coil of 0.30 m, 12 mm tubes, bell of 308 mm standing on edge.","Wahrer Koffer 0,63 mal 0,43 m mit um 105 Grad geöffnetem Deckel, Windung 0,30 m, 12-mm-Rohre, Becher 308 mm auf der Kante stehend."],["Lever rod and posts, finger hook, braces, ports, valve caps, tail knuckle, hinges, valances, the worn mouthpiece rim; the coil is a twelve-sided ring.","Hebelachse und Stützen, Fingerhaken, Streben, Stutzen, Ventildeckel, Verbindungsknie, Scharniere, Zierleisten, der abgegriffene Mundstückrand; die Windung ist ein zwölfeckiger Ring."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50/100 bottom case K y/12 0 0,0,0,315,215 0,6,0,315,215
50/100 wall-near case K y/12 0 0,6,-212,315,3 0,210,-212,315,3
50/100 wall-far case K y/12 0 0,6,212,315,3 0,210,212,315,3
50/100 wall-mouthpiece-end case K y/12 0 -312,6,0,3,209 -312,210,0,3,209
50/100 wall-bell-end case K y/12 0 312,6,0,3,209 312,210,0,3,209
50/100 bed-pad case L y/12 2 0,6,0,309,209 0,22,0,309,209
50/100 bed-near case L y/12 2 -119.5,22,-184.5,189.5,24.5 -119.5,209,-184.5,189.5,24.5
50/100 bed-left case L y/12 2 -265.5,22,-27.5,43.5,132.5 -265.5,209,-27.5,43.5,132.5
50/100 bed-far case L y/12 2 -149.5,22,157,159.5,52 -149.5,209,157,159.5,52
50/100 compartment case L y/12 2 189,22,-167,120,42 189,140,-167,120,42
50 partition-long case K y/12 2 193,22,-120.5,116,3.5 193,209,-120.5,116,3.5
50 partition-short case K y/12 2 73.5,22,-138.5,3.5,21.5 73.5,209,-138.5,3.5,21.5
50/100 cloth case W y/12 10 274,140,-167,29,36 274,152,-167,29,36
50 latch-a case K y/12 3 -200,176,-219,22,4 -200,222,-219,22,4
50 latch-b case K y/12 3 200,176,-219,22,4 200,222,-219,22,4
50 corner-a case W y/12 3 -301,0,-201,16,16 -301,30,-201,16,16
50 corner-b case W y/12 3 301,0,-201,16,16 301,30,-201,16,16
50 corner-c case W y/12 3 -301,0,201,16,16 -301,30,201,16,16
50 corner-d case W y/12 3 301,0,201,16,16 301,30,201,16,16
50/100/200 handle-grip case K x/2 4 -54,150,-243,11,11 54,150,-243,11,11
500 handle-grip case K y/12 4 0,139,-225,54,10 0,161,-225,54,10
50 trim-near case W y/12 3 0,180,-216,317,1 0,210,-216,317,1
50 trim-far case W y/12 3 0,180,216,317,1 0,210,216,317,1
50 trim-mouthpiece-end case W y/12 3 -316,180,0,1,215 -316,210,0,1,215
50 trim-bell-end case W y/12 3 316,180,0,1,215 316,210,0,1,215
100 trim-near case W y/12 3 0,155,-217,319,2 0,210,-217,319,2
100 trim-far case W y/12 3 0,155,217,319,2 0,210,217,319,2
100 trim-mouthpiece-end case W y/12 3 -317,155,0,2,215 -317,210,0,2,215
100 trim-bell-end case W y/12 3 317,155,0,2,215 317,210,0,2,215
200 trim-near case W y/12 3 0,120,-219,323,4 0,210,-219,323,4
200 trim-far case W y/12 3 0,120,219,323,4 0,210,219,323,4
200 trim-mouthpiece-end case W y/12 3 -319,120,0,4,215 -319,210,0,4,215
200 trim-bell-end case W y/12 3 319,120,0,4,215 319,210,0,4,215
50 handle-post-a case K y/12 4 -65,138,-229,10,14 -65,162,-229,10,14
50 handle-post-b case K y/12 4 65,138,-229,10,14 65,162,-229,10,14
50 oil-bottle oil-bottle W x/2 9 150,155,-168,14,14 152,155,-168,15,15 208,155,-168,15,15 215,155,-168,8,8
50 oil-cap oil-bottle K x/2 9 215,155,-168,7,7 238,155,-168,5,5
100 oil-bottle oil-bottle K x/2 9 150,155,-168,15,15 215,155,-168,15,15 238,155,-168,6,6
50 stock-upper horn K x/2 7 -91,226,-112,7,7 -59,226,-112,7,7
50 stock-lower horn K x/2 7 -111,226,-90,7,7 -59,226,-90,7,7
50 valve-outlet horn W z/2 5 -130,226,66,6,6 -130,226,110,6,6
50 stocking-f1-a horn K x/2 7 -113,240,-45,7,7 -72,240,-45,7,7
50 stocking-f1-b horn K x/2 7 -113,240,-27,7,7 -72,240,-27,7,7
50 stocking-f2-a horn K x/2 7 -113,240,-3,7,7 -91,240,-3,7,7
50 stocking-f2-b horn K x/2 7 -113,240,15,7,7 -91,240,15,7,7
50 stocking-f3-a horn K x/2 7 -113,240,39,7,7 -55,240,39,7,7
50 stocking-f3-b horn K x/2 7 -113,240,57,7,7 -55,240,57,7,7
50 casing-thumb valve-thumb K y/2 7 -130,199,-78,19,19 -130,253,-78,19,19
50 casing-1 valve-1 K y/2 7 -130,199,-36,19,19 -130,253,-36,19,19
50 casing-2 valve-2 K y/2 7 -130,199,6,19,19 -130,253,6,19,19
50 casing-3 valve-3 K y/2 7 -130,199,48,19,19 -130,253,48,19,19
50 bearing-thumb valve-thumb W y/2 7 -130,253,-78,13,13 -130,256,-78,13,13
50 bearing-1 valve-1 W y/2 7 -130,253,-36,13,13 -130,256,-36,13,13
50 bearing-2 valve-2 W y/2 7 -130,253,6,13,13 -130,256,6,13,13
50 bearing-3 valve-3 W y/2 7 -130,253,48,13,13 -130,256,48,13,13
50 paddle-thumb lever-thumb W x/12 7 -263,262,-84,2,10 -215,262,-84,2,10
50 paddle-1 lever-1 W x/12 7 -263,262,-52,2,8 -215,262,-52,2,8
50 paddle-2 lever-2 W x/12 7 -263,262,-28,2,8 -215,262,-28,2,8
50 paddle-3 lever-3 W x/12 7 -263,262,-4,2,8 -215,262,-4,2,8
50 arm-thumb lever-thumb K x/12 7 -215,262,-84,2,4 -147,262,-78,2,3
50 arm-1 lever-1 K x/12 7 -215,262,-52,2,4 -147,262,-36,2,3
50 arm-2 lever-2 K x/12 7 -215,262,-28,2,4 -147,262,6,2,3
50 arm-3 lever-3 K x/12 7 -215,262,-4,2,4 -147,262,48,2,3
100 casing-thumb valve-thumb K y/2 7 -130,195,-78,19,19 -130,256,-78,19,19
100 casing-1 valve-1 K y/2 7 -130,195,-36,19,19 -130,256,-36,19,19
100 casing-2 valve-2 K y/2 7 -130,195,6,19,19 -130,256,6,19,19
100 casing-3 valve-3 K y/2 7 -130,195,48,19,19 -130,256,48,19,19
100 lever-thumb lever-thumb K x/12 7 -263,262,-84,2,10 -215,262,-84,2,10 -205,262,-84,2,4 -147,262,-78,2,4
100 lever-1 lever-1 K x/12 7 -263,262,-52,2,8 -215,262,-52,2,8 -205,262,-51,2,4 -147,262,-36,2,4
100 lever-2 lever-2 K x/12 7 -263,262,-28,2,8 -215,262,-28,2,8 -205,262,-25,2,4 -147,262,6,2,4
100 lever-3 lever-3 K x/12 7 -263,262,-4,2,8 -215,262,-4,2,8 -205,262,0,2,4 -147,262,48,2,4
50 bell bell W x/2 5 20,178,43,19,19 150,178,43,34,34 225,178,43,68,68 268,178,43,112,112 290,178,43,154,154
50 bell-throat bell K x/2 5 290,178,43,75,75 292.5,178,43,74,74
100 bell bell W x/2 5 20,178,43,19,19 180,178,43,44,44 255,178,43,96,96 290,178,43,154,154
100 bell-throat bell K x/2 5 290,178,43,78,78 293,178,43,77,77
200 case-block case K y/12 0 0,0,0,315,215 0,204,0,315,215
200 bed case L y/12 2 0,204,0,309,209 0,210,0,309,209
200 valve-block horn K y/12 7 -130,199,-15,19,82 -130,256,-15,19,82
200 lever-plate horn K y/12 7 -239,260,-45,24,49 -239,264,-45,24,49
200 slide-deck horn K y/12 5 -56,206,6,57,57 -56,246,6,57,57
200 main-slide main-slide K x/12 5 -75,226,-101,6,17 -22,226,-101,6,17
200 bell bell W x/2 5 20,178,43,19,19 215,178,43,62,62 290,178,43,154,154
200 bell-throat bell K x/2 5 290,178,43,76,76 294,178,43,75,75
500 case-block case K y/12 0 0,0,0,315,215 0,200,0,315,215
500 bed case W y/12 2 0,200,0,300,200 0,210,0,300,200
500 valve-block horn K y/12 7 -130,199,-15,25,82 -130,256,-15,25,82
500 bell bell W x/2 5 20,178,43,22,22 215,178,43,62,62 290,178,43,154,154
500 bell-throat bell K x/2 5 290,178,43,82,82 296,178,43,81,81
"""
MARKS="""
50 tolex-tear case W y/12 1 252,30,-216.5,35,1.5 238,80,-216.5,12,1.5
50 bell-wear bell K x/2 6 236,178,43,82,82 254,178,43,102,102
100 tolex-tear case W y/12 1 252,26,-218,38,3 238,84,-218,14,3
100 bell-wear bell K x/2 6 230,178,43,79,79 254,178,43,99,99
"""
SLABS="""
50/100 lid-top lid K body 0 0,630,147,3,-215,215
50/100 lid-rim-near lid K body 0 0,630,72,72,-427,3
50/100 lid-rim-far lid K body 0 0,630,72,72,-3,3
50/100 lid-rim-mouthpiece-end lid K body 0 0,6,72,72,-215,215
50/100 lid-rim-bell-end lid K body 0 624,630,72,72,-215,215
50/100 lid-foam lid L body 2 6,624,134,10,-215,209
50 lid-corner-a lid W body 3 -2,30,136,16,-416,16
50 lid-corner-b lid W body 3 600,632,136,16,-416,16
50 lid-corner-c lid W body 3 -2,30,136,16,-14,16
50 lid-corner-d lid W body 3 600,632,136,16,-14,16
50 inventory-sticker lid W texture 1 165,255,151.5,1.5,-295,30
100 inventory-sticker lid W texture 1 162,258,153,3,-295,33
50 lid-trim-near lid W body 3 -2,632,15,15,-431,1
50 lid-trim-mouthpiece-end lid W body 3 -2,0,15,15,-215,215
50 lid-trim-bell-end lid W body 3 630,632,15,15,-215,215
100 lid-trim-near lid W body 3 -4,634,27.5,27.5,-432,2
100 lid-trim-mouthpiece-end lid W body 3 -4,0,27.5,27.5,-215,215
100 lid-trim-bell-end lid W body 3 630,634,27.5,27.5,-215,215
200 lid-trim-near lid W body 3 -8,638,45,45,-434,4
200 lid-trim-mouthpiece-end lid W body 3 -8,0,45,45,-215,215
200 lid-trim-bell-end lid W body 3 630,638,45,45,-215,215
200 lid lid K body 0 0,630,75,75,-215,215
200 lid-lining lid L body 2 6,624,-4,4,-215,209
500 lid lid K body 0 0,630,112,38,-215,215
500 lid-lining lid W body 2 0,630,37,37,-215,215
"""
TUBES="""
50 ring-a horn W body 5 -140.1,0,37.5,6 -115,0,88.3,6 -72.5,0,125.6,6 -18.9,0,143.8,6 37.5,0,140.1,6 88.3,0,115,6 125.6,0,72.5,6 143.8,0,18.9,6 140.1,0,-37.5,6 115,0,-88.3,6 72.5,0,-125.6,6 18.9,0,-143.8,6 -37.5,0,-140.1,6 -44,0,-122,6 -33,0,-103,6 -16,0,-99,6 4,0,-100,6
50 ring-b horn W body 5 132,0,0,6 122,0,50.5,6 93.3,0,93.3,6 50.5,0,122,6 0,0,132,6 -50.5,0,122,6 -93.3,0,93.3,6 -122,0,50.5,6 -132,0,0,6 -122,0,-50.5,6 -93.3,0,-93.3,6 -50.5,0,-122,6 0,0,-132,6 50.5,0,-122,6 93.3,0,-93.3,6 122,0,-50.5,6 132,0,0,6
50 ring-c horn K body 5 -133.3,-11,35.7,6 -109.5,-11,84,6 -69,-11,119.5,6 -18,-11,136.8,6 35.7,-11,133.3,6 84,-11,109.5,6 119.5,-11,69,6 136.8,-11,18,6 133.3,-11,-35.7,6 109.5,-11,-84,6 69,-11,-119.5,6 18,-11,-136.8,6 -35.7,-11,-133.3,6 -84,-11,-109.5,6
50 main-crook main-slide W body 5 -42,0,-11,6 0,0,-11,6 8,0,-8,6 11,0,0,6 8,0,8,6 0,0,11,6 -42,0,11,6
50 crook-f1 slide-f1 W body 5 -56,0,-9,6 0,0,-9,6 6,0,-6,6 9,0,0,6 6,0,6,6 0,0,9,6 -56,0,9,6
50 crook-b1 slide-b1 W body 5 -45,0,-9,6 0,0,-9,6 6,0,-6,6 9,0,0,6 6,0,6,6 0,0,9,6 -45,0,9,6
50 crook-f2 slide-f2 W body 5 -30,0,-9,6 0,0,-9,6 6,0,-6,6 9,0,0,6 6,0,6,6 0,0,9,6 -30,0,9,6
50 crook-b2 slide-b2 W body 5 -24,0,-9,6 0,0,-9,6 6,0,-6,6 9,0,0,6 6,0,6,6 0,0,9,6 -24,0,9,6
50 crook-f3 slide-f3 W body 5 -79,0,-9,6 0,0,-9,6 6,0,-6,6 9,0,0,6 6,0,6,6 0,0,9,6 -79,0,9,6
50 crook-b3 slide-b3 W body 5 -62,0,-9,6 0,0,-9,6 6,0,-6,6 9,0,0,6 6,0,6,6 0,0,9,6 -62,0,9,6
50 bell-tail bell W body 5 -68,0,-177,6 -93,0,-156,8 -110,0,-125,9 -115,0,-95,10 -109,0,-63,11 -93,0,-34,12 -68,0,-13,13 -36,0,-1,14 -10,0,0,15 118,0,0,19
100 coil horn K body 5 133.8,0,0,6,12.5 133.8,0,35.8,6,12.5 97.9,0,97.9,6,12.5 35.8,0,133.8,6,12.5 -35.8,0,133.8,6,12.5 -97.9,0,97.9,6,12.5 -133.8,0,35.8,6,12.5 -133.8,0,-35.8,6,12.5 -97.9,0,-97.9,6,12.5 -35.8,0,-133.8,6,12.5 35.8,0,-133.8,6,12.5 97.9,0,-97.9,6,12.5 133.8,0,-35.8,6,12.5 133.8,0,0,6,12.5
100 main-crook main-slide K body 5 -42,0,-11,6 0,0,-11,6 9,0,-7,6 9,0,7,6 0,0,11,6 -42,0,11,6
100 crook-f1 slide-f1 K body 5 -75,0,-9,6 0,0,-9,6 8,0,-5,6 8,0,5,6 0,0,9,6 -75,0,9,6
100 crook-b1 slide-b1 K body 5 -45,0,-9,6 0,0,-9,6 8,0,-5,6 8,0,5,6 0,0,9,6 -45,0,9,6
100 crook-f2 slide-f2 K body 5 -40,0,-9,6 0,0,-9,6 8,0,-5,6 8,0,5,6 0,0,9,6 -40,0,9,6
100 crook-b2 slide-b2 K body 5 -24,0,-9,6 0,0,-9,6 8,0,-5,6 8,0,5,6 0,0,9,6 -24,0,9,6
100 crook-f3 slide-f3 K body 5 -105,0,-9,6 0,0,-9,6 8,0,-5,6 8,0,5,6 0,0,9,6 -105,0,9,6
100 crook-b3 slide-b3 K body 5 -62,0,-9,6 0,0,-9,6 8,0,-5,6 8,0,5,6 0,0,9,6 -62,0,9,6
100 bell-tail bell K body 5 -68,0,-177,7 -108,0,-135,9 -113,0,-80,11 -80,0,-22,13 -30,0,0,15 118,0,0,19
200 coil horn K body 5 128,0,0,6,12.5 128,0,53,6,12.5 53,0,128,6,12.5 -53,0,128,6,12.5 -128,0,53,6,12.5 -128,0,-53,6,12.5 -53,0,-128,6,12.5 53,0,-128,6,12.5 128,0,-53,6,12.5 128,0,0,6,12.5
200 bell-tail bell K body 5 -68,0,-177,8 -112,0,-100,10 -68,0,-13,13 118,0,0,19
500 coil horn K body 5 128,0,0,8,16 128,0,53,8,16 53,0,128,8,16 -53,0,128,8,16 -128,0,53,8,16 -128,0,-53,8,16 -53,0,-128,8,16 53,0,-128,8,16 128,0,-53,8,16 128,0,0,8,16
"""
STROKES="""
50 leadpipe horn W body 5 -291,226,-182,5 -235,226,26,6
50 receiver horn K body 7 -292,226,-185,7 -284,226,-155,7
50 leadpipe-wear horn K texture 6 -274,226,-119,7 -248,226,-23,7
50 mouthpiece mouthpiece W body 8 105,152,-130,4 91,152,-182,12
50 stop-arm-thumb rotor-thumb K body 7 -130,258,-78,6 -148,258,-78,3
50 stop-arm-1 rotor-1 K body 7 -130,258,-36,6 -148,258,-36,3
50 stop-arm-2 rotor-2 K body 7 -130,258,6,6 -148,258,6,3
50 stop-arm-3 rotor-3 K body 7 -130,258,48,6 -148,258,48,3
50 scuffed-edge case W texture 1 -260,6,-216,6 180,6,-216,0
50 grip-shine case W texture 4 -46,154,-251,4 40,154,-251,0
50 lid-scuff-a lid W texture 1 105,258,385.5,5 225,316,401,0
50 lid-scuff-b lid W texture 1 135,238,380.5,5 245,292,394.5,0
100 leadpipe horn K body 5 -291,226,-182,6 -235,226,26,6
100 mouthpiece mouthpiece K body 8 105,152,-130,5 91,152,-182,12
200 leadpipe horn K body 5 -291,226,-182,6 -235,226,26,6
200 mouthpiece mouthpiece K body 8 105,152,-130,6 91,152,-182,12
"""
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body"):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=material,role=role)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture"):
    """🖌️ As the library stroke, with the same true depth for the side elevation."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def order(k,bone,points,reach):
    """🎚️ The paint order of a part typed in the frame of its bone: nearest to each view in grounded rest-pose metres."""
    world=[k.W(bone,p) for p in points]
    return (max(-p[2] for p in world)+reach,max(p[0] for p in world)+reach,max(p[1] for p in world)+reach)
def slab(k,id,bone,ink,material,box,role="body"):
    """🧱️ A box typed in the frame of its bone in millimetres: from u to u, centre and half thickness across v, centre and half width across w."""
    u0,u1,v,hv,w,hw=[float(n)/1000 for n in box.split(",")]
    corners=[(u,v+a*hv,w+b*hw) for u in (u0,u1) for a in (-1,1) for b in (-1,1)]
    k.limb(id,bone,SWATCH[ink],[(u0,v,w,hv,hw),(u1,v,w,hv,hw)],e=12,z=order(k,bone,corners,0),role=role,material=material)
def tube(k,id,bone,ink,material,path,role="body"):
    """➰️ A bent tube typed in the frame of its bone in millimetres: per station u, v, w and the radius, or the half height and half width of a flat band."""
    rows=[[float(n)/1000 for n in station.split(",")] for station in path.split()]
    sections=[(r[0],r[1],r[2],r[3],r[-1],2) for r in rows]
    k.limb(id,bone,SWATCH[ink],sections,e=2,z=order(k,bone,[r[:3] for r in rows],max(r[-1] for r in rows)),role=role,material=material,turn=False)
def listed(table,s,count):
    for row in table.strip().splitlines():
        cells=row.split(maxsplit=count)
        if s in cells[0].split("/"):
            yield cells[1:]
def figure(k,s):
    plates(k,s,M,PLATES)
    for id,bone,ink,axis,slot,sections in listed(MARKS,s,6):
        axis,_,exponent=axis.partition("/")
        profile(k,id,bone,ink,axis,M[int(slot)],sections,exp=float(exponent),role="texture")
    for id,bone,ink,role,slot,box in listed(SLABS,s,6):
        slab(k,id,bone,ink,M[int(slot)],box,role)
    for id,bone,ink,role,slot,path in listed(TUBES,s,6):
        tube(k,id,bone,ink,M[int(slot)],path,role)
    for id,bone,ink,role,slot,ends in listed(STROKES,s,6):
        stroke(k,id,bone,ink,M[int(slot)],ends,role=role)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
