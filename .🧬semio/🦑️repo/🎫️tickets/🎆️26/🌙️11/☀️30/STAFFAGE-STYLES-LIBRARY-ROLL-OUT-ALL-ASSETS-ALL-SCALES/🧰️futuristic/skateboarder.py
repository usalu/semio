"""🔷 A skater balances on an upturned deck with a cyan strip and independently rolling wheels."""
from measured_plates import Model
s=Model("skateboarder","fleece-cotton")
s.draw("""
tube torso street-jacket H |1.36 -87 83 73 112 342 130 417 118 481 87 529 45|1.37 -88 83 166 115 347 130 471 86 530 45|1.38 -88 83 168 115 353 129 469 88 530 45|1.38 -88 83 170 115 357 129 471 87 530 45
box pelvis hips D |-112 -99 100 133 45 179|-113 -100 100 134 50 180|-114 -100 100 134 55 180|-114 -100 100 134 60 180
bar neck collar D |-52 94 63 60|-|-|-
box hood-yoke hood L |-141 -118 83 114 44 138|-142 -120 84 115 51 139|-|-
box head helmet H |-141 -138 170 103 58 92|-142 -139 171 104 65 93|-142 -139 171 104 73 93|-142 -139 171 104 80 93
tube upper-arm* sleeves* H |1.03 -42 56 65 59 371 42|1.04 -43 57 371 43|1.05 -44 58 371 43|1.05 -44 59 371 44
bar forearm* wrist* L |-43 261 49 49|-44 262 49 50|-44 262 50 50|-44 262 50 50
box hand* palm* D |-8 -40 143 49 22 37|-9 -41 142 50 25 38|-10 -42 141 50 28 38|-10 -42 140 50 31 38
tube thigh* trousers* D |.98 -107 22 -61 72 35 94 222 74 424 55 467 18|.99 -108 24 -54 77 30 94 420 55 467 20|1 -108 26 -41 81 30 93 422 53 467 21|1 -108 29 18 94 423 53 467 22
tube shank* shin* H |.83 -47 72 112 74 438 51|.84 -48 73 438 52|.85 -49 73 438 52|.86 -49 74 438 52
floor foot* skate-shoes* L |-52 56 -66 -249 143 -249 152 -225 91 -182 2 -162 -57 -185|-52 56 -66 -249 144 -249 152 -223 86 -180 -2 -162 -58 -185|-52 57 -66 -249 144 -249 152 -221 82 -179 -5 -162 -59 -186|-52 57 -66 -249 208 -249 221 -225 132 -183 -8 -161 -59 -187
box toe* toe* D |-11 -30 83 26 10 54|-11 -31 83 27 13 54|-11 -32 83 27 16 54|-
side board deck H |-99 99 -403 33 -339 22 -245 -5 233 -6 327 18 406 42 408 51 365 53 234 12 -236 12 -364 52 -404 49|-100 100 -404 32 -341 20 -245 -6 234 -7 330 17 407 42 408 52 365 53 233 13 -234 13 -365 53 -404 49|-101 101 -405 31 -344 18 -244 -7 235 -8 334 16 408 42 409 52 364 53 231 14 -232 14 -366 53 -405 49|-102 102 -405 29 -347 16 -244 -8 236 -9 338 15 409 41 410 50 361 50 230 13 -231 13 -366 50 -405 47
top board deck-light C |12 15 -238 -76 180 -76 228 -58 185 -43 -194 -43|13 17 -237 -78 179 -78 232 -57 186 -37 -194 -37|14 19 -238 -82 181 -82 236 -55 187 -30 -196 -30|13 20 -239 -87 184 -87 241 -54 188 -18 -199 -18
box board front-truck D |179 -61 231 -5 12 95|178 -62 232 -5 15 96|177 -63 233 -5 18 97|157 -85 253 -4 25 101
box board rear-truck D |-231 -61 -179 -5 12 95|-232 -62 -178 -5 15 96|-233 -63 -177 -5 18 97|-253 -85 -157 -4 25 101
ring wheel-f front-wheel-l L |0 0 27 8 68 101|0 0 27 9 68 102|0 0 27 10 67 102|-
ring wheel-f front-wheel-r L |0 0 27 8 -101 -68|0 0 27 9 -102 -68|0 0 27 10 -102 -67|-
ring wheel-r rear-wheel-l L |0 0 27 8 68 101|0 0 27 9 68 102|0 0 27 10 67 102|-
ring wheel-r rear-wheel-r L |0 0 27 8 -101 -68|0 0 27 9 -102 -68|0 0 27 10 -102 -67|-
top board tail-marker M |27 31 -348 -44 -317 -44 -304 -31 -331 26 -354 26|28 32 -351 -49 -316 -49 -301 -34 -330 30 -359 30|-|-
""",{"board":"maple","wheel":"polyurethane","thigh":"twill","shank":"twill","foot":"skate-shoe","toe":"skate-shoe"})
s.write(["A skater balances on an upturned deck with a cyan strip and independently rolling wheels.","Eine skatende Person balanciert auf einem aufgebogenen Deck mit Cyanstreifen und unabhängig rollenden Rädern."],["The shoulders lean above the narrow board while the knees and ankles can bend through the push cycle.","Die Schultern neigen sich über dem schmalen Brett, Knie und Knöchel beugen sich beim Abstoßen."],[["Separate trucks, four wheels and a tail marker.","Getrennte Achsen, vier Räder und ein Hecksignal.","Grip texture.","Griptape-Struktur."],["Wheel rings remain separate under the illuminated deck.","Radringe bleiben unter dem Leuchtdeck getrennt.","Small axle hardware.","Kleine Achsbeschläge."],["The broad luminous stripe follows the board.","Der breite Leuchtstreifen folgt dem Brett.","Hood insert and rear marker.","Kapuzenplatte und Hecksignal."],["Axle blocks carry the kicked deck silhouette.","Achsblöcke tragen die aufgebogene Decksilhouette.","Separate wheel rings.","Separate Radringe."]])
