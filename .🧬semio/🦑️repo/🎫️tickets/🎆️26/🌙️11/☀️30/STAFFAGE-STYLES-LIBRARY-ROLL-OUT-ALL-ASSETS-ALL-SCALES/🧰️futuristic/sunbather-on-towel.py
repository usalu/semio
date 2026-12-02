"""🔷 A sunbather lies on a clipped solar mat with a cyan collector along one edge."""
from measured_plates import Model
s=Model("sunbather-on-towel","skin")
s.draw("""
tube torso lap-suit H |1.75 -219 60 -150 81 41 94 185 86 295 36|1.76 -220 62 -144 82 53 94 190 85 296 38|1.77 -266 64 -149 83 61 94 197 83 296 40|1.62 -265 69 -134 98 70 107 201 90 296 42
tube pelvis trunks D |1.58 -102 49 -46 96 41 101 86 55|1.59 -103 51 -39 97 49 100 87 57|1.59 -103 53 0 101 87 59|1.60 -103 55 5 100 87 61
tube head mask L |.80 -74 40 -32 85 48 98 110 83 154 34|.81 -75 42 -26 87 53 97 115 79 155 35|.82 -75 44 -18 88 59 96 120 75 155 36|.83 -75 46 -11 89 65 96 123 73 155 38
side head sun-goggles V |-65 65 7 -99 29 -112 76 -108 87 -92 40 -82 7 -86|-66 66 5 -100 28 -113 78 -109 90 -91 40 -80 5 -85|-68 68 2 -102 26 -130 81 -124 93 -90 40 -78 2 -84|-69 69 0 -103 24 -116 84 -111 96 -89 40 -76 0 -83
bar neck collar D |-41 115 48 54|-42 116 49 55|-42 116 50 56|-42 117 51 57
tube arm* upper-arm* L |1.04 -30 20 57 38 226 31 340 22|1.05 -31 21 65 38 341 23|1.06 -31 22 71 37 341 24|1.07 -31 23 79 37 341 25
tube forearm* forearm* L |.98 -27 20 44 34 249 19|.99 -28 21 49 34 250 20|1 -28 22 55 33 250 21|1.01 -28 23 61 33 250 22
side hand* palm* L |-55 18 -9 -21 19 -38 93 -41 174 -21 171 10 102 37 21 39 -9 16|-56 18 -10 -21 20 -39 98 -41 178 -20 174 11 103 38 20 40 -10 15|-56 19 -10 -20 22 -40 102 -42 181 -19 175 12 104 39 19 41 -10 14|-57 19 -10 -19 24 -41 106 -43 181 -18 176 13 105 40 18 42 -10 13
tube thigh* thigh* L |.93 -29 34 44 80 275 59 440 34|.94 -30 36 51 80 441 36|.94 -30 38 58 79 441 37|.95 -30 40 65 78 441 38
tube shank* shin* L |.82 -26 28 91 56 280 41 427 22|.83 -27 30 98 55 428 23|.84 -27 31 105 55 428 24|.85 -27 32 111 54 428 25
side foot* sandal* H |-34 35 -47 -68 -21 -90 64 -89 176 -37 179 -17 155 -7 54 57 5 52 -43 17|-35 35 -47 -70 -22 -91 66 -90 177 -36 180 -16 155 -6 52 58 4 53 -44 16|-35 36 -48 -72 -23 -94 68 -92 179 -35 181 -15 155 -5 50 60 3 54 -45 15|-36 36 -48 -74 -24 -96 70 -94 179 -34 181 -14 155 -4 48 61 2 55 -46 14
box toe* toe-shield* L |-3 30 23 46 5 38|-3 29 23 46 6 39|-|-
top towel sun-mat D |0 8 0 -389 61 -450 1748 -450 1800 -398 1800 398 1748 450 61 450 0 389|0 9 0 -378 72 -450 1740 -450 1800 -390 1800 390 1740 450 72 450 0 378|0 10 0 -365 85 -450 1728 -450 1800 -378 1800 378 1728 450 85 450 0 365|0 11 0 -350 100 -450 1715 -450 1800 -365 1800 365 1715 450 100 450 0 350
top towel solar-rail C |8 10 170 -417 1550 -417 1640 -397 1594 -379 225 -379|9 12 163 -424 1554 -424 1650 -397 1590 -369 222 -369|10 14 153 -432 1557 -432 1660 -397 1584 -355 218 -355|11 16 145 -441 1560 -441 1670 -395 1576 -336 215 -336
top towel charge-reader M |8 11 120 358 268 358 299 389 145 389|9 13 115 351 273 351 311 391 144 391|-|-
""",{"torso":"lycra-swimsuit","pelvis":"lycra-swimsuit","towel":"cotton-terry"})
s.write(["A sunbather lies on a clipped solar mat with a cyan collector along one edge.","Eine Person sonnt sich auf einer abgefasten Solarmatte mit seitlichem Cyankollektor."],["The reclined figure stays low above the wide mat, with both sandals raised at the foot end.","Die liegende Figur bleibt flach über der breiten Matte, beide Sandalen sind am Fußende aufgerichtet."],[["Separate charge indicator and toe shields.","Getrennte Ladeanzeige und Zehenschalen.","Textile weave.","Gewebestruktur."],["The long collector frames the supine figure.","Der lange Kollektor rahmt die liegende Figur.","Small seams.","Kleine Nähte."],["The sandals become continuous wedges.","Die Sandalen werden zu durchgehenden Keilen.","Indicator and toe divisions.","Anzeige und Zehenteilung."],["The clipped mat retains its luminous side rail.","Die abgefaste Matte behält die seitliche Leuchtschiene.","Small inset panels.","Kleine Einlegeplatten."]])
