"""🔷 A helmeted surveyor sights through a cyan optical ring on a three-legged total station."""
from measured_plates import Model
s=Model("surveyor-with-total-station","cotton-clothing")
s.draw("""
tube torso survey-vest H |1.36 -13 94 68 123 289 140 419 112 486 61|1.37 -14 96 81 126 297 139 487 62|1.38 -14 98 99 128 305 138 487 64|1.39 -14 101 117 130 315 137 487 66
box pelvis tool-belt D |-99 -124 127 138 50 176|-100 -125 128 139 56 177|-100 -126 128 140 62 178|-100 -127 128 141 68 179
box head helmet L |-121 -149 167 119 73 105|-122 -150 167 120 76 107|-122 -152 168 121 79 109|-123 -155 168 122 82 110
side head brim C |-108 108 60 -180 95 -182 110 -118 87 -112| -109 109 57 -181 97 -183 113 -116 84 -109|-110 110 53 -183 99 -184 116 -113 81 -106|-111 111 49 -184 101 -185 119 -110 78 -103
bar neck collar D |-75 79 55 61|-76 80 56 62|-76 80 57 63|-
tube upper-arm* sleeves* H |1.10 -47 33 46 61 203 48 304 31|1.11 -48 35 50 61 305 33|1.12 -48 37 55 60 305 35|1.13 -48 39 61 60 305 37
tube forearm* cuffs* L |.95 -28 30 54 46 266 26|.96 -29 32 59 46 267 27|.97 -29 33 64 45 267 28|.98 -29 34 71 45 267 29
box hand* gloves* D |-4 -39 118 47 20 35|-5 -40 119 48 23 36|-5 -41 119 49 26 37|-5 -42 119 50 29 38
tube thigh* trousers* D |.85 -41 47 57 98 271 68 400 43|.86 -42 49 65 98 401 44|.87 -42 51 74 97 401 46|.88 -42 53 83 96 401 48
tube shank* shin* H |.90 -46 41 78 69 271 50 400 35|.91 -47 43 86 69 401 36|.92 -47 45 94 68 401 37|.93 -47 47 103 67 401 38
box foot* boot* D |-79 -90 128 50 29 50|-80 -91 129 51 34 51|-80 -91 129 52 39 52|-80 -91 129 52 44 52
box toe* toe* L |-10 -1 85 74 17 51|-11 -2 86 75 20 52|-11 -2 86 76 23 52|-11 -2 86 76 26 53
tube tripod-leg-a forward-leg H |1 30 29 519 27 1008 20 1409 11|1 30 29 555 26 1409 12|1 30 30 614 26 1409 13|1 30 30 683 25 1409 14
tube tripod-leg-b left-leg H |1 30 29 515 27 1004 20 1409 11|1 30 29 551 26 1409 12|1 30 30 609 26 1409 13|1 30 30 678 25 1409 14
tube tripod-leg-c right-leg H |1 30 29 523 27 1012 20 1409 11|1 30 29 560 26 1409 12|1 30 30 619 26 1409 13|1 30 30 689 25 1409 14
box tripod pivot D |1170 -72 1420 72 26 72|1170 -73 1420 73 32 73|1170 -74 1420 74 40 74|-
side instrument turret H |-81 81 -58 -72 -34 -98 188 -98 252 -63 298 -35 298 60 243 121 138 121 97 86 -35 86 -58 62|-82 82 -59 -71 -32 -99 190 -99 254 -61 299 -33 299 61 241 122 137 122 95 87 -34 87 -59 60|-83 83 -60 -70 -30 -100 193 -100 257 -59 300 -31 300 62 240 124 136 124 93 88 -33 88 -60 59|-84 84 -60 -69 -28 -100 196 -100 259 -57 300 -29 300 63 238 125 135 125 90 89 -32 89 -60 58
ring instrument optical-window C |198 7 61 39 81 85|198 7 62 36 82 86|198 7 63 32 83 87|198 7 65 27 84 89
side instrument keypad M |81 84 1 -47 62 -47 72 -37 72 12 9 12 1 4|82 86 -1 -48 64 -48 75 -36 75 14 8 14 -1 5|-|-
""",{"head":"hdpe-shell","torso":"hi-vis-polyester","hand":"glove","foot":"leather-shoe","toe":"leather-shoe","tripod":"anodised-aluminium","instrument":"instrument-housing"})
s.write(["A helmeted surveyor sights through a cyan optical ring on a three-legged total station.","Eine behelmte Person peilt durch den cyanfarbenen Optikring einer dreibeinigen Totalstation."],["Three telescoping legs converge beneath the rotating instrument at eye level.","Drei Teleskopbeine laufen unter dem drehbaren Instrument auf Augenhöhe zusammen."],[["Separate keypad and telescoping sleeves.","Separates Tastenfeld und Teleskophülsen.","Dial markings.","Skalenstriche."],["The chamfered keypad sits below the optical window.","Das abgefaste Tastenfeld sitzt unter dem Optikfenster.","Fasteners.","Befestigungen."],["The bright optical ring remains on the turret.","Der helle Optikring bleibt am Gerätekopf.","Keypad.","Tastenfeld."],["Three tapered struts support the sighting head.","Drei spitz zulaufende Stützen tragen den Messkopf.","Separate pivot.","Separates Gelenk."]])
