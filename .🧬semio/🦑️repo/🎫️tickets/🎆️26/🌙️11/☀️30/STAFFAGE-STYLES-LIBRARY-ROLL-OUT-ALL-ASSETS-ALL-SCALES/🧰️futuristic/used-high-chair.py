"""🪑 A high chair sets a bright footplate beneath a shallow seat and three-sided guard."""
from plant_studio import Plant
s=Plant("used-high-chair","beech-lacquered","beech-plywood","🛋️furniture")
s.cut("""
crystal mat floor-cover V@wool-felt|-.31 .302 0 .012 -.30 .312 .016 .14|-.304 .296 0 .015 -.294 .306 .02 .17|-.304 .296 0 .019 -.294 .306 .026 .20|-.304 .296 0 .025 -.294 .306 .033 .23
crystal runner-r runner-r H|-.27 .22 .012 .070 -0.23 -0.202 .011 .14|-.27 .22 .012 .075 -0.23 -0.202 .014 .17|-.27 .22 .012 .083 -0.23 -0.202 .018 .20|-.27 .22 .012 .095 -0.23 -0.202 .023 .23
sail upright-r riser-r H|-0.23 -0.202 .061 .061 .124 .068 -.165 .802 -.222 .791 -.20 .704|-0.23 -0.202 .061 .061 .124 .068 -.165 .802 -.222 .791 -.206 .704|-0.23 -0.202 .061 .061 .124 .068 -.165 .802 -.222 .791 -.214 .704|-0.23 -0.202 .061 .061 .124 .068 -.165 .802 -.222 .791 -.223 .704
crystal runner-l runner-l H|-.27 .22 .012 .070 0.202 0.23 .011 .14|-.27 .22 .012 .075 0.202 0.23 .014 .17|-.27 .22 .012 .083 0.202 0.23 .018 .20|-.27 .22 .012 .095 0.202 0.23 .023 .23
sail upright-l riser-l H|0.202 0.23 .061 .061 .124 .068 -.165 .802 -.222 .791 -.20 .704|0.202 0.23 .061 .061 .124 .068 -.165 .802 -.222 .791 -.206 .704|0.202 0.23 .061 .061 .124 .068 -.165 .802 -.222 .791 -.214 .704|0.202 0.23 .061 .061 .124 .068 -.165 .802 -.222 .791 -.223 .704
crystal seat seat L|-.07 .13 .461 .482 -.210 .210 .009 .13|-.07 .13 .457 .482 -.210 .210 .012 .16|-.07 .13 .451 .482 -.210 .210 .017 .19|-.07 .13 .442 .482 -.210 .210 .022 .23
crystal footplate footrest C|-.015 .205 .241 .262 -.21 .21 .009 .13|-.015 .205 .237 .262 -.21 .21 .013 .16|-.015 .205 .23 .262 -.21 .21 .017 .19|-.015 .205 .22 .262 -.21 .21 .022 .23
crystal stretcher crossbar D|.053 .081 .10 .128 -.215 .215 .007 .14|.053 .086 .10 .128 -.215 .215 .01 .17|.053 .094 .10 .128 -.215 .215 .014 .20|.053 .106 .10 .128 -.215 .215 .018 .23
crystal backrest back O|-.215 -.135 .57 .776 -.210 .210 .027 .14|-.215 -.13 .565 .776 -.210 .210 .033 .17|-.215 -.123 .557 .776 -.210 .210 .04 .20|-.215 -.112 .547 .776 -.210 .210 .049 .23
crystal bow guard C@polypropylene|.177 .23 .494 .542 -.203 .203 .015 .14|.171 .23 .49 .542 -.203 .203 .018 .17|.164 .23 .483 .542 -.203 .203 .022 .20|.152 .23 .474 .542 -.203 .203 .026 .23
crystal bow guard-r H@polypropylene|-.1 .214 .506 .54 -.204 -.175 .009 .14|-.1 .214 .501 .54 -.204 -.171 .012 .17|-.1 .214 .494 .54 -.204 -.164 .016 .20|-.1 .214 .483 .54 -.204 -.155 .02 .23
crystal bow guard-l H@polypropylene|-.1 .214 .506 .54 .175 .204 .009 .14|-.1 .214 .501 .54 .171 .204 .012 .17|-.1 .214 .494 .54 .164 .204 .016 .20|-.1 .214 .483 .54 .155 .204 .02 .23
""")
s.finish(["A high chair sets a bright footplate beneath a shallow seat and three-sided guard.","Ein Hochstuhl stellt eine helle Fußplatte unter den flachen Sitz und den dreiseitigen Bügel.","Sloping uprights rise from long runners on a square felt mat.","Geneigte Holme steigen aus langen Kufen auf einer quadratischen Filzmatte auf."],[["Guard, footplate and runners","Bügel, Fußplatte und Kufen","Glide screws","Gleiterschrauben"],["Sloped side frames and back","Geneigte Seitenrahmen und Lehne","Lacquer scratches","Lackkratzer"],["Two ledges inside the frame","Zwei Platten im Gestell","Slot grooves","Einschubnuten"],["Tall back and broad feet","Hohe Lehne und breite Füße","Small joints","Kleine Verbindungen"]])
