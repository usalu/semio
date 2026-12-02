"""🔷 A violinist draws a slim bow over a luminous string course on a four-bout instrument."""
from measured_plates import Model
s=Model("standing-violinist","fleece-sweatshirt")
s.draw("""
tube torso concert-coat D |1.36 -265 96 -196 126 36 138 185 116 296 45|1.37 -266 98 -193 128 46 138 188 115 297 46|1.38 -266 100 -185 127 51 137 192 113 297 48|1.39 -266 102 -173 126 59 136 195 112 297 50
tube pelvis coat-tails D |1.48 -102 67 -29 112 46 114 86 69|1.49 -103 69 -26 113 52 113 87 70|1.49 -103 72 8 113 87 72|1.50 -103 74 13 112 87 74
bar neck collar L |-41 115 46 54|-42 116 47 55|-42 117 48 56|-42 117 49 57
tube head mask L |.80 -74 40 -32 89 46 98 111 83 154 34|.81 -75 42 -27 91 51 98 114 80 155 35|.82 -75 44 -18 92 58 97 117 78 155 37|.83 -75 46 -11 92 65 96 121 76 155 38
tube arm* coat-sleeves* D |1.04 -30 29 48 52 193 48 340 30|1.04 -31 31 51 52 341 32|1.05 -31 33 57 51 341 33|1.06 -31 34 62 51 341 34
tube forearm* wrist* H |.96 -27 26 47 46 249 24|.97 -28 27 52 46 250 25|.98 -28 28 56 45 250 26|.99 -28 30 62 45 250 27
side hand-l finger-stop L |-53 18 -9 -27 23 -41 88 -39 124 -21 119 22 65 42 13 40 -9 19|-54 18 -10 -27 24 -42 89 -39 126 -21 121 22 65 42 12 41 -10 18|-55 19 -10 -26 26 -43 91 -39 133 -20 124 23 64 43 11 42 -10 17|-56 19 -10 -25 28 -44 95 -39 146 -19 129 25 64 44 10 43 -10 16
box hand-r bow-grip L |-19 -37 105 36 25 19|-20 -38 108 37 27 20|-20 -39 117 39 29 21|-20 -40 129 40 31 22
tube thigh* trouser-leg* H |.90 -29 37 42 90 300 65 440 38|.91 -30 39 47 90 441 40|.92 -30 41 54 89 441 41|.93 -30 43 61 89 441 42
tube shank* trouser-cuff* D |.84 -26 35 89 66 302 43 427 29|.85 -27 36 95 65 428 30|.85 -27 37 101 65 428 31|.86 -27 39 107 64 428 32
floor foot* dress-shoe* D |-48 52 -64 0 143 0 155 14 109 40 -6 84 -53 70|-49 53 -64 0 144 0 156 16 103 42 -8 85 -54 69|-50 53 -64 0 144 0 156 18 98 44 -10 85 -55 68|-50 54 -64 0 200 0 212 17 130 40 -11 85 -56 67
box toe* toe-cap* H |-3 0 62 41 11 48|-4 0 63 42 14 49|-4 0 63 43 17 50|-
top violin resonance-body H |-25 21 0 -41 22 -75 64 -103 118 -102 161 -82 173 -53 208 -48 238 -72 279 -81 319 -73 349 -48 358 -22 358 22 349 48 319 73 279 81 238 72 208 48 173 53 161 82 118 102 64 103 22 75 0 41|-26 22 0 -43 23 -77 66 -104 120 -103 163 -81 175 -52 210 -47 240 -73 279 -82 321 -73 351 -47 359 -21 359 21 351 47 321 73 279 82 240 73 210 47 175 52 163 81 120 103 66 104 23 77 0 43|-27 23 0 -45 27 -78 68 -104 121 -103 163 -80 177 -51 211 -46 242 -74 281 -82 323 -72 352 -46 360 -20 360 20 352 46 323 72 281 82 242 74 211 46 177 51 163 80 121 103 68 104 27 78 0 45|-29 24 0 -47 31 -80 71 -104 124 -102 165 -78 179 -49 214 -44 244 -75 283 -82 325 -71 353 -45 361 -19 361 19 353 45 325 71 283 82 244 75 214 44 179 49 165 78 124 102 71 104 31 80 0 47
top violin fingerboard D |15 36 232 -21 494 -13 543 -16 550 -10 550 10 543 16 494 13 232 21|14 37 231 -22 497 -14 544 -17 551 -11 551 11 544 17 497 14 231 22|12 38 230 -23 500 -15 546 -17 552 -11 552 11 546 17 500 15 230 23|10 38 228 -24 503 -16 548 -18 553 -12 553 12 548 18 503 16 228 24
side violin scroll L |-15 15 518 9 545 10 568 -7 587 -4 592 9 583 27 565 35 524 31|-16 16 517 8 545 9 569 -7 588 -4 593 10 583 28 564 36 523 32|-16 16 516 7 545 8 570 -7 589 -3 593 11 582 29 563 37 522 33|-17 17 514 6 544 7 571 -7 590 -2 593 12 581 30 562 38 520 34
top violin strings C |36 38 55 -5 521 -3 526 0 521 3 55 5|37 39 54 -7 523 -4 528 0 523 4 54 7|38 41 52 -9 524 -6 530 0 524 6 52 9|38 42 49 -12 526 -8 532 0 526 8 49 12
top violin chinrest D |21 31 9 19 27 15 84 45 81 63 53 76 20 56|22 32 8 18 27 14 86 45 82 64 53 77 19 56|-|-
side bow bow-stick L |-3 3 0 14 44 15 408 8 711 13 745 17 750 11 715 7 409 2 44 9 0 8|-4 4 0 14 47 16 407 9 710 13 745 18 750 11 715 6 408 2 47 8 0 7|-4 4 0 13 50 16 406 9 709 13 744 18 750 10 714 5 407 1 50 7 0 6|-5 5 0 12 55 17 404 9 707 13 743 19 750 9 713 4 405 0 55 6 0 5
box bow bow-hair C |25 -3 746 0 1 2|24 -4 746 0 1 3|23 -4 747 1 2 3|-
box bow frog D |7 -3 55 16 4 5|6 -4 57 17 6 5|5 -4 59 18 8 6|-
""",{"head":"skin","hand":"skin","thigh":"denim","shank":"denim","foot":"canvas-sneaker","toe":"canvas-sneaker","violin":"violin-wood","bow":"pernambuco-horsehair"})
s.write(["A violinist draws a slim bow over a luminous string course on a four-bout instrument.","Eine Person streicht mit schmalem Bogen über die leuchtenden Saiten der taillierten Geige."],["Bent wrists meet the scroll and bow while the concert coat falls between the feet.","Die gebeugten Handgelenke führen Schnecke und Bogen, der Konzertmantel fällt zwischen den Füßen."],[["Separate chinrest, frog, strings and bow hair.","Getrennte Kinnstütze, Frosch, Saiten und Bogenhaar.","Individual hairs.","Einzelne Bogenhaare."],["Faceted lower and upper bouts join at a narrow waist.","Facettierte Ober- und Unterbügel treffen an einer schmalen Taille.","Tuning screws.","Stimmschrauben."],["A bright string strip crosses the fingerboard.","Ein heller Saitenstreifen überzieht das Griffbrett.","Chinrest.","Kinnstütze."],["The scroll and tapering bow retain the playing gesture.","Schnecke und spitzer Bogen erhalten die Spielgeste.","Separate frog and bow hair.","Separater Frosch und Bogenhaar."]])
