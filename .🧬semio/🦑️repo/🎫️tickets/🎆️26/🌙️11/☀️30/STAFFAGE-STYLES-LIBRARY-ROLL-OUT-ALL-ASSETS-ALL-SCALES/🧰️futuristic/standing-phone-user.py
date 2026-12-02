"""🔷 A listener checks a glowing handset below an illuminated headphone band."""
from measured_plates import Model
s=Model("standing-phone-user","fleece-sweatshirt")
s.draw("""
tube torso long-shell H |1.31 -132 97 -48 125 219 144 357 118 478 53|1.32 -133 99 -39 127 225 143 363 116 479 54|1.33 -133 101 -29 128 231 142 359 118 479 55|1.34 -133 103 -22 128 237 141 357 118 479 56
tube pelvis joggers D |1.45 -102 65 -29 111 53 114 106 64|1.46 -103 67 -24 112 56 113 107 66|1.47 -103 69 14 114 107 67|1.47 -103 71 16 114 107 69
bar neck ribbed-neck D |-61 119 58 57|-62 120 59 58|-63 121 60 59|-63 122 61 60
box head face L |-69 -96 158 97 64 77|-70 -97 159 98 68 78|-71 -98 160 99 72 79|-71 -99 161 100 76 80
side head ear-pad-left V |77 87 27 -39 70 -42 92 -22 94 18 70 36 33 32 19 9|77 88 25 -40 72 -43 93 -21 95 19 71 37 31 33 18 9|77 88 24 -41 73 -44 95 -20 96 20 72 38 29 34 17 10|77 89 23 -42 74 -45 97 -19 97 21 73 39 27 35 16 10
side head ear-pad-right V |-87 -77 27 -39 70 -42 92 -22 94 18 70 36 33 32 19 9|-88 -77 25 -40 72 -43 93 -21 95 19 71 37 31 33 18 9|-88 -77 24 -41 73 -44 95 -20 96 20 72 38 29 34 17 10|-89 -77 23 -42 74 -45 97 -19 97 21 73 39 27 35 16 10
top head headset-band C |-17 14 87 -87 118 -82 150 -54 164 -17 164 21 150 56 119 82 88 87 92 77 113 68 138 44 148 15 148 -13 138 -42 113 -66 92 -77|-18 15 86 -88 120 -83 151 -55 165 -17 165 22 151 57 120 83 87 88 92 76 113 66 137 42 147 15 147 -13 137 -41 112 -65 92 -76|-19 16 84 -88 120 -83 153 -55 165 -16 165 23 153 57 120 83 85 88 91 74 112 64 135 41 145 15 145 -13 135 -40 111 -63 91 -74|-21 18 81 -89 120 -84 154 -56 165 -16 165 25 154 58 120 84 82 89 90 72 110 61 132 40 143 15 143 -13 132 -39 109 -61 89 -72
tube ponytail tied-hair D |.84 -16 13 20 28 68 25 121 11|.85 -17 14 23 29 71 24 122 13|.86 -18 15 27 29 122 14|-
tube arm* sleeves* H |.96 -36 38 55 56 237 46 337 29|.97 -37 39 61 56 338 31|.98 -38 40 67 55 338 33|.99 -38 42 74 55 338 34
tube forearm* cuffs* D |.95 -25 28 52 47 247 26|.96 -26 30 55 47 248 27|.97 -26 31 60 46 248 28|.98 -26 32 66 46 248 29
box hand* palm* L |-12 -37 145 48 32 24|-13 -38 147 49 34 25|-13 -39 154 51 36 25|-13 -40 164 53 39 26
box phone handset V |0 -35 146 35 6 4|0 -36 147 36 8 4|0 -36 147 36 10 5|-
side phone screen C |4 5 10 -28 133 -28 137 -23 137 25 132 29 10 29|4 6 9 -29 134 -29 138 -23 138 25 132 30 9 30|5 8 8 -30 136 -30 139 -22 139 25 132 31 8 31|-
side hand-r comms-panel C |-|-|-|-27 33 32 -28 125 -28 138 -16 139 25 124 35 32 35
tube thigh* trousers* D |.89 -68 34 -13 78 65 93 316 66 452 38|.90 -69 35 -7 80 74 92 453 39|.91 -69 37 -1 81 79 92 453 40|.91 -69 40 20 90 85 92 453 42
tube shank* calf* H |.83 -36 36 88 68 255 50 381 29|.84 -37 37 94 68 382 30|.84 -38 39 100 67 382 31|.85 -38 40 107 67 382 32
floor foot* split-boots* D |-51 52 -74 0 142 0 155 18 115 45 4 91 -59 76|-52 53 -74 0 143 0 156 20 109 47 3 92 -60 75|-52 54 -74 0 143 0 156 22 103 49 2 92 -61 74|-53 54 -74 0 144 0 156 24 98 51 0 92 -62 73
box toe* toe-shield* L |-6 0 54 52 13 48|-7 0 55 53 16 49|-7 0 55 54 19 50|-7 0 55 55 22 50
""",{"head":"headphone-polymer","ponytail":"hair","phone":"phone-glass-metal","hand":"skin","thigh":"denim","shank":"denim","foot":"canvas-sneaker","toe":"canvas-sneaker"})
s.write(["A listener checks a glowing handset below an illuminated headphone band.","Eine Person liest das leuchtende Mobiltelefon unter einem beleuchteten Kopfhörerbügel."],["The bowed head and inward-bent wrists frame the screen.","Gesenkter Kopf und einwärts gebeugte Handgelenke rahmen den Bildschirm."],[["Separate ear pads, hair tie and phone screen.","Getrennte Ohrmuscheln, Haarband und Bildschirm.","Fabric weave.","Gewebestruktur."],["A continuous cyan arch connects the ear pads.","Ein durchgehender Cyanbügel verbindet die Ohrmuscheln.","Headphone seams.","Kopfhörernähte."],["The tied hair and handheld display remain distinct.","Zopf und Handdisplay bleiben getrennt.","Screen icons.","Bildschirmsymbole."],["The hand carries a single bright panel.","Die Hand trägt ein einzelnes Leuchtfeld.","Separate handset and ponytail.","Separates Gerät und Zopf."]])
