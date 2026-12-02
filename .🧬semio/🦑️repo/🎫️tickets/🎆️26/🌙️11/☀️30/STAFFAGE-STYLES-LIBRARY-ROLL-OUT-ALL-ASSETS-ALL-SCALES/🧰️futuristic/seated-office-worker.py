"""🔷 A seated worker types at a luminous terminal on a chamfered desk, supported by a five-castor office chair."""
from measured_plates import Model
s=Model("seated-office-worker","cotton-shirt")
s.draw("""
box pelvis trousers D |-87 -113 127 129 47 188|-88 -114 128 130 52 189|-88 -114 128 130 57 190|-88 -114 128 130 62 190
box lumbar shirt-tail H |-29 -148 211 73 43 159|-30 -149 210 74 48 159|-30 -150 210 74 53 160|-30 -150 210 74 59 160
tube torso jacket H |1.36 -19 111 42 139 216 142 334 97|1.36 -20 111 208 142 335 98|1.36 -20 112 202 142 335 99|1.36 -20 112 195 142 335 101
bar neck collar L |-19 124 63 59|-20 125 64 60|-20 125 64 60|-20 125 65 60
box head helmet H |-97 -107 138 107 57 78|-98 -108 138 108 64 79|-98 -108 138 108 70 79|-98 -108 138 108 77 79
box arm* sleeves* H |-39 -58 359 58 41 55|-40 -59 360 59 47 56|-40 -59 360 59 52 56|-40 -59 360 59 56 56
bar forearm* wrist* L |-29 261 42 43|-30 262 43 44|-30 262 43 44|-30 262 43 44
box hand* typing-hand* D |-5 -28 102 23 14 42|-5 -29 105 24 17 42|-4 -40 115 26 19 40|0 -65 126 30 25 38
tube thigh* suit* D |1.13 -48 75 82 78 470 54|1.14 -49 76 470 54|1.15 -50 77 470 55|1.16 -50 77 470 56
bar shank* shin* H |-34 427 65 57|-35 428 65 58|-35 428 66 58|-35 428 66 58
floor foot* shoe* D |-52 52 399 0 612 0 623 24 536 85 453 108 403 84|-52 52 400 0 611 0 622 26 533 84 451 106 404 82|-47 47 399 0 673 0 683 23 571 76 450 96 404 75|-46 46 399 0 671 0 683 24 566 77 449 96 405 73
box toe* toe* L |-12 0 84 46 11 52|-12 0 84 47 15 53|-|-
top desk-top desktop H |0 24 0 -573 27 -600 773 -600 800 -573 800 573 773 600 27 600 0 573|0 25 0 -560 40 -600 760 -600 800 -560 800 560 760 600 40 600 0 560|0 25 0 -545 55 -600 745 -600 800 -545 800 545 745 600 55 600 0 545|0 25 0 -531 69 -600 731 -600 800 -531 800 531 731 600 69 600 0 531
bar chair-base hub D |-44 45 39 44|-45 45 40 45|-45 45 40 45|-45 45 40 45
bar chair-column piston L |20 300 37 37|20 300 38 38|20 300 38 38|20 300 38 38
bar chair-column-sleeve casing D |29 240 35 35|28 240 36 36|-|-
box chair-seat upholstered-seat H |-220 7 225 83 32 208|-221 7 226 84 37 209|-222 7 226 84 36 210|-222 7 226 84 38 210
side chair-backrest back-shell L |-220 220 -19 -44 63 -88 486 -88 618 -48 615 16 555 55 57 57 -19 29|-221 221 -20 -42 68 -89 489 -89 618 -45 615 20 550 56 53 58 -20 27|-222 222 -20 -40 73 -90 495 -90 618 -41 613 24 545 57 50 58 -20 25|-222 222 -20 -38 77 -90 501 -90 618 -37 611 27 540 58 46 58 -20 24
top laptop keyboard H |-15 13 -7 -163 7 -178 215 -178 227 -163 227 165 212 179 6 179 -8 163|-16 13 -8 -157 13 -178 207 -178 227 -158 227 159 207 179 13 179 -8 157|-16 13 -8 -150 19 -178 200 -178 227 -151 227 152 200 179 19 179 -8 150|-16 13 -8 -145 25 -178 194 -178 227 -145 227 146 194 179 25 179 -8 145
box screen tablet-frame D |4 -28 226 2 10 177|4 -28 226 2 12 178|4 -28 226 2 14 178|4 -28 226 2 14.5 178
top screen phosphor C |-30 -28 20 -143 38 -162 194 -162 211 -144 211 144 193 161 36 161 20 144|-31 -28 18 -141 40 -165 192 -165 213 -143 213 143 191 164 40 164 18 142|-32 -28 16 -138 42 -168 190 -168 215 -141 215 141 189 167 42 167 16 139|-33 -28 13 -135 45 -171 187 -171 218 -138 218 138 186 171 45 171 13 136
top laptop trackpad M |13 15 17 -43 78 -43 86 -34 86 37 78 44 17 44|13 16 14 -47 80 -47 90 -35 90 40 78 48 14 48|-|-
side desk-leg front-left-leg D |530 570 0 334 9 330 695 330 695 370 0 370|530 570 0 336 13 330 695 330 695 370 0 370|530 570 0 338 17 330 695 330 695 370 0 370|530 570 0 340 21 330 695 330 695 370 0 370
side desk-leg back-left-leg D |530 570 0 -366 9 -370 695 -370 695 -330 0 -330|530 570 0 -364 13 -370 695 -370 695 -330 0 -330|530 570 0 -362 17 -370 695 -370 695 -330 0 -330|530 570 0 -360 21 -370 695 -370 695 -330 0 -330
side desk-leg front-right-leg D |-570 -530 0 334 9 330 695 330 695 370 0 370|-570 -530 0 336 13 330 695 330 695 370 0 370|-570 -530 0 338 17 330 695 330 695 370 0 370|-570 -530 0 340 21 330 695 330 695 370 0 370
side desk-leg back-right-leg D |-570 -530 0 -366 9 -370 695 -370 695 -330 0 -330|-570 -530 0 -364 13 -370 695 -370 695 -330 0 -330|-570 -530 0 -362 17 -370 695 -370 695 -330 0 -330|-570 -530 0 -360 21 -370 695 -370 695 -330 0 -330
side chair-arm-front radial-front H |-37 37 17 -16 48 -22 257 -76 301 -73 302 -44 246 -34 64 18 18 22|-38 38 17 -17 50 -24 259 -77 302 -72 303 -41 245 -31 62 20 18 23|-39 39 17 -18 52 -26 261 -78 303 -71 303 -39 244 -28 60 22 17 23|-39 39 17 -19 55 -27 264 -78 303 -70 303 -37 242 -26 58 22 17 23
box chair-castor-front roller-front D |-37 -25 37 25 12 37|-38 -25 38 25 15 38|-38 -25 38 25 17 38|-38 -25 38 25 19 38
side chair-arm-side-a radial-side-a H |-37 37 17 -16 48 -22 257 -76 301 -73 302 -44 246 -34 64 18 18 22|-38 38 17 -17 50 -24 259 -77 302 -72 303 -41 245 -31 62 20 18 23|-39 39 17 -18 52 -26 261 -78 303 -71 303 -39 244 -28 60 22 17 23|-39 39 17 -19 55 -27 264 -78 303 -70 303 -37 242 -26 58 22 17 23
box chair-castor-side-a roller-side-a D |-37 -25 37 25 12 37|-38 -25 38 25 15 38|-38 -25 38 25 17 38|-38 -25 38 25 19 38
side chair-arm-side-b radial-side-b H |-37 37 17 -16 48 -22 257 -76 301 -73 302 -44 246 -34 64 18 18 22|-38 38 17 -17 50 -24 259 -77 302 -72 303 -41 245 -31 62 20 18 23|-39 39 17 -18 52 -26 261 -78 303 -71 303 -39 244 -28 60 22 17 23|-39 39 17 -19 55 -27 264 -78 303 -70 303 -37 242 -26 58 22 17 23
box chair-castor-side-b roller-side-b D |-37 -25 37 25 12 37|-38 -25 38 25 15 38|-38 -25 38 25 17 38|-38 -25 38 25 19 38
side chair-arm-back-a radial-back-a H |-37 37 17 -16 48 -22 257 -76 301 -73 302 -44 246 -34 64 18 18 22|-38 38 17 -17 50 -24 259 -77 302 -72 303 -41 245 -31 62 20 18 23|-39 39 17 -18 52 -26 261 -78 303 -71 303 -39 244 -28 60 22 17 23|-39 39 17 -19 55 -27 264 -78 303 -70 303 -37 242 -26 58 22 17 23
box chair-castor-back-a roller-back-a D |-37 -25 37 25 12 37|-38 -25 38 25 15 38|-38 -25 38 25 17 38|-38 -25 38 25 19 38
side chair-arm-back-b radial-back-b H |-37 37 17 -16 48 -22 257 -76 301 -73 302 -44 246 -34 64 18 18 22|-38 38 17 -17 50 -24 259 -77 302 -72 303 -41 245 -31 62 20 18 23|-39 39 17 -18 52 -26 261 -78 303 -71 303 -39 244 -28 60 22 17 23|-39 39 17 -19 55 -27 264 -78 303 -70 303 -37 242 -26 58 22 17 23
box chair-castor-back-b roller-back-b D |-37 -25 37 25 12 37|-38 -25 38 25 15 38|-38 -25 38 25 17 38|-38 -25 38 25 19 38
""",{"desk-top":"desk-board","desk-leg":"steel-painted","chair-seat":"fabric-upholstery","chair-backrest":"fabric-upholstery","chair":"pa-plastic","laptop":"laptop-aluminium","screen":"laptop-aluminium","thigh":"wool-blend","shank":"wool-blend","foot":"leather-shoe","toe":"leather-shoe"})
s.write(["A seated worker types at a luminous terminal on a chamfered desk, supported by a five-castor office chair.","Eine sitzende Person tippt an einem Leuchtterminal auf einem abgeschrägten Tisch und sitzt auf einem Bürostuhl mit fünf Rollen."],["The forearms aim toward the keyboard above the desk, with the chair's seat and backrest moving on their own joints.","Die Unterarme zielen über dem Tisch zur Tastatur, Sitz und Lehne bewegen sich an eigenen Gelenken."],[["Separate trackpad, gas sleeve and five castors.","Separates Touchpad, Gasfederhülse und fünf Rollen.","Individual keys.","Einzeltasten."],["The trackpad sits below an illuminated display.","Das Touchpad liegt unter einer beleuchteten Anzeige.","Key legends.","Tastenbeschriftung."],["The chair retains radial legs, column and backrest.","Der Stuhl behält Fußkreuz, Säule und Rückenlehne.","Trackpad and independent shoe tips.","Touchpad und separate Schuhkappen."],["A single luminous screen identifies the workstation.","Ein einzelner Leuchtbildschirm kennzeichnet den Arbeitsplatz.","Piston sleeve.","Kolbenhülse."]])
