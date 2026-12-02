"""🔷 A reader turns a luminous page on a long faceted bench with a cup beside the book."""
from measured_plates import Model
s=Model("seated-reader","knit-wool")
s.draw("""
side torso knit-coat H |-190 190 -223 -113 -167 -170 166 -171 319 -78 318 39 252 99 -166 102 -224 47|-191 191 -224 -109 -163 -171 171 -171 320 -73 317 43 247 100 -162 103 -225 45|-192 192 -225 -105 -158 -172 177 -171 320 -68 315 47 242 101 -158 103 -225 43|-192 192 -225 -101 -152 -172 183 -171 320 -63 312 51 238 102 -154 103 -225 41
box lumbar inner-layer D |-61 -155 200 107 49 196|-62 -157 200 108 54 197|-62 -158 200 108 60 198|-
bar pelvis seat D |-84 119 121 198|-85 120 122 199|-85 120 123 200|-85 120 124 200
bar neck collar L |-39 111 79 89|-40 112 80 90|-40 112 80 90|-40 112 80 90
side head reading-cap H |-76 76 -90 -38 -48 -103 76 -104 144 -58 150 41 98 108 -40 110 -91 56|-77 77 -91 -36 -43 -104 80 -104 145 -54 150 46 95 109 -36 111 -91 57|-77 77 -91 -33 -38 -104 85 -104 146 -49 150 51 91 110 -33 111 -91 58|-77 77 -91 -31 -32 -104 90 -104 147 -45 150 56 86 110 -30 111 -91 58
box arm* sleeves* H |-28 -50 344 52 33 51|-29 -51 345 53 38 52|-30 -51 345 53 43 52|-30 -51 345 53 47 52
bar forearm* wrist* L |-37 239 40 41|-38 240 40 42|-38 240 41 42|-38 240 41 42
box hand* reading-grip* D |-8 -40 166 32 21 41|-9 -41 168 34 24 41|-10 -42 169 35 27 42|-10 -42 170 36 30 42
box thigh* trousers* D |-59 -89 469 81 49 90|-60 -90 470 82 53 91|-60 -90 470 82 58 92|-60 -90 470 82 65 92
tube shank* shin* H |.93 -29 62 96 65 398 46|.93 -30 63 398 46|.94 -30 63 398 47|.94 -30 64 398 48
floor foot* trainers* L |-49 49 339 0 537 0 550 22 482 65 401 94 347 66|-49 49 340 0 537 0 549 23 479 67 399 94 347 65|-46 46 342 0 594 0 606 22 515 64 397 84 348 63|-46 46 342 0 593 0 606 24 510 65 395 84 348 62
box toe* toe* D |-12 0 70 50 12 48|-12 0 70 51 15 49|-|-
side frame* bench-side* D |-37 37 0 -464 404 -464 366 -35 849 16 849 87 356 27 0 44 0 -29 285 -46 323 -386 0 -386|-37 37 0 -465 406 -465 366 -33 850 15 850 88 353 29 0 45 0 -29 282 -47 322 -384 0 -384|-38 38 0 -465 408 -465 367 -31 850 15 850 88 350 31 0 45 0 -29 278 -49 320 -380 0 -380|-38 38 0 -465 410 -465 369 -29 850 15 850 88 348 33 0 45 0 -29 274 -51 318 -375 0 -375
top seat bench-seat H |-60 0 0 -727 32 -760 396 -760 430 -726 430 405 395 440 32 440 0 408|-60 0 0 -717 42 -760 386 -760 430 -716 430 396 385 440 42 440 0 399|-60 0 0 -704 56 -760 374 -760 430 -704 430 384 374 440 55 440 0 385|-60 0 0 -692 68 -760 361 -760 430 -692 430 371 361 440 68 440 0 372
top backrest bench-back L |-50 0 0 -733 26 -760 264 -760 290 -734 290 412 261 440 29 440 0 411|-50 0 0 -723 37 -760 252 -760 290 -722 290 402 251 440 37 440 0 403|-50 0 0 -711 49 -760 241 -760 290 -711 290 391 240 440 48 440 0 392|-50 0 0 -700 60 -760 230 -760 290 -700 290 380 230 440 60 440 0 380
tube cup mug H |1 0 28 9 31 108 41 120 40|1 0 29 119 42|1 0 30 120 42|1 0 31 120 42
box pad reader-cover D |0 -39 209 39 13 73|0 -39 210 39 16 74|0 -39 210 39 19 74|0 -39 210 39 22 74
top page luminous-page C |5 8 8 -59 20 -71 193 -71 205 -59 205 60 193 71 20 71 8 59|5 9 8 -55 24 -71 188 -71 205 -54 205 55 188 71 24 71 8 55|-|-
top pad illuminated-cover C |-|-|-41 -39 7 -50 28 -71 183 -71 203 -49 203 50 183 71 28 71 7 50|-42 -39 7 -45 33 -71 179 -71 203 -44 203 45 179 71 33 71 7 45
top page bookmark M |8 10 142 30 197 31 197 51 141 51 150 41|9 11 137 27 198 29 198 54 137 54 148 41|-|-
bar cup rim D |103 118 42 42|101 119 43 43|-|-
""",{"frame":"wood-bench","seat":"wood-bench","backrest":"wood-bench","pad":"paper","page":"paper","cup":"paper-cup","thigh":"denim","shank":"denim","foot":"canvas-sneaker","toe":"canvas-sneaker"})
s.write(["A reader turns a luminous page on a long faceted bench with a cup beside the book.","Eine lesende Person blättert auf einer langen facettierten Bank eine Leuchtseite um, neben dem Buch steht ein Becher."],["The book and cup sit in front of the torso while the bench extends beyond both hips.","Buch und Becher liegen vor dem Oberkörper, die Bank reicht über beide Hüften hinaus."],[["The active page carries a marker and the cup has a raised rim.","Die aktive Seite trägt ein Lesezeichen, der Becher hat einen erhöhten Rand.","Individual paper leaves.","Einzelne Papierblätter."],["The page turns separately inside its rigid cover.","Die Seite dreht sich getrennt vom festen Einband.","Cover stitching.","Einbandnähte."],["Bench, cup and luminous page remain separate.","Bank, Becher und Leuchtseite bleiben getrennt.","Bookmark and rim insert.","Lesezeichen und Randeinsatz."],["The bright page faces the reader above the long seat.","Die Leuchtseite liegt der lesenden Person über dem langen Sitz gegenüber.","Independent shoe tips.","Separate Schuhkappen."]])
