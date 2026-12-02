"""🔷 A sprinter drives off a two-joint carbon blade with a luminous curved contact leaf."""
from measured_plates import Model
s=Model("runner-with-blade-prosthesis","running-singlet")
s.draw("""
tube torso singlet H |1.36 -59 101 53 130 315 133 488 82|1.36 -60 103 259 133 489 84|1.37 -60 105 255 132 490 86|1.37 -60 106 252 132 490 88
box pelvis running-shorts D |-118 -102 135 135 49 163|-119 -103 135 136 54 164|-119 -103 135 136 59 165|-119 -103 135 136 64 165
bar neck collar D |-43 111 64 76|-44 112 65 77|-45 112 66 78|-
side head speed-hood L |-79 79 -148 -43 -98 -88 74 -94 152 -54 161 32 107 97 -62 99 -145 63|-80 80 -149 -41 -93 -90 79 -95 154 -50 161 37 103 98 -59 100 -146 64|-80 80 -150 -39 -88 -91 85 -95 155 -47 161 42 100 99 -55 100 -147 64|-80 80 -150 -37 -83 -92 90 -95 157 -43 161 46 95 100 -52 100 -148 63
bar arm* arm-shell* H |-29 363 57 54|-30 363 58 54|-31 363 58 55|-31 363 58 55
tube forearm* flex-sleeve* L |.94 -29 44 79 46 266 33|.95 -30 45 266 33|.96 -30 45 266 34|.97 -30 46 266 34
box hand* glove* D |-9 -41 160 49 23 34|-10 -42 161 50 26 35|-10 -42 161 50 29 35|-10 -42 161 50 31 35
box thigh* shorts* H |-28 -103 478 106 54 90|-29 -104 478 107 61 91|-30 -104 478 107 67 91|-30 -104 478 107 73 91
tube shank-l left-calf D |.84 -36 72 105 78 448 49|.85 -37 74 448 50|.86 -38 75 448 51|.87 -38 76 448 51
floor foot-l trainer L |-49 52 -70 0 124 0 136 19 90 54 4 74 -62 53|-49 53 -71 0 124 0 136 21 86 55 0 75 -63 53|-48 54 -71 0 124 0 135 23 82 57 -3 75 -63 52|-48 55 -71 0 125 0 135 25 78 59 -5 75 -64 51
box toe-l spring-toe H |-4 0 85 51 9 50|-4 0 85 52 12 51|-4 0 85 52 15 52|-4 0 85 52 18 52
tube shank-r carbon-socket D |.93 -39 54 -12 66 92 61 180 38|.94 -40 54 -10 66 181 39|.94 -40 62 91 61 181 40|.95 -40 63 91 60 181 41
side blade-r upper-leaf H |-36 36 -20 20 24 -34 91 -48 120 -44 181 -8 181 9 166 12 108 -16 53 -14 -2 39|-37 37 -20 21 27 -35 93 -48 121 -42 182 -7 181 11 163 13 106 -15 54 -12 -2 39|-38 38 -20 20 28 -36 99 -48 126 -40 182 -6 181 13 159 14 103 -13 55 -10 -2 38|-38 38 -20 19 31 -37 102 -48 129 -38 182 -5 181 14 155 15 101 -12 57 -8 -2 38
side blade-tip-r energy-leaf C |-36 36 -11 -4 31 -39 103 -60 175 -56 254 -33 323 5 325 20 308 26 247 -8 173 -28 107 -37 45 -16 3 12|-37 37 -12 -4 32 -40 104 -61 178 -55 256 -32 324 5 325 21 307 26 245 -7 171 -26 108 -36 46 -15 3 13|-38 38 -12 -4 34 -41 105 -61 181 -54 258 -31 325 6 325 22 305 26 242 -5 169 -24 109 -34 47 -13 3 14|-38 38 -12 -4 36 -42 106 -61 183 -53 260 -30 325 7 325 23 302 26 239 -3 167 -22 111 -32 49 -11 4 15
bar shank-r socket-lock M |135 157 47 44|132 160 49 46|-|-
bar arm-l timer D |172 210 60 56|-|-|-
""",{"blade":"carbon-blade","shank-r":"carbon-socket","thigh":"compression-shorts","foot":"running-shoe","toe":"running-shoe"})
s.write(["A sprinter drives off a two-joint carbon blade with a luminous curved contact leaf.","Ein Sprinter stößt sich von einer zweigelenkigen Karbonfeder mit leuchtender gebogener Kontaktfläche ab."],["The right socket leads into the two blade segments, opposite a conventional left running shoe.","Rechts führt der Schaft in zwei Federsegmente, links bleibt der herkömmliche Laufschuh."],[["Separate socket lock, paired leaf springs and wrist timer.","Getrennter Schaftverschluss, zwei Blattfedern und Armuhr.","Fabric weave.","Stoffgewebe."],["The two blade joints retain a bright tip and socket lock.","Beide Federgelenke behalten die Leuchtspitze und den Schaftverschluss.","Wrist timer.","Armuhr."],["The spring and socket remain separate under the shorts.","Feder und Schaft bleiben unter der Shorts getrennt.","Socket lock.","Schaftverschluss."],["A wide luminous contact leaf defines the running glyph.","Eine breite leuchtende Kontaktfeder kennzeichnet die Laufpose.","Neck insert.","Halseinsatz."]])
