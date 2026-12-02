"""🔷 A server balances three faceted glasses on a tray with a luminous rim."""
from measured_plates import Model
s=Model("waiter-with-tray","cotton-shirt")
s.draw("""
tube torso service-vest D |1.43 -278 84 -181 120 31 142 186 115 312 42|1.44 -279 86 -171 122 42 141 193 112 313 44|1.45 -280 88 -160 123 53 140 199 109 313 46|1.46 -280 90 -149 123 63 139 204 106 313 48
tube pelvis cummerbund D |1.53 -107 65 -38 108 45 116 91 69|1.54 -108 67 -32 109 49 115 92 71|1.55 -108 69 6 114 92 73|1.56 -108 71 11 113 92 75
bar neck collar L |-43 121 51 58|-44 122 52 59|-44 123 53 60|-44 123 54 61
tube head mask L |.80 -78 37 -31 89 47 103 110 86 162 33|.81 -79 39 -24 91 53 102 117 81 163 35|.82 -79 41 -17 92 61 101 123 77 163 37|.83 -79 43 -10 93 69 100 129 73 163 39
tube arm* shirt-sleeve* L |1.08 -32 32 59 55 226 44 358 28|1.09 -33 34 66 55 359 30|1.10 -33 36 73 54 359 32|1.11 -33 38 81 54 359 34
tube forearm* folded-cuff* H |1 -38 31 44 49 201 36 270 24|1.01 -36 32 49 49 267 25|1.02 -31 33 55 48 265 27|1.03 -29 34 61 48 263 28
side hand* palm* L |-55 20 -10 -24 24 -41 98 -44 177 -21 173 13 109 39 22 42 -10 17|-56 20 -11 -24 25 -42 103 -44 183 -21 178 14 112 40 21 43 -11 16|-58 20 -11 -23 27 -43 108 -45 188 -20 182 15 115 41 20 44 -11 15|-59 20 -11 -22 29 -44 113 -46 191 -19 185 16 117 42 19 45 -11 14
tube thigh* apron-leg* H |.86 -104 62 -47 87 78 102 265 76 442 59 526 40|.87 -105 64 -39 89 90 101 282 75 527 42|.88 -105 66 -32 90 102 100 300 74 527 44|.89 -105 68 -24 91 114 99 319 73 527 46
tube shank* trouser-cuff* D |.85 -28 35 92 69 307 44 450 27|.86 -29 37 100 68 451 29|.87 -29 39 108 67 451 31|.88 -29 41 117 66 451 33
floor foot* dress-shoe* D |-51 51 -64 0 143 0 155 17 95 44 -4 79 -53 65|-52 52 -65 0 144 0 156 19 92 46 -5 80 -54 64|-52 52 -65 0 145 0 157 21 89 48 -6 80 -55 63|-44 44 -65 0 209 0 224 19 129 44 -7 80 -56 62
box toe* toe* H |-3 0 66 44 11 51|-4 0 67 45 14 52|-4 0 67 46 17 53|-
bar tray serving-tray H |0 11 178 178|0 12 179 179|0 13 180 180|0 14 180 180
bar tray light-rim C |11 16 180 180|12 18 180 180|13 20 181 181|14 23 182 182
tube beer-glass pint V |1 0 25 12 27 147 36 185 40|1 0 26 19 28 185 40|1 0 27 27 29 185 41|-
tube wine-glass stemware L |1 0 33 6 33 12 6 69 6 82 24 118 42 198 32|1 0 34 8 34 15 8 67 8 83 26 121 42 198 33|1 0 35 10 35 18 11 65 11 85 29 123 42 198 34|-
tube water-tumbler tumbler V |1 0 30 8 32 100 36|1 0 31 12 33 100 36|1 0 32 17 34 100 37|-
tube tray clustered-glasses V |-|-|-|.96 20 106 57 112 149 108 200 98
""",{"head":"skin","hand":"skin","torso":"waistcoat-wool","pelvis":"trouser-wool","thigh":"apron-cotton","shank":"trouser-wool","foot":"leather-shoe","toe":"leather-shoe","tray":"tray-polymer","beer-glass":"glass","wine-glass":"glass","water-tumbler":"glass"})
s.write(["A server balances three faceted glasses on a tray with a luminous rim.","Eine Servicekraft balanciert drei facettierte Gläser auf einem Tablett mit Leuchtrand."],["The serving wrist supports a wide level tray while the apron panels follow the stride.","Das Handgelenk stützt das breite waagerechte Tablett, die Schürzenfelder folgen dem Schritt."],[["Separate pint, wine glass and tumbler.","Getrenntes Bierglas, Weinglas und Wasserglas.","Glass engravings.","Glasgravuren."],["The stem and foot distinguish the wine glass.","Stiel und Fuß kennzeichnen das Weinglas.","Cloth folds.","Stofffalten."],["Three broad vessels remain on the lit tray.","Drei breite Gefäße bleiben auf dem Leuchttablett.","Fine rims.","Feine Glasränder."],["One faceted glass group sits above the octagonal rim.","Eine facettierte Glasgruppe sitzt über dem achteckigen Rand.","Individual stems.","Einzelne Stiele."]])
