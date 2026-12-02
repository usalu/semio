"""🌿 Four upturned lateral arms climb a tall fluted saguaro column."""
from plant_studio import Plant
s=Plant("saguaro-cactus","saguaro-wood","saguaro-stem")
s.cut("""
turn trunk-1 lower-ribs V |.96 0 .204 .37 .239 3.08 .232|.97 0 .211 .43 .246 3.14 .239|.98 0 .224 .51 .26 3.23 .251|1 0 .242 .63 .277 3.35 .268
turn trunk-2 middle-ribs O |.97 -.12 .234 3.14 .247|.98 -.17 .242 3.20 .255|.99 -.24 .254 3.28 .267|1 -.34 .270 3.39 .284
turn trunk-3 upper-ribs V |.98 -.13 .246 2.71 .219|.98 -.18 .254 2.78 .226|.99 -.25 .266 2.87 .238|1 -.35 .282 2.99 .254
turn crown terminal O |.98 -.10 .22 .98 .21 1.26 .15 1.40 .045|.99 -.15 .23 .96 .22 1.24 .16 1.40 .054|1 -.22 .245 .93 .235 1.21 .175 1.40 .066|1 -.31 .264 .89 .25 1.17 .19 1.40 .082
turn arm-1-a east-elbow V |.9 -.09 .15 .55 .19 .72 .15|.93 -.12 .16 .56 .20 .74 .16|.96 -.16 .176 .58 .215 .77 .173|1 -.21 .195 .60 .23 .80 .19
turn arm-1-f east-arm O |.96 -.28 .175 .32 .19 2.78 .16 3.05 .06|.97 -.32 .18 .36 .19 2.75 .168 3.05 .07|.99 -.38 .183 .41 .19 2.71 .174 3.05 .083|1 -.45 .186 .48 .19 2.66 .18 3.05 .098
turn arm-2-a west-elbow O |.91 -.09 .16 .58 .18 .74 .15|.94 -.12 .17 .59 .19 .76 .16|.97 -.16 .184 .61 .205 .79 .173|1 -.21 .20 .64 .22 .82 .19
turn arm-2-f west-arm V |.98 -.29 .176 .30 .184 2.73 .15 3 .06|.99 -.34 .18 .35 .184 2.70 .158 3 .07|1 -.40 .182 .41 .185 2.66 .166 3 .083|1 -.47 .184 .48 .186 2.61 .174 3 .098
turn arm-3-a rear-elbow V |.92 -.08 .14 .53 .17 .69 .14|.94 -.11 .15 .54 .18 .71 .15|.97 -.15 .164 .56 .193 .74 .163|1 -.20 .181 .59 .21 .77 .18
turn arm-3-f rear-arm O |1 -.27 .17 .27 .18 2.13 .145 2.39 .059|1 -.31 .174 .31 .18 2.10 .151 2.39 .068|1 -.37 .177 .37 .181 2.06 .158 2.39 .08|1 -.44 .18 .44 .182 2.01 .166 2.39 .095
turn arm-4-a forward-elbow V |.93 -.08 .13 .52 .155 .67 .13|.95 -.11 .14 .53 .166 .69 .14|.97 -.15 .153 .55 .18 .72 .154|1 -.20 .17 .58 .196 .75 .17
turn arm-4-f forward-arm O |1 -.25 .15 .22 .163 1.22 .14 1.47 .054|1 -.29 .154 .26 .164 1.19 .145 1.47 .064|1 -.35 .158 .32 .165 1.15 .151 1.47 .076|1 -.42 .162 .39 .166 1.10 .158 1.47 .090
turn trunk-2 rib-band C |1 .12 .249 .23 .249|1 .08 .259 .25 .259|1 .02 .272 .28 .272|-
""")
s.finish(["Four upturned lateral arms climb a tall fluted saguaro column.","Vier aufwärts gekrümmte Seitenarme steigen an einer hohen gerippten Saguarosäule.","The central column reaches ten metres while the two longest arms end near seven metres.","Die Mittelsäule erreicht zehn Meter, die beiden längsten Arme enden bei rund sieben Metern."],[["Four elbowed arms and a rib band.","Vier gewinkelte Arme und ein Rippenring.","Spine clusters.","Stachelbüschel."],["Stepped central cylinder and rounded tips.","Gestufter Mittelzylinder und gerundete Spitzen.","Areole wool.","Areolenwolle."],["Thickened elbows connect the branches.","Verstärkte Bögen verbinden die Äste.","Fine flutes.","Feine Rillen."],["Four upright arms frame the central column.","Vier aufrechte Arme rahmen die Mittelsäule.","Rib band.","Rippenring."]])
