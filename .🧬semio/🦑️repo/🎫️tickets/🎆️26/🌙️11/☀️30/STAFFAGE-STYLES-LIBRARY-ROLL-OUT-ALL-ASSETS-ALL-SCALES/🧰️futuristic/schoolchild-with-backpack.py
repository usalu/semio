"""🔷 A schoolchild walks with a book case, an angular front pocket and a luminous clasp."""
from measured_plates import Model
s=Model("schoolchild-with-backpack","cotton-jersey")
s.draw("""
box torso school-jacket H |-77 -92 323 99 53 122|-78 -93 324 100 59 123|-78 -93 324 100 65 124|-78 -93 324 100 70 124
bar pelvis hips L |-86 67 90 115|-87 67 91 116|-88 67 92 116|-88 67 93 117
bar neck collar D |-32 93 50 50|-33 94 51 51|-33 94 51 51|-33 94 52 51
box head helmet H |-53 -93 145 97 41 75|-54 -94 146 98 46 76|-54 -94 146 98 52 76|-54 -94 146 98 56 76
side head brim L |-77 77 19 -94 84 -95 104 -76 86 -65 40 -68 16 -78|-77 77 15 -94 89 -95 109 -74 85 -60 38 -63 11 -77|-|- 
tube arm* sleeves* H |1.02 -42 42 46 47 237 33|1.02 -43 44 237 34|1.03 -43 45 237 35|1.03 -43 45 237 36
box forearm* arms* L |-21 -30 172 34 22 30|-22 -31 173 35 25 31|-22 -31 173 35 28 31|-22 -39 308 44 34 41
box hand* hand* D |-7 -33 112 39 17 28|-7 -34 116 41 20 25|-7 -33 119 38 23 25|-
box thigh* trousers* D |-23 -72 336 75 37 65|-24 -73 336 76 41 66|-24 -73 336 76 46 66|-24 -73 336 76 50 66
bar shank* socks* H |-30 324 53 45|-31 325 53 45|-31 325 54 46|-31 325 54 46
floor foot* sneakers* L |-40 45 -56 0 87 0 96 19 53 54 -4 70 -48 51|-40 45 -56 0 87 0 96 20 50 55 -7 70 -49 50|-40 45 -56 0 88 0 96 21 47 56 -9 70 -50 50|-40 45 -73 0 88 0 96 23 45 61 -12 83 -65 54
box toe* cap* D |-2 0 65 56 10 41|-2 0 63 55 13 41|-2 0 63 56 16 42|-2 0 73 61 19 42
side pack school-case D |-130 130 -116 53 -88 30 157 30 214 66 215 135 171 175 -67 175 -117 130|-131 131 -117 55 -84 30 159 30 214 69 215 137 166 177 -65 177 -118 126|-132 132 -118 58 -80 29 161 29 215 73 215 142 161 184 -62 184 -118 122|-132 132 -118 62 -76 30 161 30 215 77 215 139 156 180 -58 180 -118 119
side pack book-pocket L |-107 107 -79 129 -52 113 48 113 72 135 72 166 42 185 -50 185 -79 167|-108 108 -81 128 -51 112 52 112 76 135 74 168 40 187 -50 187 -81 165|-112 112 -83 131 -50 113 56 113 80 136 75 170 37 191 -51 191 -83 166|-
side pack latch C |-112 112 -13 171 22 171 34 185 19 188 -17 186 -24 178|-113 113 -17 170 26 170 37 186 21 189 -21 187 -28 178|-116 116 -23 168 35 168 46 188 27 193 -25 191 -33 179|-125 125 -39 152 69 152 83 167 68 181 -33 181 -46 168
bar pack handle M |199 238 14 40|-|-|-
""",{"pack":"polyester-pack","thigh":"cotton-twill","shank":"cotton-sock","foot":"canvas-sneaker","toe":"canvas-sneaker"})
s.write(["A schoolchild walks with a book case, an angular front pocket and a luminous clasp.","Ein Schulkind trägt einen Schulranzen mit kantiger Vortasche und leuchtender Schnalle."],["The case projects behind both shoulders while the arms swing clear of its sides.","Der Ranzen ragt hinter beide Schultern, die Arme schwingen seitlich frei."],[["The case has a raised carrying handle and a separate book pocket.","Der Ranzen besitzt Tragegriff und separate Büchertasche.","Woven nylon.","Nylongewebe."],["The book pocket closes with a brighter clasp.","Die Büchertasche schließt mit einer helleren Schnalle.","Carrying handle.","Tragegriff."],["A broad clasp separates pocket from case.","Eine breite Schnalle trennt die Vortasche vom Ranzen.","Helmet brim.","Helmschirm."],["One illuminated flap identifies the school case.","Eine beleuchtete Klappe kennzeichnet den Schulranzen.","Separate hands and pocket panel.","Separate Hände und Vortaschenplatte."]])
