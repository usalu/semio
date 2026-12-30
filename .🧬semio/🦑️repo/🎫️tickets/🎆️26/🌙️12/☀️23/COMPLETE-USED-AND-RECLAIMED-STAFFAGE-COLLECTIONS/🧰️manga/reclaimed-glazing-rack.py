"""🪟️ Nine reclaimed insulating glass units stand strapped on both sides of a black steel A, seal lines black between white panes, a tenth leans loose in front as one black pane with a white rim and glint, and its fresh timber frame lies ahead of the rack."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-glazing-rack"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["float-glass","edge-seal","sealant-remnant","rack-steel","epdm-rubber","strap-polyester","frame-timber","setting-block"]
NOTES=text("Nine reclaimed insulating glass units stand strapped on both sides of a black steel A, a tenth leans loose in front as one black pane with a white rim and glint, and its fresh timber frame lies ahead of the rack.","Neun gebrauchte Isolierglasscheiben stehen verzurrt beiderseits eines schwarzen Stahl-A, eine zehnte lehnt lose davor als schwarze Scheibe mit weißem Rand und Glanzlicht, und ihr neuer Holzrahmen liegt vor dem Bock.")
DECISIONS=bilingual_decisions([["White packs with one black seal line per unit, black panes inside white rims with diagonal glints, toned inner faces; black steel with white edge lights, rust and chips; white straps; on the loose pane a suction ring, scratches, the ghost of a label and black silicone shreds; white timber frame with a black rebate.","Weiße Pakete mit einer schwarzen Dichtlinie je Scheibe, schwarze Scheiben in weißem Rand mit schrägen Glanzlichtern, getönte Innenseiten; schwarzer Stahl mit weißen Kantenlichtern, Rost und Abplatzern; weiße Gurte; auf der losen Scheibe ein Saugerring, Kratzer, der Schatten eines Etiketts und schwarze Silikonreste; weißer Holzrahmen mit schwarzem Falz."],["White packs with one seal line in front and two behind, black panes with one glint each, white straps on black posts, silicone as two black shreds, frame with a black rebate line.","Weiße Pakete mit einer Dichtlinie vorn und zwei hinten, schwarze Scheiben mit je einem Glanzlicht, weiße Gurte auf schwarzen Pfosten, Silikon als zwei schwarze Fetzen, Rahmen mit schwarzer Falzlinie."],["White glass slabs against a black A, black panes in white rims with one glint, straps black across the glass edge and white across the pane, plain white frame ring.","Weiße Glasblöcke an einem schwarzen A, schwarze Scheiben in weißem Rand mit einem Glanzlicht, Gurte schwarz über der Glaskante und weiß über der Scheibe, schlichter weißer Rahmenring."],["A sign: a black A between two white glass slabs, a black pane with a white rim, a black frame ring on the ground.","Ein Zeichen: ein schwarzes A zwischen zwei weißen Glasblöcken, eine schwarze Scheibe mit weißem Rand, ein schwarzer Rahmenring am Boden."]],["True units 1200 by 2000 by 24 mm leaning 5 degrees, rack 1100 by 1250 mm, frame 1360 by 2160 mm; seal lines 10 mm instead of 16 so that the panes stay white, in the 1:50 body one line in front and two behind; at 1:500 posts 75 mm, frame members 80 mm and the packs grow inwards.","Wahre Scheiben 1200 mal 2000 mal 24 mm, 5 Grad geneigt, Bock 1100 mal 1250 mm, Rahmen 1360 mal 2160 mm; Dichtlinien 10 statt 16 mm, damit die Scheiben weiß bleiben, im Körper 1:50 eine Linie vorn und zwei hinten; in 1:500 Pfosten 75 mm, Rahmenhölzer 80 mm, die Pakete wachsen nach innen."],["Ratchets, hollow tubes, single panes and foam sheets; coarser than 1:50 the suction ring, scratches, label, rust, wood grain and setting blocks; from 1:200 rails, mid ties, seal lines and rebate; at 1:500 straps, tubes and glints.","Ratschen, Hohlprofile, Einzelscheiben und Schaumlagen; gröber als 1:50 Saugerring, Kratzer, Etikett, Rost, Maserung und Klötze; ab 1:200 Riegel, mittlere Querstäbe, Dichtlinien und Falz; in 1:500 Gurte, Rohre und Glanzlichter."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50/100/200 base-tube rack K z/12 3 550,30,-575,30,30 550,30,575,30,30
50/100/200 top-tube rack K z/12 3 550,1915,-575,25,25 550,1915,575,25,25
50/100/200 head-tie-right rack K x/12 3 358,1915,-600,25,25 742,1915,-600,25,25
50/100/200 head-tie-left rack K x/12 3 358,1915,600,25,25 742,1915,600,25,25
50/100 mid-tie-right rack K x/12 3 284,1068,-600,25,25 816,1068,-600,25,25
50/100 mid-tie-left rack K x/12 3 284,1068,600,25,25 816,1068,600,25,25
50 mid-tie-light rack W x/12 3 330,1080,-626,5,1 700,1080,-626,1,1
"""
LEANS="""
50/100/200 post-front-right rack@pack-front K u 3 -55,-40,-600,25,25 1800,-40,-600,25,25
50/100/200 post-front-left rack@pack-front K u 3 -55,-40,600,25,25 1800,-40,600,25,25
50/100/200 post-back-right rack@pack-back K u 3 -55,-40,-600,25,25 1800,-40,-600,25,25
50/100/200 post-back-left rack@pack-back K u 3 -55,-40,600,25,25 1800,-40,600,25,25
50/100 post-rubber-front-right rack@pack-front K u 4 0,-7.5,-600,7.5,25 1800,-7.5,-600,7.5,25
50/100 post-rubber-front-left rack@pack-front K u 4 0,-7.5,600,7.5,25 1800,-7.5,600,7.5,25
50/100 post-rubber-back-right rack@pack-back K u 4 0,-7.5,-600,7.5,25 1800,-7.5,-600,7.5,25
50/100 post-rubber-back-left rack@pack-back K u 4 0,-7.5,600,7.5,25 1800,-7.5,600,7.5,25
50 post-light-front rack@pack-front W u 3 840,-46,-626,5,1 1380,-46,-626,2,1
50 post-light-front-low rack@pack-front W u 3 90,-46,-626,5,1 690,-46,-626,2,1
50 post-light-back rack@pack-back W u 3 840,-34,-626,5,1 1380,-34,-626,2,1
50 post-light-back-low rack@pack-back W u 3 90,-34,-626,5,1 690,-34,-626,2,1
100 post-light-front rack@pack-front W u 3 90,-42,-627,10,2 690,-42,-627,4,2
100 post-light-back rack@pack-back W u 3 90,-38,-627,10,2 690,-38,-627,4,2
50 seat-front rack@pack-front W w 3 -40,60,-625,25,75 -40,60,625,25,75
50 seat-back rack@pack-back W w 3 -40,60,-625,25,75 -40,60,625,25,75
100 seat-front rack@pack-front W w 3 -40,60,-625,28,75 -40,60,625,28,75
100 seat-back rack@pack-back W w 3 -40,60,-625,28,75 -40,60,625,28,75
200 seat-front rack@pack-front K w 3 -32,60,-625,32,75 -32,60,625,32,75
200 seat-back rack@pack-back K w 3 -32,60,-625,32,75 -32,60,625,32,75
500 seat-front rack@pack-front K w 3 -37,60,-625,37,75 -37,60,625,37,75
500 seat-back rack@pack-back K w 3 -37,60,-625,37,75 -37,60,625,37,75
50/100 seat-rubber-front rack@pack-front K w 4 -7.5,60,-625,7.5,75 -7.5,60,625,7.5,75
50/100 seat-rubber-back rack@pack-back K w 4 -7.5,60,-625,7.5,75 -7.5,60,625,7.5,75
50/100 rail-low-front rack@pack-front K w 3 500,-28,-575,20,27 500,-28,575,20,27
50/100 rail-high-front rack@pack-front K w 3 1500,-28,-575,20,27 1500,-28,575,20,27
50/100 rail-low-back rack@pack-back K w 3 500,-28,-575,20,27 500,-28,575,20,27
50/100 rail-high-back rack@pack-back K w 3 1500,-28,-575,20,27 1500,-28,575,20,27
50 pack-front-glass pack-front W u 0 0,50,0,50,600 2000,50,0,50,600
50 pack-front-seal-1 pack-front K u 1 0,10,0,5,603 2003,10,0,5,603
50 pack-front-seal-2 pack-front K u 1 0,37,0,5,603 2003,37,0,5,603
50 pack-front-seal-3 pack-front K u 1 0,63,0,5,603 2003,63,0,5,603
50 pack-front-seal-4 pack-front K u 1 0,90,0,5,603 2003,90,0,5,603
50 pack-front-line pack-front K u 1 0,50,0,.5,603 2003,50,0,.5,603
50 pack-front-pane pack-front K u 0 36,101,0,1,564 1964,101,0,1,564
50 pack-front-inside pack-front L u 0 36,-1,0,1,564 1964,-1,0,1,564
50 pack-front-glint pack-front W u 0 820,103,-80,1,50 1400,103,300,1,50
50 pack-back-glass pack-back W u 0 0,64,0,64,600 2000,64,0,64,600
50 pack-back-seal-1 pack-back K u 1 0,10,0,5,603 2003,10,0,5,603
50 pack-back-seal-2 pack-back K u 1 0,37,0,5,603 2003,37,0,5,603
50 pack-back-seal-3 pack-back K u 1 0,64,0,5,603 2003,64,0,5,603
50 pack-back-seal-4 pack-back K u 1 0,91,0,5,603 2003,91,0,5,603
50 pack-back-seal-5 pack-back K u 1 0,118,0,5,603 2003,118,0,5,603
50 pack-back-line-1 pack-back K u 1 0,43,0,.5,603 2003,43,0,.5,603
50 pack-back-line-2 pack-back K u 1 0,86,0,.5,603 2003,86,0,.5,603
50 pack-back-pane pack-back K u 0 36,129,0,1,564 1964,129,0,1,564
50 pack-back-inside pack-back L u 0 36,-1,0,1,564 1964,-1,0,1,564
50 pack-back-glint-1 pack-back W u 0 820,131,120,1,50 1400,131,-260,1,50
50 pack-back-glint-2 pack-back W u 0 1520,131,-120,1,14 1880,131,-356,1,14
100 pack-front-glass pack-front W u 0 0,48,0,48,600 2000,48,0,48,600
100 pack-front-seal pack-front K u 1 0,50,0,10,605 2005,50,0,10,605
100 pack-front-pane pack-front K u 0 55,99,0,3,545 1945,99,0,3,545
100 pack-front-inside pack-front L u 0 55,-2,0,2,545 1945,-2,0,2,545
100 pack-front-glint pack-front W u 0 830,103,-80,1,55 1390,103,290,1,55
100 pack-back-glass pack-back W u 0 0,64,0,64,600 2000,64,0,64,600
100 pack-back-seal-1 pack-back K u 1 0,43,0,10,605 2005,43,0,10,605
100 pack-back-seal-2 pack-back K u 1 0,85,0,10,605 2005,85,0,10,605
100 pack-back-pane pack-back K u 0 55,131,0,3,545 1945,131,0,3,545
100 pack-back-inside pack-back L u 0 55,-2,0,2,545 1945,-2,0,2,545
100 pack-back-glint pack-back W u 0 830,135,120,1,55 1390,135,-250,1,55
200 pack-front-glass pack-front W u 0 0,46,0,46,600 2000,46,0,46,600
200 pack-front-pane pack-front K u 0 90,97,0,5,510 1910,97,0,5,510
200 pack-back-glass pack-back W u 0 0,62,0,62,600 2000,62,0,62,600
200 pack-back-pane pack-back K u 0 90,129,0,5,510 1910,129,0,5,510
500 pack-front-glass pack-front W u 0 0,18,0,64,600 2000,18,0,64,600
500 pack-front-pane pack-front K u 0 150,92,0,10,450 1850,92,0,10,450
500 pack-back-glass pack-back W u 0 0,32,0,80,600 2000,32,0,80,600
500 pack-back-pane pack-back K u 0 150,121,0,9,450 1850,121,0,9,450
50 strap-front-low-right strap-front W u 5 725,18,-627,87,2 775,18,-627,87,2
50 strap-front-low-left strap-front W u 5 725,18,627,87,2 775,18,627,87,2
50 strap-front-low-face strap-front W w 5 750,103.5,-625,25,1.5 750,103.5,625,25,1.5
50 strap-front-low-inside strap-front W w 5 750,-67,-625,25,2 750,-67,625,25,2
50 strap-front-high-right strap-front W u 5 1425,18,-627,87,2 1475,18,-627,87,2
50 strap-front-high-left strap-front W u 5 1425,18,627,87,2 1475,18,627,87,2
50 strap-front-high-face strap-front W w 5 1450,103.5,-625,25,1.5 1450,103.5,625,25,1.5
50 strap-front-high-inside strap-front W w 5 1450,-67,-625,25,2 1450,-67,625,25,2
50 strap-back-low-right strap-back W u 5 725,32,-627,101,2 775,32,-627,101,2
50 strap-back-low-left strap-back W u 5 725,32,627,101,2 775,32,627,101,2
50 strap-back-low-face strap-back W w 5 750,132,-625,25,2 750,132,625,25,2
50 strap-back-low-inside strap-back W w 5 750,-67,-625,25,2 750,-67,625,25,2
50 strap-back-high-right strap-back W u 5 1425,32,-627,101,2 1475,32,-627,101,2
50 strap-back-high-left strap-back W u 5 1425,32,627,101,2 1475,32,627,101,2
50 strap-back-high-face strap-back W w 5 1450,132,-625,25,2 1450,132,625,25,2
50 strap-back-high-inside strap-back W w 5 1450,-67,-625,25,2 1450,-67,625,25,2
100 strap-front-low-right strap-front W u 5 722,18,-628,87,3 778,18,-628,87,3
100 strap-front-low-left strap-front W u 5 722,18,628,87,3 778,18,628,87,3
100 strap-front-low-face strap-front W w 5 750,103.5,-625,28,1.5 750,103.5,625,28,1.5
100 strap-front-high-right strap-front W u 5 1422,18,-628,87,3 1478,18,-628,87,3
100 strap-front-high-left strap-front W u 5 1422,18,628,87,3 1478,18,628,87,3
100 strap-front-high-face strap-front W w 5 1450,103.5,-625,28,1.5 1450,103.5,625,28,1.5
100 strap-back-low-right strap-back W u 5 722,34,-628,103,3 778,34,-628,103,3
100 strap-back-low-left strap-back W u 5 722,34,628,103,3 778,34,628,103,3
100 strap-back-low-face strap-back W w 5 750,135.5,-625,28,1.5 750,135.5,625,28,1.5
100 strap-back-high-right strap-back W u 5 1422,34,-628,103,3 1478,34,-628,103,3
100 strap-back-high-left strap-back W u 5 1422,34,628,103,3 1478,34,628,103,3
100 strap-back-high-face strap-back W w 5 1450,135.5,-625,28,1.5 1450,135.5,625,28,1.5
200 strap-front-low-right strap-front K u 5 725,32,-606,72,6 775,32,-606,72,6
200 strap-front-low-left strap-front K u 5 725,32,606,72,6 775,32,606,72,6
200 strap-front-low-face strap-front W w 5 750,103,-510,25,2 750,103,510,25,2
200 strap-front-high-right strap-front K u 5 1425,32,-606,72,6 1475,32,-606,72,6
200 strap-front-high-left strap-front K u 5 1425,32,606,72,6 1475,32,606,72,6
200 strap-front-high-face strap-front W w 5 1450,103,-510,25,2 1450,103,510,25,2
200 strap-back-low-right strap-back K u 5 725,47,-606,87,6 775,47,-606,87,6
200 strap-back-low-left strap-back K u 5 725,47,606,87,6 775,47,606,87,6
200 strap-back-low-face strap-back W w 5 750,136,-510,25,3 750,136,510,25,3
200 strap-back-high-right strap-back K u 5 1425,47,-606,87,6 1475,47,-606,87,6
200 strap-back-high-left strap-back K u 5 1425,47,606,87,6 1475,47,606,87,6
200 strap-back-high-face strap-back W w 5 1450,136,-510,25,3 1450,136,510,25,3
50/100 unit-body unit K u 1 0,13.5,0,10.5,600 2000,13.5,0,10.5,600
200 unit-body unit K u 1 0,15,0,9,600 2000,15,0,9,600
500 unit-body unit K u 1 0,16,0,8,600 2000,16,0,8,600
50/100 unit-back-rim unit W u 0 0,2,0,1,600 2000,2,0,1,600
50 unit-back-pane unit K u 0 36,.5,0,.5,564 1964,.5,0,.5,564
100 unit-back-pane unit K u 0 55,.5,0,.5,545 1945,.5,0,.5,545
200 unit-back-rim unit W u 0 0,4,0,2,600 2000,4,0,2,600
200 unit-back-pane unit K u 0 90,.5,0,1.5,510 1910,.5,0,1.5,510
500 unit-back-rim unit W u 0 0,4,0,4,600 2000,4,0,4,600
500 unit-back-pane unit K u 0 150,-1,0,1,450 1850,-1,0,1,450
50 unit-rim unit W u 0 0,24,0,2,600 2000,24,0,2,600
50 unit-pane unit K u 0 36,27,0,1,564 1964,27,0,1,564
50 unit-glint-1 unit W u 0 1000,29,-250,1,62 1880,29,330,1,62
50 unit-glint-2 unit W u 0 1000,29,-130,1,14 1880,29,450,1,14
50 unit-glint-3 unit W u 0 230,29,210,1,8 640,29,480,1,30
50 unit-back-glint unit W u 0 900,-.75,200,.75,60 1700,-.75,-300,.75,60
50 unit-scratch-1 unit W u 2 840,29,90,1,1 1010,29,250,1,6
50 unit-scratch-2 unit W u 2 800,29,130,1,1 970,29,290,1,6
50 unit-scratch-3 unit W u 2 780,29,180,1,1 900,29,295,1,5
50 unit-label-ghost unit L u 2 100,29,-440,1,60 180,29,-440,1,60
50 unit-silicone-1 unit K u 2 350,30,-583,4,5 720,30,-583,4,9
50 unit-silicone-2 unit K u 2 760,30,-583,4,9 1130,30,-581,4,5
50 unit-silicone-3 unit K u 2 1190,30,-582,4,8 1550,30,-583,4,3
50 unit-silicone-top-1 unit K w 2 1984,30,-500,8,4 1982,30,-240,5,4
50 unit-silicone-top-2 unit K w 2 1983,30,-190,5,4 1984,30,100,8,4
100 unit-rim unit W u 0 0,23,0,3,600 2000,23,0,3,600
100 unit-pane unit K u 0 55,28,0,2,545 1945,28,0,2,545
100 unit-glint-1 unit W u 0 1000,31,-240,1,66 1860,31,330,1,66
100 unit-glint-2 unit W u 0 260,31,200,1,10 640,31,450,1,32
100 unit-back-glint unit W u 0 900,-.75,200,.75,66 1700,-.75,-300,.75,66
100 unit-silicone-1 unit K u 2 350,29,-577,5,10 900,29,-577,5,13
100 unit-silicone-2 unit K u 2 980,29,-577,5,13 1550,29,-577,5,6
200 unit-rim unit W u 0 0,24,0,6,600 2000,24,0,6,600
200 unit-pane unit K u 0 90,35,0,5,510 1910,35,0,5,510
200 unit-glint unit W u 0 900,41,-250,1,70 1800,41,300,1,70
500 unit-rim unit W u 0 0,22,0,8,600 2000,22,0,8,600
500 unit-pane unit K u 0 150,36,0,6,450 1850,36,0,6,450
50/100 frame-sill frame W w 6 37.5,34,-680,37.5,34 37.5,34,680,37.5,34
50/100 frame-head frame W w 6 2122.5,34,-680,37.5,34 2122.5,34,680,37.5,34
50/100 frame-jamb-right frame W u 6 75,34,-642.5,34,37.5 2085,34,-642.5,34,37.5
50/100 frame-jamb-left frame W u 6 75,34,642.5,34,37.5 2085,34,642.5,34,37.5
50 frame-bead-sill frame K w 6 84,9.5,-605,9,9.5 84,9.5,605,9,9.5
50 frame-bead-head frame K w 6 2076,9.5,-605,9,9.5 2076,9.5,605,9,9.5
50 frame-bead-right frame K u 6 93,9.5,-596,9.5,9 2067,9.5,-596,9.5,9
50 frame-bead-left frame K u 6 93,9.5,596,9.5,9 2067,9.5,596,9.5,9
50 frame-stop-sill frame K w 6 84,57,-605,9,11 84,57,605,9,11
50 frame-stop-head frame K w 6 2076,57,-605,9,11 2076,57,605,9,11
50 frame-stop-right frame K u 6 93,57,-596,11,9 2067,57,-596,11,9
50 frame-stop-left frame K u 6 93,57,596,11,9 2067,57,596,11,9
50 frame-block-right frame K w 7 77.5,34,-510,2.5,12 77.5,34,-390,2.5,12
50 frame-block-left frame K w 7 77.5,34,390,2.5,12 77.5,34,510,2.5,12
50 frame-grain-1 frame K u 6 240,69,-648,1,1 760,69,-644,1,5
50 frame-grain-2 frame K u 6 1240,69,-640,1,5 1780,69,-646,1,1
50 frame-grain-3 frame K u 6 420,69,642,1,5 1010,69,648,1,1
50 frame-grain-4 frame K u 6 1500,69,650,1,1 1930,69,644,1,5
50 frame-side-grain frame K u 6 380,44,-681,5,1 1050,46,-681,1,1
50 frame-side-grain-2 frame K u 6 1290,28,-681,1,1 1840,26,-681,5,1
50 frame-front-grain frame K w 6 2161,42,-420,1,5 2161,40,60,1,1
100 frame-rebate-sill frame K w 6 85,34,-605,10,30 85,34,605,10,30
100 frame-rebate-head frame K w 6 2075,34,-605,10,30 2075,34,605,10,30
100 frame-rebate-right frame K u 6 95,34,-595,30,10 2065,34,-595,30,10
100 frame-rebate-left frame K u 6 95,34,595,30,10 2065,34,595,30,10
200 frame-sill frame W w 6 46.5,34,-680,46.5,34 46.5,34,680,46.5,34
200 frame-head frame W w 6 2113.5,34,-680,46.5,34 2113.5,34,680,46.5,34
200 frame-jamb-right frame W u 6 93,34,-633.5,34,46.5 2067,34,-633.5,34,46.5
200 frame-jamb-left frame W u 6 93,34,633.5,34,46.5 2067,34,633.5,34,46.5
500 frame-sill frame K w 6 40,34,-680,40,34 40,34,680,40,34
500 frame-head frame K w 6 2120,34,-680,40,34 2120,34,680,40,34
500 frame-jamb-right frame K u 6 80,34,-640,34,40 2080,34,-640,34,40
500 frame-jamb-left frame K u 6 80,34,640,34,40 2080,34,640,34,40
"""
OUT={"pack-front":-1,"strap-front":-1,"unit":-1,"pack-back":1,"strap-back":1,"frame":1}
AXES={"u":((0,1,0),(0,0,1),(1,0,0)),"d":((1,0,0),(0,0,1),(0,-1,0)),"w":((1,0,0),(0,1,0),(0,0,1))}
FACES=("-pane","-inside","-glint","-rim","-face","-scratch","-label","-seal","-line","-light","-grain","-bead","-stop","-rebate","-block","-silicone","-suction","-chip","-rust")
def turned(k,frame,axis):
    """🧭️ The rotation of a section whose loft runs along an axis of a leaning frame, seen in the grounded rest rig."""
    f=k.frames[frame]
    return _quat([[sum(f["uvw"[n]][i]*AXES[axis][j][n] for n in range(3)) for j in range(3)] for i in range(3)])
def order(frame,id,corners,world):
    """📏️ Paint order in elevation, front and plan: nearest to the right; the outer glass over the inner; the standing head over its unit."""
    out=max(c[1] for c in corners)/1000
    if frame=="frame":
        part={"frame-head":.4,"frame-front-grain":.45,"frame-jamb-right":.2,"frame-jamb-left":.2,"frame-sill":.1}.get(id,.25 if "frame-grain" in id else 0)
        return (max(-p[2] for p in world),3.5+part-out/10,3+out+part)
    front={"unit":1.07+out,"pack-front":.96+out,"strap-front":.96+out}.get(frame,.14-out)
    return (max(-p[2] for p in world),front,max(p[1] for p in world))
def leans(k,s,table):
    """🪜️ Parts typed in millimetres in a leaning frame: `u` up the glass, `d` outwards from the rubber, `w` to the left; half widths follow the loft axis (u: d w, w: u d, d: u w)."""
    for row in table.strip().splitlines():
        limits,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if limits!="all" and s not in limits.split("/"):
            continue
        axis,_,exponent=axis.partition("/")
        bone,_,frame=bone.partition("@")
        frame=frame or bone
        rows=[tuple(float(v) for v in section.split(",")) for section in sections.split()]
        spread={"u":(None,3,4),"w":(3,4,None),"d":(3,None,4)}[axis]
        corners=[tuple(r[i]+(0 if spread[i] is None else sign[i]*r[spread[i]]) for i in range(3)) for r in rows for sign in [(a,b,c) for a in (-1,1) for b in (-1,1) for c in (-1,1)]]
        place=lambda p:k.W(frame,(p[0]/1000,OUT[frame]*p[1]/1000,p[2]/1000))
        world=[place(c) for c in corners]
        z=list(order(frame,id,corners,world))
        if bone!="rack" and frame in ("pack-front","pack-back"):
            z[2]=2+max(c[1] for c in corners)/1000
        if frame=="unit":
            z[2]=2.2+max(c[1] for c in corners)/1000
        inner=any(mark in id for mark in FACES)
        thin=[max(p[i] for p in world)-min(p[i] for p in world)<.009 for i in range(3)]
        if min(c[2] for c in corners)>300:
            z[0]=None
        if frame in ("pack-front","pack-back","unit") and any(mark in id for mark in ("-pane","-inside","-glint","-rim","-scratch","-label","-suction")):
            z[0]=None
        z=[None if thin[a] or thin[b] else v for v,(a,b) in zip(z,((0,1),(2,1),(0,2)))]
        if "-face" in id or "-inside" in id or id.startswith("unit-back"):
            z=[None,z[1],None]
        if id.startswith("unit-back") or "-line" in id:
            z=[None]*3
        if frame=="unit" and (any(mark in id for mark in ("-scratch","-label","-suction","-silicone")) or s=="200" and "-glint" in id):
            z[2]=None
        role="texture" if inner and not ("-rim" in id or ("-face" in id and s!="200")) else "body"
        material=M[int(slot)]
        rotation=turned(k,frame,axis)
        e=float(exponent or 48)
        out=[{"at":list(place(r)),"rx":r[3]/1000,"ry":r[4]/1000,"exponent":e,"rotation":rotation} for r in rows]
        if k.m and not (s=="50" and "-seal" in id):
            if "-seal" in id:
                for section in out:
                    section["rx"]=.001
            k.m.put(id,bone,SWATCH[ink],"loft",{"sections":out,"capStart":True,"capEnd":True},role=role,material=material)
        if k.a:
            f=k.frames[bone]
            own=_quat([[sum(f[a][i]*sum(k.frames[frame]["uvw"[n]][i]*AXES[axis][j][n] for n in range(3)) for i in range(3)) for j in range(3)] for a in "uvw"])
            k._shape(tuple(z),id,bone,SWATCH[ink],role,None,[{"at":k.local(bone,place(r)),"rx":r[3]/1000,"ry":r[4]/1000,"exponent":e,"rotation":own} for r in rows])
def side(k,id,ink,outline,z0,z1,near=True,role="body",material="rack-steel"):
    """🅰️ A plate of the rack cut from one hand-typed side outline in metres and extruded sideways; front and plan show its box."""
    x=[p[0] for p in outline]
    y=[p[1] for p in outline]
    if k.m:
        k.m.ext(id,"rack",SWATCH[ink],"side",outline,z0,z1,role=role,material=material)
    if near:
        k.el(id,"rack",P(outline),SWATCH[ink],z=-z0,role=role)
    if z1-z0>.01:
        k.fr(id,"rack",P([(z0,min(y)),(z1,min(y)),(z1,max(y)),(z0,max(y))]),SWATCH[ink],z=max(x),role=role)
        k.pl(id,"rack",P([(min(x),z0),(max(x),z0),(max(x),z1),(min(x),z1)]),SWATCH[ink],z=max(y),role=role)
def figure(k,s):
    plates(k,s,M,PLATES)
    leans(k,s,LEANS)
    if s in ("50","100"):
        runner=[(0,0),(1.1,0),(1.1,.1),(.892,.081),(.208,.081),(0,.1)]
        side(k,"runner-right","K",runner,-.625,-.575)
        side(k,"runner-left","K",runner,.575,.625,near=False)
    if s=="50":
        side(k,"runner-light-ahead","W",[(.62,.058),(1.05,.068),(1.05,.08),(.62,.063)],-.627,-.625,role="texture")
        side(k,"runner-rust-back","L",[(.012,.088),(.07,.082),(.112,.052),(.09,.03),(.052,.036),(.03,.014),(.012,.02)],-.627,-.625,role="texture")
        side(k,"runner-light-middle","W",[(.24,.05),(.5,.06),(.5,.064),(.24,.062)],-.627,-.625,role="texture")
        leans(k,s,"50 unit-suction-ring unit W d/2 0 1500,28,-335,118,118 1500,29,-335,118,118\n50 unit-suction-core unit K d/2 0 1500,28.5,-335,104,104 1500,30,-335,104,104")
        leans(k,s,"50 post-chip-1 rack@pack-front W u 3 1560,-30,-626,3,1 1592,-28,-626,9,1\n50 post-chip-2 rack@pack-front W u 3 1604,-32,-626,7,1 1622,-32,-626,2,1\n50 post-chip-3 rack@pack-back W u 3 1290,-20,-626,2,1 1330,-24,-626,8,1")
    if s=="100":
        side(k,"runner-light","W",[(.45,.046),(1.04,.058),(1.04,.08),(.45,.056)],-.628,-.625,role="texture")
    if s=="200":
        side(k,"runner-right","K",[(0,0),(1.1,0),(1.1,.1),(0,.1)],-.625,-.575)
        side(k,"runner-left","K",[(0,0),(1.1,0),(1.1,.1),(0,.1)],.575,.625,near=False)
    if s=="500":
        side(k,"runner-right","K",[(0,0),(1.1,0),(1.1,.1),(0,.1)],-.628,-.552)
        side(k,"runner-left","K",[(0,0),(1.1,0),(1.1,.1),(0,.1)],.552,.628,near=False)
        trestle=[(.919,.09),(.757,1.941),(.343,1.941),(.181,.09),(.257,.09),(.412,1.86),(.688,1.86),(.843,.09)]
        side(k,"trestle-right","K",trestle,-.628,-.552)
        side(k,"trestle-left","K",trestle,.552,.628,near=False)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
