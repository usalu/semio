"""🎺️ A contrabass tuba stands on its white bell in an open black gig bag with toned plush: a fat white U of tubes, four black valve drums, white paddles, a dented bottom bow, the flap lying in front like a shadow of the bag, a thin black playing stand beside it."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-tuba"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["nylon-padded","nylon-worn","webbing","buckle-plastic","brass-lacquer","brass-worn","nickel-silver","steel-coated","silver-plate"]
NOTES=text("A contrabass tuba stands on its white bell in an open black gig bag with toned plush: a fat white U of tubes, four black valve drums, white paddles, a dented bottom bow; the flap lies in front, a thin black playing stand waits beside it.","Eine Kontrabasstuba steht auf ihrem weißen Schallstück in einem offenen schwarzen Gigbag mit getöntem Plüsch: ein dickes weißes U aus Rohren, vier schwarze Ventiltrommeln, weiße Drücker, ein verbeulter Unterbogen; die Klappe liegt davor, ein dünner schwarzer Spielständer wartet daneben.")
DECISIONS=bilingual_decisions([
["White tubes with one black shadow stroke each and black seam rings, black drums with white bearing plates, white paddles on black arms, white crooks in black stockings, bottom bow with a black dent wedge, bare brass as a dark band; black bag with white light planes, white zip tapes, toned patch and plush, the pressed plush darker; black stand with a white clamp collar.","Weiße Rohre mit je einem schwarzen Schattenstrich und schwarzen Nahtringen, schwarze Trommeln mit weißen Lagerplatten, weiße Drücker an schwarzen Armen, weiße Bögen in schwarzen Hülsen, Unterbogen mit schwarzem Beulenkeil, blankes Messing als dunkles Band; schwarze Tasche mit weißen Lichtflächen, weißen Reißverschlussbändern, getöntem Flicken und Plüsch, der gedrückte Plüsch dunkler; schwarzer Ständer mit weißer Klemmschelle."],
["The big tubes stay white, all small tubing, drums, levers and slides are a black line drawing at true width before them; one zip tape, patch, dent and pressed plush stay.","Die großen Rohre bleiben weiß, alle dünnen Rohre, Trommeln, Drücker und Züge sind davor eine schwarze Strichzeichnung in wahrer Breite; ein Reißverschlussband, Flicken, Beule und gedrückter Plüsch bleiben."],
["White bell and white U, one black valve block with its slides and front loop, black bag with toned plush.","Weißes Schallstück und weißes U, ein schwarzer Ventilblock mit Zügen und vorderer Schleife, schwarze Tasche mit getöntem Plüsch."],
["A black bag with a white inside, a black loop on a white bell, the flap as a white field with a black border, the stand as a black sign.","Eine schwarze Tasche mit weißem Inneren, eine schwarze Schleife auf weißem Schallstück, die Klappe als weißes Feld mit schwarzem Rand, der Ständer als schwarzes Zeichen."]],
["True height, bell width, tube sections and bag depth.","Wahre Höhe, Schallstückweite, Rohrquerschnitte und Taschentiefe."],
["Zip teeth, valve caps, lever posts and leadpipe brace.","Reißverschlusszähne, Ventildeckel, Drückerböcke und Mundrohrstütze."])
VOLUME_DECISIONS=DECISIONS
EXTRUSIONS="""
50 back-panel bag K 0 body side 215,235 285,5 -240,5 -240,215 -108,490 -108,905 -45,995 225,995 285,935 @-.24
50 gusset bag K 0 body side -215,215 285,5 -240,5 -240,215 -108,490 -108,905 -45,995 225,995 285,935 | 263,20 263,926 216,973 -34,973 -86,898 -86,485 -218,210 -218,20 @-.23
50 base-welt-near bag K 0 body top 0,5 -240,-215 285,-215 285,-195 -240,-195
50 base-welt-far bag K 0 body top 0,5 -240,215 285,215 285,235 -240,235
50 base-welt-low bag K 0 body top 0,5 -240,-195 -220,-195 -220,215 -240,215
50 base-welt-high bag K 0 body top 0,5 265,-195 285,-195 285,215 265,215
50 base-binding-near bag W 2 texture top 0,5 -220,-195 265,-195 265,-165 -220,-165
50 base-binding-far bag W 2 texture top 0,5 -220,185 265,185 265,215 -220,215
50 base-plate bag L 1 texture top 0,5 -220,-165 265,-165 265,185 -220,185
50 lining bag L 0 texture side 212,214 263,20 263,926 216,973 -34,973 -86,898 -86,485 -218,210 -218,20 @-.22
50 lining-floor bag L 0 texture side -205,212 -218,20 263,20 263,22 -218,22 @-.219
50 lining-low bag L 0 texture side -205,208 -218,24 -216,24 -216,207 -218,207 @-.219
50 lining-slope bag L 0 texture side -205,208 -215,214 -88,482 -86,481 -213,213 @-.219
50 lining-side bag L 0 texture side -205,208 -86,490 -84,490 -84,894 -86,894 @-.219
50 crown-shadow bag K 0 texture side 208,211 -86,485 -86,898 -34,973 216,973 263,926 263,880 200,930 -20,930 -48,888 -48,470 @-.21
50 bell-shadow bag K 0 texture side 208,211 52,360 96,250 160,185 263,150 263,22 60,22 40,180 @-.21
50 light-low bag W 0 texture side -188,208 -240,28 -240,206 -243,206 -243,28
50 light-slope bag W 0 texture side -188,208 -235.5,224 -112.5,481 -115.5,482.5 -238.5,225.5 @,1.01
50 light-side bag W 0 texture side -188,208 -108,502 -108,896 -111,896 -111,502
50 light-top bag W 0 texture side -188,208 -34,995 214,995 214,998 -34,998
50 zip-tape-front bag W 2 texture side -206,-174 285,30 288,30 288,925 285,925
50 zip-tape-back bag W 2 texture side 176,208 285,30 288,30 288,925 285,925
50 handle-pad bag W 2 texture side -45,45 285,392 288,392 288,608 285,608
50 handle bag K 2 body side -13,13 285,418 312,430 325,450 325,550 312,570 285,582 285,562 303,547 303,453 285,438
50 repair-patch bag L 1 texture side -112,32 285,118 288,118 288,262 285,262
50 patch-seam-low bag K 1 texture side -88,8 288,130 290,130 290,140 288,140
50 patch-seam-high bag K 1 texture side -88,8 288,240 290,240 290,250 288,250
50 strap-1 bag W 2 body side 235,243 -45,200 5,200 5,880 -45,880
50 strap-2 bag W 2 body side 235,243 95,200 145,200 145,880 95,880
50 buckle-1 bag K 3 body side 243,251 -52,298 12,298 12,342 -52,342
50 buckle-2 bag K 3 body side 243,251 88,298 152,298 152,342 88,342
50 base-scuff bag L 1 texture side 235,237 -200,6 250,6 235,58 -170,64
50 pocket-near bag W 0 body side -70,-66 -185,564 -108,564 -108,650 -185,650 @,1.014
50 pocket-far bag W 0 body side 66,70 -185,564 -108,564 -108,650 -185,650 @,1.014
50 pocket-end bag W 0 body side -66,66 -185,564 -181,564 -181,650 -185,650 @,1.014
50 pocket-binding bag K 2 texture side -72,-70 -185,636 -108,636 -108,650 -185,650 @,1.016
50 pocket-bottom bag K 0 body side -70,70 -185,560 -108,560 -108,564 -185,564 @,1.012
50 flap flap K 0 body top 2,20 285,-215 -240,-215 -240,-410 -108,-685 -108,-1100 -45,-1190 225,-1190 285,-1130 @.9
50 plush flap L 0 texture top 20,22 259,-232 -214,-232 -214,-405 -82,-680 -82,-1092 -32,-1164 215,-1164 259,-1120 @.89
50 plush-pressed flap D 1 texture top 22,24 -12,-645 134,-640 128,-918 -4,-912 @.889
50 music-pocket flap W 0 texture top 0,2 -70,-285 240,-285 240,-540 -70,-540 @.901
50 music-pocket-lid flap W 0 texture top 0,2 -70,-556 240,-556 240,-625 -70,-625 @.901
50 stand-cradle stand K 7 body side 37,117 -728,578 -592,578 -592,648 -602,648 -602,588 -718,588 -718,648 -728,648
100 back-panel bag K 0 body side 215,235 285,5 -240,5 -240,218 -106,495 -106,900 -40,995 220,995 285,930 @-.24
100 gusset bag K 0 body side -215,215 285,5 -240,5 -240,218 -106,495 -106,900 -40,995 220,995 285,930 | 261,24 261,920 210,971 -28,971 -82,893 -82,490 -216,212 -216,24 @-.23
100 base-welt-near bag K 0 body top 0,5 -240,-215 285,-215 285,-190 -240,-190
100 base-welt-far bag K 0 body top 0,5 -240,210 285,210 285,235 -240,235
100 base-welt-low bag K 0 body top 0,5 -240,-190 -215,-190 -215,210 -240,210
100 base-welt-high bag K 0 body top 0,5 260,-190 285,-190 285,210 260,210
100 base-binding-near bag W 2 texture top 0,5 -215,-190 260,-190 260,-145 -215,-145
100 base-binding-far bag W 2 texture top 0,5 -215,165 260,165 260,210 -215,210
100 base-plate bag L 1 texture top 0,5 -215,-145 260,-145 260,165 -215,165
100 lining bag L 0 texture side 209,213 261,24 261,920 210,971 -28,971 -82,893 -82,490 -216,212 -216,24 @-.22
100 lining-floor bag L 0 texture side -200,209 -216,24 261,24 261,28 -216,28 @-.219
100 lining-low bag L 0 texture side -200,204 -216,30 -212,30 -212,207 -216,207 @-.219
100 lining-slope bag L 0 texture side -200,204 -213,218 -83,486 -79,484 -209,216 @-.219
100 lining-side bag L 0 texture side -200,204 -82,496 -78,496 -78,888 -82,888 @-.219
100 bell-shadow bag K 0 texture side 203,208 50,370 100,245 170,180 261,140 261,28 60,28 40,180 @-.21
100 light-slope bag W 0 texture side -165,205 -233,232 -114,478 -119,480.5 -238,234.5 @,1.01
100 light-side bag W 0 texture side -165,205 -106,515 -106,885 -111,885 -111,515
100 light-top bag W 0 texture side -165,205 -28,995 208,995 208,1000 -28,1000
100 zip-tape-front bag W 2 texture side -208,-150 285,40 290,40 290,915 285,915
100 handle-pad bag W 2 texture side -60,60 285,385 290,385 290,615 285,615
100 handle bag K 2 body side -14,14 285,415 325,440 325,560 285,585 285,560 302,545 302,455 285,440
100 repair-patch bag L 1 texture side -115,35 285,115 290,115 290,265 285,265
100 strap-1 bag W 2 body side 235,250 -48,200 8,200 8,880 -48,880
100 strap-2 bag W 2 body side 235,250 92,200 148,200 148,880 92,880
100 base-scuff bag L 1 texture side 235,239 -200,8 250,8 232,80 -165,84
100 pocket-near bag W 0 body side -70,-62 -185,568 -106,568 -106,650 -185,650 @,1.014
100 pocket-far bag W 0 body side 62,70 -185,568 -106,568 -106,650 -185,650 @,1.014
100 pocket-end bag W 0 body side -62,62 -185,568 -177,568 -177,650 -185,650 @,1.014
100 pocket-bottom bag W 0 body side -70,70 -185,560 -106,560 -106,568 -185,568 @,1.012
100 flap flap K 0 body top 4,20 285,-215 -240,-215 -240,-413 -106,-690 -106,-1095 -40,-1190 220,-1190 285,-1125 @.9
100 plush flap L 0 texture top 20,24 251,-240 -206,-240 -206,-405 -72,-682 -72,-1084 -22,-1156 206,-1156 251,-1111 @.89
100 plush-pressed flap D 1 texture top 24,28 -20,-640 140,-636 134,-925 -10,-918 @.889
100 music-pocket flap W 0 texture top 0,4 -75,-290 240,-290 240,-625 -75,-625 @.901
100 stand-cradle stand K 7 body side 37,117 -733,573 -587,573 -587,648 -602,648 -602,588 -718,588 -718,648 -733,648
200 back-panel bag K 0 body side 210,235 280,5 -240,5 -240,222 -105,500 -105,895 -35,995 215,995 280,930 @-.24
200 gusset bag K 0 body side -215,210 280,5 -240,5 -240,222 -105,500 -105,895 -35,995 215,995 280,930 | 250,30 250,917 202,965 -20,965 -75,886 -75,493 -210,215 -210,30 @-.23
200 base-welt-near bag K 0 body top 0,5 -240,-215 280,-215 280,-180 -240,-180
200 base-binding-near bag W 2 texture top 0,5 -240,-180 280,-180 280,-110 -240,-110
200 base-middle bag K 0 body top 0,5 -240,-110 280,-110 280,130 -240,130
200 base-binding-far bag W 2 texture top 0,5 -240,130 280,130 280,200 -240,200
200 base-welt-far bag K 0 body top 0,5 -240,200 280,200 280,235 -240,235
200 lining bag L 0 texture side 202,209 250,30 250,917 202,965 -20,965 -75,886 -75,493 -210,215 -210,30 @-.22
200 lining-low bag L 0 texture side -195,200 -210,32 -202,32 -202,210 -210,210 @-.219
200 lining-slope bag L 0 texture side -195,200 -206,224 -73,488 -65,484 -198,220 @-.219
200 lining-side bag L 0 texture side -195,200 -75,498 -67,498 -67,880 -75,880 @-.219
200 strap bag W 2 texture side 235,250 0,200 92,200 92,880 0,880
200 loop-shadow bag K 0 texture side 194,202 50,612 170,612 170,262 128,244 88,300 58,420 @-.21
200 light-slope bag W 0 texture side -140,190 -231,240 -112,485 -121,489.5 -240,244.5 @,1.01
200 light-side bag W 0 texture side -140,190 -105,525 -105,870 -115,870 -115,525
200 light-top bag W 0 texture side -140,190 -15,995 200,995 200,1005 -15,1005
200 zip-tape-front bag W 2 texture side -205,-112 280,60 290,60 290,900 280,900
200 handle bag K 2 body side -20,20 280,425 320,440 320,560 280,575
200 pocket-near bag W 0 body side -70,-55 -185,575 -105,575 -105,650 -185,650 @,1.014
200 pocket-far bag W 0 body side 55,70 -185,575 -105,575 -105,650 -185,650 @,1.014
200 pocket-end bag W 0 body side -55,55 -185,575 -170,575 -170,650 -185,650 @,1.014
200 pocket-bottom bag W 0 body side -70,70 -185,560 -105,560 -105,575 -185,575 @,1.012
200 flap flap K 0 body top 6,24 280,-215 -240,-215 -240,-417 -105,-695 -105,-1090 -35,-1190 215,-1190 280,-1125 @.9
200 plush flap L 0 texture top 24,32 230,-255 -190,-255 -190,-405 -55,-683 -55,-1075 -10,-1140 194,-1140 230,-1104 @.89
200 music-pocket flap W 0 texture top 0,6 -75,-300 235,-300 235,-620 -75,-620 @.901
200 slide-deck tuba K 6 texture side -112,-78 28,482 28,682 -115,682 -115,570 -92,570 -92,482
200 stand-cradle stand K 7 body side 37,117 -735,555 -585,555 -585,588 -735,588
500 back-panel bag K 0 body side 205,235 285,5 -240,5 -240,225 -105,500 -105,895 -35,995 215,995 285,925 @-.24
500 gusset bag K 0 body side -215,205 285,5 -240,5 -240,225 -105,500 -105,895 -35,995 215,995 285,925 | 250,20 250,908 198,962 -18,962 -70,884 -70,491 -205,216 -205,20 @-.23
500 base-welt-near bag K 0 body top 0,5 -240,-215 285,-215 285,-110 -240,-110
500 base-field bag W 2 texture top 0,5 -240,-110 285,-110 285,130 -240,130
500 base-welt-far bag K 0 body top 0,5 -240,130 285,130 285,235 -240,235
500 lining bag W 0 texture side 190,204 250,20 250,908 198,962 -18,962 -70,884 -70,491 -205,216 -205,20 @-.22
500 light-slope bag W 0 texture side -130,175 -226,254 -119,476 -132,482 -239,260 @,1.01
500 light-side bag W 0 texture side -130,175 -105,540 -105,850 -120,850 -120,540
500 zip-tape-front bag W 2 texture side -195,-12 285,70 300,70 300,890 285,890
500 light-top bag W 0 texture side -130,175 -10,995 190,995 190,1010 -10,1010
500 handle bag K 2 body side -38,38 285,460 325,460 325,540 285,540
500 flap flap K 0 body top 0,24 285,-215 -240,-215 -240,-420 -105,-695 -105,-1090 -35,-1190 215,-1190 285,-1120 @.9
500 plush flap W 0 texture top 24,38 215,-275 -170,-275 -170,-400 -35,-675 -35,-1060 0,-1115 180,-1115 215,-1080 @.89
"""
TUBES="""
50 stack tuba W 4 body 362,0,-100,56.5 157,0,-100,55.5
50 bow tuba W 4 body 157,0,-100,56 124,0,-95,55 95,0,-80,54 72,0,-57,53 57,0,-27,52 52,0,5,52 57,0,37,51 77,0,62,45 97,0,88,48 124,0,105,48 157,0,110,47
50 outer-branch tuba W 4 body 157,0,110,47 690,0,110,37
50 top-bow tuba W 4 body 690,0,110,37 714,0,104,36 731,0,86,35.5 738,0,62,35 731,0,39,34 714,0,21,33.5 690,0,15,33 380,0,15,28
50 bare-band tuba D 5 texture 440,0,110,43.5 600,0,110,40.5 @.0476
50 seam-stack tuba K 6 texture 350,0,-100,58 362,0,-100,58
50 seam-bow-bell tuba K 6 texture 151,0,-100,58 163,0,-100,58
50 seam-bow-outer tuba K 6 texture 151,0,110,49 163,0,110,49 @.0492
50 seam-top-outer tuba K 6 texture 684,0,110,39 696,0,110,39 @.0478
50 seam-top-inner tuba K 6 texture 684,0,15,35 696,0,15,35
50 shade-stack tuba K 4 texture 172,41,-62,3,3 200,41,-62,9,4 345,41,-62,9,4 @.0585
50 shade-bell bell K 4 texture 372,41,39,9,4 600,48,45,11,4 780,66,62,15,5 850,84,80,19,5 896,109,103,8,4
50 bell-gleam bell W 4 texture 790,0,86,4,7 885,0,130,4,20 905,0,148,4,24 918,0,161,4,12 @.0545,.621
50 shade-outer tuba K 4 texture 172,34,142,8,4 432,32,139,7,4 @.0479
50 shade-outer-low tuba K 4 texture 606,30,137,6,4 680,28,135,6,4 @.0479
50 shade-top-bow tuba K 4 texture 714,26,126,5,4 742,26,98,8,4 756,25,66,8,4 746,24,30,3,3 @.0479
50 cross-bow tuba W 4 body 380,0,15,28 346,14,15,27.5 332,47,15,26 346,81,15,25 380,95,15,24
50 front-branch tuba W 4 body 380,95,15,24 470,95,15,17 520,95,15,14
50 return-tube tuba W 4 body 520,95,85,12 275,95,85,12 240,95,76,11.5 214,95,50,11.5 205,95,15,11.5 214,95,-20,11 240,95,-46,11 275,95,-55,11 530,95,-55,11
50 main-crook main-slide W 4 body -40,0,-35,14 0,0,-35,14 18,0,-30,14 30,0,-18,14 35,0,0,14 30,0,18,14 18,0,30,14 0,0,35,14 -40,0,35,14
50 main-stocking-a main-slide K 6 body -52,0,-35,16 -22,0,-35,16
50 main-stocking-b main-slide K 6 body -52,0,35,16 -22,0,35,16
50 leadpipe tuba K 4 body 600,-125,62,8 600,60,62,8 600,85,52,9 600,95,28,9 600,95,-20,9 590,95,-45,10 565,95,-55,10 520,95,-55,11
50 receiver tuba W 6 body 600,-128,62,11 600,-90,62,11
50 brace-upper tuba K 6 body 420,0,-16,5 420,0,-44,5
50 brace-lower tuba K 6 body 560,0,-14,5 560,0,-38,5
50 lever-rod tuba K 6 body 338,132,15,4 464,132,15,4
50 stub-1-a tuba K 6 texture 484,95,-74,9 484,95,-112,9
50 stub-1-b tuba K 6 texture 456,95,-74,9 456,95,-112,9
50 stub-2-a tuba K 6 texture 429,95,-74,9 429,95,-96,9
50 stub-2-b tuba K 6 texture 401,95,-74,9 401,95,-96,9
50 stub-3-a tuba K 6 texture 374,95,-74,9 374,95,-118,9
50 stub-3-b tuba K 6 texture 346,95,-74,9 346,95,-118,9
50 stub-4-a tuba K 6 texture 319,95,-74,9 319,95,-118,9
50 stub-4-b tuba K 6 texture 291,95,-74,9 291,95,-118,9
50 crook-1 slide-1 W 4 body -34,0,14,11 0,0,14,11 10,0,10,11 14,0,0,11 10,0,-10,11 0,0,-14,11 -34,0,-14,11
50 crook-2 slide-2 W 4 body -24,0,14,11 0,0,14,11 10,0,10,11 14,0,0,11 10,0,-10,11 0,0,-14,11 -24,0,-14,11
50 crook-3 slide-3 W 4 body -38,0,14,11 0,0,14,11 10,0,10,11 14,0,0,11 10,0,-10,11 0,0,-14,11 -38,0,-14,11
50 crook-4 slide-4 W 4 body -38,0,14,11 0,0,14,11 10,0,10,11 14,0,0,11 10,0,-10,11 0,0,-14,11 -38,0,-14,11
50 stand-screw stand K 7 body 337,20,0,7 337,50,0,7
100 stack tuba W 4 body 362,0,-100,56.5 157,0,-100,55.5
100 bow tuba W 4 body 157,0,-100,56 110,0,-89,55 72,0,-57,53 52,0,5,51 72,0,67,50 110,0,99,48 157,0,110,47
100 outer-branch tuba W 4 body 157,0,110,47 690,0,110,37
100 top-bow tuba W 4 body 690,0,110,37 724,0,96,36 738,0,62,35 724,0,29,34 690,0,15,33 380,0,15,29
100 seam-stack tuba K 6 texture 346,0,-100,61 366,0,-100,61
100 seam-bow-bell tuba K 6 texture 147,0,-100,61 167,0,-100,61
100 seam-bow-outer tuba K 6 texture 147,0,110,52 167,0,110,52 @.0492
100 shade-bell bell K 4 texture 376,42,39,12,6 600,49,45,14,6 780,67,62,19,7 890,107,100,10,6
100 bell-gleam bell W 4 texture 790,0,83,5,10 885,0,126,5,24 905,0,146,5,26 916,0,158,5,12 @.0545,.621
100 shade-outer tuba K 4 texture 176,34,141,11,6 424,32,138,10,6 @.0535
100 cross-bow tuba W 4 body 380,0,15,28 340,24,15,28 340,71,15,28 380,95,15,28
100 front-branch tuba W 4 body 380,95,15,28 505,95,15,28
100 return-tube tuba K 4 texture 520,95,85,12 275,95,85,12 226,95,64,12 205,95,15,12 226,95,-34,12 275,95,-55,12 530,95,-55,12
100 main-crook main-slide K 4 texture -50,0,-35,15 0,0,-35,15 25,0,-25,15 35,0,0,15 25,0,25,15 0,0,35,15 -50,0,35,15
100 leadpipe tuba K 4 texture 600,-127,62,10 600,60,62,10 600,90,45,10 600,95,-20,10 588,95,-46,11 520,95,-55,12
100 crook-1 slide-1 K 6 texture -62,0,0,13 8,0,0,13 18,0,0,9
100 crook-2 slide-2 K 6 texture -38,0,0,13 8,0,0,13 18,0,0,9
100 crook-3 slide-3 K 6 texture -72,0,0,13 8,0,0,13 18,0,0,9
100 crook-4 slide-4 K 6 texture -72,0,0,13 8,0,0,13 18,0,0,9
200 stack tuba W 4 body 362,0,-100,56.5 157,0,-100,55.5
200 bow tuba W 4 body 157,0,-100,56 82,0,-69,54 52,0,5,51 82,0,79,49 157,0,110,47
200 outer-branch tuba W 4 body 157,0,110,47 690,0,110,40 724,0,96,39 738,0,62,38
200 inner-branch tuba K 4 texture 738,0,62,36 724,0,29,34 690,0,15,33 350,0,15,30
200 cross-knuckle tuba K 4 texture 350,0,15,26 350,95,15,26
200 bell-gleam bell W 4 texture 800,0,86,8,40 860,0,103,8,50 902,0,150,8,40 @.0545,.621
200 front-loop tuba K 4 texture 350,95,15,22 520,95,15,20 555,95,50,20 520,95,85,20 275,95,85,20 226,95,64,20 205,95,15,20 226,95,-34,20 275,95,-55,20
200 leadpipe tuba K 4 texture 600,-127,62,15 600,60,62,15 600,95,28,15 600,95,-20,15 565,95,-55,15 480,95,-55,15
500 bow tuba K 4 texture 345,0,-100,56 157,0,-100,56 82,0,-69,54 52,0,5,51 82,0,79,49 157,0,110,47 690,0,110,40 733,0,90,38 748,0,62,36
"""
REVOLVES="""
50 bell bell W 4 body 3 358,56 480,60 600,66 700,76 780,91 840,111 885,138 920,171 941,199 950,213 @.056
50 bell-inside bell K 4 texture 3 360,52 480,56 600,62 700,72 780,87 840,107 885,134 920,167 @.054,.619
50 bell-rim-wear bell K 5 texture 2 918,171 932,189 941,202 @.058,,.215
50 casing-1 valve-1 K 6 texture 0 -36,20 -30,24 30,24
50 casing-2 valve-2 K 6 texture 0 -36,20 -30,24 30,24
50 casing-3 valve-3 K 6 texture 0 -36,20 -30,24 30,24
50 casing-4 valve-4 K 6 texture 0 -36,20 -30,24 30,24
50 bearing-1 valve-1 W 6 texture 0 30,17 33,17
50 bearing-2 valve-2 W 6 texture 0 30,17 33,17
50 bearing-3 valve-3 W 6 texture 0 30,17 33,17
50 bearing-4 valve-4 W 6 texture 0 30,17 33,17
50 mouthpiece mouthpiece W 8 body 0 0,6 30,7 50,10 66,19 78,23.5 85,22.5 @,1.013
50 mouthpiece-cup mouthpiece K 8 texture 0 85,15 86,15 @,1.0135
50 stand-base stand K 7 body 0 0,140 8,140 12,134
50 stand-ring stand W 7 texture 0 12,122 14,122
50 stand-socket stand K 7 body 0 12,86 17,82 17,28 42,22
50 stand-column stand K 7 body 0 40,14 324,14
50 stand-collar stand W 7 body 0 322,22 354,22
50 stand-rod stand K 7 body 0 352,10 580,10
100 bell bell W 4 body 5 358,56 600,66 780,91 885,138 930,182 950,213 @.056
100 bell-inside bell K 4 texture 4 362,50 600,60 780,85 885,132 918,163 @.054,.619
100 bell-rim-wear bell K 5 texture 4 905,162 926,184 938,202 @.058,,.215
100 casing-1 valve-1 K 6 texture 0 -36,18 -30,22 30,22 38,16
100 casing-2 valve-2 K 6 texture 0 -36,18 -30,22 30,22 38,16
100 casing-3 valve-3 K 6 texture 0 -36,18 -30,22 30,22 38,16
100 casing-4 valve-4 K 6 texture 0 -36,18 -30,22 30,22 38,16
100 mouthpiece mouthpiece K 8 body 0 0,8 45,9 70,23.5 85,23.5 @,1.013
100 stand-base stand K 7 body 0 0,140 16,140
100 stand-ring stand W 7 texture 0 16,122 20,122
100 stand-socket stand K 7 body 0 16,62 26,56
100 stand-column stand K 7 body 0 20,14 575,14
200 bell bell W 4 body 8 358,56 700,76 860,122 950,213 @.056
200 bell-inside bell K 4 texture 6 364,46 700,66 860,112 905,158 @.054,.619
200 bell-rim-wear bell K 5 texture 6 900,167 936,204 @.058,,.215
200 mouthpiece mouthpiece K 8 body 0 0,10 45,12 70,23.5 85,23.5 @,1.013
200 stand-base stand K 7 body 0 0,140 30,140
200 stand-column stand K 7 body 0 28,15 560,15
500 bell bell W 4 body 0 340,60 700,80 860,125 950,213 @.056
500 stand stand K 7 body 0 0,140 60,140 60,30 520,30 520,75 588,75
500 bell-mouth bell K 4 texture 0 950,165 956,165 @.055,.62
"""
RINGS="""
50 throat-ring bell W 4 texture 770,80,4,24 @,.62
100 throat-ring bell W 4 texture 770,76,6,20 @,.62
200 throat-ring bell W 4 texture 780,74,11,16 @,.62
"""
SLABS="""
50 stop-arm-1 rotor-1 K 6 body 0,6,0,5,8,15
50 stop-arm-2 rotor-2 K 6 body 0,6,0,5,8,15
50 stop-arm-3 rotor-3 K 6 body 0,6,0,5,8,15
50 stop-arm-4 rotor-4 K 6 body 0,6,0,5,8,15
50 paddle-1 lever-1 W 6 body -76,-26,0,2.5,0,10.5
50 paddle-2 lever-2 W 6 body -76,-26,0,2.5,0,10.5
50 paddle-3 lever-3 W 6 body -76,-26,0,2.5,0,10.5
50 paddle-4 lever-4 W 6 body -76,-26,0,2.5,0,10.5
200 valve-block tuba K 6 texture 275,500,95,34,-55,30
200 lever-plate tuba K 6 texture 345,460,135,7,12,80
500 valve-mass tuba K 6 texture 300,470,84,52,20,75
"""
ARMS="""
50 arm-1 lever-1 K 6 -28,0,0,4 48,0,30,3
50 arm-2 lever-2 K 6 -28,0,0,4 48,0,1,3
50 arm-3 lever-3 K 6 -28,0,0,4 48,0,-28,3
50 arm-4 lever-4 K 6 -28,0,0,4 48,0,-57,3
100 lever-1 lever-1 K 6 -76,-4,0,5,7 -20,-4,0,5,7 60,-4,30,5,5
100 lever-2 lever-2 K 6 -76,-4,0,5,7 -20,-4,0,5,7 60,-4,1,5,5
100 lever-3 lever-3 K 6 -76,-4,0,5,7 -20,-4,0,5,7 60,-4,-28,5,5
100 lever-4 lever-4 K 6 -76,-4,0,5,7 -20,-4,0,5,7 60,-4,-57,5,5
"""
STROKES="""
50 dent-wedge tuba K 5 66,30,100,11 98,46,66,2
50 dent-crease tuba K 5 60,40,64,7 78,46,44,2
50 plush-fold-a flap K 1 -150,-1,60,6 -20,-1,120,1
50 plush-fold-b flap K 1 -165,-1,100,5 -70,-1,146,1
100 dent-wedge tuba K 5 64,34,102,14 102,48,62,4
"""
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def pairs(cells):
    return [tuple(float(v)/1000 for v in cell.split(",")) for cell in cells]
def listed(table,s,count):
    for row in table.strip().splitlines():
        cells=row.split(maxsplit=count)
        if cells[0]==s:
            yield cells[1:]
def split(cells):
    """🔖️ The stations of a row and its typed places in the side elevation, the plan and the front, where it has them."""
    cells=cells.split()
    return (cells[:-1],[float(v) if v else None for v in (cells[-1][1:]+",,").split(",")[:3]]) if cells[-1][0]=="@" else (cells,(None,None,None))
def placed(k,id,bone,ink,role,points,solid,depth):
    """🧭️ One flat outline in the frame of its bone that the drawing pushes or turns, so it stands right in every view and pose."""
    if k.a:
        for view,z in zip(("elevation","front","plan"),depth):
            k.a.views[view].append({"kind":"poly","id":id,"bone":bone,"role":role,"z":round(z,5),"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],"points":[[round(v,5) for v in p] for p in points],"closed":True,"solid":solid})
def order(k,bone,points,reach):
    """🎚️ The paint order of a part typed in the frame of its bone: nearest to each view in grounded rest-pose metres."""
    world=[k.W(bone,p) for p in points]
    return tuple(max(sign*p[axis] for p in world)+reach for axis,sign in ((2,-1),(0,1),(1,1)))
def push(k,id,bone,ink,material,role,plane,span,points,hole,near):
    """🔪️ A sharp outline in millimetres of the rest pose: `side` (x, y) between two z, `top` (x, z) between two y."""
    a,b=(float(v)/1000 for v in span.split(","))
    corners=[(x,q,h) if plane=="side" else (x,h,q) for x,q in points for h in (a,b)]
    depth=[max(-c[2] for c in corners),max(c[0] for c in corners),max(c[1] for c in corners)]
    for view,z in zip((0,2,1),near):
        depth[view]=depth[view] if z is None else z
    turned=lambda ring:clockwise(ring if plane=="side" else [(z,x) for x,z in ring])
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],plane,turned(points),a,b,material=material,role=role,**({"holes":[turned(hole)]} if hole else {}))
    axis=2 if plane=="side" else 1
    flat=[k.local(bone,(x,q,a) if plane=="side" else (x,a,q)) for x,q in points]
    ends=sorted(k.local(bone,(0,0,h) if plane=="side" else (0,h,0))[axis] for h in (a,b))
    placed(k,id,bone,ink,role,[(p[0],p[3-axis]) for p in flat],{"kind":"extruded","sweep":"uvw"[axis],"z0":ends[0],"z1":ends[1]},depth)
def turn(k,id,bone,ink,material,role,wall,rows,near):
    """🏺️ A turned part, along and across the first axis of its bone in millimetres; with a wall it is an open shell in the body and in the drawing, so a view into its mouth orders what lies inside by depth and no lid closes it."""
    frame=k.frames[bone]
    low,high=rows[0][0],rows[-1][0]
    inner=[(u,r-wall) for u,r in rows[::-1]]
    solid=[*rows,*inner] if wall else [(low,0),*rows,(high,0)]
    if k.m:
        k.rev(id,bone,SWATCH[ink],k.W(bone,(0,0,0)),frame["u"],[*rows,*inner,rows[0]] if wall else solid,material=material,role=role)
    depth=[max(v) for v in zip(*(order(k,bone,[(u,0,0)],0) for u in (low,high)))]
    across=max(r for _,r in rows)
    depth=[d+across*math.sqrt(max(0,1-frame["u"][axis]**2)) for d,axis in zip(depth,(2,0,1))]
    for view,z in zip((0,2,1),near):
        depth[view]=depth[view] if z is None else z
    placed(k,id,bone,ink,role,solid,{"kind":"revolved","axisBone":bone,"axis":"u","axisX":0,"axisZ":0,"mirror":True},depth)
def slab(k,id,bone,ink,material,box,role):
    """🧱️ A box typed in the frame of its bone in millimetres: from u to u, centre and half thickness across v, centre and half width across w."""
    u0,u1,v,hv,w,hw=[float(n)/1000 for n in box.split(",")]
    corners=[(u,v+a*hv,w+b*hw) for u in (u0,u1) for a in (-1,1) for b in (-1,1)]
    k.limb(id,bone,SWATCH[ink],[(u0,v,w,hv,hw),(u1,v,w,hv,hw)],e=12,z=order(k,bone,corners,0),role=role,material=material)
def tube(k,id,bone,ink,material,path,role,near):
    """➰️ A bent tube typed in the frame of its bone in millimetres: per station u, v, w and the radius, or the half width and half height of a flat band."""
    rows=pairs(path)
    depth=order(k,bone,[r[:3] for r in rows],max(r[-1] for r in rows))
    k.limb(id,bone,SWATCH[ink],[(r[0],r[1],r[2],r[3],r[-1],2) for r in rows],e=2,z=tuple(depth[view] if near[place] is None else near[place] for view,place in ((0,0),(1,2),(2,1))),role=role,material=material,turn=False)
def ring(k,id,bone,ink,material,role,bead,near):
    """⭕️ A round bead about the first axis of its bone in millimetres: its station, its radius, the radius of its wire and the number of its sides."""
    u,across,wire,sides=(float(v) for v in bead.split(","))
    rows=[(u/1000,across/1000*math.cos(turn),across/1000*math.sin(turn)) for turn in (2*math.pi*side/sides for side in range(int(sides)+1))]
    depth=order(k,bone,rows,wire/1000)
    k.limb(id,bone,SWATCH[ink],[(*row,wire/1000,wire/1000,2) for row in rows],e=2,z=tuple(depth[view] if near[place] is None else near[place] for view,place in ((0,0),(1,2),(2,1))),role=role,material=material,turn=False)
def blade(k,id,bone,ink,material,path,role="body"):
    """🎹️ A flat arm along its bone in millimetres: per station u, v, w, half thickness and half width."""
    rows=pairs(path.split())
    k.limb(id,bone,SWATCH[ink],[(*r[:3],r[3],r[-1]) for r in rows],e=8,z=order(k,bone,[r[:3] for r in rows],max(r[3] for r in rows)),role=role,material=material)
def figure(k,s):
    for id,bone,ink,slot,role,plane,span,rest in listed(EXTRUSIONS,s,8):
        rest,near=split(rest)
        cut=rest.index("|") if "|" in rest else len(rest)
        push(k,id,bone,ink,M[int(slot)],role,plane,span,pairs(rest[:cut]),pairs(rest[cut+1:]),near)
    for id,bone,ink,slot,role,wall,rest in listed(REVOLVES,s,7):
        rest,near=split(rest)
        turn(k,id,bone,ink,M[int(slot)],role,float(wall)/1000,pairs(rest),near)
    for id,bone,ink,slot,role,path in listed(TUBES,s,6):
        path,near=split(path)
        tube(k,id,bone,ink,M[int(slot)],path,role,near)
    for id,bone,ink,slot,role,bead in listed(RINGS,s,6):
        bead,near=split(bead)
        ring(k,id,bone,ink,M[int(slot)],role,bead[0],near)
    for id,bone,ink,slot,role,box in listed(SLABS,s,6):
        slab(k,id,bone,ink,M[int(slot)],box,role)
    for id,bone,ink,slot,path in listed(ARMS,s,5):
        blade(k,id,bone,ink,M[int(slot)],path)
    for id,bone,ink,slot,ends in listed(STROKES,s,5):
        a,b=pairs(ends.split())
        k.cone(id,bone,SWATCH[ink],a[:3],b[:3],a[3],b[3],z=order(k,bone,[a[:3],b[:3]],max(a[3],b[3])),local=True,material=M[int(slot)])
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
