"""🔷 A running child wears a compact sprint pod with a luminous tail light."""
from measured_plates import Model
s=Model("running-child","cotton-jersey")
s.draw("""
tube torso wind-shell H |1.36 -68 65 8 79 175 82 291 55|1.37 -69 68 171 82 292 57|1.37 -70 69 168 82 292 59|1.37 -70 70 163 82 292 60
box pelvis running-shorts D |-78 -71 60 87 28 103|-79 -72 60 88 31 104|-79 -72 60 88 35 104|-79 -72 60 88 37 105
bar neck collar D |-28 84 44 45|-29 85 45 45|-30 85 45 46|-30 85 46 46
side head speed-cap L |-73 73 -52 -41 -23 -88 76 -91 137 -52 141 33 96 92 -22 94 -53 48|-74 74 -53 -39 -20 -89 80 -91 138 -48 141 38 93 93 -20 95 -53 49|-74 74 -53 -36 -16 -90 85 -91 139 -45 141 42 89 94 -17 95 -53 50|-74 74 -53 -34 -13 -90 90 -91 140 -41 141 46 84 94 -14 95 -53 51
box arm* running-sleeve* H |-35 -36 205 40 26 37|-36 -37 206 41 29 38|-37 -37 206 41 32 38|-37 -37 206 41 35 38
bar forearm* wrist* L |-18 150 28 26|-19 150 29 27|-19 150 29 27|-19 267 35 35
box hand* hand* D |-6 -29 97 33 16 24|-6 -29 101 35 18 23|-6 -29 104 33 21 22|-
tube thigh* shorts* D |.91 -19 61 47 64 285 40|.91 -20 62 285 41|.92 -20 63 285 42|.93 -20 63 285 43
box shank* calf* H |-26 -47 275 40 31 37|-27 -48 275 41 34 38|-27 -48 275 41 38 38|-27 -48 275 41 40 38
floor foot* trainers* L |-34 37 -48 0 73 0 82 15 44 46 -3 59 -42 43|-34 37 -47 0 73 0 82 16 41 47 -5 59 -42 42|-34 38 -47 0 73 0 82 17 38 48 -7 60 -42 42|-34 38 -62 0 73 0 81 18 35 55 -10 70 -55 46
box toe* toe* D |-2 0 57 49 9 35|-2 0 55 49 12 35|-2 0 55 49 14 35|-2 0 62 52 16 36
side pack sprint-pod H |-94 94 -90 43 -71 27 131 27 175 53 176 85 145 111 -52 111 -90 82|-95 95 -91 45 -68 27 132 27 175 55 176 86 142 112 -50 112 -91 80|-95 95 -91 47 -64 27 134 27 176 57 176 88 139 112 -48 112 -91 78|-95 95 -91 49 -61 27 136 27 176 59 176 89 136 112 -46 112 -91 76
side pack tail-light C |-66 66 -53 104 40 105 53 116 38 124 -41 124 -56 117|-68 68 -55 104 44 105 58 116 41 125 -43 125 -59 116|-73 73 -62 95 70 96 78 108 69 113 -51 113 -66 105|-79 79 -70 89 85 91 93 103 83 113 -54 113 -71 103
bar shank* ankle-lock* D |177 202 43 39|174 205 44 39|-|-
side pack top-pull M |-19 19 157 55 184 55 195 69 182 84 157 83|-|-|-
""",{"pack":"nylon-pack","thigh":"cotton-short","shank":"cotton-sock","foot":"canvas-sneaker","toe":"canvas-sneaker"})
s.write(["A running child wears a compact sprint pod with a luminous tail light.","Ein laufendes Kind trägt einen kompakten Rückencontainer mit leuchtendem Rücklicht."],["The shell sits high between the shoulders while the tilted limbs carry the sprint.","Die Schale sitzt hoch zwischen den Schultern, die geneigten Glieder tragen den Sprint."],[["Separate pull tab, ankle locks and bright pod lens.","Zuglasche, Fußgelenkverschlüsse und Leuchtlinse sind getrennt.","Fabric fibres.","Stofffasern."],["The pod keeps one light below its upper shell.","Der Container behält eine Leuchte unter der Oberschale.","Pull tab.","Zuglasche."],["The pod lens grows into a rear stripe.","Die Containerlinse wird zum Rückenstreifen.","Ankle locks.","Fußgelenkverschlüsse."],["The luminous pack sits between the swinging arms.","Der Leuchtrucksack sitzt zwischen den schwingenden Armen.","Separate hands.","Separate Hände."]])
