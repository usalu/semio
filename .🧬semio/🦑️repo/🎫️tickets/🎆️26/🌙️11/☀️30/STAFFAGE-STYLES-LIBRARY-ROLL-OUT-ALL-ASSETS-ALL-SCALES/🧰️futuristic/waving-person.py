"""🔷 A greeter raises a luminous palm beside the head, with separate fingers at the two larger scales."""
from measured_plates import Model
s=Model("waving-person","fleece-sweatshirt")
s.draw("""
tube torso windbreaker H |1.45 -264 78 -179 112 43 133 180 109 296 39|1.46 -265 80 -167 114 54 132 185 106 297 41|1.47 -266 82 -155 115 65 131 191 103 297 43|1.48 -266 84 -143 115 76 130 198 100 297 45
tube pelvis joggers D |1.51 -102 59 -38 104 39 110 86 66|1.52 -103 61 -33 105 44 109 87 68|1.53 -103 63 8 109 87 70|1.54 -103 65 13 109 87 72
bar neck collar D |-41 115 49 53|-42 116 50 54|-42 117 51 55|-42 117 52 56
tube head mask L |.79 -74 34 -29 83 42 100 104 79 154 29|.80 -75 36 -22 85 48 99 108 76 155 31|.81 -75 38 -15 86 54 98 113 73 155 33|.82 -75 40 -8 87 60 97 118 70 155 35
tube arm* arms* H |1.08 -30 29 47 52 210 42 340 25|1.09 -31 31 54 52 341 27|1.10 -31 33 61 51 341 29|1.11 -31 35 68 51 341 31
tube forearm* forearm* L |1 -38 27 44 47 199 33 257 22|1.01 -36 28 49 47 255 23|1.02 -31 29 55 46 253 24|1.03 -28 30 61 46 250 25
box hand-l palm-l L |-10 -39 163 39 22 32|-10 -40 167 40 25 33|-10 -41 174 41 28 34|-10 -42 181 42 31 35
box hand-r palm-r H |-18 -38 105 39 20 18|-16 -39 107 40 22 19|-12 -41 170 42 26 24|-10 -43 180 43 30 28
side hand-r greeting-light C |18 22 16 -24 64 -26 81 -11 82 18 68 28 19 24|19 24 13 -25 66 -27 84 -11 85 19 69 29 16 25|24 30 12 -28 117 -30 138 -9 137 24 119 33 15 28|28 36 9 -30 123 -32 146 -9 144 25 124 35 12 30
bar index-proximal-r index L |0 69 8 8|0 70 9 9|-|-
bar middle-proximal-r middle L |0 76 9 9|0 77 10 10|-|-
bar ring-proximal-r ring L |0 70 8 8|0 71 9 9|-|-
bar little-proximal-r little L |0 54 7 7|0 55 8 8|-|-
bar thumb-proximal-r thumb L |0 42 9 9|0 43 10 10|-|-
tube thigh* trousers* D |.91 -29 36 44 90 300 61 440 34|.92 -30 38 51 90 441 36|.93 -30 40 58 89 441 38|.94 -30 42 65 89 441 40
tube shank* shin* H |.84 -26 31 87 66 284 43 427 26|.85 -27 33 94 66 428 28|.86 -27 35 102 65 428 30|.87 -27 37 110 65 428 32
floor foot* trainers* D |-48 49 -62 0 142 0 154 16 91 44 -3 75 -51 61|-49 50 -62 0 143 0 155 18 87 46 -4 76 -52 60|-49 50 -62 0 144 0 156 20 83 48 -5 76 -53 59|-42 42 -62 0 199 0 213 19 124 44 -6 76 -54 58
box toe* toe* L |-3 0 62 42 11 48|-4 0 63 43 14 49|-4 0 63 44 17 50|-
box belt-bag belt-pouch D |0 -28 117 29 15 114|0 -29 118 30 18 115|0 -30 118 30 21 115|-
""",{"head":"skin","hand":"skin","index":"skin","middle":"skin","ring":"skin","little":"skin","thumb":"skin","thigh":"denim","shank":"denim","foot":"canvas-sneaker","toe":"canvas-sneaker","belt-bag":"nylon-belt-bag"})
s.write(["A greeter raises a luminous palm beside the head, with separate fingers at the two larger scales.","Eine grüßende Person hebt eine leuchtende Hand neben den Kopf, mit getrennten Fingern in den beiden größeren Maßstäben."],["The raised right palm turns outward while the left sleeve hangs beside the belt pouch.","Die rechte Handfläche dreht sich nach außen, während der linke Ärmel neben der Gürteltasche hängt."],[["Separate finger bars and luminous palm.","Getrennte Fingerstege und Leuchthandfläche.","Fine skin creases.","Feine Hautlinien."],["Five fingers remain on the raised hand.","Fünf Finger bleiben an der erhobenen Hand.","Seam stitches.","Nahtstiche."],["The broad luminous palm replaces the finger bars.","Die breite Leuchthandfläche ersetzt die Fingerstege.","Finger subdivisions.","Fingerglieder."],["A glowing palm punctuates the waving silhouette.","Eine leuchtende Handfläche zeichnet die Winksilhouette aus.","Separate belt pouch.","Getrennte Gürteltasche."]])
