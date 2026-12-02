"""🔷 A tour guide directs visitors with a pointer and a forked holographic flag."""
from measured_plates import Model
s=Model("tour-guide","softshell")
s.draw("""
tube torso guide-coat H |1.49 -188 92 -128 119 189 134 328 122 474 56|1.50 -189 94 -116 120 201 133 340 117 475 58|1.51 -189 96 -104 120 213 132 348 113 475 60|1.52 -189 98 -92 120 225 131 357 109 475 62
tube pelvis waistband D |1.54 -129 67 -81 105 -34 114 29 66|1.55 -130 69 -77 106 -31 113 30 68|1.56 -130 71 -47 112 30 70|1.57 -130 73 -44 111 30 72
bar neck collar D |-39 90 51 59|-40 91 52 60|-40 91 53 61|-40 91 54 62
tube head mask L |.86 -60 40 -16 86 58 99 133 75 188 27|.87 -61 42 -10 87 64 98 137 72 189 29|.88 -61 44 -4 88 71 97 142 69 190 31|.89 -61 46 2 89 78 96 146 67 191 33
side head peak H |-86 86 92 -194 104 -200 129 -134 134 -53 113 -49 102 -113|-87 87 90 -195 104 -201 131 -134 136 -51 112 -47 100 -113|-88 88 87 -196 104 -201 133 -133 138 -50 111 -45 98 -113|-89 89 84 -197 104 -201 135 -132 140 -49 110 -43 96 -113
tube upper-arm* sleeves* H |1.13 -9 36 66 58 227 47 363 32|1.14 -10 38 72 58 364 34|1.15 -10 40 79 57 364 36|1.16 -10 42 86 57 364 38
tube forearm* cuffs* D |.97 -38 32 41 55 219 30|.98 -39 34 47 55 220 32|.99 -39 36 53 54 220 33|1 -39 38 60 54 220 34
box hand* palm* L |-29 -39 109 47 23 43|-30 -40 110 48 26 44|-30 -41 110 49 29 45|-30 -42 110 50 32 46
tube thigh* trousers* D |.90 40 64 97 98 286 72 442 39|.91 40 66 104 97 443 41|.92 40 68 111 96 443 43|.93 40 70 119 95 443 45
tube shank* shin* H |.87 -36 38 87 72 291 47 417 30|.88 -37 40 95 71 418 32|.89 -37 42 103 70 418 34|.90 -37 44 112 69 418 36
side foot* boot* D |-51 51 -74 -55 -55 -81 143 -81 155 -61 138 -37 28 16 -45 16 -74 -6|-52 52 -75 -55 -55 -82 145 -82 157 -60 136 -35 25 17 -46 17 -75 -7|-52 52 -75 -54 -54 -83 146 -83 158 -59 134 -33 22 17 -47 17 -75 -8|-53 53 -75 -53 -53 -83 224 -83 240 -61 216 -38 21 17 -48 17 -75 -9
box toe* toe* L |-7 0 86 55 14 51|-8 0 87 56 17 52|-8 0 87 56 20 52|-
bar pointer wand L |-55 554 5 5|-55 554 6 6|-55 554 7 7|-55 554 9 9
bar flag-pole mast D |-330 1012 10 10|-330 1012 11 11|-330 1012 12 12|-330 1012 14 14
side flag pennant H |-21 20 4 0 447 41 458 75 335 153 413 225 11 319 4 286|-23 22 4 0 447 39 458 76 331 153 415 227 12 320 4 285|-25 24 4 0 447 37 458 77 327 154 417 229 13 320 4 283|-28 27 4 0 447 35 458 78 323 155 419 231 14 320 4 281
side flag beacon C |20 28 49 57 320 78 280 106 88 95 88 218 49 227|22 30 47 54 328 76 282 109 91 96 91 220 47 231|24 32 44 50 337 74 283 113 94 98 94 222 44 235|27 36 40 46 346 71 284 118 98 100 98 225 40 240
bar pointer illuminated-tip M |491 554 7 7|480 554 8 8|-|-
""",{"head":"cap-fabric","hand":"skin","thigh":"cotton-clothing","shank":"cotton-clothing","foot":"leather-shoe","toe":"leather-shoe","pointer":"pointer-aluminium","flag-pole":"pointer-aluminium","flag":"flag-textile"})
s.write(["A tour guide directs visitors with a pointer and a forked holographic flag.","Eine Führungsperson weist mit Zeigestab und gegabelter Hologrammfahne den Weg."],["A light chevron spans the broad flag above the narrow pole.","Ein Leuchtwinkel durchzieht die breite Fahne am schmalen Mast."],[["Separate wand tip and bright flag inset.","Getrennte Stabspitze und leuchtender Fahneneinsatz.","Fabric stitching.","Stoffnähte."],["The forked fly breaks the flag silhouette.","Das gegabelte Flugteil gliedert die Fahnensilhouette.","Glove seams.","Handschuhnähte."],["The luminous flag retains the direction cue.","Die Leuchtfahne erhält den Richtungshinweis.","Wand tip light.","Leuchtende Stabspitze."],["The pointer and mast remain independent.","Zeigestab und Mast bleiben unabhängig.","Separate toe shields.","Getrennte Zehenschalen."]])
