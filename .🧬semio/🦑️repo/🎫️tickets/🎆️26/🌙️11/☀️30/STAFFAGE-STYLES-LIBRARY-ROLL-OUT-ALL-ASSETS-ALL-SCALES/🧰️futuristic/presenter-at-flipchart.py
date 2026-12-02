"""🔷 A presenter draws a rising cyan graph on a freestanding dark flipchart."""
from measured_plates import Model
s=Model("presenter-at-flipchart","softshell")
s.draw("""
box torso lecture-jacket H |-193 -137 488 140 86 203|-194 -138 489 141 94 204|-195 -138 489 142 102 205|-195 -138 489 142 114 206
bar pelvis belt D |-132 31 119 179|-133 31 120 180|-134 31 121 181|-134 31 122 181
bar neck collar L |-40 93 62 64|-41 94 63 65|-42 94 64 66|-42 94 64 66
side head peak H |-94 94 -61 -41 -23 -111 83 -123 106 -205 136 -206 139 -129 192 -65 196 37 132 95 -24 98 -63 48|-95 95 -62 -40 -18 -113 83 -125 106 -206 138 -206 142 -130 193 -61 197 42 129 97 -22 99 -63 48|-95 95 -63 -37 -14 -115 81 -126 105 -207 141 -206 145 -131 194 -57 197 47 125 98 -20 99 -63 49|-95 95 -63 -35 -10 -116 79 -127 104 -207 143 -207 148 -132 195 -53 197 51 121 99 -17 99 -63 51
tube upper-arm* sleeves* H |1.1 -9 57 51 61 374 44|1.1 -10 59 375 45|1.11 -10 60 375 46|1.12 -10 60 375 47
box forearm* cuffs* L |-38 -56 227 57 37 54|-39 -57 227 58 41 55|-40 -58 227 58 46 56|-40 -58 227 58 51 56
box hand* palm* D |-29 -42 112 50 21 45|-30 -43 113 51 24 46|-31 -43 113 51 27 47|-31 -43 113 51 31 48
tube thigh* trousers* D |.91 40 101 110 101 456 61|.92 41 102 456 62|.93 41 102 456 63|.94 41 103 456 64
bar shank* shin* H |-38 430 74 64|-39 431 75 65|-39 431 76 65|-39 431 77 66
floor foot* boot* D |-54 54 -77 -953 145 -953 161 -927 94 -882 0 -851 -67 -877|-55 55 -77 -953 146 -953 162 -925 90 -880 -3 -850 -68 -878|-55 55 -77 -953 147 -953 163 -924 87 -878 -6 -850 -68 -879|-55 55 -77 -953 234 -953 247 -928 144 -879 -7 -850 -69 -880
box toe* toe* L |-9 0 101 64 13 54|-10 0 101 65 17 55|-10 0 101 65 21 55|-
bar marker stylus C |0 139 8 8|0 140 9 9|0 140 10 10|-
top easel left-upright H |0 29 0 3 8 0 2009 0 2020 10 2020 28 0 28|0 30 0 4 10 0 2008 0 2020 12 2020 28 0 28|0 30 0 5 13 0 2004 0 2020 15 2020 28 0 28|0 30 0 6 16 0 2000 0 2020 18 2020 28 0 28
top easel right-upright H |0 29 0 -727 2011 -727 2020 -718 2020 -700 0 -700|0 30 0 -728 2009 -728 2020 -716 2020 -700 0 -700|0 30 0 -728 2006 -728 2020 -714 2020 -700 0 -700|0 30 0 -728 2001 -728 2020 -710 2020 -700 0 -700
top easel board L |0 18 1009 -673 1036 -700 1981 -700 2009 -672 2009 -30 1979 0 1036 0 1009 -27|0 18 1009 -663 1047 -700 1971 -700 2009 -662 2009 -40 1969 0 1047 0 1009 -39|0 19 1009 -651 1059 -700 1958 -700 2009 -649 2009 -51 1958 0 1059 0 1009 -50|0 20 1009 -641 1069 -700 1947 -700 2009 -639 2009 -62 1947 0 1069 0 1009 -59
top easel writing-field D |-6 0 1040 -649 1067 -675 1949 -675 1977 -648 1977 -50 1952 -25 1065 -25 1040 -51|-6 0 1041 -639 1077 -675 1939 -675 1977 -637 1977 -61 1941 -25 1076 -25 1041 -60|-6 0 1042 -628 1087 -675 1929 -675 1977 -626 1977 -72 1930 -25 1086 -25 1042 -71|-6 0 1043 -617 1098 -675 1917 -675 1977 -615 1977 -85 1917 -25 1097 -25 1043 -83
top easel diagram C |-9 -6 1280 -550 1321 -552 1513 -417 1460 -331 1714 -162 1686 -134 1406 -325 1457 -409|-10 -6 1276 -551 1326 -553 1520 -417 1466 -334 1719 -164 1687 -129 1399 -324 1450 -408|-11 -6 1270 -551 1332 -554 1528 -418 1473 -336 1723 -166 1688 -122 1390 -323 1442 -406|-13 -6 1262 -550 1340 -554 1537 -419 1481 -338 1729 -168 1687 -113 1379 -321 1432 -404
top rear-leg support D |-15 15 0 -361 5 -364 2022 -364 2028 -358 2028 -336 0 -336|-15 15 0 -360 7 -364 2020 -364 2028 -355 2028 -336 0 -336|-15 15 0 -359 9 -364 2017 -364 2028 -353 2028 -336 0 -336|-15 15 0 -358 12 -364 2013 -364 2028 -350 2028 -336 0 -336
top easel chart-title M |-10 -6 1840 -559 1881 -559 1881 -277 1840 -277|-10 -6 1837 -560 1885 -560 1885 -266 1837 -266|-|-
""",{"easel":"board-melamine","rear-leg":"aluminium-anodised","marker":"marker-polymer","foot":"leather-shoe","toe":"leather-shoe","thigh":"cotton-clothing"})
s.write(["A presenter draws a rising cyan graph on a freestanding dark flipchart.","Eine vortragende Person zeichnet eine ansteigende cyanfarbene Kurve auf ein freistehendes dunkles Flipchart."],["The folding rear leg supports a tall panel beside the presenter's raised hand.","Das klappbare Hinterbein stützt neben der erhobenen Hand eine hohe Tafel."],[["Separate stylus, traced graph and heading.","Getrennter Stift, Diagramm und Überschrift.","Paper grain.","Papierstruktur."],["Wider luminous graph below a single heading.","Breitere Leuchtkurve unter einer Überschrift.","Graph grid.","Diagrammraster."],["The graph remains separate from the writing field.","Die Kurve bleibt von der Schreibfläche getrennt.","Heading strip.","Titelstreifen."],["One bright graph marks the faceted board.","Eine Leuchtkurve kennzeichnet die facettierte Tafel.","Separate stylus.","Separater Stift."]])
