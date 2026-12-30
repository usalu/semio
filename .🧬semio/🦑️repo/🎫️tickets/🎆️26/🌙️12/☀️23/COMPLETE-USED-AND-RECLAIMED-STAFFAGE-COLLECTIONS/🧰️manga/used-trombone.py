"""🎺️ A slide trombone hangs like a white hook on its black tripod: white brass and white slide tubes with black joints, a black bell mouth, a dent wedge in the flare; behind it lies a toned coffin case with a white lid and a hard diagonal shadow."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-trombone"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["steel-black","rubber-felt","case-ply-tolex","tolex-torn","foam-plush","nickel-steel","aluminium-dull","handle-pvc","brass-lacquer","brass-worn","nickel-silver","chrome-nickel","silver-plate"]
NOTES=text("A slide trombone hangs like a white hook on its black tripod: white tubes with black joints, a black bell mouth, a dent wedge in the flare; behind it lies a toned coffin case with a white lid and a hard diagonal shadow.","Eine Zugposaune hängt wie ein weißer Haken auf ihrem schwarzen Dreibein: weiße Rohre mit schwarzen Verbindungen, ein schwarzer Schalltrichter, ein Beulenkeil im Becher; dahinter liegt ein getönter Sargkoffer mit weißem Deckel und hartem diagonalem Schatten.")
DECISIONS=bilingual_decisions([
["White brass and white outer slide with black sleeves, braces and ferrules; the inner slide is black, so the pulled slide shows its reach; white bell with a black shadow stroke, black inside, black dent wedge over a toned bruise, dark band of bare brass; black stand with a white clamp; toned case with a dark slanted wall, white lid, white closure band, a white torn patch with a black flap on the near wall, a white ragged scuff with two black scratches at the bell end, both in a thin contour, toned sticker ghost and lid scuff.","Weißes Messing und weißer Außenzug mit schwarzen Hülsen, Stegen und Zwingen; der Innenzug ist schwarz, sodass der gezogene Zug seine Länge zeigt; weißer Schallbecher mit schwarzem Schattenstrich, innen schwarz, schwarzer Beulenkeil auf getönter Druckstelle, dunkles Band blanken Messings; schwarzer Ständer mit weißer Klemme; getönter Koffer mit dunkler Schrägwand, weißem Deckel, weißem Schließband, einem weißen Riss mit schwarzem Lappen an der vorderen Wand, einer weißen gezackten Schürfstelle mit zwei schwarzen Kratzern am Becherende, beide mit dünner Kontur, getönter Aufkleberspur und Deckelschramme."],
["All tubes are a black line drawing at true width around the white bell; black closure band with white latches; dent wedge, sticker ghost and lid scuff stay; the tear is one black spot with sharp corners, the scuffed bell end black teeth rising from the black bottom.","Alle Rohre sind eine schwarze Strichzeichnung in wahrer Breite um den weißen Schallbecher; schwarzes Schließband mit weißen Schlössern; Beulenkeil, Aufkleberspur und Deckelschramme bleiben; der Riss ist ein schwarzer Fleck mit scharfen Ecken, das verschrammte Becherende schwarze Zacken, die aus dem schwarzen Boden steigen."],
["Black slide loop, black hook of neck and tuning bow, white bell with one black shadow plane, white case with a black handle and a hard diagonal shadow end.","Schwarze Zugschleife, schwarzer Haken aus Hals und Stimmbogen, weißer Schallbecher mit einer schwarzen Schattenfläche, weißer Koffer mit schwarzem Griff und hartem diagonalem Schattenende."],
["A black sign of slide loop, hook and bell with a white mouth on a black tripod, a white case with a black end.","Ein schwarzes Zeichen aus Zugschleife, Haken und Schallbecher mit weißer Öffnung auf schwarzem Dreibein, ein weißer Koffer mit schwarzem Ende."]],
["True height, slide spacing, bell width and case outline; tubes keep their true width at 1:50 and 1:100 and are 20 and 24 mm wide at 1:200 and 1:500.","Wahre Höhe, Zugabstand, Becherweite und Kofferumriss; die Rohre behalten bei 1:50 und 1:100 ihre wahre Breite und sind bei 1:200 und 1:500 20 und 24 mm breit."],
["The flare keeps its round section, the dent is drawn on it; wing nut thread and case rivets.","Der Becher behält seinen runden Querschnitt, die Beule ist daraufgezeichnet; Schraubengewinde und Kofferniete."])
VOLUME_DECISIONS=DECISIONS
EXTRUSIONS="""
50 case-foot-1 case K 1 body top 0,10 -312,203 -288,203 -288,227 -312,227
50 case-foot-2 case K 1 body top 0,10 -312,393 -288,393 -288,417 -312,417
50 case-foot-3 case K 1 body top 0,10 468,223 492,223 492,247 468,247
50 case-foot-4 case K 1 body top 0,10 468,373 492,373 492,397 468,397
50 case-bottom case K 2 texture top 10,18 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450
50 case-walls case L 2 hollow top 18,140 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450 | -332.5,444 -354,422.5 -354,197.5 -332.5,176 239.6,176 534,215.3 534,404.7 239.6,444
50 case-pad case D 4 texture top 18,30 -332.5,444 -354,422.5 -354,197.5 -332.5,176 239.6,176 534,215.3 534,404.7 239.6,444
50 pad-pressed case L 4 texture top 30,31 -300,236 470,262 470,284 -300,300
50 rest-bell case W 4 body top 30,85 -120,210 -90,210 -90,410 -120,410
50 rest-slide case W 4 body top 30,75 300,225 330,225 330,395 300,395
50 closure-band case W 6 hollow top 140,157 -335.8,452 -362,425.8 -362,194.2 -335.8,168 240,168 542,208.2 542,411.8 240,452 | -332.5,444 -354,422.5 -354,197.5 -332.5,176 239.6,176 534,215.3 534,404.7 239.6,444
50 band-shadow case K 2 texture side 167.5,170 -335,140 240,140 240,128 -335,137
50 slant-shade case D 2 texture top 18,140 244,170.5 538,209.7 538.3,207.2 244.3,168
50 end-shade case K 2 texture ahead 540,542.5 256,18 410,18 410,140 303,140
50 far-shade case K 2 texture top 18,140 -330,450 240,450 538,410.3 538.3,413.3 240.2,453 -330,453
50 latch-1 case W 5 body side 163,170 -270,126 -230,126 -230,158 -236,166 -264,166 -270,158
50 latch-2 case W 5 body side 163,170 160,126 200,126 200,158 194,166 166,166 160,158
50 latch-slot-1 case K 5 texture side 161,163 -256,134 -244,134 -244,152 -256,152
50 latch-slot-2 case K 5 texture side 161,163 174,134 186,134 186,152 174,152
50 hinge-1 case W 5 texture side 453,455 -255,138 -205,138 -205,162 -255,162
50 hinge-2 case W 5 texture side 453,455 115,138 165,138 165,162 115,162
50 handle case K 7 texture top 91,109 -14,137 74,137 81,146 81,170 66,170 66,155 -6,155 -6,170 -21,170 -21,146
50 wall-tear case W 3 body side 168.5,170 30,60 52,84 70,70 92,86 112,62 96,48 106,28 78,34 58,22 46,42
50 end-scuff case W 3 body side 168.5,170 -326,18 -130,18 -150,40 -176,30 -200,58 -228,40 -254,70 -282,46 -306,60 -326,38
50 lid-rim case-lid L 2 hollow top 157,244 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450 | -332.5,444 -354,422.5 -354,197.5 -332.5,176 239.6,176 534,215.3 534,404.7 239.6,444
50 lid-top case-lid W 2 body top 244,250 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450
50 lid-foam case-lid L 4 texture top 222,244 -332.5,444 -354,422.5 -354,197.5 -332.5,176 239.6,176 534,215.3 534,404.7 239.6,444
50 foam-pressed case-lid W 4 texture top 220.5,222 -290,300 460,288 460,322 -290,352
50 foam-shade case-lid K 4 texture top 220.5,222 -332,176 239.6,176 534,215.3 534,226 239,200 -332,188
50 lid-slant-shade case-lid D 2 texture top 157,244 244,170.5 538,209.7 538.3,207.2 244.3,168
50 lid-end-shade case-lid K 2 texture ahead 540,542.5 309,157 410,157 410,244 342,244
50 lid-far-shade case-lid K 2 texture top 157,244 -330,450 240,450 538,410.3 538.3,413.3 240.2,453 -330,453
50 sticker-ghost case-lid L 3 texture top 250,251.5 -35,260 85,260 85,318 62,340 -35,340
50 lid-scuff case-lid L 3 texture top 250,251.5 268,240 302,206 352,224 420,212 505,240 492,300 420,318 382,292 300,316
100 case-bottom case K 2 texture top 0,20 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450
100 case-walls case L 2 hollow top 20,150 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450 | -330,438 -348,420 -348,200 -330,182 239,182 528,220.5 528,399.5 239,438
100 case-pad case D 4 texture top 20,34 -330,438 -348,420 -348,200 -330,182 239,182 528,220.5 528,399.5 239,438
100 rest-bell case W 4 texture top 34,85 -125,200 -85,200 -85,420 -125,420
100 closure-band case K 6 hoop top 139,161 -335.8,453 -363,425.8 -363,194.2 -335.8,167 240,167 543,207.2 543,412.8 240,453 | -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450
100 slant-shade case D 2 texture top 20,139 246,170.8 537,209.6 537.5,205.6 246.5,166.8
100 end-shade case K 2 texture ahead 540,544 250,20 410,20 410,139 302,139
100 far-shade case K 2 texture top 20,139 -330,450 240,450 537,410.4 537.6,414.4 240.3,454 -330,454
100 latch-1 case W 5 texture side 162,167 -272,126 -228,126 -228,172 -272,172
100 latch-2 case W 5 texture side 162,167 158,126 202,126 202,172 158,172
100 handle case K 7 texture top 88,112 -14,136 74,136 84,150 84,170 60,170 60,160 0,160 0,170 -24,170 -24,150
100 wall-tear case K 3 texture side 167,170 26,56 54,86 72,64 114,72 92,46 106,22 60,34
100 end-scuff case K 3 texture side 167,170 -324,20 -130,20 -160,46 -196,28 -236,74 -272,34 -304,62 -324,36
100 lid-rim case-lid L 2 hollow top 150,240 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450 | -330,438 -348,420 -348,200 -330,182 239,182 528,220.5 528,399.5 239,438
100 lid-top case-lid W 2 body top 240,250 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450
100 lid-foam case-lid L 4 texture top 222,240 -330,438 -348,420 -348,200 -330,182 239,182 528,220.5 528,399.5 239,438
100 foam-shade case-lid K 4 texture top 219,222 -330,182 239,182 528,220.5 528,242 239,210 -330,202
100 lid-slant-shade case-lid D 2 texture top 161,240 246,170.8 537,209.6 537.5,205.6 246.5,166.8
100 lid-end-shade case-lid K 2 texture ahead 540,544 311,161 410,161 410,240 345,240
100 lid-far-shade case-lid K 2 texture top 161,240 -330,450 240,450 537,410.4 537.6,414.4 240.3,454 -330,454
100 sticker-ghost case-lid L 3 texture top 250,253 -40,255 90,255 90,318 66,342 -40,342
100 lid-scuff case-lid L 3 texture top 250,253 266,240 304,206 420,212 505,240 490,302 382,294 298,318
200 case-floor case K 2 texture top 0,32 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450
200 case-walls case W 2 hollow top 32,150 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450 | -324,422 -332,414 -332,206 -324,198 238,198 512,234.5 512,385.5 238,422
200 end-shade case K 2 texture ahead 540,548 238,32 408,32 408,150 300,150
200 far-shade case K 2 texture top 32,150 -328,450 240,450 534,410.8 535,418.8 241,458 -328,458
200 handle case K 7 texture top 78,122 -30,140 90,140 90,170 -30,170
200 lid-rim case-lid W 2 hollow top 150,222 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450 | -324,422 -332,414 -332,206 -324,198 238,198 512,234.5 512,385.5 238,422
200 lid-top case-lid W 2 body top 222,250 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450
200 lid-end-shade case-lid K 2 texture ahead 540,548 300,150 408,150 408,222 352,222
200 lid-far-shade case-lid K 2 texture top 150,222 -328,450 240,450 534,410.8 535,418.8 241,458 -328,458
500 case-base case W 2 body top 0,150 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450
500 end-shade case K 2 texture ahead 540,555 210,0 410,0 410,150 210,150
500 lid case-lid W 2 body top 150,250 -335,450 -360,425 -360,195 -335,170 240,170 540,210 540,410 240,450
"""
TUBES="""
50 inner-a slide K 11 texture 74,0,98,6.6 738,0,98,6.6
50 inner-b slide K 11 texture 74,0,0,6.6 738,0,0,6.6
50 lock-nut slide K 10 texture -6,0,0,11.5 22,0,0,11.5
50 receiver slide K 10 texture -6,0,98,9 22,0,98,9
50 barrel-a slide K 10 texture 22,0,98,9.5 78,0,98,9.5
50 barrel-b slide K 10 texture 22,0,0,9.5 78,0,0,9.5
50 inner-brace slide K 10 texture 50,0,9,5.5 50,0,89,5.5
50 outer-a outer-slide W 10 body 0,0,98,7.3 672,0,98,7.3
50 outer-b outer-slide W 10 body 0,0,0,7.3 672,0,0,7.3
50 slide-bow outer-slide W 8 body 672,0,0,7.4 690.75,0,3.73,7.4 706.65,0,14.35,7.4 717.27,0,30.25,7.4 721,0,49,7.4 717.27,0,67.75,7.4 706.65,0,83.65,7.4 690.75,0,94.27,7.4 672,0,98,7.4
50 ferrule-a outer-slide K 10 texture 652,0,98,8.8 682,0,98,8.8
50 ferrule-b outer-slide K 10 texture 652,0,0,8.8 682,0,0,8.8
50 grip-brace outer-slide K 10 texture 22,0,6,5.5 22,0,92,5.5
50 slide-knob outer-slide K 8 texture 726,0,49,6.5 744,0,49,6.5
50 gooseneck bell-section W 8 body 0,0,0,7 -255,0,0,7.2
50 bell-receiver bell-section K 10 texture -34,0,0,9 -6,0,0,9
50 tuning-sleeve-neck bell-section K 10 texture -185,0,0,8.6 -255,0,0,8.6
50 tuning-sleeve-bell bell-section K 10 texture -181,0,125,11.4 -255,0,125,11.4
50 brace-front bell-section K 10 texture -30,0,6,5.5 -30,0,111,5.5
50 brace-rear bell-section K 10 texture -165,0,6,5.5 -165,0,115,5.5
50 tuning-crook tuning-slide W 8 body 100,0,-62.5,7 0,0,-62.5,7.7 -23.9,0,-57.7,7.9 -44.2,0,-44.2,8.05 -57.7,0,-23.9,8.2 -62.5,0,0,8.4 -57.7,0,23.9,8.6 -44.2,0,44.2,8.7 -23.9,0,57.7,8.9 0,0,62.5,9.1 70,0,62.5,9.8
50 tuning-brace tuning-slide K 10 texture -12,0,-56,4 -12,0,55,4
50 shade-bell bell K 8 texture 40,11.8,-11.8,2,2 110,16.2,-16.2,4.5,3 170,22,-22,8,3 215,32,-32,12,3.5 245,45,-45,14,4 262,58,-58,5,4 @.3240,.1040,
50 bell-gleam bell W 8 texture 205,-26,20,3,2 235,-37,28,8,2 258,-52,40,11,2 270,-64,49,4,2 @.2,.05,.55
50 dent-bruise bell-dent D 9 texture -26,4,0,5,3 -10,4,0,21,3 9,4,0,25,3 25,4,0,7,3 @.3242,,.7030
100 inner-a slide K 11 texture 70,0,98,7.5 738,0,98,7.5
100 inner-b slide K 11 texture 70,0,0,7.5 738,0,0,7.5
100 sleeve-a slide K 10 texture -6,0,98,10 78,0,98,10
100 sleeve-b slide K 10 texture -6,0,0,11.5 78,0,0,11.5
100 inner-brace slide K 10 texture 44,0,8,7.5 44,0,90,7.5
100 outer-slide outer-slide K 10 texture 0,0,0,8 672,0,0,8 696.5,0,6.6,8 714.4,0,24.5,8 721,0,49,8 714.4,0,73.5,8 696.5,0,91.4,8 672,0,98,8 0,0,98,8
100 grip-brace outer-slide K 10 texture 24,0,6,7.5 24,0,92,7.5
100 slide-knob outer-slide K 8 texture 726,0,49,8 742,0,49,8
100 gooseneck bell-section K 8 texture 0,0,0,8 -255,0,0,8.2
100 brace-front bell-section K 10 texture -30,0,6,7.5 -30,0,111,7.5
100 brace-rear bell-section K 10 texture -165,0,6,7.5 -165,0,115,7.5
100 tuning-crook tuning-slide K 8 texture 70,0,-62.5,8.2 0,0,-62.5,8.8 -31.2,0,-54.1,9.1 -54.1,0,-31.2,9.4 -62.5,0,0,9.7 -54.1,0,31.2,10 -31.2,0,54.1,10.3 0,0,62.5,10.6 70,0,62.5,11.2
100 bell-stem bell K 8 texture -185,0,0,11.2 -60,0,0,14
100 shade-bell bell K 8 texture 60,13.5,-13.5,3,3 150,20,-20,10,4 215,32,-32,14,5 268,64,-64,11,5 @.3240,.1040,
100 bell-gleam bell W 8 texture 205,-25,19,6,3 245,-41,32,14,3 268,-60,46,8,3 @.2,.05,.55
200 inner-a slide K 11 texture 60,0,98,8 738,0,98,8
200 inner-b slide K 11 texture 60,0,0,8 738,0,0,8
200 sleeve-a slide K 10 texture -6,0,98,13.5 78,0,98,13.5
200 sleeve-b slide K 10 texture -6,0,0,13.5 78,0,0,13.5
200 inner-brace slide K 10 texture 36,0,8,11 36,0,90,11
200 outer-slide outer-slide K 10 texture 0,0,0,10 672,0,0,10 696.5,0,6.6,10 714.4,0,24.5,10 721,0,49,10 714.4,0,73.5,10 696.5,0,91.4,10 672,0,98,10 0,0,98,10
200 neck-and-bow bell-section K 8 texture 0,0,0,10 -255,0,0,10.2 -286.2,0,8.4,10.4 -309.1,0,31.2,10.5 -317.5,0,62.5,10.7 -309.1,0,93.8,10.8 -286.2,0,116.6,11 -255,0,125,11 -185,0,125,11.5 100,0,125,21
200 shade-bell bell K 8 texture 130,20,-20,8,5 215,34,-34,20,7 268,64,-64,16,7 @.3240,.1040,
500 inner-a slide K 11 detail -6,0,98,9.5 738,0,98,9.5
500 inner-b slide K 11 detail -6,0,0,9.5 738,0,0,9.5
500 inner-brace slide K 10 detail 30,0,5,12 30,0,93,12
500 outer-slide outer-slide K 10 detail 0,0,0,12 672,0,0,12 696.5,0,6.6,12 714.4,0,24.5,12 721,0,49,12 714.4,0,73.5,12 696.5,0,91.4,12 672,0,98,12 0,0,98,12
500 neck-and-bow bell-section K 8 detail 0,0,0,13 -255,0,0,13 -286.2,0,8.4,13 -309.1,0,31.2,13 -317.5,0,62.5,13 -309.1,0,93.8,13 -286.2,0,116.6,13 -255,0,125,13 -185,0,125,13
"""
REVOLVES="""
50 peg-tube stand-peg K 0 texture 0 -180,9.5 145,9.5
50 bell-cone stand-peg K 1 texture 0 138,18 150,37 182,27 200,17 318,11 322,8 @,,.59
50 hub stand K 0 texture 0 150,21 195,21
50 mast stand K 0 texture 0 195,12.5 485,12.5
50 clamp stand W 0 body 0 485,17 515,17
50 leg-1 leg-1 K 0 texture 0 0,8 279.1,8
50 leg-2 leg-2 K 0 texture 0 0,8 279.1,8
50 leg-3 leg-3 K 0 texture 0 0,8 279.1,8
50 foot-1 leg-1 K 1 texture 0 269.1,10.5 299.1,10.5
50 foot-2 leg-2 K 1 texture 0 269.1,10.5 299.1,10.5
50 foot-3 leg-3 K 1 texture 0 269.1,10.5 299.1,10.5
50 mouthpiece mouthpiece W 12 body 5 0,5.6 30,6.2 45,7.5 60,15 74,19.5 80,19
50 mouthpiece-cup mouthpiece K 12 texture 0 62,10 64,10 @,,.9175
50 bell bell W 8 body 1.5 -185,10.5 -65,13.5 25,17.2 95,22 145,27.8 180,34.5 205,42 220,48.5 235,57.5 247,67 257,77 265,87 271,96 275,102 277,103.5 @,,.70
50 bell-inside bell K 8 texture 2 -40,12.5 25,15.4 95,20.2 145,26 180,32.7 205,40.2 220,46.7 235,55.7 247,65.2 257,75.2 265,85.2 271,94.2 274.5,99.5 @,,.60
50 bell-seam bell K 8 texture 1 203,42.8 208,44.6 @.3238,.1038,.701
50 stem-wear bell D 9 body 1 -75,14.4 -45,15.4 -15,16.7 @.3238,.1038,.701
100 peg-tube stand-peg K 0 texture 0 -150,10 150,10
100 bell-cone stand-peg K 1 texture 0 138,19 150,36 182,26 200,16 320,11 @,,.59
100 mast stand K 0 texture 0 150,21 195,21 195,13 485,13 485,18 515,18
100 leg-1 leg-1 K 0 texture 0 0,8.5 269.1,8.5 269.1,10.5 299.1,10.5
100 leg-2 leg-2 K 0 texture 0 0,8.5 269.1,8.5 269.1,10.5 299.1,10.5
100 leg-3 leg-3 K 0 texture 0 0,8.5 269.1,8.5 269.1,10.5 299.1,10.5
100 mouthpiece mouthpiece K 12 texture 0 0,7.5 45,8 62,16 80,19.5
100 bell bell W 8 body 2.5 -65,14 25,17.2 95,22 145,27.8 180,34.5 205,42 235,57.5 257,77 271,96 277,103.5 @,,.70
100 bell-inside bell K 8 texture 2 25,14 95,18.8 145,24.6 205,38.8 235,54.3 257,73.8 271,92.8 274.5,98 @,,.60
200 post stand K 0 texture 0 150,22 195,22 195,15 640,15
200 bell-cone stand-peg K 1 texture 0 138,18 150,34 184,24 210,13 318,11 @,,.59
200 leg-1 leg-1 K 0 texture 0 0,10 299.1,10
200 leg-2 leg-2 K 0 texture 0 0,10 299.1,10
200 leg-3 leg-3 K 0 texture 0 0,10 299.1,10
200 mouthpiece mouthpiece K 12 texture 0 0,15 50,15 66,19.5 80,19.5
200 bell bell W 8 body 3 90,21.6 145,27.8 205,42 245,65 268,92 277,103.6 @,,.70
200 bell-inside bell K 8 texture 2 100,18.5 145,24 205,38 245,61 268,88 273,96 @,,.60
500 post stand K 0 detail 0 150,20 640,20 650,34 690,25 790,18
500 leg-1 leg-1 K 0 detail 0 0,15 299.1,15
500 leg-2 leg-2 K 0 detail 0 0,15 299.1,15
500 leg-3 leg-3 K 0 detail 0 0,15 299.1,15
500 mouthpiece mouthpiece K 12 texture 0 10,13 40,13 62,21 80,21
500 bell bell K 8 detail 6 -195,13 25,19 145,30 215,50 255,80 277,103.6
500 bell-inside bell W 8 texture 4 185,32 215,43 255,73 274,94 @,,.60
"""
MOUTHS="""
50 bell-mouth bell K 8 texture 0 277.6,98 278.6,98 @,,.585
100 bell-mouth bell K 8 texture 0 277.6,97 278.6,97 @,,.585
200 bell-mouth bell K 8 texture 0 277.8,92 278.8,92 @,,.585
500 bell-mouth bell W 8 texture 0 278,84 279,84 @,,.585
"""
STROKES="""
50 clamp-screw stand K 0 500,16,0,5.5 500,44,0,5.5
50 key-lever water-key K 10 -16,0,0,2.6 18,0,0,2.6
50 key-cup water-key K 10 16,0,0,4.4 16,6,0,4.4
50 neck-wear bell-section K 9 -150,4,-4,1 -72,4,-4,4.6
50 dent-wedge bell-dent K 9 -16,6,-12,6.5 18,6,10,.5 @.3246,,.7032
50 dent-crease bell-dent K 9 4,6,-18,3.5 24,6,-4,.5 @.3246,,.7032
50 tear-flap case K 3 412,66,-141,5 458,40,-141,.5
50 scuff-scratch-a case K 3 60,24,-141,5.5 84,58,-141,.5
50 scuff-scratch-b case K 3 92,24,-141,5.5 120,64,-141,.5
50 lid-scratch-a case-lid K 3 150,102,-272,5 206,102,-192,.5
50 lid-scratch-b case-lid K 3 182,102,-266,4 228,102,-200,.5
50 foot-scratch case-lid K 3 640,102,-214,4 690,102,-150,.5
100 dent-wedge bell-dent K 9 -20,8,-16,13 20,7,14,2 @.3246,,.7032
100 lid-scratch case-lid K 3 150,104,-276,10 214,104,-186,1
"""
BENDS={"slide-bow":((672,0,49),49,7.4,(0,0,-1),(("y",90),)),"tuning-crook":((0,0,0),62.5,8.4,(0,0,1),())}
SIDES=(("back",(0,1,2,3)),("near",(3,4)),("slant",(4,5)),("end",(5,6)),("far-slant",(6,7)),("far",(7,0)))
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
    """🔖️ The stations of a row and its typed places in elevation, front and plan, where it has them."""
    cells=cells.split()
    return (cells[:-1],[float(v) if v else None for v in cells[-1][1:].split(",")]) if cells[-1][0]=="@" else (cells,(None,)*3)
def settled(depth,near):
    return [d if n is None else n for d,n in zip(depth,near)]
def thin(k,s,id,ink,slot):
    """🪡️ White tubes, clamp, band, latches, the torn and scuffed tolex and the whole 1:200 keep a contour of 0.1 mm, so the pen never drowns them."""
    if k.a and s!="500" and ink!="K" and (s=="200" or slot in (0,3,5,6) or slot>7):
        for shapes in k.a.views.values():
            for shape in shapes:
                if (shape["id"]==id or shape["id"].startswith(id+"-")) and shape["role"]=="body":
                    shape["penMm"]=.1
def placed(k,id,bone,ink,role,points,solid,depth):
    """🧭️ One flat outline in the frame of its bone that the drawing pushes or turns, so it stands right in every view and pose."""
    if k.a:
        for view,z in zip(("elevation","front","plan"),depth):
            k.a.views[view].append({"kind":"poly","id":id,"bone":bone,"role":role,"z":round(z,5),"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],"points":[[round(v,5) for v in p] for p in points],"closed":True,"solid":solid})
def order(k,bone,points,reach):
    """🎚️ The paint order of a part typed in the frame of its bone: nearest to each view in grounded rest-pose metres."""
    world=[k.W(bone,p) for p in points]
    return tuple(max(sign*p[axis] for p in world)+reach for axis,sign in ((2,-1),(0,1),(1,1)))
def push(k,id,bone,ink,material,role,plane,span,points,hole):
    """🔪️ A sharp outline in millimetres of the rest pose: `side` (x, y) between two z, `top` (x, z) between two y, `ahead` (z, y) between two x. A `hollow` (contoured) or `hoop` (black) ring is one solid with a hole, drawn wall by wall."""
    a,b=(float(v)/1000 for v in span.split(","))
    ring=role in ("hollow","hoop")
    role={"hollow":"body","hoop":"texture"}.get(role,role)
    spot={"side":lambda p,h:(p[0],p[1],h),"top":lambda p,h:(p[0],h,p[1]),"ahead":lambda p,h:(h,p[1],p[0])}[plane]
    turned=lambda loop:clockwise({"side":loop,"top":[(z,x) for x,z in loop],"ahead":[(y,z) for z,y in loop]}[plane])
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],{"ahead":"front"}.get(plane,plane),turned(points),a,b,material=material,role=role,**({"holes":[turned(hole)]} if hole else {}))
    axis={"ahead":0,"top":1,"side":2}[plane]
    ends=[a,b] if plane=="side" else sorted(k.local(bone,spot((0,0),h))[axis] for h in (a,b))
    loops=[(f"{id}-{name}",[points[i] for i in at]+[hole[i] for i in at[::-1]]) for name,at in SIDES] if ring else [(id,points)]
    for name,loop in loops:
        corners=[spot(p,h) for p in loop for h in (a,b)]
        flat=[k.local(bone,spot(p,a)) for p in loop]
        placed(k,name,bone,ink,role,[tuple(v for i,v in enumerate(p) if i!=axis) for p in flat],{"kind":"extruded","sweep":"uvw"[axis],"z0":ends[0],"z1":ends[1]},[max(-c[2] for c in corners),max(c[0] for c in corners),max(c[1] for c in corners)])
def turn(k,id,bone,ink,material,role,wall,rows,near):
    """🏺️ A turned part, along and across the first axis of its bone in millimetres; with a wall it is an open shell."""
    frame=k.frames[bone]
    low,high=rows[0][0],rows[-1][0]
    solid=[(low,0),*rows,(high,0)]
    if k.m:
        inner=[(u,r-wall) for u,r in rows[::-1]]
        k.rev(id,bone,SWATCH[ink],k.W(bone,(0,0,0)),frame["u"],[*rows,*inner,rows[0]] if wall else solid,material=material,role=role)
    depth=[max(v) for v in zip(*(order(k,bone,[(u,0,0)],0) for u in (low,high)))]
    across=max(r for _,r in rows)
    depth=[d+across*math.sqrt(max(0,1-frame["u"][axis]**2)) for d,axis in zip(depth,(2,0,1))]
    placed(k,id,bone,ink,role,solid,{"kind":"revolved","axisBone":bone,"axis":"u","axisX":0,"axisZ":0,"mirror":True},settled(depth,near))
def smooth(k,id,bone,ink,material,rows):
    """🌀️ The solid of a white tube without facet lines: a straight one is turned about its own line, a bow is a ring section swept half a turn about its centre."""
    if id in BENDS:
        centre,reach,r,axis,rot=BENDS[id]
        ring=[(round(r*math.cos(math.tau*i/16)/1000,5),round((reach+r*math.sin(math.tau*i/16))/1000,5)) for i in range(16)]
        k.m.put(id,bone,SWATCH[ink],"revolve",{"profile":[list(q) for q in [*ring,ring[0]]],"axis":list(axis),"origin":[0,0,0],"sweepRad":round(math.pi,5)},centre=k.W(bone,tuple(v/1000 for v in centre)),rot=rot,role="body",material=material)
        return
    (u,v,w,r),(end,_,_,last)=rows
    low,high=sorted(((u,r),(end,last)))
    k.rev(id,bone,SWATCH[ink],k.W(bone,(0,v,w)),k.frames[bone]["u"],[(low[0],0),low,high,(high[0],0)],material=material)
def tube(k,id,bone,ink,material,path,role,near):
    """➰️ A bent tube typed in the frame of its bone in millimetres: per station u, v, w and the radius, or the half width and half height of a flat band. Every section is turned into the mitre of its bend, so a tube that turns back never twists."""
    if k.m and role=="body" and ink=="W":
        smooth(k,id,bone,ink,material,pairs(path))
        return
    rows=pairs(path)
    depth=settled(order(k,bone,[r[:3] for r in rows],max(r[-1] for r in rows)),near)
    if len(rows)<3 or any(r[1] for r in rows):
        k.limb(id,bone,SWATCH[ink],[(r[0],r[1],r[2],r[3],r[-1],2) for r in rows],e=2,z=depth,role=role,material=material,turn=False)
        return
    headings=[math.atan2(q[2]-p[2],q[0]-p[0]) for p,q in zip(rows,rows[1:])]
    frame,drawn,carved=k.frames[bone],[],[]
    for r,before,after in zip(rows,headings[:1]+headings,headings+headings[-1:]):
        half=math.remainder(after-before,math.tau)/2
        c,n=math.cos(before+half),math.sin(before+half)
        axes=((0,1,0),(-n,0,c),(c,0,n))
        size={"rx":r[3],"ry":round(r[3]/math.cos(half),5),"exponent":2}
        drawn.append({"at":[round(v,5) for v in r[:3]],**size,"rotation":_quat([[a[i] for a in axes] for i in range(3)])})
        carved.append({"at":list(k.W(bone,r[:3])),**size,"rotation":_quat([[sum(frame["uvw"[j]][i]*a[j] for j in range(3)) for a in axes] for i in range(3)])})
    if k.m:
        k.m.put(id,bone,SWATCH[ink],"loft",{"sections":carved,"capStart":True,"capEnd":True},role=role,material=material)
    k._shape(depth,id,bone,SWATCH[ink],role,None,drawn)
def figure(k,s):
    """🗂️ One row per part and scale; a bell mouth is drawn in 2D only, where the closed outline of the bell would hide its open inside."""
    for id,bone,ink,slot,role,plane,span,rest in listed(EXTRUSIONS,s,8):
        rest=rest.split()
        cut=rest.index("|") if "|" in rest else len(rest)
        push(k,id,bone,ink,M[int(slot)],role,plane,span,pairs(rest[:cut]),pairs(rest[cut+1:]))
        thin(k,s,id,ink,int(slot))
    for id,bone,ink,slot,role,wall,rest in listed(REVOLVES if k.m else REVOLVES+MOUTHS.lstrip(),s,7):
        rest,near=split(rest)
        turn(k,id,bone,ink,M[int(slot)],role,float(wall)/1000,pairs(rest),near)
        thin(k,s,id,ink,int(slot))
    for id,bone,ink,slot,role,path in listed(TUBES,s,6):
        path,near=split(path)
        tube(k,id,bone,ink,M[int(slot)],path,role,near)
        thin(k,s,id,ink,int(slot))
    for id,bone,ink,slot,ends in listed(STROKES,s,5):
        ends,near=split(ends)
        a,b=pairs(ends)
        k.cone(id,bone,SWATCH[ink],a[:3],b[:3],a[3],b[3],z=settled(order(k,bone,[a[:3],b[:3]],max(a[3],b[3])),near),local=True,material=M[int(slot)])
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
