"""🔷 A seated rider propels an angular wheelchair with luminous handrims and swept three-spoke wheels."""
from measured_plates import Model
s=Model("wheelchair-user","fleece")
s.draw("""
tube torso seated-parka H |1.36 -228 93 -140 118 68 146 207 124 339 51|1.37 -229 95 -128 120 79 145 213 121 340 53|1.38 -230 97 -116 122 90 144 219 118 340 55|1.39 -230 99 -104 123 101 143 225 115 340 57
tube pelvis seat-liner D |1.65 -98 70 -29 113 49 118 119 74|1.66 -99 72 -22 114 56 117 120 76|1.67 -99 74 9 116 120 78|-
bar neck collar D |-34 123 50 55|-35 124 51 56|-35 125 52 57|-
tube head knit-mask L |.80 -128 37 -49 90 39 106 103 85 141 35|.81 -129 39 -42 91 45 105 109 81 142 37|.82 -130 41 -34 93 51 104 115 77 142 39|.83 -130 43 -26 94 57 103 120 74 142 41
tube arm* push-sleeve* H |1.06 -49 31 51 58 209 46 359 30|1.07 -50 33 58 58 360 32|1.08 -50 35 65 57 360 34|1.09 -50 37 72 57 360 36
tube forearm* cuffs* L |1.06 -42 29 43 47 245 25|1.07 -43 31 49 47 246 27|1.08 -43 33 55 46 246 29|1.09 -43 35 61 46 246 31
box hand* driving-glove* D |-26 -58 164 30 25 41|-27 -60 166 31 29 42|-27 -62 167 32 33 43|-27 -64 168 33 37 44
tube thigh* lap* D |1.13 -49 43 53 80 325 60 489 38|1.14 -50 45 61 80 490 40|1.15 -50 47 69 79 490 42|1.16 -50 49 77 79 490 44
tube shank* shin* H |.88 -39 31 76 64 286 43 419 27|.89 -40 33 84 64 420 29|.90 -40 35 92 63 420 31|.91 -40 37 101 63 420 33
floor foot* trainers* H |-53 54 488 96 690 96 706 114 645 145 556 192 501 164|-54 55 488 95 691 95 706 116 641 147 554 187 500 163|-54 55 488 93 768 93 783 114 682 148 551 183 499 161|-55 55 486 86 760 86 776 111 676 148 548 186 497 160
box toe* toe* D |-9 -44 78 12 13 53|-10 -45 79 12 16 54|-|-
side frame rail-l H |190 226 -91 166 -56 192 365 173 401 138 549 -204 564 -223 548 -237 527 -221 379 97 350 139 -58 153 -82 136|189 227 -91 166 -54 193 367 174 404 138 550 -203 565 -222 548 -238 525 -221 377 96 348 137 -58 151 -83 134|188 228 -92 166 -52 194 369 175 407 138 552 -202 566 -221 548 -239 523 -221 375 94 346 135 -58 149 -84 132|187 229 -93 166 -50 195 371 176 410 138 554 -201 566 -220 548 -238 521 -220 373 92 344 133 -58 147 -85 130
side frame rail-r H |-226 -190 -91 166 -56 192 365 173 401 138 549 -204 564 -223 548 -237 527 -221 379 97 350 139 -58 153 -82 136|-227 -189 -91 166 -54 193 367 174 404 138 550 -203 565 -222 548 -238 525 -221 377 96 348 137 -58 151 -83 134|-228 -188 -92 166 -52 194 369 175 407 138 552 -202 566 -221 548 -239 523 -221 375 94 346 135 -58 149 -84 132|-229 -187 -93 166 -50 195 371 176 410 138 554 -201 566 -220 548 -238 521 -220 373 92 344 133 -58 147 -85 130
box frame seat D |-70 140 380 249 21 228|-71 139 381 250 26 229|-71 139 381 251 32 230|-71 139 381 251 38 230
side frame seat-back H |-228 228 -155 532 -145 553 -111 553 -64 248 -72 224 -99 225|-229 229 -156 530 -145 554 -109 554 -63 250 -72 225 -101 225|-230 230 -156 528 -144 555 -107 555 -63 252 -73 225 -103 225|-230 230 -156 526 -143 555 -105 555 -63 254 -74 225 -105 225
box frame footplate D |542 -244 714 -218 8 213|542 -244 715 -217 9 214|542 -249 715 -216 11 215|541 -238 566 -214 8 215
ring rear-wheel main-l H |0 0 305 279 246 283|0 0 305 277 245 284|0 0 302 273 244 285|0 0 305 269 243 286
ring rear-wheel main-r H |0 0 305 279 -283 -246|0 0 305 277 -284 -245|0 0 302 273 -285 -244|0 0 305 269 -286 -243
ring rear-wheel pushrim-l C |0 0 278 264 304 320|0 0 278 262 303 320|0 0 278 259 301 320|0 0 278 255 299 320
ring rear-wheel pushrim-r C |0 0 278 264 -320 -304|0 0 278 262 -320 -303|0 0 278 259 -320 -301|0 0 278 255 -320 -299
side rear-wheel spoke-l L |269 282 -269 -72 -256 -98 -7 -19 187 -208 210 -188 24 6 80 263 50 272 -17 22|268 283 -270 -72 -255 -100 -8 -21 187 -210 212 -187 26 7 82 264 49 274 -18 24|267 284 -271 -71 -254 -102 -9 -23 186 -212 214 -186 28 8 84 265 48 276 -19 26|266 285 -272 -70 -253 -104 -10 -25 185 -214 216 -185 30 9 86 266 47 278 -20 28
side rear-wheel spoke-r L |-282 -269 -269 -72 -256 -98 -7 -19 187 -208 210 -188 24 6 80 263 50 272 -17 22|-283 -268 -270 -72 -255 -100 -8 -21 187 -210 212 -187 26 7 82 264 49 274 -18 24|-284 -267 -271 -71 -254 -102 -9 -23 186 -212 214 -186 28 8 84 265 48 276 -19 26|-285 -266 -272 -70 -253 -104 -10 -25 185 -214 216 -185 30 9 86 266 47 278 -20 28
ring castor front-l D |0 0 68 21 211 253|0 0 68 22 210 253|0 0 68 23 209 253|0 0 68 25 208 253
ring castor front-r D |0 0 68 21 -253 -211|0 0 68 22 -253 -210|0 0 68 23 -253 -209|0 0 68 25 -253 -208
""",{"head":"knit-wool","hand":"leather-glove","pelvis":"denim","thigh":"denim","shank":"denim","foot":"canvas-sneaker","toe":"canvas-sneaker","frame":"aluminium","rear-wheel":"rubber","castor":"rubber"})
for view,parts in s.fig.sheets[500].geometry.items():
    s.fig.sheets[500].geometry[view]=[part for part in parts if part['bone'] not in ('hand-l','hand-r')]
s.write(["A seated rider propels an angular wheelchair with luminous handrims and swept three-spoke wheels.","Eine sitzende Person treibt einen kantigen Rollstuhl mit leuchtenden Greifreifen und geschwungenen Dreispeichenrädern an."],["The seat spans the side rails above the paired castors and forward footplate.","Der Sitz spannt zwischen den Seitenholmen über den Lenkrollen und der vorderen Fußplatte."],[["Separate handrims, swept spokes and footplate.","Getrennte Greifreifen, geschwungene Speichen und Fußplatte.","Spoke nipples.","Speichennippel."],["Cyan handrims sit outboard of the drive wheels.","Cyanfarbene Greifreifen liegen außerhalb der Antriebsräder.","Upholstery seams.","Polsternähte."],["The forward footplate supports both shoes.","Die vordere Fußplatte stützt beide Schuhe.","Toe divisions.","Zehenteilung."],["The chair keeps its paired drive wheels and castors.","Beide Antriebsräder und Lenkrollen bleiben erhalten.","Separate neck and seat liner.","Separater Hals und Sitzfutter."]])
