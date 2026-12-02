"""🔷 A traveller pulls a roller case with twin slides and an illuminated lock strip."""
from measured_plates import Model
s=Model("traveller-with-rolling-suitcase","wool-coat")
s.draw("""
tube torso travel-coat H |1.47 -32 103 41 132 153 146 245 127 321 69|1.48 -192 111 -22 120 53 134 165 145 322 71|1.49 -194 113 -20 121 65 135 178 144 322 73|1.50 -196 115 -18 122 77 136 190 143 322 75
tube lumbar middle H |1.39 -86 99 46 138 156 129 207 94|-|-|-
tube pelvis long-skirt D |1.18 -410 128 -335 142 -107 146 55 126 122 90|1.19 -411 129 -318 143 -95 145 123 92|1.20 -411 130 -299 143 -82 144 123 94|1.21 -411 131 -279 142 -68 143 123 96
bar neck scarf L |-12 95 92 94|-13 96 93 95|-13 96 94 96|-13 96 95 96
tube head mask L |.80 -88 41 -31 89 56 103 112 83 153 32|.81 -89 43 -23 90 61 102 117 79 154 34|.82 -89 45 -16 91 66 101 121 76 154 36|.83 -89 47 -9 92 71 100 124 73 154 38
tube arm* sleeves* H |1.01 -25 36 51 68 240 52 379 31|1.02 -26 38 59 68 380 33|1.03 -26 40 67 67 380 35|1.04 -26 42 75 67 380 37
tube forearm* cuffs* H |1.11 -43 34 48 59 202 45 278 28|1.12 -44 36 54 59 261 30|1.13 -44 38 60 58 258 32|1.14 -44 40 66 58 255 34
box hand* palm* L |-9 -39 161 46 27 35|-12 -40 168 47 30 37|-13 -41 174 49 33 39|-14 -42 178 50 36 41
tube thigh* trouser-leg* D |.91 -36 66 38 127 131 103 258 72 482 41|.92 -37 68 48 125 149 100 483 43|.93 -37 70 58 123 166 98 483 45|.94 -37 72 69 121 184 96 483 47
tube shank* trouser-cuff* D |.92 -39 37 86 69 305 47 436 29|.93 -40 39 94 68 437 31|.94 -40 41 101 67 437 33|.95 -40 43 109 66 437 35
floor foot* travel-boot* H |-52 52 -61 0 157 0 171 18 105 54 5 98 -49 76|-53 53 -62 0 158 0 172 20 101 57 4 99 -50 75|-53 54 -62 0 159 0 173 22 97 60 3 99 -51 74|-53 54 -62 0 222 0 239 22 139 55 1 99 -52 73
box toe* toe* L |-19 0 66 57 13 54|-20 0 67 58 16 55|-20 0 67 59 19 56|-
side bag shoulder-case D |-156 -60 420 -134 451 -166 631 -166 661 -137 661 129 632 163 453 163 420 133|-158 -59 419 -130 457 -167 625 -167 662 -131 662 125 626 164 457 164 419 127|-159 -58 418 -126 463 -167 619 -167 662 -125 662 120 620 165 462 165 418 121|-157 -57 417 -121 469 -167 613 -167 662 -119 662 115 614 166 468 166 417 115
side bag shoulder-loop H |-77 -64 -52 -20 -27 -50 425 -148 437 -131 -22 -30 -32 -12 -13 21 428 129 418 147 -25 41|-79 -63 -53 -21 -26 -51 425 -149 439 -129 -22 -28 -32 -11 -12 20 430 127 417 148 -26 43|-81 -62 -53 -22 -25 -52 426 -150 441 -127 -21 -26 -31 -10 -11 19 432 125 416 149 -27 45|-83 -61 -53 -23 -24 -53 427 -151 443 -125 -20 -24 -30 -9 -10 18 434 123 415 150 -28 47
box suitcase roll-case H |-4 2 555 242 45 194|-5 1 555 242 54 195|-5 0 555 242 64 195|-5 0 555 242 76 195
side suitcase left-slide L |108 125 542 19 989 19 1005 31 995 46 542 46|107 126 540 18 989 18 1006 31 994 47 540 47|105 127 538 16 989 16 1006 31 993 49 538 49|102 129 535 14 988 14 1006 31 992 52 535 52
side suitcase right-slide L |-125 -108 542 19 989 19 1005 31 995 46 542 46|-126 -107 540 18 989 18 1006 31 994 47 540 47|-127 -105 538 16 989 16 1006 31 993 49 538 49|-129 -102 535 14 988 14 1006 31 992 52 535 52
box suitcase grab-bar D |979 16 1006 48 6 124|977 15 1006 49 7 125|975 13 1006 51 9 127|971 11 1006 54 11 129
top suitcase lock-strip C |240 245 70 -138 414 -138 471 -115 426 -94 116 -94|240 246 65 -144 417 -144 480 -115 425 -86 110 -86|240 248 58 -151 420 -151 489 -115 423 -77 103 -77|239 250 50 -160 424 -160 499 -114 420 -66 94 -66
ring case-wheels left-wheel D |0 0 38 11 160 190|0 0 39 12 158 190|0 0 39 13 155 190|0 0 39 15 151 190
ring case-wheels right-wheel D |0 0 38 11 -190 -160|0 0 39 12 -190 -158|0 0 39 13 -190 -155|0 0 39 15 -190 -151
""",{"head":"skin","neck":"wool-scarf","hand":"skin","shank":"wool-trouser","foot":"leather-shoe","toe":"leather-shoe","bag":"leather-bag","suitcase":"polycarbonate","case-wheels":"nylon-wheel"})
for view,parts in s.fig.sheets[500].geometry.items():
    s.fig.sheets[500].geometry[view]=[part for part in parts if part['bone']!='hand-r']
s.write(["A traveller pulls a roller case with twin slides and an illuminated lock strip.","Eine reisende Person zieht einen Rollkoffer mit zwei Auszügen und leuchtender Schlossleiste."],["An open shoulder loop carries the small bag opposite the rolling case.","Eine offene Schulterschlaufe trägt die kleine Tasche gegenüber dem Rollkoffer."],[["Separate wheel hubs, slides and shoulder loop.","Getrennte Radnaben, Auszüge und Schulterschlaufe.","Lock digits.","Schlossziffern."],["The twin slides connect to a dark grip.","Beide Auszüge sind mit einem dunklen Griff verbunden.","Coat seams.","Mantelnähte."],["The luminous lock strip broadens across the case.","Die leuchtende Schlossleiste verbreitert sich am Koffer.","Wheel detailing.","Raddetails."],["Two wheels and the bright case face survive.","Zwei Räder und die leuchtende Kofferfläche bleiben sichtbar.","Separate toe shields.","Getrennte Zehenschalen."]])
