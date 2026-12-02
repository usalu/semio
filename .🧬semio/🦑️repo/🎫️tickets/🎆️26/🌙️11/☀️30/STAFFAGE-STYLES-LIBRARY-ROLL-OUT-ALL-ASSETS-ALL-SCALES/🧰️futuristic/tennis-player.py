"""🔷 A tennis player swings a faceted composite racket with a cyan rim and dark string bed."""
from measured_plates import Model
s=Model("tennis-player","nylon-clothing")
s.draw("""
tube chest court-jersey H |1.36 -230 74 -142 112 39 131 163 115 291 47|1.37 -231 76 -132 114 50 130 169 111 292 49|1.38 -232 78 -120 115 61 129 174 108 292 50|1.39 -232 80 -108 115 72 128 181 105 292 52
tube pelvis shorts D |1.43 -113 64 -33 112 57 113 128 61|1.44 -114 66 -27 111 61 112 129 63|1.45 -114 68 13 111 129 65|1.46 -114 70 17 110 129 67
bar neck collar D |-55 103 58 66|-56 104 59 67|-56 104 60 68|-56 104 61 69
tube head visor L |.80 -85 37 -31 86 55 95 113 75 153 29|.81 -86 39 -25 87 61 94 118 72 154 31|.82 -86 41 -18 88 67 93 122 70 154 33|.83 -86 43 -11 89 73 92 126 68 154 35
tube upper-arm* serving-arm* H |.96 -29 30 55 58 195 45 337 28|.97 -30 32 61 58 338 30|.98 -30 34 68 57 338 31|.99 -30 36 76 57 338 32
tube forearm* wrist* L |.94 -28 25 54 44 261 23|.95 -29 27 60 44 262 24|.96 -29 29 66 43 262 26|.97 -29 30 72 43 262 27
box hand* grip* D |-9 -34 147 42 21 32|-10 -35 150 43 24 33|-10 -37 152 45 28 34|-10 -39 154 47 32 34
tube thigh* court-shorts* H |.88 -28 44 65 100 138 95 150 72 340 58 465 36|.89 -29 46 72 99 147 94 158 71 466 38|.90 -29 48 78 98 160 90 177 70 466 40|.91 -29 50 84 98 173 87 192 69 466 42
tube shank* shin* L |.85 -35 34 100 68 293 44 437 28|.86 -36 36 107 67 438 29|.87 -36 38 114 66 438 30|.88 -36 40 122 66 438 31
box foot* trainer* H |-71 -78 131 2 21 49|-72 -79 132 3 24 50|-72 -79 132 3 28 51|-72 -79 132 3 32 51
box toe* toe* D |-3 0 84 46 11 49|-4 0 85 47 14 50|-4 0 85 48 16 50|-4 0 85 49 19 51
box racket handle D |-65 -15 146 15 6 13|-65 -16 148 16 7 14|-65 -17 151 17 8 15|-65 -18 154 18 10 16
side racket yoke-upper H |-7 7 119 1 152 -1 337 81 330 99 202 45| -8 8 118 1 155 -2 340 80 331 101 201 46|-9 9 117 0 158 -3 343 79 332 103 200 47|-10 10 116 -1 161 -4 346 78 333 105 199 48
side racket yoke-lower H |-7 7 119 -1 202 -45 330 -99 337 -81 152 1|-8 8 118 -1 201 -46 331 -101 340 -80 155 2|-9 9 117 0 200 -47 332 -103 343 -79 158 3|-10 10 116 1 199 -48 333 -105 346 -78 161 4
side racket string-bed V |-2 2 281 -37 320 -91 386 -119 487 -119 560 -92 605 -40 609 27 575 80 515 115 409 120 331 101 289 52|-2 2 279 -38 318 -92 384 -120 489 -120 562 -93 606 -40 610 28 577 81 517 116 407 121 329 102 287 53|-3 3 277 -39 316 -93 382 -121 491 -121 564 -94 607 -40 611 29 579 82 519 117 405 122 327 103 285 54|-3 3 275 -40 314 -94 380 -122 493 -122 566 -95 608 -40 612 30 581 83 521 118 403 123 325 104 283 55
side racket lit-rim C |-5 5 272 -42 315 -101 383 -130 489 -130 566 -101 616 -43 619 0 606 0 601 -36 554 -87 485 -115 388 -115 325 -87 286 -35 284 2 271 2|-6 6 271 -42 314 -101 382 -130 490 -130 567 -101 617 -43 620 0 604 0 599 -35 552 -85 484 -113 389 -113 327 -85 288 -34 286 2 270 2|-6 6 270 -43 313 -102 381 -130 491 -130 568 -102 617 -43 620 1 602 1 597 -34 550 -82 483 -110 390 -110 329 -82 290 -32 288 3 269 3|-7 7 269 -44 312 -103 380 -130 492 -130 569 -103 617 -44 620 2 599 2 594 -32 547 -79 482 -106 391 -106 332 -79 293 -30 291 4 268 4
side racket crown H |-5 5 271 1 284 1 292 48 336 95 410 114 511 109 568 76 605 24 606 -1 619 -1 618 29 580 88 517 125 407 130 326 108 279 57|-6 6 270 1 286 1 295 47 338 93 411 112 510 107 566 74 603 23 604 -1 620 -1 619 30 581 89 518 126 406 130 325 109 278 58|-6 6 269 2 288 2 298 46 341 90 412 109 508 104 563 71 600 21 602 0 620 0 619 31 582 90 519 127 405 130 324 110 277 59|-7 7 268 3 291 3 301 44 344 86 413 105 506 100 559 67 597 19 599 1 620 1 619 32 583 91 520 128 404 130 323 111 276 60
box racket string-stripe L |302 -2 595 2 1 4|302 -3 595 3 2 4|-|-
""",{"head":"skin","hand":"skin","forearm":"skin","shank":"skin","foot":"leather-shoe","toe":"leather-shoe","racket":"racket-composite"})
s.write(["A tennis player swings a faceted composite racket with a cyan rim and dark string bed.","Eine Person schwingt einen facettierten Tennisschläger mit Cyanrahmen und dunklem Saitenbett."],["Twin throat struts join the grip to the broad racket head.","Zwei Herzstreben verbinden den Griff mit dem breiten Schlägerkopf."],[["Separate string stripe and twin throat struts.","Getrennter Saitenstreifen und zwei Herzstreben.","Individual strings.","Einzelsaiten."],["The rim encloses the dark string bed.","Der Rahmen umfasst das dunkle Saitenbett.","Grip tape seams.","Griffbandnähte."],["The cyan lower rim carries the swing.","Der cyanfarbene Unterrahmen betont den Schwung.","Central string stripe.","Mittlerer Saitenstreifen."],["The split yoke and lit rim remain distinct.","Geteiltes Herz und Leuchtrahmen bleiben erkennbar.","Fine wrist detail.","Feine Handgelenkdetails."]])
