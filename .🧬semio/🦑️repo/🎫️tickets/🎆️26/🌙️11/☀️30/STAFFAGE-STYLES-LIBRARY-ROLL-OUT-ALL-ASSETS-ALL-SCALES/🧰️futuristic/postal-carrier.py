"""🔷 A postal carrier brings a sealed letter from a rigid delivery case with a luminous route display."""
from measured_plates import Model
s=Model("postal-carrier","service-coat")
s.draw("""
box pelvis coat-skirt H |-402 -145 125 146 56 169|-403 -145 124 146 64 169|-403 -146 122 146 72 169|-403 -146 121 146 83 168
box lumbar lining D |-83 -136 205 138 43 190|-84 -137 204 138 49 191|-85 -137 204 139 58 191|-
box torso coat H |-32 -143 317 146 62 211|-33 -143 316 147 67 212|-33 -142 316 147 72 212|-263 -142 316 146 83 212
tube neck scarf L |1.02 -12 90 40 95 94 82|1.02 -12 91 94 83|1.01 -13 93 94 83|1.01 -13 93 94 84
side head service-cap H |-79 79 -86 -49 -43 -102 83 -101 146 -60 153 38 114 87 69 102 -30 104 -85 53|-80 80 -87 -46 -39 -102 87 -102 147 -56 152 43 110 88 65 103 -28 104 -86 54|-80 80 -87 -43 -35 -102 91 -102 148 -52 152 48 109 88 63 104 -26 105 -86 55|-80 80 -87 -40 -31 -102 95 -102 149 -48 152 51 106 88 61 104 -25 105 -87 55
bar arm* sleeves* H |-24 373 68 65|-25 373 68 66|-26 373 69 66|-26 373 69 66
box forearm* cuffs* L |-41 -61 250 54 38 56|-42 -62 250 55 42 57|-43 -63 250 55 47 58|-43 -63 250 55 51 59
box hand-l hand-l D |-13 -41 174 49 24 40|-13 -42 175 50 28 40|-14 -42 175 50 31 41|-
box hand-r letter-grip D |-13 -37 105 42 17 34|-13 -38 106 42 19 34|-14 -38 107 43 23 35|-
box hand-l hand-l D |-|-|-|-14 -42 175 50 34 41
tube thigh* trousers* D |.91 -33 90 86 90 474 57|.92 -34 91 474 58|.93 -35 91 474 59|.93 -36 92 474 60
box shank* boot-shaft* H |-37 -64 429 71 45 60|-38 -65 428 72 51 61|-39 -65 428 73 57 62|-39 -65 428 73 61 62
floor foot* sole* D |-52 52 -61 0 165 0 185 23 125 74 28 96 -53 68|-52 52 -61 0 166 0 185 25 120 76 24 97 -54 67|-52 52 -61 0 167 0 185 28 116 78 21 97 -55 67|-52 52 -61 0 221 0 235 25 152 76 18 97 -55 66
box toe* toe* L |-19 0 65 57 12 52|-20 0 65 58 16 53|-20 0 65 58 19 53|-
side satchel delivery-case H |-201 -54 423 -159 459 -201 652 -201 693 -151 693 139 656 185 462 186 423 139|-202 -54 423 -156 462 -202 650 -202 694 -146 694 136 652 187 465 187 423 136|-202 -54 422 -151 466 -203 647 -203 695 -143 695 132 649 187 468 188 422 132|-203 -54 421 -146 470 -204 644 -204 696 -139 696 129 645 188 471 188 421 128
side satchel shoulder-loop D |-88 -44 -50 -4 -28 -52 466 -166 458 -125 31 -20 2 3 19 48 462 134 452 170 -22 77 -51 34|-87 -44 -51 -4 -28 -54 466 -166 458 -122 32 -19 2 4 20 47 462 133 452 171 -22 79 -52 34|-88 -43 -51 -3 -28 -55 467 -166 458 -118 33 -18 3 5 21 46 463 132 451 172 -23 81 -52 34|-89 -42 -51 -2 -28 -56 468 -166 458 -115 34 -17 4 6 22 45 464 130 450 173 -24 83 -52 34
side satchel route-display C |-203 -201 477 -158 585 -158 607 -133 588 -94 478 -94 460 -119|-204 -202 476 -157 586 -157 610 -131 589 -87 475 -87 456 -117|-204 -202 473 -155 590 -155 613 -128 591 -77 472 -77 451 -113|-205 -203 468 -154 594 -154 617 -124 593 -63 467 -63 444 -110
box letter envelope L |-35 -30 75 190 6 1|-35 -30 75 190 9 2|-35 -30 75 190 12 2|-35 -30 75 190 16 3
side letter seal M |1 3 10 54 29 69 14 87 -3 73|2 4 6 51 32 69 14 93 -8 74|-|-
bar forearm* sleeve-lock* D |159 203 61 60|157 206 62 60|-|-
""",{"letter":"paper","satchel":"satchel-canvas","neck":"service-scarf","thigh":"service-trouser","shank":"service-trouser","foot":"leather-shoe","toe":"leather-shoe"})
s.write(["A postal carrier brings a sealed letter from a rigid delivery case with a luminous route display.","Ein Zusteller bringt einen versiegelten Brief aus einem festen Postkoffer mit leuchtender Routenanzeige."],["The side case hangs from a shoulder loop while the envelope follows the delivery hand.","Der seitliche Koffer hängt am Schulterbügel, der Umschlag folgt der Zustellhand."],[["The envelope carries a seal and the side case a separate display.","Der Umschlag trägt ein Siegel, der Koffer ein eigenes Anzeigefeld.","Canvas weave.","Segeltuchstruktur."],["The broad case and small seal follow different joints.","Breiter Koffer und kleines Siegel folgen verschiedenen Gelenken.","Fabric seams.","Stoffnähte."],["One bright route panel and a letter remain.","Routenfeld und Brief bleiben lesbar.","Envelope seal.","Briefsiegel."],["The long loop and luminous case identify the courier.","Langer Bügel und Leuchtkoffer kennzeichnen den Zusteller.","Separate boot tips.","Separate Schuhkappen."]])
