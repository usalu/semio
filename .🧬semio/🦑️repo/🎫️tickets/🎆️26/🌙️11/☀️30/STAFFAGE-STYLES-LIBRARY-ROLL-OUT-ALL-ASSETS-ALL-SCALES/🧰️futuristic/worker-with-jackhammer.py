"""🔷 A helmeted worker braces a powered pavement breaker with ear defenders and a cyan stroke gauge."""
from measured_plates import Model
s=Model("worker-with-jackhammer","cotton-clothing")
s.draw("""
tube torso impact-vest D |1.56 -14 87 79 116 315 132 443 108 527 55|1.57 -15 89 92 118 328 131 450 105 528 57|1.58 -15 91 105 119 341 130 457 102 528 59|1.59 -15 93 118 120 354 129 465 99 528 61
tube pelvis utility-belt H |1.34 -108 92 -43 139 59 148 138 88|1.35 -109 94 -34 141 66 147 139 90|1.36 -109 96 10 146 139 92|1.37 -109 98 18 145 139 94
tube head helmet L |.88 -132 44 -55 98 47 128 127 101 181 43|.89 -133 46 -47 100 54 127 133 97 182 45|.90 -133 48 -39 102 61 126 139 93 182 47|.91 -133 50 -31 103 68 125 145 89 182 49
side head brow H |-112 112 74 -195 99 -198 128 -113 109 -96 81 -110|-113 113 71 -196 101 -199 131 -112 108 -94 78 -108|-114 114 68 -197 103 -199 134 -111 107 -92 75 -106|-115 115 65 -198 105 -200 137 -110 106 -90 72 -104
ring head defender-left L |24 6 55 21 91 123|24 6 56 19 92 124|24 6 57 17 93 124|24 6 58 14 94 124
ring head defender-right L |24 6 55 21 -123 -91|24 6 56 19 -124 -92|24 6 57 17 -124 -93|24 6 58 14 -124 -94
bar neck collar D |-81 85 61 65|-82 86 62 66|-82 87 63 67|-
tube upper-arm* impact-sleeve* H |1.16 -51 34 57 65 211 52 330 32|1.17 -52 36 65 65 331 34|1.18 -52 38 73 64 331 36|1.19 -52 40 81 64 331 38
tube forearm* wrist* L |.95 -30 29 56 50 288 26|.96 -31 31 62 50 289 28|.97 -31 33 68 49 289 30|.98 -31 35 74 49 289 32
box hand* vibration-glove* D |-4 -41 128 50 21 39|-5 -42 129 51 24 40|-5 -43 129 52 27 41|-5 -44 129 53 30 42
tube thigh* trousers* D |.85 -45 49 71 107 299 73 434 42|.86 -46 51 80 107 435 44|.87 -46 53 89 106 435 46|.88 -46 55 98 105 435 48
tube shank* shin* H |.90 -50 39 91 75 304 49 434 31|.91 -51 41 100 75 435 33|.92 -51 43 109 74 435 35|.93 -51 45 118 73 435 37
box foot* boot* D |-86 -98 139 54 31 54|-87 -99 140 55 35 55|-87 -99 140 56 40 56|-87 -99 140 56 45 57
box toe* toe* L |-11 0 92 80 18 56|-12 0 93 81 21 57|-12 0 93 82 24 57|-12 0 93 83 27 58
box breaker handlebar D |-29 -329 29 329 12 29|-30 -330 30 330 15 30|-30 -330 30 330 18 30|-30 -330 30 330 21 30
side breaker motor H |-96 96 2 -68 43 -108 238 -108 284 -81 459 -74 498 -41 496 41 453 75 283 82 239 108 44 108 2 70|-97 97 1 -67 45 -109 240 -109 287 -81 461 -75 500 -40 498 40 455 76 286 82 241 109 46 109 1 69|-98 98 0 -66 47 -110 242 -110 290 -81 463 -76 502 -39 500 39 457 77 289 82 243 110 48 110 0 68|-99 99 0 -65 49 -110 244 -110 293 -81 465 -77 504 -38 502 38 459 78 292 82 245 110 50 110 0 67
tube breaker nose D |1 447 62 481 74 526 57 612 44|1 446 63 484 75 531 57 615 45|1 445 64 487 76 536 56 618 46|1 444 65 490 77 541 55 620 47
tube breaker chisel L |.85 601 31 694 35 867 27 960 8|.86 600 32 704 36 871 26 960 9|.87 600 33 714 37 875 25 960 10|.88 600 34 724 38 879 24 960 11
side breaker stroke-gauge C |96 99 84 -67 214 -67 235 -46 207 -29 84 -29|97 101 80 -70 218 -70 242 -46 208 -25 80 -25|98 103 75 -73 223 -73 250 -46 210 -20 75 -20|99 106 69 -77 229 -77 259 -46 213 -14 69 -14
side breaker warning M |96 100 83 21 121 21 139 38 121 56 83 56|97 102 79 19 123 19 144 38 123 59 79 59|-|-
""",{"head":"hdpe-shell","torso":"hi-vis-polyester","hand":"glove","foot":"leather-shoe","toe":"leather-shoe","breaker":"breaker-housing"})
s.write(["A helmeted worker braces a powered pavement breaker with ear defenders and a cyan stroke gauge.","Eine behelmte Arbeitskraft führt einen Aufbruchhammer mit Gehörschutz und cyanfarbener Hubanzeige."],["The wide grip spans both gloves above the faceted motor and tapered chisel.","Der breite Griff spannt zwischen beiden Handschuhen über Motor und spitzem Meißel."],[["Separate chisel, nose, gauge and warning plate.","Getrennter Meißel, Aufnahmekopf, Hubanzeige und Warnfeld.","Housing bolts.","Gehäuseschrauben."],["The motor steps down into a separate nosepiece.","Der Motor verjüngt sich zu einem getrennten Aufnahmekopf.","Grip ribs.","Griffrippen."],["The cyan stroke gauge remains on the motor.","Die cyanfarbene Hubanzeige bleibt am Motor.","Warning plate.","Warnfeld."],["The broad bar and narrow chisel define the tool.","Breiter Quergriff und schmaler Meißel kennzeichnen das Gerät.","Separate collar.","Separater Kragen."]])
