"""🎼️ A concert zither lies in its open black case on a plain white table: toned soundboard with a black sound hole inside a black rim, black fretboard with white frets, black strings fanning to the oblique white pin block, the lid standing behind with its dark-toned plush."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-zither"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["spruce-top-aged","maple-lacquered","spruce-bare-worn","rosewood-fretted","string-steel","nickel-steel","covered-plywood","leathercloth-scuffed","velvet-lining","spruce-table","beech-frame","sticker-paper"]
NOTES=text("A concert zither lies in its open black case on a plain white table: toned soundboard with a black sound hole inside a black rim, black fretboard with white frets, black strings fanning to the oblique white pin block, the lid standing behind with its dark-toned plush.","Eine Konzertzither liegt im offenen schwarzen Koffer auf einem schlichten weißen Tisch: getönte Decke mit schwarzem Schallloch in schwarzem Rand, schwarzes Griffbrett mit weißen Bünden, schwarze Saiten fächern zum schrägen weißen Stimmstock, dahinter steht der Deckel mit dunkel getöntem Plüsch.")
DECISIONS=bilingual_decisions([["Black body of the Salzburg form under a toned soundboard set in by a pen width, black sound hole, the bare wrist patch and the worn front edge white; black fretboard with eight white frets, a toned patch on the first frets and three white melody strings, white tuner plate with five black buttons, black bridges, white pin block with five black pins, eight black free strings; black ring with a white eye; black case with white rim trims, dark-toned bed, black latches, hinges and handle with a white shine, four white scuffed corners; standing lid with dark-toned plush, white trims, white price label and two scuff strokes on its back; white table with toned aprons and a toned band of foot marks.","Schwarzer Korpus der Salzburger Form unter einer um Strichbreite eingerückten getönten Decke, schwarzes Schallloch, die blanke Handgelenkstelle und die abgegriffene Vorderkante weiß; schwarzes Griffbrett mit acht weißen Bünden, getönter Stelle an den ersten Bünden und drei weißen Melodiesaiten, weiße Mechanikplatte mit fünf schwarzen Knöpfen, schwarze Stege, weißer Stimmstock mit fünf schwarzen Wirbeln, acht schwarze Freisaiten; schwarzer Ring mit weißem Auge; schwarzer Koffer mit weißen Randleisten, dunkel getöntem Bett, schwarzen Schlössern, Scharnieren und Griff mit weißem Glanzstrich, vier weiße abgestoßene Ecken; stehender Deckel mit dunkel getöntem Plüsch, weißen Leisten, weißem Preisschild und zwei Schrammen auf dem Rücken; weißer Tisch mit getönten Zargen und getöntem Band der Fußspuren."],["Body and white soundboard, sound hole, toned wrist patch, fretboard, tuner head, hitch rail, white pin block with a black oblique pin band, four black strings; ring as a black disc; black case with dark-toned bed, handle and two latches; lid with dark-toned plush; table with black legs and toned aprons.","Korpus und weiße Decke, Schallloch, getönte Handgelenkstelle, Griffbrett, Mechanikkopf, Saitenhalter, weißer Stimmstock mit schwarzem schrägem Wirbelband, vier schwarze Saiten; Ring als schwarze Scheibe; schwarzer Koffer mit dunkel getöntem Bett, Griff und zwei Schlössern; Deckel mit dunkel getöntem Plüsch; Tisch mit schwarzen Beinen und getönten Zargen."],["Black body under a white soundboard with black fretboard, pin band and sound hole in a black tray with a white bed; the lid plush as the one tone under a white top edge; white table top on black legs and aprons.","Schwarzer Korpus unter weißer Decke mit schwarzem Griffbrett, Wirbelband und Schallloch in schwarzer Wanne mit weißem Bett; der Deckelplüsch als einziger Ton unter weißer Oberkante; weiße Tischplatte auf schwarzen Beinen und Zargen."],["A sign: white table on black legs, a white box with the white plate of the zither and its black fretboard band, the black lid with a white inside standing behind.","Ein Zeichen: weißer Tisch auf schwarzen Beinen, ein weißer Kasten mit der weißen Platte der Zither und ihrem schwarzen Griffbrettband, dahinter der schwarze Deckel mit weißer Innenseite."]],["True zither of 560 by 300 by 43 mm with the bulge on the far side and the oblique pin end, case of 660 by 360 by 70 mm with the lid leaning 8 degrees back, table of 800 by 500 by 680 mm.","Wahre Zither von 560 auf 300 auf 43 mm mit dem Bauch auf der abgewandten Seite und schrägem Wirbelende, Koffer 660 auf 360 auf 70 mm mit 8 Grad zurückgelehntem Deckel, Tisch 800 auf 500 auf 680 mm."],["Twenty-three of the thirty-four strings, single pins, fret dots, purfling, lid stay, taper of the legs.","Dreiundzwanzig der vierunddreißig Saiten, einzelne Wirbel, Bundpunkte, Randeinlage, Deckelstütze, Verjüngung der Beine."])
VOLUME_DECISIONS=DECISIONS
PARTS="""
50 table-top table W x/12 9 body -400,669,0,11,250 400,669,0,11,250
50 leg-1 table W y/12 10 body -350,0,-200,20,20 -350,658,-200,20,20
50 leg-2 table W y/12 10 body 350,0,-200,20,20 350,658,-200,20,20
50 leg-3 table W y/12 10 body -350,0,200,20,20 -350,658,200,20,20
50 leg-4 table W y/12 10 body 350,0,200,20,20 350,658,200,20,20
50 apron-front table L x/12 10 body -330,618,-200,40,10 330,618,-200,40,10
50 apron-back table L x/12 10 body -330,618,200,40,10 330,618,200,40,10
50 apron-left table L z/12 10 body -350,618,-180,10,40 -350,618,180,10,40
50 apron-right table L z/12 10 body 350,618,-180,10,40 350,618,180,10,40
50 table-wear table L x/12 2 texture -300,680.5,-212.5,0.5,32.5 300,680.5,-212.5,0.5,32.5
50 shell-bottom case K z/12 6 body 0,682.5,-218,330,2.5 0,682.5,142,330,2.5
50 wall-front case K x/12 6 body -330,717.5,-215.5,32.5,2.5 330,717.5,-215.5,32.5,2.5
50 wall-back case K x/12 6 body -330,717.5,139.5,32.5,2.5 330,717.5,139.5,32.5,2.5
50 wall-left case K z/12 6 body -327.5,717.5,-218,2.5,32.5 -327.5,717.5,142,2.5,32.5
50 wall-right case K z/12 6 body 327.5,717.5,-218,2.5,32.5 327.5,717.5,142,2.5,32.5
50 lining-bed case D z/12 8 body 0,689,-213,325,4 0,689,137,325,4
50 divider case K z/12 8 body 274,716.5,-213,6,23.5 274,716.5,137,6,23.5
50 trim-front case W x/12 7 body -331.5,736,-219,14,1.5 331.5,736,-219,14,1.5
50 trim-back case W x/12 7 body -331.5,736,143,14,1.5 331.5,736,143,14,1.5
50 trim-left case W z/12 7 body -331,736,-219.5,1.5,14 -331,736,143.5,1.5,14
50 trim-right case W z/12 7 body 331,736,-219.5,1.5,14 331,736,143.5,1.5,14
50 latch-1 case K y/12 5 body -190,722,-223,15,4 -190,750,-223,15,4
50 latch-2 case K y/12 5 body 190,722,-223,15,4 190,750,-223,15,4
50 hinge-1 case K y/12 5 body -210,734,146.5,20,4 -210,750,146.5,20,4
50 hinge-2 case K y/12 5 body 210,734,146.5,20,4 210,750,146.5,20,4
50 handle-grip case K x/12 6 body -60,715,-244,10,6 60,715,-244,10,6
50 handle-post-a case K z/12 6 body -52.5,715,-240,7.5,10 -52.5,715,-218,7.5,10
50 handle-post-b case K z/12 6 body 52.5,715,-240,7.5,10 52.5,715,-218,7.5,10
50 handle-shine case W rod 6 texture -40,719,-251,3 30,719,-251,0
50 scuff-1 case W z/12 7 texture -331.3,702,-214,0.8,18 -331.3,702,-158,0.8,18
50 scuff-2 case W z/12 7 texture 331.3,702,-214,0.8,18 331.3,702,-158,0.8,18
50 scuff-3 case W z/12 7 texture -331.3,702,82,0.8,18 -331.3,702,138,0.8,18
50 scuff-4 case W z/12 7 texture 331.3,702,82,0.8,18 331.3,702,138,0.8,18
50 body-a zither K z/12 1 body -20,724.5,-208,280,19.5 -20,724.5,-128,280,19.5
50 body-b zither K z/12 1 body -20,724.5,-128,280,19.5 -51.5,724.5,52,248.5,19.5
50 body-c zither K z/12 1 body -50,724.5,52,150,19.5 -50,724.5,72,90,19.5
50 body-d zither K z/12 1 body -50,724.5,72,90,19.5 -50,724.5,87,50,19.5
50 body-e zither K z/12 1 body -50,724.5,87,50,19.5 -50,724.5,92,20,19.5
50 top-a zither L z/12 0 texture -20,746,-203,275,2 -20,746,-128,275,2
50 top-b zither L z/12 0 texture -20,746,-128.5,275,2 -51.5,746,52,243.5,2
50 top-c zither L z/12 0 texture -50,746,51.5,147,2 -50,746,70,88,2
50 top-d zither L z/12 0 texture -50,746,69.5,88,2 -50,746,84,50,2
50 top-e zither L z/12 0 texture -50,746,83.5,50,2 -50,746,87.5,22,2
50 foot-1 zither K y/2 5 body -255,693,-178,8,8 -255,705,-178,8,8
50 foot-2 zither K y/2 5 body -255,693,22,8,8 -255,705,22,8,8
50 foot-3 zither K y/2 5 body 215,693,-163,8,8 215,705,-163,8,8
50 fretboard zither K x/12 3 body -270,752,-178,4,25 145,752,-178,4,25
50 fret-wear zither L x/12 3 texture -240,756.3,-187,0.3,13 -100,756.3,-187,0.3,13
50 fret-1 zither W y/12 5 texture -225,755.5,-178,2.5,24 -225,757,-178,2.5,24
50 fret-2 zither W y/12 5 texture -180,755.5,-178,2.5,24 -180,757,-178,2.5,24
50 fret-3 zither W y/12 5 texture -137,755.5,-178,2.5,24 -137,757,-178,2.5,24
50 fret-4 zither W y/12 5 texture -96,755.5,-178,2.5,24 -96,757,-178,2.5,24
50 fret-5 zither W y/12 5 texture -57,755.5,-178,2.5,24 -57,757,-178,2.5,24
50 fret-6 zither W y/12 5 texture -20,755.5,-178,2.5,24 -20,757,-178,2.5,24
50 fret-7 zither W y/12 5 texture 15,755.5,-178,2.5,24 15,757,-178,2.5,24
50 fret-8 zither W y/12 5 texture 48,755.5,-178,2.5,24 48,757,-178,2.5,24
50 melody-string-1 zither W rod 4 body -286,758.5,-196,1 160,758.5,-196,1
50 melody-string-2 zither W rod 4 body -286,758.5,-178,1 160,758.5,-178,1
50 melody-string-3 zither W rod 4 body -286,758.5,-160,1 160,758.5,-160,1
50 tuner-plate zither W y/12 5 body -286,748,-178,14,26 -286,756,-178,14,26
50 tuner-button-1 zither K x/12 5 body -316,738,-196,5,3.8 -300,738,-196,5,3.8
50 tuner-button-2 zither K x/12 5 body -316,738,-187,5,3.8 -300,738,-187,5,3.8
50 tuner-button-3 zither K x/12 5 body -316,738,-178,5,3.8 -300,738,-178,5,3.8
50 tuner-button-4 zither K x/12 5 body -316,738,-169,5,3.8 -300,738,-169,5,3.8
50 tuner-button-5 zither K x/12 5 body -316,738,-160,5,3.8 -300,738,-160,5,3.8
50 melody-bridge zither K y/12 3 body 160,748,-178,5,25 160,758,-178,5,25
50 hitch-bridge zither K z/12 3 body -250,753,-146,5,5 -250,753,45,5,5
50 pin-bridge zither K z/12 3 body 196.3,753,-144,5,5 133.7,753,43,5,5
50 pin-block-a zither W z/12 5 body 223,755.5,-206,33,7.5 223,755.5,-138,33,7.5
50 pin-block-b zither W z/12 5 body 239,755.5,-138,17,7.5 172.7,755.5,43,11,7.5
50 pin-1 zither K y/2 5 body 227.6,763,-118,4,4 227.6,766,-118,4,4
50 pin-2 zither K y/2 5 body 214.2,763,-78,4,4 214.2,766,-78,4,4
50 pin-3 zither K y/2 5 body 200.8,763,-38,4,4 200.8,766,-38,4,4
50 pin-4 zither K y/2 5 body 187.5,763,2,4,4 187.5,766,2,4,4
50 pin-5 zither K y/2 5 body 175.7,763,37,4,4 175.7,766,37,4,4
50 free-string-1 zither K rod 4 body -250,758.5,-140,1 235,758.5,-140,1
50 free-string-2 zither K rod 4 body -250,758.5,-114.4,1 226.4,758.5,-114.4,1
50 free-string-3 zither K rod 4 body -250,758.5,-88.8,1 217.9,758.5,-88.8,1
50 free-string-4 zither K rod 4 body -250,758.5,-63.2,1 209.3,758.5,-63.2,1
50 free-string-5 zither K rod 4 body -250,758.5,-37.6,1 200.7,758.5,-37.6,1
50 free-string-6 zither K rod 4 body -250,758.5,-12,1 192.1,758.5,-12,1
50 free-string-7 zither K rod 4 body -250,758.5,13.6,1 183.6,758.5,13.6,1
50 free-string-8 zither K rod 4 body -250,758.5,39.2,1 175,758.5,39.2,1
50 sound-hole zither K y/2 0 texture -30,748,-43,35,35 -30,749,-43,35,35
50 worn-top zither W z/12 2 texture 135,748.6,-148,35,0.6 126,748.6,-93,33,0.6
50 worn-edge zither W z/12 2 texture 120,732,-209.2,120,15 120,732,-207.6,120,15
50 ring-plectrum ring K x/2 5 body 296,715,-178,12,12 304,715,-178,12,12
50 ring-eye ring W x/2 5 texture 295.5,715,-178,6,6 304.5,715,-178,6,6
50 ring-tip ring K rod 5 body 300,705,-178,5 300,693.5,-178,0
100 table-top table W x/12 9 body -400,669,0,11,250 400,669,0,11,250
100 leg-1 table K y/12 10 body -350,0,-200,20,20 -350,658,-200,20,20
100 leg-2 table K y/12 10 body 350,0,-200,20,20 350,658,-200,20,20
100 leg-3 table K y/12 10 body -350,0,200,20,20 -350,658,200,20,20
100 leg-4 table K y/12 10 body 350,0,200,20,20 350,658,200,20,20
100 apron-front table L x/12 10 body -330,618,-200,40,10 330,618,-200,40,10
100 apron-back table L x/12 10 body -330,618,200,40,10 330,618,200,40,10
100 apron-left table L z/12 10 body -350,618,-180,10,40 -350,618,180,10,40
100 apron-right table L z/12 10 body 350,618,-180,10,40 350,618,180,10,40
100 shell-bottom case K z/12 6 body 0,682.5,-218,330,2.5 0,682.5,142,330,2.5
100 wall-front case K x/12 6 body -330,717.5,-214,32.5,4 330,717.5,-214,32.5,4
100 wall-back case K x/12 6 body -330,717.5,138,32.5,4 330,717.5,138,32.5,4
100 wall-left case K z/12 6 body -326,717.5,-218,4,32.5 -326,717.5,142,4,32.5
100 wall-right case K z/12 6 body 326,717.5,-218,4,32.5 326,717.5,142,4,32.5
100 lining-bed case D z/12 8 body 0,689,-210,322,4 0,689,134,322,4
100 handle case K x/12 6 body -65,715,-234,10,16 65,715,-234,10,16
100 latch-1 case K y/12 5 body -190,715,-223,20,5 -190,750,-223,20,5
100 latch-2 case K y/12 5 body 190,715,-223,20,5 190,750,-223,20,5
100 body-a zither K z/12 1 body -20,724.5,-208,280,19.5 -20,724.5,-128,280,19.5
100 body-b zither K z/12 1 body -20,724.5,-128,280,19.5 -52.5,724.5,52,247.5,19.5
100 body-c zither K z/12 1 body -50,724.5,52,130,19.5 -50,724.5,77,80,19.5
100 body-d zither K z/12 1 body -50,724.5,77,80,19.5 -50,724.5,92,25,19.5
100 top-a zither W z/12 0 texture -20,746,-200,272,2 -20,746,-128,272,2
100 top-b zither W z/12 0 texture -20,746,-128.5,272,2 -52.5,746,52,239.5,2
100 top-c zither W z/12 0 texture -50,746,51.5,125,2 -50,746,74,76,2
100 top-d zither W z/12 0 texture -50,746,73.5,76,2 -50,746,85,30,2
100 fretboard zither K x/12 3 body -300,752,-178,4,25 165,752,-178,4,25
100 tuner-head zither K x/12 5 body -316,738.5,-178,7.5,24 -300,738.5,-178,7.5,24
100 hitch-rail zither K z/12 3 body -255.5,752.5,-150,7.5,4.5 -255.5,752.5,45,7.5,4.5
100 pin-block zither W z/12 5 body 222.5,755.5,-208,37.5,7.5 222.5,755.5,-128,37.5,7.5
100 pin-band zither K z/12 5 body 234,755.5,-128,16,7.5 180,755.5,52,15,7.5
100 string-1 zither K rod 4 body -248,758.5,-130,1 226,758.5,-130,1
100 string-2 zither K rod 4 body -248,758.5,-78,1 210,758.5,-78,1
100 string-3 zither K rod 4 body -248,758.5,-26,1 194,758.5,-26,1
100 string-4 zither K rod 4 body -248,758.5,26,1 178,758.5,26,1
100 sound-hole zither K y/2 0 texture -30,748,-43,35,35 -30,749.5,-43,35,35
100 worn-top zither L z/12 2 texture 130,749,-148,40,1 130,749,-88,40,1
100 ring-plectrum ring K x/2 5 body 296,705,-178,12,12 304,705,-178,12,12
200 table-top table W x/12 9 body -400,669,0,11,250 400,669,0,11,250
200 leg-1 table K y/12 10 body -350,0,-200,20,20 -350,658,-200,20,20
200 leg-2 table K y/12 10 body 350,0,-200,20,20 350,658,-200,20,20
200 leg-3 table K y/12 10 body -350,0,200,20,20 -350,658,200,20,20
200 leg-4 table K y/12 10 body 350,0,200,20,20 350,658,200,20,20
200 apron-front table K x/12 10 body -330,618,-195,40,15 330,618,-195,40,15
200 apron-back table K x/12 10 body -330,618,195,40,15 330,618,195,40,15
200 shell-bottom case K z/12 6 body 0,682.5,-218,330,2.5 0,682.5,142,330,2.5
200 wall-front case K x/12 6 body -330,717.5,-213,32.5,5 330,717.5,-213,32.5,5
200 wall-back case K x/12 6 body -330,717.5,137,32.5,5 330,717.5,137,32.5,5
200 wall-left case K z/12 6 body -325,717.5,-218,5,32.5 -325,717.5,142,5,32.5
200 wall-right case K z/12 6 body 325,717.5,-218,5,32.5 325,717.5,142,5,32.5
200 lining-bed case W z/12 8 body 0,689,-208,320,4 0,689,132,320,4
200 body-a zither K z/12 1 body -20,718.5,-208,280,25.5 -20,718.5,-118,280,25.5
200 body-b zither K z/12 1 body -20,718.5,-118,280,25.5 -50,718.5,52,250,25.5
200 body-c zither K z/12 1 body -50,718.5,52,110,25.5 -50,718.5,92,50,25.5
200 top-a zither W z/12 0 texture -20,746,-198,270,2 -20,746,-118,270,2
200 top-b zither W z/12 0 texture -20,746,-118.5,270,2 -50,746,52,238,2
200 top-c zither W z/12 0 texture -50,746,51.5,100,2 -50,746,82,48,2
200 fretboard zither K x/12 3 body -300,749,-178,2,30 170,749,-178,2,30
200 pin-band zither K z/12 5 body 230,749,-208,30,2 185,749,52,15,2
200 sound-hole zither K y/2 0 texture -30,748,-43,35,35 -30,750,-43,35,35
500 table-top table W x/12 9 body -400,642.5,0,37.5,250 400,642.5,0,37.5,250
500 leg-1 table K y/12 10 body -342.5,0,-192.5,37.5,37.5 -342.5,605,-192.5,37.5,37.5
500 leg-2 table K y/12 10 body 342.5,0,-192.5,37.5,37.5 342.5,605,-192.5,37.5,37.5
500 leg-3 table K y/12 10 body -342.5,0,192.5,37.5,37.5 -342.5,605,192.5,37.5,37.5
500 leg-4 table K y/12 10 body 342.5,0,192.5,37.5,37.5 342.5,605,192.5,37.5,37.5
500 shell case W z/12 6 body 0,712.5,-218,330,32.5 0,712.5,142,330,32.5
500 body-a zither W z/12 1 body -20,750,-198,270,5 -50,750,52,240,5
500 body-b zither W z/12 1 body -50,750,52,100,5 -50,750,92,50,5
500 fretboard zither K x/12 3 body -300,756,-173,1,35 180,756,-173,1,35
"""
LID="""
50 lid-top lid K body 6 0,660,180,180,37.5,2.5
50 lid-wall-hinge lid K body 6 0,660,2.5,2.5,17.5,17.5
50 lid-wall-top lid K body 6 0,660,357.5,2.5,17.5,17.5
50 lid-wall-left lid K body 6 0,5,180,180,17.5,17.5
50 lid-wall-right lid K body 6 655,660,180,180,17.5,17.5
50 lid-lining lid D body 8 5,655,180,175,31,4
50 lid-trim-top lid W body 7 -1.5,661.5,361,1.5,14,14
50 lid-trim-left lid W body 7 -1.5,0,180,181,14,14
50 lid-trim-right lid W body 7 660,661.5,180,181,14,14
50 price-label lid W texture 11 500,580,265,25,26.2,0.8
50 catch-1 lid K body 5 125,155,364,4,10,10
50 catch-2 lid K body 5 505,535,364,4,10,10
100 lid-top lid K body 6 0,660,180,180,37,3
100 lid-wall-hinge lid K body 6 0,660,4,4,17,17
100 lid-wall-top lid K body 6 0,660,356,4,17,17
100 lid-wall-left lid K body 6 0,8,180,180,17,17
100 lid-wall-right lid K body 6 652,660,180,180,17,17
100 lid-lining lid D body 8 8,652,180,172,30,4
200 lid-slab lid K body 6 0,660,180,180,20,20
200 lid-lining lid L body 8 10,650,180,170,-3,3
200 lid-edge lid W body 7 0,660,363,3,20,20
500 lid-slab lid K body 6 0,660,180,180,32.5,32.5
500 lid-inside lid W body 8 30,630,180,150,-5,5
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
    """🖌️ As the library stroke, with the same true depth for the side elevation; with two equal radii it is a round rod."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def order(k,bone,points,reach):
    """🎚️ The paint order of a part typed in the frame of its bone: nearest to each view in grounded rest-pose metres."""
    world=[k.W(bone,p) for p in points]
    return (max(-p[2] for p in world)+reach,max(p[0] for p in world)+reach,max(p[1] for p in world)+reach)
def slab(k,id,bone,ink,material,box,role="body"):
    """🧱️ A box typed in the frame of the leaning lid in millimetres: from u to u along the hinge, centre and half height up the lid, centre and half thickness through it (towards the back)."""
    u0,u1,v,hv,w,hw=[float(n)/1000 for n in box.split(",")]
    corners=[(u,v+a*hv,w+b*hw) for u in (u0,u1) for a in (-1,1) for b in (-1,1)]
    k.limb(id,bone,SWATCH[ink],[(u0,v,w,hv,hw),(u1,v,w,hv,hw)],e=12,z=order(k,bone,corners,0),role=role,material=material)
def figure(k,s):
    """🗂️ One row per part: scale, id, bone, ink, loft axis and exponent or `rod`, material, role, sections in rest-pose millimetres; the lid rows are boxes in the frame of the lid."""
    for row in PARTS.strip().splitlines():
        limits,id,bone,ink,kind,slot,role,sections=row.split(maxsplit=7)
        if s not in limits.split("/"):
            continue
        if kind=="rod":
            stroke(k,id,bone,ink,M[int(slot)],sections,role=role)
        else:
            axis,_,exponent=kind.partition("/")
            profile(k,id,bone,ink,axis,M[int(slot)],sections,exp=float(exponent),role=role)
    for row in LID.strip().splitlines():
        limits,id,bone,ink,role,slot,box=row.split(maxsplit=6)
        if s in limits.split("/"):
            slab(k,id,bone,ink,M[int(slot)],box,role)
    if s=="50":
        for id,a,b,r in (("lid-scuff-a",(.42,.25,.0405),(.54,.305,.0405),.005),("lid-scuff-b",(.45,.225,.0405),(.56,.275,.0405),.004)):
            k.cone(id,"lid","white",a,b,r,0.0,z=order(k,"lid",(a,b),r),role="texture",local=True,material=M[7])
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
