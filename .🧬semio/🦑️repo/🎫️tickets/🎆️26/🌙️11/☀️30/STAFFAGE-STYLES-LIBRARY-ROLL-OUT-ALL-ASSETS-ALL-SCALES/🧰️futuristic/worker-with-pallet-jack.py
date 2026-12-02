"""🔷 A worker pulls a pallet jack carrying a chamfered shipment with a luminous scan stripe."""
from measured_plates import Model
s=Model("worker-with-pallet-jack","hivis-softshell")
s.draw("""
tube torso high-vis-shell H |1.43 -128 89 -47 119 201 140 371 116 505 50|1.44 -129 91 -37 121 213 139 378 113 506 52|1.45 -130 93 -27 122 225 138 386 110 506 54|1.46 -130 95 -17 123 237 137 394 107 506 56
tube pelvis trousers D |1.47 -98 62 -32 103 43 112 102 64|1.48 -99 64 -26 104 49 111 103 66|1.49 -99 66 8 110 103 68|-
bar neck collar D |-19 123 58 55|-20 124 59 56|-20 125 60 57|-20 125 61 58
tube head knit-cap L |.80 -55 38 1 88 63 108 126 86 181 34|.81 -56 40 8 90 70 107 132 82 182 36|.82 -56 42 15 91 77 106 138 78 182 38|.83 -56 44 22 92 84 105 144 74 182 40
tube arm* work-sleeve* H |1.07 -33 32 59 60 236 47 371 29|1.08 -34 34 66 60 372 31|1.09 -34 36 73 59 372 33|1.10 -34 38 81 59 372 35
tube forearm* wrist* L |.95 -31 27 48 46 249 24|.96 -32 29 54 46 250 26|.97 -32 31 60 45 250 28|.98 -32 33 66 45 250 30
box hand* grip* D |-5 -54 128 30 18 44|-6 -55 130 31 21 45|-6 -56 132 32 24 46|-6 -57 134 33 27 47
tube thigh* trousers* D |.87 -29 39 61 96 319 66 473 36|.88 -30 41 68 96 474 38|.89 -30 43 76 95 474 40|.90 -30 45 84 95 474 42
tube shank* shin* H |.88 -29 37 83 73 269 49 374 29|.89 -30 39 91 73 375 31|.90 -30 41 99 72 375 33|.91 -30 43 108 71 375 35
floor foot* boot* D |-51 55 -67 0 174 0 189 24 108 76 3 139 -50 107|-51 56 -68 0 175 0 190 26 104 78 2 140 -51 106|-52 56 -68 0 176 0 190 28 100 80 1 140 -52 105|-52 57 -68 0 177 0 190 30 96 82 0 140 -53 104
box toe* toe-shield* L |-11 0 69 77 16 53|-12 0 70 78 19 54|-12 0 70 79 22 55|-12 0 70 80 25 55
ring pallet-jack steering-wheel D |0 0 100 29 -68 68|0 0 100 31 -69 69|0 0 100 34 -70 70|0 0 100 38 -70 70
ring pallet-jack roller-l D |-1200 -59 41 13 130 200|-1200 -59 41 14 130 200|-1200 -59 41 15 130 200|-1200 -59 41 17 130 200
ring pallet-jack roller-r D |-1200 -59 41 13 -200 -130|-1200 -59 41 14 -200 -130|-1200 -59 41 15 -200 -130|-1200 -59 41 17 -200 -130
side pallet-jack pump H |-82 82 -73 30 68 30 75 55 56 155 43 173 32 312 19 334 -58 334 -79 307 -68 165|-83 83 -74 30 68 30 75 56 55 156 42 174 32 311 18 335 -59 335 -80 306 -68 164|-84 84 -74 30 68 30 75 57 54 157 41 175 32 310 17 335 -60 335 -80 305 -68 163|-85 85 -75 30 68 30 75 58 53 158 40 176 32 309 16 335 -61 335 -80 304 -68 162
side forks tine-left L |90 240 -1150 51 -1126 40 0 40 0 99 -1106 99 -1150 71|90 240 -1150 51 -1121 40 0 40 0 100 -1101 100 -1150 72|90 240 -1150 51 -1115 40 0 40 0 100 -1095 100 -1150 73|90 240 -1150 51 -1108 40 0 40 0 100 -1088 100 -1150 74
side forks tine-right L |-240 -90 -1150 51 -1126 40 0 40 0 99 -1106 99 -1150 71|-240 -90 -1150 51 -1121 40 0 40 0 100 -1101 100 -1150 72|-240 -90 -1150 51 -1115 40 0 40 0 100 -1095 100 -1150 73|-240 -90 -1150 51 -1108 40 0 40 0 100 -1088 100 -1150 74
box forks heel H |-5 40 105 269 21 239|-5 40 105 270 26 240|-5 40 105 270 31 240|-5 40 105 270 37 240
box load freight-pallet D |-1205 0 -5 144 30 399|-1205 0 -5 144 38 400|-1205 0 -5 144 46 400|-1205 0 -5 144 54 400
box load shipment H |-1195 144 -15 994 54 389|-1195 144 -15 994 68 390|-1195 144 -15 994 84 390|-1195 144 -15 994 102 390
side load scan-line C |389 394 -1105 705 -1005 805 -142 805 -142 756 -973 756 -1046 683|390 395 -1110 700 -1005 811 -137 811 -137 752 -970 752 -1044 677|390 396 -1118 692 -1005 820 -129 820 -129 746 -965 746 -1040 668|390 398 -1127 682 -1005 831 -120 831 -120 738 -959 738 -1035 657
side load seal M |389 394 -1070 253 -952 253 -923 281 -923 338 -1044 338 -1070 312|390 396 -1076 247 -949 247 -917 280 -917 345 -1046 345 -1076 314|-|-
bar tiller shaft H |-47 876 17 17|-47 877 18 18|-47 877 19 19|-47 877 21 21
box tiller handbar L |843 -37 917 37 17 165|843 -38 917 38 20 166|843 -38 917 38 23 167|843 -38 917 38 26 167
""",{"head":"wool-cap","hand":"fabric-glove","pelvis":"cotton-workwear","thigh":"cotton-workwear","shank":"cotton-workwear","foot":"leather-work-boot","toe":"leather-work-boot","pallet-jack":"painted-steel","forks":"painted-steel","load":"wrapped-cartons","tiller":"painted-steel"})
s.write(["A worker pulls a pallet jack carrying a chamfered shipment with a luminous scan stripe.","Eine Arbeitskraft zieht einen Hubwagen mit abgefaster Fracht und leuchtendem Scanstreifen."],["The long forks sit beneath the load and the tall tiller turns with the guiding glove.","Die langen Gabeln liegen unter der Last, die hohe Deichsel folgt dem führenden Handschuh."],[["Separate pallet, case seal, forks and load rollers.","Getrennte Palette, Frachtsiegel, Gabeln und Lastrollen.","Wrap texture.","Folienstruktur."],["The pump rises behind the load.","Die Pumpe ragt hinter der Last auf.","Wheel fasteners.","Radbefestigungen."],["The two tines and tall tiller remain distinct.","Beide Gabelzinken und die hohe Deichsel bleiben getrennt.","Small case seal.","Kleines Frachtsiegel."],["The scan stripe crosses a single broad load shell.","Der Scanstreifen quert einen breiten Frachtkörper.","Separate waistband.","Separater Hüftbund."]])
