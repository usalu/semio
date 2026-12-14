"""🛸 Courtyard pool house: a lit U of plates on a cyan belt around a stepped court, magenta light columns under the canopy, a bridge tip with port lights hovering over the holo pool"""
from house_studio import House
h=House("courtyard-pool-house",dict(D="concrete",H="insulated-render",L="insulated-render",V="glass",O="glass",C="glass",M="magenta-steel",G="glass"))
h.consts["c"]=(.045,.045,.045,.0625)
h.cut("""
box site soil D@soil 50-500 -7 25 -3.5 -G -8 24 g
slab site lawn-w V@lawn 200-500 -G 0 -7,-8 25,-8 25,5.7 9.7,5.7 9.7,9.3 16,9.3 16,24 -7,24 g
slab site lawn-s V@lawn 200-500 -G 0 16,17.5 19.3,17.5 19.3,5.7 25,5.7 25,24 16,24 g
box site lawn-a V@lawn 50-100 -7 25 -G 0 -8 5.7 g
box site lawn-b V@lawn 50-100 -7 9.7 -G 0 5.7 24 g
box site lawn-c V@lawn 50-100 9.7 16 -G 0 9.3 24 g
box site lawn-d V@lawn 50-100 16 19.3 -G 0 17.5 24 g
box site lawn-e V@lawn 50-100 19.3 25 -G 0 5.7 24 g
box site path L@paving 50-500 -7 -2.7 0 K -1 1 g
slab pool-water water O@water 50-500 -1.5 -.1 10,6 19,6 19,17.2 16.3,17.2 16.3,9 10,9
ribp site coping-1 L@stone 50-500 -.15 .05 .3 9.85,9.3 9.85,5.85 19.15,5.85 19.15,17.5
ribp site coping-2 L@stone 50-500 -.15 .05 .3 19.3,17.35 16.15,17.35 16.15,9.15 9.7,9.15
box pool-water pool-light C@water 50-100 10.4 18.6 -.14 -.1 7.5 7.5+E
box house cellar D@concrete 50-500 0 15.5 -2.4 -.8 -3 2.5
slab house base D@concrete 50-500 -.8 .5 0,-3 15.5,-3 15.5,2.5 6.5,2.5 6.5,12.5 15.5,12.5 15.5,18 0,18
slab house belt C@concrete 50-500 .5 .6/.6/.62/.75 -P,-3-P 15.5+P,-3-P 15.5+P,2.5+P 6.5+P,2.5+P 6.5+P,12.5-P 15.5,12.5-P 15.5,18+P -P,18+P
slab house block D@concrete 50 .5 4.15 .06,-2.64 .36,-2.94 15.14,-2.94 15.44,-2.64 15.44,2.44 6.56,2.44 6.56,12.56 15.5,12.56 15.5,17.94 .36,17.94 .06,17.64
slab house shell L@insulated-render 100-500 .6/.6/.62/.75 4.45 0,-2.7 .3,-3 15.2,-3 15.5,-2.7 15.5,2.5 6.5,2.5 6.5,12.5 15.5,12.5 15.5,18 .3,18 0,17.7
box house p-w-1 L@insulated-render 50 .36 6.47 .65 4.45 -3 -2.94 e .15
box house p-w-2 L@insulated-render 50 6.53 15.14 .65 4.45 -3 -2.94 e .15
box house p-end L@insulated-render 50 15.44 15.5 .65 4.45 -2.64 2.44 f .15
box house p-cw L@insulated-render 50 6.56 15.44 .65 3.6 2.44 2.5 e .15
box house p-cb L@insulated-render 50 6.5 6.56 .65 3.6 2.56 12.44 f .15
box house p-ce L@insulated-render 50 6.56 15.47 .65 3.6 12.5 12.56 e .15
box house p-e-1 L@insulated-render 50 .36 6.47 .65 4.45 17.94 18 e .15
box house p-e-2 L@insulated-render 50 6.53 15.47 .65 4.45 17.94 18 e .15
box house p-n-1 L@insulated-render 50 0 .06 .65 4.45 -2.64 7.47 f .15
box house p-n-2 L@insulated-render 50 0 .06 .65 4.45 7.53 17.64 f .15
box house roof-w H@roof-insulation 50-100 .3 15.2 4.15/4.45 4.19/4.49 -2.7 2.2 p .15
box house roof-b H@roof-insulation 50-100 .3 6.2 4.15/4.45 4.19/4.49 2.3 12.7 p .15
box house roof-e H@roof-insulation 50-100 .3 11.4 4.15/4.45 4.19/4.49 12.8 17.7 p .15
slab house canopy H@larch 50-500 3.62 3.92 6.5,2.5 15.5,2.5 15.5,4.5 8.5,4.5 8.5,10.5 15.5,10.5 15.5,12.5 6.5,12.5
ribp house canopy-light C@larch 50-200 3.7 3.84 .06/.06/.1/.2 15.5,4.5 8.5,4.5 8.5,10.5 15.5,10.5
box house column-w M@magenta-steel 50-500 8.25-c 8.25+c .87 3.62 4.25-c 4.25+c n=4/4/2/2,x,2.3333/2.3333/7/7
box house column-e M@magenta-steel 50-500 8.25-c 8.25+c .87 3.62 10.75-c 10.75+c n=4/4/2/2,x,2.3333/2.3333/7/7
box house column-n M@magenta-steel 50-100 8.25-c 8.25+c .87 3.62 6.4-c 6.4+c n=2,z,2.2
slab site deck L@larch 50-500 0 .87 6.5,2.5 15.5,2.5 15.5,4.5 8.5,4.5 8.5,10.5 15.5,10.5 15.5,12.5 6.5,12.5
slab site step-1 H@larch 50 0 .7 8.5,4.5 15.5,4.5 15.5,4.8 8.8,4.8 8.8,10.2 15.5,10.2 15.5,10.5 8.5,10.5
slab site step-2 H@larch 50 0 .52 8.8,4.8 15.5,4.8 15.5,5.1 9.1,5.1 9.1,9.9 15.5,9.9 15.5,10.2 8.8,10.2
slab site step-3 H@larch 50 0 .35 9.1,5.1 15.5,5.1 15.5,5.4 9.4,5.4 9.4,9.6 15.5,9.6 15.5,9.9 9.1,9.9
slab site step-4 H@larch 50 0 .17 9.4,5.4 15.5,5.4 15.5,5.7 9.7,5.7 9.7,9.3 15.5,9.3 15.5,9.6 9.4,9.6
slab site step-a H@larch 100-500 0 .6 8.5,4.5 15.5,4.5 15.5,5.1 9.1,5.1 9.1,9.9 15.5,9.9 15.5,10.5 8.5,10.5
slab site step-b H@larch 100-500 0 .3 9.1,5.1 15.5,5.1 15.5,5.7 9.7,5.7 9.7,9.3 15.5,9.3 15.5,9.9 9.1,9.9
box house door D@oak 50-200 -P 0 .9 3.1 -.5 .5 f .12
box house door-light C@oak 50 -1.4 -.1 3.25-E 3.25 -.9 .9
box house entrance-canopy H@concrete 50-500 -1.5 0 3.25/3.25/3.25/3.1 3.37/3.37/3.37/3.4 -1 1
plate site entrance L@concrete 50 -1 1 0,0 0,.9 -1.5,.9 -1.5,.72 -1.8,.72 -1.8,.54 -2.1,.54 -2.1,.36 -2.4,.36 -2.4,.18 -2.7,.18 -2.7,0
plate site entrance L@concrete 100-500 -1 1 0,0 0,.9 -1.5,.9 -2.55,.15 -2.7,.15 -2.7,0
box site heat-pump D@aluminium 50-100 -.8 -.25 0 1 -2.5 -1.3 p .1/.1/.1/0
box house glass-n-1 V@glass 50-100 -P 0 2.4 3 1.3 1.9 f .12
box house glass-n-2 V@glass 50-500 -P 0 1.95 3.2 3.5 7.5 f .12
box house glass-n-3 V@glass 50-500 -P 0 1.8 3.2 9 15 f .12
box house glass-w-1 V@glass 50-200 2.4 4.8 2.4 3.2 -3-P -3 e .12
box house glass-w-7 V@glass 50-500 13 14.6 1.5 3.2 -3-P -3 e .12
box house glass-end V@glass 50-500 15.5 15.5+P .9 3.5 -1.8 1.4 f .12
box house glass-cw-1 V@glass 50-500 6.7 8.25 .9 3.5 2.5 2.5+P e .12
box bed-slider glass-cw-slide V@glass 50-500 8.15 9.7 .9 3.5 2.5+P 2.5+P+P e .12
box house glass-cw-3 V@glass 50-200 10.5 11.7 1.8 3.2 2.5 2.5+P e .12
box house glass-cw-4 V@glass 50-500 12.7 14.7 .9 3.5 2.5 2.5+P e .12
box house glass-cb-1 V@glass 50 6.5 6.5+P .9 3.5 3 5.15 f .12
box house glass-cb-2 V@glass 50 6.5 6.5+P .9 3.5 5.25 7.45 f .12
box house glass-cb-3 V@glass 50 6.5 6.5+P .9 3.5 7.55 9.75 f .12
box house glass-cb-4 V@glass 50 6.5 6.5+P .9 3.5 9.85 12 f .12
box house glass-cb V@glass 100-500 6.5 6.5+P .9 3.5 3 12 f .12
box house glass-ce-1 V@glass 50-500 7 8.55 .9 3.5 12.5-P 12.5 e .12
box study-slider glass-ce-slide V@glass 50-500 8.45 10 .9 3.5 12.5-P-P 12.5-P e .12
box house glass-ce-3 V@glass 50-200 11 12.2 1.8 3.2 12.5-P 12.5 e .12
box house glass-e-1 V@glass 50-500 1.2 3.8 1.8 3.2 18 18+P e .12
box house port-w C@glass 50-100 7 7.4 2.4 2.8 -3-P -3 e .08 n=5,x,1.2
box house port-w C@glass 200 6.9 7.5 2.3 2.9 -3-P -3 e .1 n=3,x,2.4
box house port-e C@glass 50-100 7 7.4 2.4 2.8 18 18+P e .08 n=7,x,1.3167
box house port-e C@glass 200 6.9 7.5 2.3 2.9 18 18+P e .1 n=4,x,2.6333
box house port-ce C@glass 50-100 13.7 14.1 2.4 2.8 12.5-P 12.5 e .08 n=2,x,1.2
box house port-ce C@glass 200 13.6 14.2 2.3 2.9 12.5-P 12.5 e .1 n=1,x,1.2
box house port-w C@glass 500 7 12.2 2.4 2.8 -3-P -3
box house port-e C@glass 500 7 15.3 2.4 2.8 18 18+P
box east-cantilever block-c D@concrete 50-100 15.5 17.8 .5 4.15 12.7 17.8
box east-cantilever block-c H@larch 200-500 15.5 17.8 .5 4.15 12.7 17.8
plate east-cantilever beam-c L@insulated-render 50-500 12.5 12.7 15.5+J,.34 19.15,.34 19.5,.69 19.5,4.3 19.35,4.45 15.5+J,4.45
plate east-cantilever beam-e L@insulated-render 50-500 17.8 18 15.5+J,.34 19.15,.34 19.5,.69 19.5,4.3 19.35,4.45 15.5+J,4.45
box east-cantilever port-cc C@glass 50-100 15.8 16.2 2.4 2.8 12.5-P 12.5 e .08 n=5,x,.7
box east-cantilever port-cc C@glass 200 15.7 16.3 2.3 2.9 12.5-P 12.5 e .1 n=3,x,1.4
box east-cantilever port-cx C@glass 50-100 15.8 16.2 2.4 2.8 18 18+P e .08 n=5,x,.7
box east-cantilever port-cx C@glass 200 15.7 16.3 2.3 2.9 18 18+P e .1 n=3,x,1.4
box east-cantilever port-cc C@glass 500 15.8 19 2.4 2.8 12.5-P 12.5
box east-cantilever port-cx C@glass 500 15.8 19 2.4 2.8 18 18+P
box east-cantilever loggia-floor H@concrete 50-500 17.8 19.5 .34 .9 12.7 17.8 e 0 .35 0 0
box east-cantilever loggia-roof H@concrete 50-500 17.8 19.5 3.7 4.15 12.7 17.8
box east-cantilever tip-upstand L@insulated-render 50-200 19.3 19.5 4.15 4.45 12.7 17.8
box east-cantilever loggia-glass O@glass 50-500 17.82-t 17.82+t .9 3.7 12.7 15.25
box loggia-slider loggia-slide O@glass 50-500 17.82+t/17.82+t/17.85/17.8825 17.82+t+t+t/17.82+t+t+t/17.91/18.0075 .9 3.7 15.2 17.8
box east-cantilever loggia-rail O@safety-glass 50-500 19.43-t 19.43+t .9 2 12.7 17.8
box east-cantilever loggia-rail-light C@safety-glass 50 19.43-t 19.43+t 2 2+E 12.7 17.8
box east-cantilever under-glow C@insulated-render 50-200 15.9 19.1 .34-E .34 13 17.5
box east-cantilever beam-line-c C@insulated-render 50 15.8 19.1 .85 .9 12.5-K 12.5
box east-cantilever beam-line-e C@insulated-render 50 15.8 19.1 .85 .9 18 18+K
box house balcony L@larch 50-500 11.5 15.5 4.15/4.15/4.45/4.45 4.2/4.2/4.5/4.55 12.8 17.7
box east-cantilever balcony-c L@larch 50-500 15.5 19.2 4.15 4.2/4.2/4.2/4.3 12.8 17.7
ribp house rail M@magenta-steel 50-500 5.26-c 5.26+c c+c 12.75,17.85 19.05,17.85 19.35,17.55 19.35,12.95 19.05,12.65 11.95,12.65 11.65,12.95 11.65,17.85
box house rail-post-e M@magenta-steel 50 12.72 12.78 4.45 5.22 17.82 17.88 n=6,x,1.25
box house rail-post-c M@magenta-steel 50 11.92 11.98 4.45 5.22 12.62 12.68 n=6,x,1.4
box house rail-post-t M@magenta-steel 50 19.32 19.38 4.45 5.22 13.87 13.93 n=3,z,1.35
box house rail-post-w M@magenta-steel 50 11.62 11.68 4.45 5.22 13.97 14.03 n=3,z,1.35
ribp house rail-glass O@safety-glass 200-500 4.45 5.26-c t+t 12.75,17.85 19.05,17.85 19.35,17.55 19.35,12.95 19.05,12.65 11.95,12.65 11.65,12.95 11.65,17.85
box house rail-glass-e O@safety-glass 50-100 12.75 19.2 4.45 5.15 17.85-t 17.85+t
box house rail-glass-c O@safety-glass 50-100 11.8 19.2 4.45 5.15 12.65-t 12.65+t
box house rail-glass-t O@safety-glass 50-100 19.35-t 19.35+t 4.45 5.15 12.8 17.7
box house rail-glass-w O@safety-glass 50-100 11.65-t 11.65+t 4.45 5.15 12.8 17.85
plate house stair H@concrete 50-500 18.05 19 4.82,0 5.4,0 11.4,3.9 12.6,3.9 12.6,4.27 11.2,4.27 4.82,.12
ribe house stair-line C@concrete 50 19 19+K .05 5.3,.2 11.3,4.1 12.5,4.1
box house stair-prop M@magenta-steel 50-200 12.1-c 12.1+c 0 3.9 18.75-c 18.75+c
ribe house stair-rail M@magenta-steel 50-200 18.95-c 18.95+c c+c 4.86,0 4.86,.9 5,1.04 11.3,5.14 11.5,5.22 12.59,5.22
""")
h.why=('the courtyard keeps its canopy on magenta columns (corner columns only from 1:200), the three sliding panes on their own bones, the cantilever with loggia and port lights (every second at 1:200, one band at 1:500), the L-shaped pool and the roof balcony with its magenta rail','der Hof behält sein Vordach auf magentafarbenen Stützen (ab 1:200 nur die Eckstützen), die drei Schiebescheiben an eigenen Knochen, die Auskragung mit Loggia und Lichtluken (bei 1:200 jede zweite, bei 1:500 ein Band), den L-förmigen Pool und den Dachbalkon mit magentafarbenem Geländer')
h.run(["A lit U of plates on a cyan belt around a stepped court, magenta light columns under the canopy, a bridge tip with port lights hovering over the L-shaped holo pool, a magenta rail on the roof balcony","Ein beleuchtetes U aus Platten auf einem cyanfarbenen Gürtel um einen gestuften Hof, magentafarbene Lichtstützen unter dem Vordach, eine Brückenspitze mit Lichtluken über dem L-förmigen Holo-Becken, ein magentafarbenes Geländer auf dem Dachbalkon","Plan, levels, the 4 m cantilever, canopy and pool of the house; outer corners cut at 45°, rail bends as 45° facets, the outside stair as one floating flight","Grundriss, Höhen, die 4 m Auskragung, Vordach und Becken des Hauses; Außenecken unter 45° geschnitten, Geländerbögen als 45°-Facetten, die Außentreppe als ein schwebender Lauf"],
[["Facade panels over a dark core, proud panes, four court steps, rail posts","Fassadenplatten über dunklem Kern, vorgesetzte Scheiben, vier Hofstufen, Geländerpfosten","Rooms, cellar fit-out, wall layers, frames, stair treads","Räume, Kellerausbau, Wandschichten, Rahmen, Treppenstufen"],
["One panel per facade, court glazing as one pane","Eine Platte je Fassade, Hofverglasung als eine Scheibe","Rail posts, mullions, rail light","Geländerpfosten, Pfosten der Verglasung, Geländerlicht"],
["One shell for the U, court steps as two","Eine Schale für das U, Hofstufen als zwei","Panels, seams, door light, small panes","Platten, Fugen, Türlicht, kleine Scheiben"],
["Massing shell, each row of port lights as one cyan band","Baumasse, jede Reihe Lichtluken als ein cyanfarbenes Band","Roof plates, door, under-glow, canopy light, stair prop","Dachplatten, Tür, Unterlicht, Vordachlicht, Treppenstütze"]])
