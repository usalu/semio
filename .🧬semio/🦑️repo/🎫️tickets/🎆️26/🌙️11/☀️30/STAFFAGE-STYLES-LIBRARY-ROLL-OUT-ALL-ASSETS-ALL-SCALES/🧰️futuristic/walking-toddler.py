"""🔷 A toddler balances in short boots and a domed helmet with a bright brow."""
from measured_plates import Model
s=Model("walking-toddler","cotton-jersey")
s.draw("""
tube torso romper H |1.31 -58 43 -22 60 81 72 159 64 244 31|1.32 -59 44 -16 61 88 71 165 61 245 32|1.33 -59 46 -10 62 95 70 170 58 245 33|1.34 -59 47 -5 62 102 70 175 56 245 34
tube pelvis nappy-cover D |1.15 -66 43 -33 66 9 84 49 47|1.16 -67 44 -29 67 13 84 50 48|1.17 -67 45 -13 83 50 49|1.18 -67 46 -10 83 50 50
bar neck collar L |-22 62 31 32|-23 63 32 33|-23 64 33 34|-23 64 34 35
tube head bubble-helmet L |.79 -48 32 -12 68 48 85 95 74 129 26|.80 -49 33 -8 69 53 84 99 71 130 27|.81 -49 34 -4 70 58 83 103 68 130 29|.82 -49 35 1 71 63 82 106 65 130 31
side head brow C |-52 52 43 -81 63 -84 86 -76 86 -64 63 -72 43 -68|-53 53 40 -82 63 -85 89 -76 89 -62 63 -71 40 -66|-54 54 37 -83 63 -85 92 -76 92 -60 63 -69 37 -64|-55 55 34 -84 63 -86 95 -76 95 -57 63 -67 34 -62
tube arm* short-sleeve* H |.96 -25 17 20 28 56 26 66 20 143 14|.97 -26 18 24 28 63 25 73 20 144 15|.98 -26 19 29 27 70 24 82 20 144 16|.99 -26 20 34 27 77 23 91 19 144 17
tube forearm* forearm* L |.96 -12 12 23 20 105 13|.97 -13 13 28 21 107 14|.98 -13 14 33 21 109 15|.99 -13 15 37 25 115 18 150 26 189 14
box hand* mitten* L |-4 -19 67 22 11 17|-4 -20 68 23 13 18|-4 -21 69 24 15 18|-
tube thigh* shorts* D |.91 -13 23 20 42 58 40 77 32 193 18|.92 -14 24 25 42 65 39 85 32 194 19|.93 -14 25 30 41 73 38 94 31 194 20|.94 -14 26 35 41 81 37 104 31 194 21
tube shank* sock* H |.87 -17 17 41 30 127 22 186 14|.88 -18 18 47 30 187 15|.89 -18 19 52 29 187 16|.90 -18 20 58 29 187 17
floor foot* bootie* D |-23 25 -42 0 46 0 55 9 35 27 -3 47 -33 37|-23 25 -42 0 47 0 55 10 33 29 -4 48 -34 36|-24 26 -42 0 47 0 55 11 31 31 -5 48 -35 35|-24 26 -42 0 48 0 55 12 29 33 -6 48 -36 34
box toe* toe* L |-1 0 38 23 6 24|-1 0 39 25 7 24|-1 0 40 28 8 25|-1 0 42 35 10 25
side torso chest-light M |-26 26 58 -66 86 -71 105 -67 101 -54 65 -52|-27 27 54 -66 86 -72 109 -66 104 -52 63 -49|-|-
""",{"head":"skin","forearm":"skin","hand":"skin","pelvis":"cotton-short","thigh":"cotton-short","shank":"cotton-sock","foot":"canvas-sneaker","toe":"canvas-sneaker"})
s.write(["A toddler balances in short boots and a domed helmet with a bright brow.","Ein Kleinkind balanciert in kurzen Stiefeln und einem Kuppelhelm mit leuchtender Stirnblende."],["The large helmet and short legs keep the proportions of an early walker.","Der große Helm und die kurzen Beine bewahren die Proportionen eines Laufanfängers."],[["Separate mittens and a chest indicator.","Getrennte Fäustlinge und Brustanzeige.","Jersey texture.","Jerseystruktur."],["The compact booties turn with the toes.","Die kurzen Stiefel folgen den Zehen.","Fine cuff seams.","Feine Bündchennähte."],["The bright brow caps the oversized head.","Die helle Blende schließt den großen Kopf ab.","Chest indicator.","Brustanzeige."],["The hands merge into the forearm silhouettes.","Die Hände verschmelzen mit den Unterarmsilhouetten.","Separate mittens.","Separate Fäustlinge."]])
