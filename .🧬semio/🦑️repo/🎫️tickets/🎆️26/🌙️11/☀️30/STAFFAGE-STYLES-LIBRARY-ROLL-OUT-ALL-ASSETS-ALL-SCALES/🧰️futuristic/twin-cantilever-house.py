"""🛸 Twin cantilever house: two smooth petrol bars crossing on a dark lawn, the upper one hovering on under-glow over street and garden with a few cyan lights where a room asks for them, a glass stair house and one magenta pipe with four equal bends round its balcony, a swing on two light ropes, a holo pool"""
from house_studio import House, bend
h=House("twin-cantilever-house",dict(D="concrete",H="skin",L="skin",V="skin",O="glass",C="glass",M="steel-pure-orange",G="glass"))
pipe=bend([(4.2,6.85,-6.73),(4.2,7.58,-6.73),(4.2,7.58,9.3),(10.8,7.58,9.3),(10.8,7.58,-1.33),(10.8,6.85,-1.33)],.73,8)
h.dark={"heart-upper":(500,)}
h.cut(f"""
box site soil D@soil 50-500 -6 22 -2.25 -G -17.5 17.5 g
box site lawn-n H@lawn 50-500 -6 22 -G 0 -17.5 10.3 g
box site lawn-s H@lawn 50-500 -6 22 -G 0 14.5 17.5 g
box site lawn-e H@lawn 50-500 -6 1.7 -G 0 10.3 14.5 g
box site lawn-w H@lawn 50-500 14.3 22 -G 0 10.3 14.5 g
box site street D@asphalt 50-500 -6 22 0 K -17.5 -16.5 g
box site sidewalk L@paving 50-500 -6 22 0 K -16.5 -15 g
box site path L@paving 50-500 6.65 8.35 0 K -15 -12.5 g
box site forecourt L@paving 50-500 4 11 0 K -12.5 -8.5 g
box site drive L@paving 50-200 11 14 0 K -15 -8.9 g
box site service-yard L@paving 50-100 1.2 4 0 K -10.1 -5.5 g
bar site podium H@paving 50-100 6.25 8.75 0,-9.75 0,-8.5 .28,-8.5 .28,-9.4 .15,-9.4 .15,-9.75 g
box site podium H@paving 200 6.25 8.75 0 .28 -9.75 -8.5 g
box site service-step H@paving 50 1.2 2.8 0 .14 -6.5 -5.5 g
box pool-water water O@water 50-500 2 14 -1.5 0 10.6 14.2 g
ribp site coping-1 L@stone 50-500 -.1 .14 .3 1.85,14.5 1.85,10.45 14.3,10.45 g
ribp site coping-2 L@stone 50-500 -.1 .14 .3 14.15,10.3 14.15,14.35 1.7,14.35 g
box pool-water pool-light C@water 50-100 2.4 13.6 -.04 0 12.3 12.3+E g
box site pool-step-1 L@stone 50 2.1 2.9 -.4 0 10.7 11.3 g
box site pool-step-2 L@stone 50 2.1 2.5 -.7 0 11.3 11.9 g
box site street-line C@asphalt 50 -6 22 K K+.01 -17.03 -16.97 g
slab house block-g D@concrete 50-100 -.05 3 .06,-5.14 .36,-5.44 4.06,-5.44 4.06,-8.14 4.36,-8.44 10.64,-8.44 10.94,-8.14 10.94,-5.44 15.64,-5.44 15.94,-5.14 15.94,2.14 15.64,2.44 .36,2.44 .06,2.14
slab house heart-ground G@concrete 50-500 .15/-.05/-.05/-.05 2.85/3/3/3 1.3,-4.2 4.9,-4.2 4.9,-7.3 10.1,-7.3 10.1,-4.2 14.7,-4.2 14.7,1.3 1.3,1.3 v=
box house heart-upper G@concrete 50-500 5.4 9.6 3.4 6.1/6.1/6.1/6.6 -11.3 7.15/7.15/7.25/7.2 v=
box house top-e D@concrete 50-100 .06 4.2 3 3.4 -5.44 2.44
box house top-w D@concrete 50-100 10.8 15.94 3 3.4 -5.44 2.44
slab house ground V@skin 200-500 -.05 3 0,-5.2 .3,-5.5 4,-5.5 4,-8.2 4.3,-8.5 10.7,-8.5 11,-8.2 11,-5.5 15.7,-5.5 16,-5.2 16,2.2 15.7,2.5 .3,2.5 0,2.2
box house top-e V@skin 200-500 0 4 3 3.75 -5.5 2.5 p .3 0 0 .3
box house top-w V@skin 200-500 11 16 3 3.75 -5.5 2.5 p 0 .3 .3 0
box house terrace-e L@pavers 50-500 .4 4 3.4/3.4/3.75/3.75 3.45/3.45/3.79/3.85 -5.1 2.1 p .15 0 0 .15
box house terrace-w L@pavers 50-500 11 15.6 3.4/3.4/3.75/3.75 3.45/3.45/3.79/3.85 -5.1 2.1 p 0 .15 .15 0
box house wall-s-e V@skin 50-100 .36 3.97 -.05 3.75 2.44 2.5 e .1 0 0 0
box house wall-s-m V@skin 50-100 4.03 10.97 -.05 2.85 2.44 2.5
box house wall-s-w V@skin 50-100 11.03 15.64 -.05 3.75 2.44 2.5 e 0 .1 0 0
box house wall-n-e V@skin 50-100 .36 4 -.05 3.75 -5.5 -5.44 e .1 0 0 0
box house wall-n-w V@skin 50-100 11 15.64 -.05 3.75 -5.5 -5.44 e 0 .1 0 0
box house wall-n-m V@skin 50-100 4.36 10.64 -.05 2.85 -8.5 -8.44 e .1 .1 0 0
box house wall-ent-e V@skin 50-100 4 4.06 -.05 2.85 -8.14 -5.5
box house wall-ent-w V@skin 50-100 10.94 11 -.05 2.85 -8.14 -5.5
box house wall-end-e V@skin 50-100 0 .06 -.05 3.75 -5.14 2.14 f .1 0 0 .1
box house wall-end-w V@skin 50-100 15.94 16 -.05 3.75 -5.14 2.14 f .1 0 0 .1
slab house rim-corner-ne V@skin 50-100 3.4 3.75 0.00,-5.14 0.36,-5.50 0.36,-5.34 0.16,-5.14
slab house rim-corner-se V@skin 50-100 3.4 3.75 0.00,2.14 0.36,2.50 0.36,2.34 0.16,2.14
slab house rim-corner-nw V@skin 50-100 3.4 3.75 16.00,-5.14 15.64,-5.50 15.64,-5.34 15.84,-5.14
slab house rim-corner-sw V@skin 50-100 3.4 3.75 16.00,2.14 15.64,2.50 15.64,2.34 15.84,2.14
box house block-u D@concrete 50-100 4.2 10.8 2.85 6.5 -12.44 7.75 f .4 0 0 0
box house block-u D@concrete 200-500 4.2 10.8 2.85 6.55 -12.45 7.75 f .35 0 0 0
box house bridge-e-street V@skin 50 4 4.2 2.85 6.85 -12.5 -8.53 f .35 0 0 0
box house bridge-e-middle V@skin 50 4 4.2 2.85 6.85 -8.47 2.47
box house bridge-e-garden V@skin 50 4 4.2 2.85 6.85 2.53 9.5 f 0 0 0 .35
box house bridge-w-street V@skin 50 10.8 11 2.85 6.85 -12.5 -8.53 f .35 0 0 0
box house bridge-w-middle V@skin 50 10.8 11 2.85 6.85 -8.47 2.47
box house bridge-w-garden V@skin 50 10.8 11 2.85 6.85 2.53 9.5 f 0 0 0 .35
box house bridge-e V@skin 100-500 4 4.2 2.85 6.85 -12.5 9.5 f .35 0 0 .35
box house bridge-w V@skin 100-500 10.8 11 2.85 6.85 -12.5 9.5 f .35 0 0 .35
box house front-n V@skin 50-100 4.2 10.8 3.2 6.85 -12.5 -12.3
box house front-n V@skin 200-500 4.2 10.8 3.2 6.85 -12.5 -12.2
box house loggia-floor V@skin 50-500 4.2 10.8 2.85 3.4 7.75 9.5 f 0 0 0 .35
box house loggia-roof V@skin 50-500 4.2 10.8 6.1 6.5 7.75 9.5
box house tip-upstand V@skin 50-500 4.2 10.8 6.5 6.85 9.3/9.3/9.25/9.2 9.5
box house glow-garden C@skin 50-200 4.6 10.4 2.85-E 2.85 3 8.9
box house glow-street C@skin 50-200 4.6 10.4 2.85-E 2.85 -11.9 -9
box house roof-street L@roofing 50-500 4.25/4.25/4.25/4.2 10.75/10.75/10.75/10.8 6.5/6.5/6.55/6.55 6.55/6.55/6.7/6.8 -12.25 -6.1 p .15
slab house balcony L@larch 50-500 6.5/6.5/6.55/6.55 6.56/6.56/6.7/6.8 4.25/4.25/4.25/4.2,-6 8.4,-6 8.4,-.4 10.75/10.75/10.75/10.8,-.4 10.75/10.75/10.75/10.8,8.7 10.15,9.3 4.85,9.3 4.25/4.25/4.25/4.2,8.7
box house balcony-line D@larch 50-100 4.4 10.6 6.56 6.57/6.58 .8 .84/.88 r=body n=5/4,z,1.7/2.1
box house frame-kitchen D@frame 50-100 .88 4.05 .2 2.82 2.5 2.52 e .15
box house frame-dining D@frame 50-100 4.3 10.7 .2 2.82 2.5 2.52 e .15
box house frame-living D@frame 50-100 10.98 15.12 .2 2.82 2.5 2.52 e .15
box house glass-kitchen O@glass 50-500 1 3.95 .3 2.7 2.5 2.5+P e .12
box house glass-dining O@glass 50-500 4.4 7.5 .3 2.7 2.5 2.5+P e .12
box sliding-door glass-slide C@glass 50-500 7.44 10.6 .3 2.7 2.5+P 2.5+P+P e .12
box house glass-living O@glass 50-500 11.08 15 .3 2.7 2.5 2.5+P e .12
box house door-service D@frame 50-200 1.5 2.5 .3 2.7 -5.5-P -5.5 e .12
box house glass-clerestory C@glass 50-200 11.9 14.7 1.9 2.7 -5.5-P -5.5 e .12
box house frame-clerestory D@frame 50 11.8 14.8 1.8 2.8 -5.52 -5.5 e .15
box house glass-end-e O@glass 50-500 -P 0 1.2 2.7 -2.3 .9 f .12
box house frame-end-e D@frame 50 -.02 0 1.1 2.8 -2.4 1 f .15
box house glass-end-w O@glass 50-500 16 16+P .3 2.7 -3.1 1.3 f .12
box house frame-end-w D@frame 50-100 16 16.02 .2 2.8 -3.2 1.4 f .15
box house door D@frame 50-200 7 8 .3 2.7 -8.5-P -8.5 e .12
box house door-light G@frame 50 7 10 2.76 2.76+E -8.5-P -8.5
box house glass-hall O@glass 50-200 8.2 10 .3 2.7 -8.5-P -8.5 e .12
box house glass-bath C@glass 50-100 5 5.8 1.9 2.7 -8.5-P -8.5 e .1
box house frame-child-1 D@frame 50-100 4.9 6.9 4.2 6 -12.52 -12.5 e .15
box house frame-child-2 D@frame 50-100 8.1 10.1 4.2 6 -12.52 -12.5 e .15
box house glass-child-1 O@glass 50-500 5 6.8 4.3 5.9 -12.5-P -12.5 e .12
box house glass-child-2 O@glass 50-500 8.2 10 4.3 5.9 -12.5-P -12.5 e .12
box house win-e-bed C@glass 50-500 4-P 4 4.3/4.3/4.2/4.1 4.9/4.9/5/5.1 -10.9/-10.9/-11/-11.1 -10.3/-10.3/-10.2/-10.1 f .08/.08/.1/.2
box house win-e-hall C@glass 50-100 4-P 4 4.3 4.9 -7.4 -7 f .08
box house win-e-bath C@glass 50-200 4-P 4 4.55 5.65 -5.8 -4.8 f .1
box house door-e-terrace O@glass 50-500 4-P 4 3.45/3.45/3.79/3.85 5.9 -3.1 -1.5 f .12
box house win-e-master-bath C@glass 50-200 4-P 4 4.55 5.65 .2 1.2 f .1
box house win-e-armchair C@glass 50-500 4-P 4 4.3/4.3/4.2/4.1 4.9/4.9/5/5.1 6.6/6.6/6.5/6.4 7.2/7.2/7.3/7.35 f .08/.08/.1/.2
box house win-w-desk C@glass 50-500 11 11+P 4.3/4.3/4.2/4.1 4.9/4.9/5/5.1 -11.6/-11.6/-11.7/-11.8 -11/-11/-10.9/-10.8 f .08/.08/.1/.2
box house win-w-stair-high C@glass 50-200 11 11+P 5/5/4.9 5.6/5.6/5.7 -6.3/-6.3/-6.4 -5.7/-5.7/-5.6 f .08/.08/.1
box house win-w-stair-low C@glass 50-200 11 11+P 4.3/4.3/4.2 4.9/4.9/5 -3.9/-3.9/-4 -3.3/-3.3/-3.2 f .08/.08/.1
box house door-w-terrace O@glass 50-500 11 11+P 3.45/3.45/3.79/3.85 5.9 -1.7 -.1 f .12
box house win-w-bed C@glass 50-200 11 11+P 4.5/4.5/4.35 4.9/4.9/5.05 4.9/4.9/4.8 5.5/5.5/5.6 f .08/.08/.1
box house win-w-loggia C@glass 50-500 11 11+P 4.3/4.3/4.2/4.1 4.9/4.9/5/5.1 8.3/8.3/8.2/8 8.9/8.9/9/9 f .08/.08/.1/.2
box house frame-win-e-bed D@frame 50 3.98 4 4.22 4.98 -10.98 -10.22 f .1
box house frame-win-e-bath D@frame 50 3.98 4 4.47 5.73 -5.88 -4.72 f .12
box house frame-door-e D@frame 50 3.98 4 3.45 5.98 -3.18 -1.42 f 0 0 .12 .12
box house frame-win-e-master-bath D@frame 50 3.98 4 4.47 5.73 .12 1.28 f .12
box house frame-win-e-armchair D@frame 50 3.98 4 4.22 4.98 6.52 7.28 f .1
box house frame-win-w-desk D@frame 50 11 11.02 4.22 4.98 -11.68 -10.92 f .1
box house frame-win-w-stair-high D@frame 50 11 11.02 4.92 5.68 -6.38 -5.62 f .1
box house frame-win-w-stair-low D@frame 50 11 11.02 4.22 4.98 -3.98 -3.22 f .1
box house frame-door-w D@frame 50 11 11.02 3.45 5.98 -1.78 -.02 f 0 0 .12 .12
box house frame-win-w-bed D@frame 50 11 11.02 4.42 4.98 4.82 5.58 f .1
box house frame-win-w-loggia D@frame 50 11 11.02 4.22 4.98 8.22 8.98 f .1
box house loggia-glass-e O@glass 50-500 4.2 6.45 3.4 6.1 7.75 7.75+t+t
box house loggia-glass-w O@glass 50-500 8.55 10.8 3.4 6.1 7.75 7.75+t+t
box loggia-door loggia-slide C@glass 50-500 6.42 8.58 3.4 6.1 7.69/7.69/7.67/7.625 7.75
box house loggia-rail O@safety-glass 50-500 4.2 10.8 3.4 4.5 9.4-t 9.4+t
box house loggia-rail-light C@safety-glass 50 4.2 10.8 4.5 4.5+E 9.4-t 9.4+t
box house stair-house O@glass 50-500 8.5 10.6 6.55 8.9 -6 -.5
box house stair-house-door C@glass 50-100 9.5 10.5 6.6 8.8 -.5 -.5+P e .1
box house stair-roof L@aluminium 50-500 8.4 10.7 8.9 9.1 -6.1 -.4 p .2
box house guard-e O@safety-glass 50-500 .2-t .2+t 3.75 4.5 -5.3 2.3
box house guard-e-n O@safety-glass 50-200 .2+t 4 3.75 4.5 -5.3-t -5.3+t
box house guard-e-s O@safety-glass 50-200 .2+t 4 3.75 4.5 2.3-t 2.3+t
box house guard-w O@safety-glass 50-500 15.8-t 15.8+t 3.75 4.5 -5.3 2.3
box house guard-w-n O@safety-glass 50-200 11 15.8-t 3.75 4.5 -5.3-t -5.3+t
box house guard-w-s O@safety-glass 50-200 11 15.8-t 3.75 4.5 2.3-t 2.3+t
box house balcony-glass-n O@safety-glass 50-500 4.4 8.5 6.55 7.65 -6-t -6+t
box house balcony-glass-e O@safety-glass 50-500 4.2-t 4.2+t 6.85 7.51 -6 8.57
box house balcony-glass-w O@safety-glass 50-500 10.8-t 10.8+t 6.85 7.51 -.6 8.57
box house balcony-glass-tip O@safety-glass 50-500 4.93 10.07 6.85 7.51 9.3-t 9.3+t
box house post-e D@steel-pure-orange 50 4.17 4.23 6.85 7.52 -6.03 -5.97 n=5,z,3.6 r=body
box house post-w D@steel-pure-orange 50 10.77 10.83 6.85 7.52 -.63 -.57 n=4,z,3 r=body
box house post-tip D@steel-pure-orange 50 5.07 5.13 6.85 7.52 9.27 9.33 n=3,x,2.4 r=body
pipe house pipe M@steel-pure-orange 50-500 .075/.085/.11/.16 2 {pipe}
box house heat-pump D@unit 50-500 -1.05 -.5 0 1 -4.8 -3.6 p .1/.1/.1/0
box house heat-pump-fan C@unit 50 -1.05-K -1.05 .25 .75 -4.45 -3.95 f .15
box swing-seat seat L@larch 50-500 5.15 5.65 .75 .81/.81/.87/.9 5.7 6.1
box swing-seat rope-a C@rope 50-500 5.19-r 5.19+r .81 2.85 5.9-r 5.9+r
box swing-seat rope-b C@rope 50-500 5.61-r 5.61+r .81 2.85 5.9-r 5.9+r
slab site deck L@larch 50-500 0 .28 0,2.5 16,2.5 16,5.7 11,5.7 11,7.9 4,7.9 4,5.7 0,5.7
box site pool-deck L@larch 50-500 1.7 14.3 0 .14/.14/.16/.2 7.9 10.3
ribp site deck-light C@larch 50-200 .12 .22 .06/.06/.1/.2 0,5.7 4,5.7 4,7.9 11,7.9 11,5.7 16,5.7
box site step-e H@larch 50-100 0 4 0 .14 5.7 6.05
box site step-w H@larch 50 11 16 0 .14 5.7 6.05
box site pool-bench O@larch 50-200 1.7 3.9 .14/.14/.16/.2 .59 7.9 8.4 p .1
box site deck-line-n D@larch 50-100 .3 15.7 .28 .29/.3 3.3 3.34/3.38 r=body n=3/2,z,.8/1.2
box site deck-line-s D@larch 50 4.2 10.8 .28 .29 5.7 5.74 r=body n=3,z,.7
""")
h.why=('two cantilevers with wall pair, loggia, roof and glass front, one pane per chosen window, the terraces with their glass, the pool, the swing and the leaves on their own bones and the terrain parts are each one part already','zwei Auskragungen mit Wandpaar, Loggia, Dach und Glasfront, eine Scheibe je gewähltem Fenster, die Terrassen mit ihrem Glas, der Pool, Schaukel und Flügel an eigenen Knochen und die Geländeteile sind bereits je ein Teil')
h.run(["Two smooth petrol bars that cross on a dark lawn; the upper one hovers on its under-glow 4 m over the street side and 7 m over the garden, with a few cyan lights where a bed, a desk, a stair or an armchair asks for them; one magenta pipe with four equal bends rails the balcony on its roof, a swing hangs on two ropes of light, a holo pool lies beyond the larch veranda","Zwei glatte petrolfarbene Riegel, die sich auf dunklem Rasen kreuzen; der obere schwebt über seinem Unterlicht 4 m zur Straße und 7 m über den Garten, mit wenigen cyanfarbenen Lichtern, wo Bett, Schreibtisch, Treppe oder Sessel sie verlangen; ein magentafarbenes Rohr mit vier gleichen Bögen umfasst den Balkon auf seinem Dach, eine Schaukel hängt an zwei Lichtseilen, ein Holo-Becken liegt vor der Lärchenveranda","Plan, levels, both cantilevers and every opening of the house at its true place; the skin stays smooth, corners cut at 45°, tips of the bridge walls chamfered below, the pipe one line with bends of 0.73 m","Grundriss, Höhen, beide Auskragungen und jede Öffnung des Hauses am wahren Ort; die Haut bleibt glatt, Ecken unter 45° geschnitten, Spitzen der Brückenwände unten gefast, das Rohr eine Linie mit Bögen von 0,73 m"],
[["Smooth skin plates before a dark core, one seam where each cantilever leaves its support, panes set back in dark frames, rail posts","Glatte Hautplatten vor dunklem Kern, eine Fuge, wo jede Auskragung ihr Auflager verlässt, zurückgesetzte Scheiben in dunklen Rahmen, Geländerpfosten","Rooms, wall layers, sills, single deck boards, stair flights","Räume, Wandschichten, Fensterbänke, einzelne Dielen, Treppenläufe"],
["One plate per bridge wall, frames only at the large openings, fewer deck lines","Eine Platte je Brückenwand, Rahmen nur an den großen Öffnungen, weniger Dielenlinien","Rail posts, loggia rail light, pool steps, lintel light","Geländerpfosten, Licht des Loggiageländers, Beckenstufen, Sturzlicht"],
["One block per bar in the petrol of the skin, small windows enlarged at their place","Ein Block je Riegel im Petrol der Haut, kleine Fenster an ihrem Ort vergrößert","Frames, corridor window, bath window, deck lines, steps","Rahmen, Flurfenster, Badfenster, Dielenlinien, Stufen"],
["Massing blocks with the large panes, two enlarged lights per bridge wall","Baumassen mit den großen Scheiben, zwei vergrößerte Lichter je Brückenwand","Under-glow, door, clerestory, stair and bath windows, terrace side glass, deck light","Unterlicht, Tür, Oberlicht, Treppen- und Badfenster, seitliches Terrassenglas, Decklicht"]])
