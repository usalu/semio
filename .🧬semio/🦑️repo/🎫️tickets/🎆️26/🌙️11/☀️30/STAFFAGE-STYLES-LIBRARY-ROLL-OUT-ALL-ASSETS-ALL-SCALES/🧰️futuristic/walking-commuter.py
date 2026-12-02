"""🔷 A commuter strides in a vented overcoat with a bright diagonal strip on a shoulder bag."""
from measured_plates import Model
s=Model("walking-commuter","wool-coat")
s.draw("""
tube torso commuter-shell H |1.49 -32 96 29 123 143 142 246 119 315 62|1.50 -187 103 -46 115 56 130 153 141 316 64|1.51 -189 105 -42 116 68 131 166 140 316 66|1.52 -191 107 -38 117 80 132 179 139 316 68
tube lumbar inner-jacket H |1.43 -84 89 35 132 137 124 203 86|-|-|-
tube pelvis overcoat D |1.16 -402 128 -329 141 -112 144 47 122 120 81|1.17 -403 129 -314 142 -101 143 121 83|1.18 -403 130 -296 141 -90 142 121 85|1.19 -403 131 -278 140 -79 141 121 87
box neck scarf L |-12 -80 92 95 35 87|-13 -81 93 96 39 89|-13 -82 94 97 43 90|-13 -83 94 98 46 91
tube head mask L |.79 -86 34 -35 82 43 101 103 85 150 29|.80 -87 36 -29 84 50 100 109 81 151 31|.81 -87 38 -22 86 57 99 115 77 151 33|.82 -87 40 -15 87 64 98 121 73 151 35
tube arm* rain-sleeve* H |1 -25 33 46 67 229 49 372 30|1.01 -26 35 54 67 373 32|1.02 -26 37 63 66 373 34|1.03 -26 39 72 66 373 36
tube forearm* sleeve-end* D |1.10 -42 31 43 59 203 42 275 25|1.11 -43 33 50 59 256 27|1.12 -43 35 57 58 253 29|1.13 -43 37 64 58 250 31
box hand-l palm-l L |-9 -38 157 45 26 34|-11 -39 163 47 29 36|-13 -41 169 48 32 38|-14 -42 175 50 35 40
box hand-r palm-r L |-3 -38 125 43 23 32|0 -39 124 44 26 33|3 -41 122 45 28 34|7 -43 119 45 31 35
tube thigh* coat-vent* D |.89 -35 61 39 119 118 103 221 76 331 59 473 36|.90 -36 63 47 119 133 101 240 75 474 38|.91 -36 65 55 118 149 98 261 73 474 40|.92 -36 67 63 117 165 96 282 71 474 42
tube shank* trouser-cuff* H |.90 -38 34 85 69 291 43 427 27|.91 -39 36 92 68 428 29|.92 -39 38 100 67 428 31|.93 -39 40 109 66 428 33
floor foot* city-shoe* D |-50 51 -60 0 154 0 169 17 96 52 0 96 -48 74|-51 52 -61 0 155 0 170 19 92 54 -1 97 -49 73|-51 52 -61 0 156 0 171 21 88 56 -2 97 -50 72|-52 52 -61 0 220 0 235 19 135 52 -3 97 -51 71
box toe* toe* H |-17 0 64 55 13 52|-18 0 65 56 16 53|-19 0 66 57 19 54|-
side bag messenger D |-151 -58 407 -127 443 -164 617 -164 648 -133 648 134 620 163 448 163 407 123|-153 -57 406 -122 449 -165 612 -165 649 -128 649 129 615 164 453 164 406 118|-154 -56 405 -117 455 -165 606 -165 649 -122 649 124 609 165 459 165 405 112|-153 -55 404 -111 462 -165 600 -165 649 -116 649 119 604 165 465 165 404 106
side bag shoulder-strap H |-72 -56 -51 -22 -23 -54 419 -148 426 -129 -19 -32 -27 -16 -12 18 419 127 413 146 -25 40|-74 -55 -52 -23 -22 -55 420 -149 428 -127 -19 -30 -27 -15 -11 17 421 125 412 147 -26 42|-76 -54 -52 -24 -21 -56 421 -150 430 -125 -18 -28 -26 -14 -10 16 423 123 411 148 -27 44|-78 -53 -52 -25 -20 -57 422 -151 432 -123 -17 -26 -25 -13 -9 15 425 121 410 149 -28 46
side bag transit-strip C |-156 -151 448 -119 469 -140 554 128 531 133|-158 -153 443 -119 471 -143 558 127 528 135|-161 -154 437 -118 474 -146 564 126 523 138|-162 -153 430 -117 478 -150 570 125 517 142
side bag pass-holder M |-157 -152 564 -121 611 -121 620 -110 620 -62 564 -62|-160 -154 561 -123 613 -123 623 -110 623 -58 561 -58|-|-
""",{"head":"skin","hand":"skin","neck":"wool-scarf","shank":"wool-trouser","foot":"leather-shoe","toe":"leather-shoe","bag":"leather-bag"})
for view,parts in s.fig.sheets[500].geometry.items():
    s.fig.sheets[500].geometry[view]=[part for part in parts if part['bone']!='hand-r']
s.write(["A commuter strides in a vented overcoat with a bright diagonal strip on a shoulder bag.","Eine pendelnde Person schreitet im geschlitzten Mantel mit diagonal leuchtendem Streifen auf der Umhängetasche."],["The bag hangs at the hip while the two coat vents travel with the thighs.","Die Tasche hängt an der Hüfte, während die beiden Mantelschlitze den Oberschenkeln folgen."],[["Separate pass holder and woven strap.","Separates Kartenfach und Trageriemen.","Coat buttons.","Mantelknöpfe."],["The diagonal catches light on the satchel flap.","Die Diagonale leuchtet auf der Taschenklappe.","Small strap lugs.","Kleine Riemenösen."],["The high scarf and shoulder loop frame the stride.","Hoher Schal und Schulterschlaufe rahmen den Schritt.","Pass holder.","Kartenfach."],["The bright slash crosses the whole bag.","Der Leuchtstreifen quert die gesamte Tasche.","Separate toe shields.","Getrennte Zehenschalen."]])
