"""🔷 A seated guitarist picks a faceted electric-acoustic body with a luminous sound port."""
from measured_plates import Model
s=Model("seated-guitarist","flannel")
s.draw("""
side torso performance-shirt H |-199 199 -69 -78 -18 -125 341 -126 483 -52 486 62 363 119 -17 122 -69 73|-200 200 -70 -75 -14 -126 345 -126 485 -48 487 65 358 121 -13 123 -70 71|-202 202 -70 -72 -10 -126 351 -127 485 -44 487 69 353 122 -9 123 -70 69|-202 202 -70 -70 -6 -127 356 -127 486 -40 487 73 348 123 -4 123 -70 67
box pelvis hips D |-87 -98 118 135 45 178|-88 -99 118 136 50 179|-88 -99 118 136 56 180|-88 -99 118 136 61 180
bar neck collar D |-58 89 64 63|-59 90 65 63|-60 90 65 64|-
box head musician-hood L |-129 -127 177 89 62 89|-130 -128 178 90 69 90|-130 -128 178 90 77 90|-130 -128 178 90 84 90
bar upper-arm* sleeves* H |-58 374 60 55|-59 375 61 56|-60 375 61 56|-60 375 61 56
box forearm* handguard* L |-48 -44 249 44 31 43|-49 -45 248 45 36 44|-50 -45 248 45 40 44|-50 -45 248 45 43 44
box hand-l fret-hand D |-4 -18 142 49 19 39|-4 -18 145 50 22 40|-4 -18 149 51 24 41|-4 -18 150 52 27 42
box hand-r pick-hand D |-3 -21 135 46 21 37|-4 -22 138 47 24 38|-4 -21 143 49 26 39|-4 -20 145 50 29 40
tube thigh* denim* H |.94 -77 88 60 92 490 60|.95 -78 90 490 61|.95 -79 91 490 62|.95 -80 92 490 63
bar shank* shin* D |-60 424 67 58|-61 424 68 58|-62 424 68 59|-62 424 69 59
floor foot* boot* H |-51 51 -76 -245 132 -245 146 -217 91 -158 -6 -121 -64 -148|-52 52 -77 -245 133 -245 147 -215 88 -157 -8 -119 -65 -149|-52 52 -77 -245 201 -245 212 -216 123 -158 -10 -117 -65 -150|-52 52 -77 -245 200 -245 212 -214 119 -156 -12 -117 -66 -150
box toe* toe* D |-6 0 82 63 13 53|-6 0 83 64 17 54|-|-
bar stool saddle H |535 610 163 163|534 610 164 164|534 610 165 165|534 610 166 166
side stool front-rail-l D |134 196 0 -205 549 -106 550 -52 0 -139|133 198 0 -205 550 -105 550 -50 0 -137|132 200 0 -206 550 -105 550 -47 0 -134|129 203 0 -206 550 -105 550 -43 0 -131
side stool front-rail-r D |-196 -134 0 -205 549 -106 550 -52 0 -139|-198 -133 0 -205 550 -105 550 -50 0 -137|-200 -132 0 -206 550 -105 550 -47 0 -134|-203 -129 0 -206 550 -105 550 -43 0 -131
side stool back-rail-l H |134 196 0 139 550 52 549 106 0 205|133 198 0 137 550 50 550 105 0 205|132 200 0 134 550 47 550 105 0 206|129 203 0 131 550 43 550 105 0 206
side stool back-rail-r H |-196 -134 0 139 550 52 549 106 0 205|-198 -133 0 137 550 50 550 105 0 205|-200 -132 0 134 550 47 550 105 0 206|-203 -129 0 131 550 43 550 105 0 206
side stool foot-rail L |-165 165 204 -156 216 -163 240 -158 240 -130 210 -130|-167 167 202 -156 217 -165 243 -158 242 -128 208 -128|-171 171 201 -158 217 -167 245 -159 244 -126 207 -126|-
top guitar soundbox H |-57 55 -285 -226 -230 -309 -147 -333 -58 -314 7 -245 74 -277 162 -274 215 -214 221 -92 175 -15 85 -5 19 -47 -52 18 -133 58 -219 41 -284 -45|-58 56 -286 -223 -226 -310 -143 -333 -54 -311 9 -243 78 -276 165 -272 216 -211 221 -87 172 -11 82 -3 18 -46 -54 19 -137 59 -221 37 -286 -49|-59 56 -286 -219 -222 -312 -139 -334 -50 -308 13 -239 82 -275 170 -270 218 -207 221 -82 168 -8 78 -2 17 -44 -56 21 -141 60 -224 34 -286 -53|-60 57 -286 -215 -217 -313 -135 -334 -46 -305 17 -236 86 -273 173 -267 219 -203 221 -76 164 -5 73 0 15 -42 -60 22 -145 61 -226 29 -286 -57
top guitar fingerboard L |-61 -36 103 -165 574 -159 590 -151 588 -118 102 -106|-62 -35 102 -166 574 -160 591 -151 589 -116 101 -106|-62 -34 101 -168 574 -161 592 -151 590 -114 100 -104|-62 -33 100 -170 574 -162 593 -151 591 -112 99 -102
top guitar tuning-head H |-36 -7 564 -156 609 -178 699 -181 740 -164 737 -111 695 -91 610 -94 564 -117|-36 -7 564 -157 612 -179 701 -181 740 -162 737 -108 691 -90 606 -95 564 -115|-35 -6 563 -159 614 -180 704 -182 740 -160 737 -105 686 -89 603 -96 563 -113|-35 -6 562 -161 617 -181 707 -182 740 -158 737 -102 682 -88 600 -97 562 -111
top guitar sound-port C |-61 -57 -104 -170 -57 -199 5 -171 18 -125 -25 -86 -81 -93 -108 -125|-62 -58 -111 -171 -58 -205 10 -173 24 -123 -23 -81 -85 -88 -115 -125|-63 -59 -120 -172 -59 -211 16 -176 32 -122 -21 -75 -90 -82 -123 -125|-64 -60 -131 -174 -61 -218 23 -180 42 -121 -18 -67 -96 -75 -133 -125
top guitar bridge M |-60 -57 -192 -196 -168 -196 -156 -185 -157 -90 -191 -89|-61 -58 -195 -196 -166 -196 -152 -184 -153 -85 -195 -85|-|-
""",{"guitar":"spruce","stool":"pine","thigh":"denim","shank":"denim","foot":"leather","toe":"leather"})
s.write(["A seated guitarist picks a faceted electric-acoustic body with a luminous sound port.","Ein sitzender Gitarrist spielt einen facettierten elektroakustischen Korpus mit leuchtender Schallöffnung."],["The neck extends across the fretting hand while the musician balances on a four-legged stool.","Der Hals reicht über die Greifhand hinaus, der Musiker sitzt auf einem vierbeinigen Hocker."],[["Separate bridge, light port, tuning head and foot rail.","Steg, Leuchtöffnung, Kopfplatte und Fußstrebe bleiben getrennt.","Individual strings.","Einzelsaiten."],["One broad bridge and fretboard mark the playing surface.","Ein breiter Steg und das Griffbrett markieren die Spielfläche.","String windings.","Saitenwicklungen."],["The tuning head and sound port remain distinct.","Kopfplatte und Schallöffnung bleiben getrennt.","Bridge and toe caps.","Steg und Schuhkappen."],["One bright port and a long neck define the instrument.","Eine Leuchtöffnung und ein langer Hals kennzeichnen das Instrument.","Foot rail and collar insert.","Fußstrebe und Krageneinsatz."]])
