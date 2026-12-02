"""🔷 A helmeted worker carries a chamfered cargo box with a luminous routing label."""
from measured_plates import Model
s=Model("worker-carrying-box","cotton-clothing")
s.draw("""
tube torso lifting-vest H |1.52 -13 88 71 115 302 130 432 108 510 57|1.53 -14 90 83 116 316 130 438 107 511 59|1.54 -15 92 96 117 329 129 445 105 511 61|1.55 -15 94 109 118 341 128 452 104 511 63
box pelvis tool-belt D |-104 -126 133 144 51 185|-105 -128 134 145 57 186|-105 -130 134 146 63 187|-105 -132 134 147 69 188
tube head hardhat L |.86 -128 40 -44 101 49 132 118 112 175 46|.87 -129 42 -37 102 55 131 124 108 176 48|.88 -129 44 -30 104 61 130 130 104 176 50|.89 -129 46 -23 105 67 129 136 101 176 52
side head peak H |-113 113 68 -188 92 -192 113 -126 98 -102 71 -113| -114 114 65 -189 94 -193 116 -125 97 -100 68 -111|-115 115 62 -190 96 -193 119 -124 96 -98 65 -109|-116 116 59 -191 98 -193 122 -123 95 -96 62 -107
bar neck collar D |-78 82 59 65|-79 83 60 66|-80 84 61 67|-
tube upper-arm* sleeves* H |1.15 -49 35 48 63 218 49 319 31|1.16 -50 37 56 63 320 33|1.17 -50 39 64 62 320 35|1.18 -50 41 72 62 320 37
tube forearm* wrist* L |.95 -29 27 49 48 279 25|.96 -30 29 55 48 280 27|.97 -30 31 61 47 280 29|.98 -30 33 67 47 280 31
box hand* load-glove* D |-4 -41 124 47 19 37|-5 -42 125 48 22 38|-5 -43 125 49 25 39|-5 -44 125 50 28 40
tube thigh* work-trousers* D |.84 -43 45 63 104 277 72 420 41|.85 -44 47 71 104 421 43|.86 -44 49 80 103 421 45|.87 -44 51 89 102 421 47
tube shank* shin* H |.90 -48 36 83 72 286 48 420 29|.91 -49 38 92 72 421 31|.92 -49 40 101 71 421 33|.93 -49 42 110 70 421 35
box foot* steel-boot* D |-83 -95 134 52 27 53|-84 -96 135 53 31 54|-84 -96 135 54 36 55|-84 -96 135 54 41 55
box toe* toe-shield* L |-11 0 89 77 17 53|-12 0 90 78 20 54|-12 0 90 79 23 55|-12 0 90 80 26 55
side box-r cargo-shell H |17 417 -150 -202 -117 -235 118 -235 150 -203 150 34 119 65 -120 65 -150 35|17 417 -150 -197 -112 -235 113 -235 150 -198 150 29 114 65 -115 65 -150 30|17 417 -150 -190 -105 -235 106 -235 150 -191 150 22 107 65 -108 65 -150 23|17 417 -150 -182 -97 -235 98 -235 150 -183 150 14 99 65 -100 65 -150 15
side box-r routing-label C |417 420 -93 -169 -32 -169 -32 -141 29 -141 29 -114 -93 -114|417 422 -97 -173 -27 -173 -27 -142 35 -142 35 -110 -97 -110|417 424 -103 -178 -21 -178 -21 -143 42 -143 42 -105 -103 -105|417 426 -109 -184 -14 -184 -14 -144 50 -144 50 -99 -109 -99
side box-r tamper-seal M |416 421 67 -185 91 -185 108 -168 108 -125 84 -125 67 -143|416 423 63 -189 93 -189 112 -167 112 -121 84 -121 63 -142|-|-
""",{"head":"hdpe-shell","torso":"hi-vis-polyester","hand":"glove","foot":"leather-shoe","toe":"leather-shoe","box":"cardboard"})
s.write(["A helmeted worker carries a chamfered cargo box with a luminous routing label.","Eine behelmte Arbeitskraft trägt einen abgefasten Frachtkasten mit leuchtendem Versandetikett."],["The load moves with the right grip while the opposite glove supports the near corner.","Die Last folgt dem rechten Griff, der andere Handschuh stützt die vordere Ecke."],[["Separate routing label and tamper seal.","Getrenntes Versandetikett und Prüfsiegel.","Corrugations.","Wellpappenstruktur."],["The label turns across the cargo face.","Das Etikett knickt über die Kastenfläche.","Printed serials.","Seriennummern."],["The illuminated label identifies the box.","Das Leuchtetikett kennzeichnet den Kasten.","Tamper seal.","Prüfsiegel."],["The beveled load stays between the gloves.","Die abgefaste Last bleibt zwischen den Handschuhen.","Separate collar.","Separater Kragen."]])
