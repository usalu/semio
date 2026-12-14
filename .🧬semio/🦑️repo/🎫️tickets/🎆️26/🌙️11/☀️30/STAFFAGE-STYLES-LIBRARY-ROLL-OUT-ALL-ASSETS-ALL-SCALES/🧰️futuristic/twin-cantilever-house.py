"""🛸 Twin cantilever house: a lit bridge bar with two rows of cyan port lights hovering across a low dark bar, a magenta rail pipe, a swing on two light ropes"""
from house_studio import House
h=House("twin-cantilever-house",dict(D="concrete",H="render",L="render",V="glass",O="glass",C="glass",M="steel-pure-orange",G="glass"))
h.cut("""
box site soil D@soil 50-500 -6 22 -3 -G -17.5 17.5 g
box site lawn-n V@lawn 50-500 -6 22 -G 0 -17.5 10.25 g
box site lawn-s V@lawn 50-500 -6 22 -G 0 14.55 17.5 g
box site lawn-e V@lawn 50-500 -6 1.65 -G 0 10.25 14.55 g
box site lawn-w V@lawn 50-500 14.35 22 -G 0 10.25 14.55 g
box site street D@asphalt 50-500 -6 22 0 K -17.5 -16.5 g
box site sidewalk L@paving 50-500 -6 22 0 K -16.5 -15 g
box site path L@paving 50-500 5.2 6.6 0 K -15 -10.05 g
bar site podium H@paving 50-100 5 6.8 0,-10.05 0,-8.5 .28,-8.5 .28,-9.7 .14,-9.7 .14,-10.05 g
box site podium H@paving 200-500 5 6.8 0 .28 -10.05 -8.5 g
box pool-water water O@water 50-500 2 14 -1.5 -.1 10.6 14.2 g
ribp site coping-1 L@stone 50-500 -.1 .04 .35 1.825,14.55 1.825,10.425 14.35,10.425 g
ribp site coping-2 L@stone 50-500 -.1 .04 .35 14.175,10.25 14.175,14.375 1.65,14.375 g
box pool-water pool-light C@water 50-100 2.4 13.6 -.14 -.1 12.3 12.3+E g
slab house block-g D@concrete 50-100 0 3 .06,-5.14 .36,-5.44 4.06,-5.44 4.06,-8.14 4.36,-8.44 10.64,-8.44 10.94,-8.14 10.94,-5.44 15.64,-5.44 15.94,-5.14 15.94,2.14 15.64,2.44 .36,2.44 .06,2.14
box house top-e D@concrete 50-100 .06 4.2 3 3.45 -5.44 2.44
box house top-w D@concrete 50-100 10.8 15.94 3 3.45 -5.44 2.44
slab house ground H@render 200-500 0 3 0,-5.2 .3,-5.5 4,-5.5 4,-8.2 4.3,-8.5 10.7,-8.5 11,-8.2 11,-5.5 15.7,-5.5 16,-5.2 16,2.2 15.7,2.5 .3,2.5 0,2.2
box house top-e H@render 200-500 0 4 3 3.75 -5.5 2.5 p .3 0 0 .3
box house top-w H@render 200-500 11 16 3 3.75 -5.5 2.5 p 0 .3 .3 0
box house roof-e D@roofing 50-100 .4 3.95 3.45/3.45/3.75 3.49/3.49/3.79 -5.1 2.1 p .15
box house roof-w D@roofing 50-100 11.05 15.6 3.45/3.45/3.75 3.49/3.49/3.79 -5.1 2.1 p .15
box house p-s-e H@render 50-100 .36 3.97 0 3.75 2.44 2.5 e .15
box house p-s-m H@render 50-100 4.23 10.77 0 2.85 2.44 2.5 e .15
box house p-s-w H@render 50-100 11.03 15.64 0 3.75 2.44 2.5 e .15
box house p-n-e H@render 50-100 .36 3.97 0 3.75 -5.5 -5.44 e .15
box house p-n-w H@render 50-100 11.03 15.64 0 3.75 -5.5 -5.44 e .15
box house p-n-m H@render 50-100 4.36 10.64 0 2.85 -8.5 -8.44 e .15
box house p-ent-e H@render 50 4 4.06 0 2.85 -8.14 -5.53 f .15
box house p-ent-w H@render 50 10.94 11 0 2.85 -8.14 -5.53 f .15
box house p-end-e H@render 50-100 0 .06 0 3.75 -5.14 2.14 f .15
box house p-end-w H@render 50-100 15.94 16 0 3.75 -5.14 2.14 f .15
box house glass-office V@glass 50-500 .9 3.5 .3 2.7 2.5 2.5+P e .12
box house glass-dining V@glass 50-500 5 7.5 .3 2.7 2.5 2.5+P e .12
box sliding-door glass-slide V@glass 50-500 7.44 10 .3 2.7 2.5+P 2.5+P+P e .12
box house glass-living V@glass 50-500 11.6 15.2 .3 2.7 2.5 2.5+P e .12
box house light-s C@frame 50 .9 15.2 2.76 2.76+E 2.5 2.5+P
box house glass-bath V@glass 50 1.2 2.8 1.9 2.6 -5.5-P -5.5 e .12
box house glass-clerestory V@glass 50-100 11.8 15 1.9 2.6 -5.5-P -5.5 e .12
box house glass-end-e V@glass 50-100 -P 0 1.2 2.6 -.9 1.3 f .12
box house glass-end-w V@glass 50-500 16 16+P .3 2.7 -3.5 .5 f .12
box house door D@frame 50-100 5.4 6.4 .3 2.4 -8.5-P -8.5 e .12
box house door-light C@frame 50 5.4 6.4 2.46 2.46+E -8.5-P -8.5
box house glass-technical V@glass 50 8.4 9.6 1.9 2.6 -8.5-P -8.5 e .12
box house heat-pump D@unit 50-500 3.1 3.55 0 1 -7.5 -6.4 p .1/.1/.1/0
box house heat-pump-fan C@unit 50 3.1-K 3.1 .25 .75 -7.2 -6.7 f .15
box house block-u D@concrete 50-100 4.2 10.8 2.85 6.55 -12.44 7.9 f .4 0 0 0
box house block-u H@roofing 200-500 4.2 10.8 2.85 6.55 -12.5 7.9 f .35 0 0 0
box house up-e-1 L@render 50-100 4 4.2 2.85 6.85 -12.5 -8.53 f .35 0 0 0
box house up-e-2 L@render 50-100 4 4.2 2.85 6.85 -8.47 2.47
box house up-e-3 L@render 50-100 4 4.2 2.85 6.85 2.53 9.5 f 0 0 0 .35
box house up-w-1 L@render 50-100 10.8 11 2.85 6.85 -12.5 -8.53 f .35 0 0 0
box house up-w-2 L@render 50-100 10.8 11 2.85 6.85 -8.47 2.47
box house up-w-3 L@render 50-100 10.8 11 2.85 6.85 2.53 9.5 f 0 0 0 .35
box house up-e L@render 200-500 4 4.2 2.85 6.85 -12.5 9.5 f .35 0 0 .35
box house up-w L@render 200-500 10.8 11 2.85 6.85 -12.5 9.5 f .35 0 0 .35
box house up-n L@render 50-100 4.25 10.75 3.25 6.85 -12.5 -12.44 e .15
box house up-n-top L@render 200-500 4.2 10.8 6.55 6.85 -12.5 -12.2
box house glass-bed-1 V@glass 50-500 4.6 7.3 3.4 5.9 -12.5-P -12.5 e .12
box house glass-bed-2 V@glass 50-500 7.7 10.4 3.4 5.9 -12.5-P -12.5 e .12
box house port-e C@glass 50-200 4-P 4 4.7 5.1 -11.5 -11.1 f .08 n=12,z,1.6
box house port-w C@glass 50-200 11 11+P 4.7 5.1 -11.5 -11.1 f .08 n=12,z,1.6
box house port-e C@glass 500 4-P 4 4.7 5.1 -11.5 6.5
box house port-w C@glass 500 11 11+P 4.7 5.1 -11.5 6.5
box house line-e C@render 50 4-K 4 3.3 3.35 -12 9
box house line-w C@render 50 11 11+K 3.3 3.35 -12 9
box house loggia-floor H@concrete 50-500 4.2 10.8 2.85 3.3 7.9 9.5 f 0 0 0 .35
box house loggia-roof H@concrete 50-500 4.2 10.8 6.1 6.55 7.9 9.5
box house tip-upstand L@render 50-100 4.2 10.8 6.55 6.85 9.3 9.5
box house loggia-glass-e O@glass 50-100 4.2 6.45 3.3 6.1 7.95-t 7.95+t
box house loggia-glass-w O@glass 50-100 8.55 10.8 3.3 6.1 7.95-t 7.95+t
box house loggia-glass O@glass 200-500 4.2 10.8 3.3 6.1 7.95 7.95+t+t
box loggia-door loggia-slide O@glass 50-500 6.42 8.58 3.3 6.1 7.9-t-t/7.9-t-t/7.83/7.7 7.9/7.9/7.89/7.825
box house loggia-rail O@safety-glass 50-500 4.2 10.8 3.3 4.4 9.4-t 9.4+t
box house loggia-rail-light C@safety-glass 50 4.2 10.8 4.4 4.4+E 9.4-t 9.4+t
box house glow-garden C@mineral-wool 50-100 4.7 10.3 2.85-E 2.85 3 8.9
box house glow-street C@mineral-wool 50-100 4.7 10.3 2.85-E 2.85 -11.9 -9
box house roof-u-1 H@roofing 50 4.25 10.75 6.55 6.59 -12.39 -5.6 p .15
box house roof-u-2 H@roofing 50 4.25 10.75 6.55 6.59 -5.4 2.65 p .15
box house roof-u-3 H@roofing 50 4.25 10.75 6.55 6.59 2.75 9.25 p .15
box house roof-u H@roofing 100 4.25 10.75 6.55 6.59 -12.39 9.25 p .15
box house hatch-curb H@concrete 50 4.25 5.6 6.55 6.85 -3.2 .96 p .1
box house hatch-lid V@safety-glass 50-500 4.3 5.6 6.85/6.85/6.55/6.55 6.9/6.9/6.95/7 -3.2 .96 p .12
box house terrace-glass-e O@safety-glass 50-100 4.2-t 4.2+t 6.85 7.65 -5.5 2.7
box house terrace-glass-w O@safety-glass 50-100 10.8-t 10.8+t 6.85 7.65 -5.5 2.7
box house terrace-glass-end O@safety-glass 50-500 4.2 10.8 6.55 7.65 -5.5-t -5.5+t
box house balcony-glass-e O@safety-glass 50-500 4.2-t 4.2+t 6.85 7.51 3.6 9.2
box house balcony-glass-w O@safety-glass 50-500 10.8-t 10.8+t 6.85 7.51 3.6 9.2
box house balcony-glass-tip O@safety-glass 50-500 4.5 10.5 6.85 7.51 9.3-t 9.3+t
box house frame-office D@frame 50 .8 3.6 .2 2.8 2.5 2.5+P*.5 e .15
box house frame-dining D@frame 50 4.9 10.1 .2 2.8 2.5 2.5+P*.5 e .15
box house frame-living D@frame 50 11.5 15.3 .2 2.8 2.5 2.5+P*.5 e .15
box house frame-end-w D@frame 50 16 16+P*.5 .2 2.8 -3.6 .6 f .15
box house frame-bed-1 D@frame 50 4.5 7.4 3.3 6 -12.5-P*.5 -12.5 e .15
box house frame-bed-2 D@frame 50 7.6 10.5 3.3 6 -12.5-P*.5 -12.5 e .15
box house roof-line-e C@roofing 50 3.95 4 3.45 3.5 -5.1 2.1
box house roof-line-w C@roofing 50 11 11.05 3.45 3.5 -5.1 2.1
box house tip-light C@render 50 4.4 10.6 6.72 6.77 9.5 9.5+K
box site pool-step-1 H@stone 50 2.1 2.9 -.4 -.1 10.7 11.3 g
box site pool-step-2 H@stone 50 2.1 2.5 -.7 -.1 11.3 11.9 g
box site street-line C@asphalt 50 -6 22 K K+.01 -17.03 -16.97 g
ribf house pipe-e M@steel-pure-orange 50-500 4.13 4.27 .14 6.82,2.77 7.58,3.53 7.58,8.45
ribp house pipe-tip M@steel-pure-orange 50-500 7.51 7.65 .14 4.2,8.35 4.2,8.4 5.1,9.3 9.9,9.3 10.8,8.4 10.8,8.35
ribf house pipe-w M@steel-pure-orange 50-500 10.73 10.87 .14 6.82,2.77 7.58,3.53 7.58,8.45
box house post-e M@steel-pure-orange 50 4.17 4.23 6.85 7.51 3.5 3.56 n=4,z,1.63
box house post-w M@steel-pure-orange 50 10.77 10.83 6.85 7.51 3.5 3.56 n=4,z,1.63
box house post-tip M@steel-pure-orange 50 5.07 5.13 6.85 7.51 9.27 9.33 n=3,x,2.4
box swing-seat seat L@larch 50-500 7.3 7.7 .5 .56/.56/.62/.65 6.75 7.25
box swing-seat rope-a C@rope 50-500 7.5-r 7.5+r .56 2.85 6.79-r 6.79+r
box swing-seat rope-b C@rope 50-500 7.5-r 7.5+r .56 2.85 7.21-r 7.21+r
slab site deck L@larch 50-500 0 .28 0,2.5 16,2.5 16,5.7 11,5.7 11,9.8 4,9.8 4,5.7 0,5.7
ribp site deck-light C@larch 50-100 .12 .22 .06/.06/.1/.2 0,5.7 4,5.7 4,9.8 11,9.8 11,5.7 16,5.7
box site step-e H@larch 50-100 0 4 0 .14 5.7 6.05
box site step-w H@larch 50-100 11 16 0 .14 5.7 6.05
box site step-pool H@larch 50-200 4 11 0 .14 9.8 10.25
box site pool-box D@larch 50-500 14.8 15.6 0 .6 10.8 11.6 p .1
box site deck-line-1 C@larch 50 .3 15.7 .28 .29 4.1 4.15
box site deck-line-2 C@larch 50 7.47 7.53 .28 .29 5.9 9.6
""")
h.why=('two cantilevers with wall pair, loggia floor, roof, front and rail each, the row of port lights, the pool, the swing on its own bone and the terrain parts are each one part already','zwei Auskragungen mit je Wandpaar, Loggiaboden, Dach, Front und Geländer, die Reihe der Lichtluken, der Pool, die Schaukel am eigenen Knochen und die Geländeteile sind bereits je ein Teil')
h.run(["A lit bridge bar with two rows of cyan port lights that hovers across a low dark bar and reaches out to street and garden, a magenta rail pipe on its roof, a swing on two ropes of light, a holo pool","Ein beleuchteter Brückenriegel mit zwei Reihen cyanfarbener Lichtluken, der quer über einem niedrigen dunklen Riegel schwebt und zu Straße und Garten auskragt, ein magentafarbenes Geländerrohr auf dem Dach, eine Schaukel an zwei Lichtseilen, ein Holo-Becken","Plan, levels and both cantilevers (4 m and 7 m) of the house; corners cut at 45°, tips of the bridge walls chamfered, pipe bends as 45° facets","Grundriss, Höhen und beide Auskragungen (4 m und 7 m) des Hauses; Ecken unter 45° geschnitten, Spitzen der Brückenwände gefast, Rohrbögen als 45°-Facetten"],
[["Facade panels with open seams over a dark core, proud glass panes, rail posts","Fassadenplatten mit offenen Fugen über dunklem Kern, vorgesetzte Glasscheiben, Geländerpfosten","Rooms, wall layers, frames, deck boards, raft","Räume, Wandschichten, Rahmen, Dielen, Bodenplatte"],
["One roof plate, panels without the entrance cheeks","Eine Dachplatte, Platten ohne Eingangswangen","Rail posts, deck seams, lintel light, interior","Geländerpfosten, Deckfugen, Sturzlicht, Inneres"],
["One block per bar, one plate per bridge wall, loggia glass as one pane","Ein Block je Riegel, eine Platte je Brückenwand, Loggiaglas als eine Scheibe","Facade panels, seams, small windows of the ground bar","Fassadenplatten, Fugen, kleine Fenster des Erdgeschossriegels"],
["Massing blocks, each row of port lights as one cyan band","Baumassen, jede Reihe Lichtluken als ein cyanfarbenes Band","Under-glow, steps, door, terrace side glass, deck light","Unterlicht, Stufen, Tür, seitliches Terrassenglas, Decklicht"]])
