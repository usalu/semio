"""🛸 Slope cantilever house: a lit bridge storey with cyan port lights shooting ten metres out of the hill, propped by one leaning magenta facet pipe over a holo pool"""
from house_studio import House
h=House("slope-cantilever-house",dict(D="concrete",H="concrete",L="concrete",V="glass",O="glass",C="glass",M="red-steel",G="glass"))
h.cut("""
plate site soil-w D@soil 50-100 -8 -3 -12,-4.5 16,-4.5 16,-3.25-G 6,-.75-G 6,-G 0,-G 0,.75-G -8,2.75-G -12,3.75-G g
plate site soil-w D@soil 200 -8 -3 -8,-4.5 0,-4.5 0,.75-G -8,2.75-G g
plate site soil-e D@soil 50-100 11 15 -12,-4.5 16,-4.5 16,-3.25-G 6,-.75-G 6,-G 0,-G 0,.75-G -8,2.75-G -12,3.75-G g
plate site soil-e D@soil 200 11 15 -8,-4.5 0,-4.5 0,.75-G -8,2.75-G g
plate site soil-up D@soil 50-100 -3 11 -12,-4.5 -8,-4.5 -8,2.75-G -12,3.75-G g
plate site soil-up D@soil 200 -8 15 -12,-4.5 -8,-4.5 -8,2.75-G -12,3.75-G g
plate site soil-down D@soil 200 -8 15 0,-4.5 16,-4.5 16,-3.25-G 6,-.75-G 6,-G 0,-G g
plate site soil-terrace D@soil 50-100 -3 3.55 0,-4.5 16,-4.5 16,-3.25-G 6,-.75-G 6,-G 0,-G g
plate site soil-pool D@soil 50-100 3.55 10.75 0,-4.5 16,-4.5 16,-3.25-G 6,-.75-G 6,-1.67 2.25,-1.67 2.25,-G 0,-G g
plate site soil-end D@soil 50-100 10.75 11 0,-4.5 16,-4.5 16,-3.25-G 6,-.75-G 6,-G 0,-G g
plate site lawn-up V@lawn 50-200 -8 15 -12,3.75-G -8,2.75-G -8,2.75 -12,3.75 g
plate site lawn-w V@lawn 50-200 -8 -3 -8,2.75-G 0,.75-G 0,.75 -8,2.75 g
plate site lawn-e V@lawn 50-200 11 15 -8,2.75-G 0,.75-G 0,.75 -8,2.75 g
plate site soil-up V@lawn 500 -8 15 -12,-4.5 -8,-4.5 -8,2.75 -12,3.75 g
plate site soil-w V@lawn 500 -8 -3 -8,-4.5 0,-4.5 0,.75 -8,2.75 g
plate site soil-e V@lawn 500 11 15 -8,-4.5 0,-4.5 0,.75 -8,2.75 g
plate site soil-down V@lawn 500 -8 15 0,-4.5 16,-4.5 16,-3.25 6,-.75 6,-G 0,-G g
box site terrace-strip V@lawn 50-100 0 .6 -G 0 -8 -3 g
box site terrace-path L@paving 50-100 .6 2.1 -G 0 -8 -3 g
box site terrace-w V@lawn 50-100 2.1 6 -G 0 -8 -3 g
box site terrace-w V@lawn 200-500 0 6 -G 0 -8 -3 g
slab site terrace-paving L@paving 50-500 -G 0 0,-3 6,-3 6,3.55 2.25,3.55 2.25,10.75 6,10.75 6,11.3 0,11.3 g
box site terrace-e V@lawn 50-500 0 6 -G 0 11.3 15 g
plate site lawn-down V@lawn 50-200 -8 15 6,-.75-G 16,-3.25-G 16,-3.25 6,-.75 g
box site wall-w H@concrete 50-100 0 .25 0 .9 -8 -3 g
box site wall-e H@concrete 50-100 0 .25 0 .9 11 15 g
box pool-water water O@water 50-500 2.5 5.75 -1.42 -.02/-.02/-.02/-.05 3.8 10.5 g
ribp site pool-rim-1 L@concrete 50-200 -.3 0 .25 2.375,10.75 2.375,3.675 6,3.675 g
ribp site pool-rim-2 L@concrete 50-200 -.3 0 .25 5.875,3.55 5.875,10.625 2.25,10.625 g
box pool-water pool-light C@water 50-100 4.1 4.1+E -.06 -.02 4.2 10.1 g
box house tower-core D@concrete 50 -7.94 -.06 -3.15 2.95 -2.94 2.94 p 0 .3 0 0
box house tower H@concrete 100-500 -8 0 -3.15 2.95 -3 3 p 0 .3 0 0
box house p-t-s H@concrete 50 -.06 0 0 2.9 -2.64 2.94 f .15
box house p-t-w H@concrete 50 -7.94 -.36 -.25 2.9 -3 -2.94 e .15
box house wing-core D@concrete 50 -7.94 -.06 -.25 3.4 3 10.94 p 0 0 .3 0
box house wing H@concrete 100-500 -8 0 -.25 3.7 3 11 p 0 0 .3 0
box house p-b-s H@concrete 50 -.06 0 0 3.7 3.03 10.64 f .15
box house p-b-e H@concrete 50 -7.94 -.36 -.25 3.7 10.94 11 e .15
box house p-b-n H@concrete 50 -8 -7.94 2.7 3.7 3.03 10.94
box house roof-wing D@concrete 50-100 -7.7 -.3 3.4/3.4/3.7 3.44/3.44/3.74 3.2 10.7 p .15
box house roof-wing-line C@concrete 50 -4.03 -3.97 3.44 3.45 3.3 10.6
box house glass-hall V@glass 50-500 0 P .15 2.55 -2.2 -.2 f .12
box house door D@oak 50-100 0 P .15 2.25 .3 1.3 f .12
box house door-light C@oak 50 0 P 2.31 2.31+E .3 1.3
box house glass-bed V@glass 50-200 0 P .15 2.55 3.3 6.1 f .12
box house glass-master V@glass 50-200 0 P .15 2.55 6.9 10.3 f .12
box house glass-wing V@glass 500 0 P .15 2.55 3.3 10.3
box house frame-hall D@aluminium 50 0 P*.5 .05 2.65 -2.3 1.4 f .15
box house frame-bed D@aluminium 50 0 P*.5 .05 2.65 3.2 6.2 f .15
box house frame-master D@aluminium 50 0 P*.5 .05 2.65 6.8 10.4 f .15
box house light-s C@aluminium 50-100 0 P 2.75 2.75+E 3.3 10.3
box house block-u D@concrete 50-100 -7.94 0 2.95 6.5 -2.8 2.8
box house block-u H@gravel 200-500 -8 0 2.95 6.5 -2.8 2.8
box cantilever block-c D@concrete 50-100 0 7.5 2.95 6.5 -2.8 2.8
box cantilever block-c H@gravel 200-500 0 7.5 2.95 6.5 -2.8 2.8
box house wall-u-w L@concrete 50-500 -8 -J -.0+2.95 6.65 -3 -2.8 e 0 0 0 .15
box house wall-u-e L@concrete 50-500 -8 -J 2.95 6.65 2.8 3 e 0 0 0 .15
plate cantilever bridge-w L@concrete 50-500 -3 -2.8 J,2.95 9.65,2.95 10,3.3 10,6.5 9.85,6.65 J,6.65
plate cantilever bridge-e L@concrete 50-500 2.8 3 J,2.95 9.65,2.95 10,3.3 10,6.5 9.85,6.65 J,6.65
box house wall-u-n L@concrete 50-500 -8 -7.94/-7.94/-7.88/-7.7 3 6.65 -2.8 2.8 f .15/.15/.15/0
box house glass-study V@glass 50-200 -8-P -8 4.25 5.55 -.2 1.4 f .12
box house port-w C@glass 50 -7.2 -6.8 4.75 5.15 -3-P -3 e .08 n=6,x,1.25
box house port-w C@glass 100-200 -7.3 -6.7 4.65 5.25 -3-P -3 e .1 n=3,x,2.5
box house port-e C@glass 50 -7.2 -6.8 4.75 5.15 3 3+P e .08 n=6,x,1.25
box house port-e C@glass 100-200 -7.3 -6.7 4.65 5.25 3 3+P e .1 n=3,x,2.5
box cantilever port-cw C@glass 50 .3 .7 4.75 5.15 -3-P -3 e .08 n=8,x,1.25
box cantilever port-cw C@glass 100-200 0.2 0.8 4.65 5.25 -3-P -3 e .1 n=4,x,2.5
box cantilever port-ce C@glass 50 .3 .7 4.75 5.15 3 3+P e .08 n=8,x,1.25
box cantilever port-ce C@glass 100-200 0.2 0.8 4.65 5.25 3 3+P e .1 n=4,x,2.5
box house port-w C@glass 500 -7.2 -6.2 4.45 5.45 -3-P -3 n=2,x,4.4
box house port-e C@glass 500 -7.2 -6.2 4.45 5.45 3 3+P n=2,x,4.4
box cantilever port-cw C@glass 500 1.6 2.6 4.45 5.45 -3-P -3 n=2,x,4.4
box cantilever port-ce C@glass 500 1.6 2.6 4.45 5.45 3 3+P n=2,x,4.4
box cantilever line-w C@concrete 50 .5 9.4 3.3 3.35 -3-K -3
box cantilever line-e C@concrete 50 .5 9.4 3.3 3.35 3 3+K
box cantilever under-glow C@concrete 50-200 .6 9.3 2.95-E 2.95 -2.3 2.3
box cantilever loggia-floor H@concrete 50-500 7.5 10 2.95 3.35 -2.8 2.8 e 0 .35 0 0
box cantilever loggia-roof H@concrete 50-500 7.5 10 6.05 6.5 -2.8 2.8
box cantilever fascia L@concrete 50-100 9.75 10 6.5 6.65 -2.8 2.8
box cantilever fascia-light C@concrete 50 10 10+K 6.3 6.35 -2.6 2.6
box cantilever front-fixed-w O@glass 50-500 7.56-t 7.56+t 3.35 6.05 -2.8 -1.3
box cantilever front-fixed-e O@glass 50-500 7.56-t 7.56+t 3.35 6.05 1.3 2.8
box glazing-panel-east front-slide-e O@glass 50-500 7.56-t-t-t/7.56-t-t-t/7.47/7.37 7.56-t/7.56-t/7.53/7.495 3.35 6.05 .01 1.29
box glazing-panel-west front-slide-w O@glass 50-500 7.56-t-t-t/7.56-t-t-t/7.47/7.37 7.56-t/7.56-t/7.53/7.495 3.35 6.05 -1.29 -.01
box cantilever loggia-rail O@glass 50-200 9.9-t 9.9+t 3.35 4.45 -2.8 2.8
box cantilever loggia-rail-light C@glass 50 9.9-t 9.9+t 4.45 4.45+E -2.8 2.8
box house roof-u H@gravel 50 -7.75 -.03 6.5 6.54 -2.75 2.75 p .15
box cantilever roof-c-1 H@gravel 50 .03 4.82 6.5 6.54 -2.75 2.75 p .15
box cantilever roof-c-2 H@gravel 50 4.88 9.7 6.5 6.54 -2.75 2.75 p .15
pipe pipe red-pipe M@red-steel 50-500 .135 6 12,-2.5,-1.25 10.9,-1.4,-.55 9.9,.45,.1 9.5,2.95,.4
box swing-seat seat L@oak 50-500 3.8 4.2 .5 .56/.56/.62/.65 .95 1.45
box swing-seat rope-a C@steel 50-500 4-r 4+r .56 2.95 .98-r .98+r
box swing-seat rope-b C@steel 50-500 4-r 4+r .56 2.95 1.42-r 1.42+r
""")
h.why=('already sparse at 1:50 (95 parts, 21 of them the terraced slope); the slope, the pool, the two sliding panes and the swing on their own bones, the bridge walls, the port lights (fourteen a side, every second from 1:100, four enlarged at 1:500) and the magenta pipe remain','schon bei 1:50 sparsam (95 Teile, davon 21 der terrassierte Hang); es bleiben der Hang, der Pool, die zwei Schiebescheiben und die Schaukel an eigenen Knochen, die Brückenwände, die Lichtluken (ab 1:100 jede zweite, bei 1:500 vier vergrößerte) und das magentafarbene Rohr')
h.run(["A lit bridge storey with two rows of cyan port lights that shoots ten metres out of the hill over a dark base, propped by one leaning magenta facet pipe, with a swing on two ropes of light and a holo pool at the terrace edge","Ein beleuchtetes Brückengeschoss mit zwei Reihen cyanfarbener Lichtluken, das zehn Meter aus dem Hang über einen dunklen Sockel schießt, gestützt von einem geneigten magentafarbenen Facettenrohr, mit einer Schaukel an zwei Lichtseilen und einem Holo-Becken an der Terrassenkante","Plan, levels, the slope of 25 % and the 10 m cantilever of the house; tips of the bridge walls chamfered, the bent pipe as three facets","Grundriss, Höhen, das Gefälle von 25 % und die 10 m Auskragung des Hauses; Spitzen der Brückenwände gefast, das gebogene Rohr in drei Facetten"],
[["Facade panels over a dark core, proud panes with frames, roof plates with seams","Fassadenplatten über dunklem Kern, vorgesetzte Scheiben mit Rahmen, Dachplatten mit Fugen","Rooms, stairs, cellar fit-out, wall layers, pool steps","Räume, Treppen, Kellerausbau, Wandschichten, Beckenstufen"],
["One roof plate per part, panes without frames","Eine Dachplatte je Teil, Scheiben ohne Rahmen","Roof seams, rail and fascia lights","Dachfugen, Geländer- und Stirnlichter"],
["One block per volume, walls of the bridge storey as plates","Ein Block je Baukörper, Wände des Brückengeschosses als Platten","Panels, seams, door light, beam light lines","Platten, Fugen, Türlicht, Lichtlinien der Träger"],
["Massing blocks, the port lights as four enlarged ones a side","Baumassen, jede Reihe Lichtluken als ein cyanfarbenes Band","Under-glow, door, pool light, fascia","Unterlicht, Tür, Beckenlicht, Stirnblende"]])
