"""🛸 Garden veranda house: a lit bar hovering on a light band, its bridge beams with cyan port lights, one magenta pipe"""
from house_studio import House
h=House("garden-veranda-house",dict(D="concrete",H="render",L="render",V="glass",O="glass",C="glass",M="pipe-steel",G="glass"))
h.cut("""
box site soil D@soil 50-500 -16 16 -2 -G -14 14 g
box site lawn V@lawn 50-500 -16 16 -G 0 -14 14 g
box site path L@paving 50-500 -16 -11.9 0 K 5 7 g
slab site gravel H@gravel 50 0 K -3,-8 .5,-8 .5,-1.5 4,-1.5 4,2 -3,2 g
slab house plinth D@concrete 50-500 -.8 .55 -8.5,-7.5 -3,-7.5 -3,2 3.5,2 3.5,7.5 -8.5,7.5
slab house hover C@concrete 50-500 .45/.45/.4/.3 .55 -8.6,-7.6 -2.9,-7.6 -2.9,1.9 3.6,1.9 3.6,7.6 -8.6,7.6
slab house block D@concrete 50-100 .55 4.15 -8.94,-7.64 -8.64,-7.94 -2.86,-7.94 -2.56,-7.64 -2.56,1.56 4,1.56 4,7.94 -8.64,7.94 -8.94,7.64
slab house bar L@render 200-500 .55 4.65 -9,1.5 4,1.5 4,8 -8.7,8 -9,7.7
slab house wing H@render 200-500 .55 4.65 -9,-7.7 -8.7,-8 -2.8,-8 -2.5,-7.7 -2.5,1.5 -9,1.5
box house roof-bar D@roof-finish 200 -8.7 3.9 4.65 4.65+K 1.8 7.7 p .2
box house roof-wing D@roof-finish 200 -8.7 -2.8 4.65 4.65+K -7.7 1.5 p .2
box cantilever block-c D@concrete 50-100 4 7.5 .55 4.15 1.7 7.8
box cantilever block-c H@roof-finish 200-500 4 7.5 .55 4.15 1.7 7.8
box house p-s-wing-1 H@render 50 -8.64 -7.6 .6 4.65 -8 -7.94 e .15
box house p-s-wing-2 H@render 50 -7.54 -3.96 .6 4.65 -8 -7.94 e .15
box house p-s-wing-3 H@render 50 -3.9 -2.86 .6 4.65 -8 -7.94 e .15
box house p-s-wing H@render 100 -8.64 -2.86 .6 4.65 -8 -7.94 e .15
box house p-w-wing-1 H@render 50 -9 -8.94 .6 4.65 -7.64 -4.63 f .15
box house p-w-wing-2 H@render 50 -9 -8.94 .6 4.65 -4.57 1.47 f .15
box house p-w-wing H@render 100 -9 -8.94 .6 4.65 -7.64 1.47 f .15
box house p-w-bar-1 L@render 50 -9 -8.94 .6 4.65 1.53 4.97 f .15
box house p-w-bar-2 L@render 50 -9 -8.94 .6 4.65 5.03 7.64 f .15
box house p-w-bar L@render 100 -9 -8.94 .6 4.65 1.53 7.64 f .15
box house p-n-1 L@render 50 -8.64 -2.53 .6 4.65 7.94 8 e .15
box house p-n-2 L@render 50 -2.47 3.97 .6 4.65 7.94 8 e .15
box house p-n L@render 100 -8.64 3.97 .6 4.65 7.94 8 e .15
box house p-e-wing-1 H@render 50 -2.56 -2.5 .6 4.65 -7.64 -4.23 f .15
box house p-e-wing-2 H@render 50 -2.56 -2.5 .6 4.65 -4.17 -.63 f .15
box house p-e-wing-3 H@render 50 -2.56 -2.5 .6 4.65 -.57 1.44 f .15
box house p-e-wing H@render 100 -2.56 -2.5 .6 4.65 -7.64 1.44 f .15
box house p-s-bar-1 L@render 50 -2.5 -1.78 .6 4.65 1.5 1.56 e .15
box house p-s-bar-2 L@render 50 -1.72 3.32 .6 4.65 1.5 1.56 e .15
box house p-s-bar-3 L@render 50 3.38 3.97 .6 4.65 1.5 1.56 e .15
box house p-s-bar L@render 100 -2.5 3.97 .6 4.65 1.5 1.56 e .15
plate cantilever beam-s L@render 50-500 1.5 1.7 4+J,.55 8.65,.55 9,.9 9,4.3 4+J,4.3
plate cantilever beam-n L@render 50-500 7.8 8 4+J,.55 8.65,.55 9,.9 9,4.85 8.65,5.2 4+J,5.2
box cantilever loggia-floor H@concrete 50-500 7.5 9 .55 1 1.7 7.8 e 0 .35 0 0
box cantilever loggia-roof H@concrete 50-500 7.5 9 3.7 4.15 1.7 7.8
box cantilever tip-upstand L@render 50-100 8.8 9 4.15 4.3 1.7 7.8
box cantilever terrace-1 H@roof-finish 50 4.08 6.37 4.15 4.19 1.75 7.75 p .15
box cantilever terrace-2 H@roof-finish 50 6.43 8.75 4.15 4.19 1.75 7.75 p .15
box cantilever terrace H@roof-finish 100 4.08 8.75 4.15 4.19 1.75 7.75 p .15
box cantilever front-glass-1 O@glass 50 7.5-t 7.5+t 1 3.7 1.7 3.78
box cantilever front-glass-2 O@glass 50 7.5-t 7.5+t 1 3.7 3.82 5.68
box cantilever front-glass-3 O@glass 50 7.5-t 7.5+t 1 3.7 5.72 7.8
box cantilever front-glass O@glass 100-500 7.5-t 7.5+t 1 3.7 1.7 7.8
box cantilever loggia-rail O@rail-glass 50-500 8.8-t 8.8+t 1 2.1 1.7 7.8
box cantilever loggia-rail-light C@rail-glass 50 8.8-t 8.8+t 2.1 2.1+E 1.7 7.8
box cantilever under-glow C@concrete 50-100 4.4 8.3 .55-E .55 2.1 7.4
box cantilever beam-s-line C@render 50 4.4 8.5 .95 1 1.5-K 1.5
box cantilever beam-n-line C@render 50 4.4 8.5 .95 1 8 8+K
box cantilever win-s-1 C@glass 50-200 4.6 5.1 2.5 3 1.5-P 1.5 e .08
box cantilever win-s-2 C@glass 50-200 5.6 6.1 2.5 3 1.5-P 1.5 e .08
box cantilever win-s-3 C@glass 50-200 6.6 7.1 2.5 3 1.5-P 1.5 e .08
box cantilever win-s-4 C@glass 50-200 7.6 8.1 2.5 3 1.5-P 1.5 e .08
box cantilever win-n-1 C@glass 50-200 4.6 5.1 2.5 3 8 8+P e .08
box cantilever win-n-2 C@glass 50-200 5.6 6.1 2.5 3 8 8+P e .08
box cantilever win-n-3 C@glass 50-200 6.6 7.1 2.5 3 8 8+P e .08
box cantilever win-n-4 C@glass 50-200 7.6 8.1 2.5 3 8 8+P e .08
box cantilever win-s C@glass 500 4.85 5.85 2.25 3.25 1.5-P 1.5 n=2,x,2
box cantilever win-n C@glass 500 4.85 5.85 2.25 3.25 8 8+P n=2,x,2
box house win-n-slit C@glass 50-100 -8 -6.5 2.5 3 8 8+P e .08
box house win-n-port C@glass 50-100 -2 -1.5 2.5 3 8 8+P e .08
box house glass-s-fixed V@glass 50-500 -1.7 .8 1 3.4 1.5-P 1.5 e .12
box slider glass-s-slide V@glass 50-500 .75 3.3 1 3.4 1.5-P-P 1.5-P e .12
box house light-s C@aluminium 50 -1.7 3.3 3.45 3.45+E 1.5-P 1.5
box house glass-wing-s V@glass 50-500 -7.5 -4 1 3.4 -8-P -8 e .12
box house glass-e-1 V@glass 50-500 -2.5 -2.5+P 1 3.4 -7.1 -4.9 f .12
box house glass-e-2 V@glass 50-500 -2.5 -2.5+P 1 3.4 -3.5 -1.3 f .12
box house glass-e-3 V@glass 50-100 -2.5 -2.5+P 2.2 3 0 .8 f .12
box house glass-w-1 V@glass 50-200 -9-P -9 1.9 3.4 -7 -5.4 f .12
box house glass-w-2 V@glass 50-100 -9-P -9 2.4 3 -3.5 -1.5 f .12
box house glass-w-3 V@glass 50-100 -9-P -9 2.4 3 .1 1.1 f .12
box house door D@larch 50-100 -9-P -9 1 3.2 5.5 6.6 f .12
box house door-light C@larch 50 -9-P -9 3.25 3.25+E 5.5 6.6
box house roof-bar-1 H@roof-finish 50 -8.88 -2.62 4.15 4.19 1.62 7.88 p .15
box house roof-bar-2 H@roof-finish 50 -2.56 3.97 4.15 4.19 1.62 7.88 p .15
box house roof-bar H@roof-finish 100 -8.88 3.97 4.15 4.19 1.62 7.88 p .15
box house roof-wing-1 H@roof-finish 50 -8.88 -2.62 4.15 4.19 -7.88 -3.23 p .15
box house roof-wing-2 H@roof-finish 50 -8.88 -2.62 4.15 4.19 -3.17 1.56 p .15
box house roof-wing H@roof-finish 100 -8.88 -2.62 4.15 4.19 -7.88 1.56 p .15
box house hatch-up H@aluminium 50-100 -.05 4.05 4.15 4.45 6.35 7.6 p .12
box hatch-lid hatch-glass V@glass 50-100 -.05 4.05 4.45 4.55 6.35 7.6 p .12
box hatch-lid hatch-glass V@glass 200-500 -.05 4.05 4.65+K 4.9 6.35 7.6 p .12
box cantilever rail-s O@rail-glass 50-500 4.7 8.5 4.3 5.07 1.7-t 1.7+t
box cantilever rail-w O@rail-glass 50-100 4-t 4+t 4.15 5.07 1.92 5.55
box cantilever rail-e O@rail-glass 50-500 8.8-t 8.8+t 4.3 5.2 1.7 7.8
box house frame-s D@aluminium 50 -1.8 3.4 .9 3.5 1.5-P*.5 1.5 e .15
box house frame-wing-s D@aluminium 50 -7.6 -3.9 .9 3.5 -8-P*.5 -8 e .15
box house frame-e-1 D@aluminium 50 -2.5 -2.5+P*.5 .9 3.5 -7.2 -4.8 f .15
box house frame-e-2 D@aluminium 50 -2.5 -2.5+P*.5 .9 3.5 -3.6 -1.2 f .15
box house frame-w-1 D@aluminium 50 -9-P*.5 -9 1.8 3.5 -7.1 -5.3 f .15
box house roof-line C@roof-finish 50 -2.62 -2.56 4.15 4.2 1.62 7.88
box site deck-line-1 C@larch 50 -2.3 3.8 .98 .99 .45 .5
box site deck-line-2 C@larch 50 -1.52 -1.47 .98 .99 -7.8 -1.7
box cantilever tip-light C@render 50 8.98 9 4.2 4.25 1.9 7.6
ribf cantilever pipe-rise M@pipe-steel 50-500 9.065 9.235 .17 0,.7 1.42,1.44 3,1.7 4.62,1.7
ribe cantilever pipe-bend M@pipe-steel 50-500 1.615 1.785 .17 9.15,4.5 9.15,4.55 8.55,5.15 4.55,5.15
ribp cantilever pipe-turn M@pipe-steel 50-500 5.065 5.235 .17 4.65,1.7 4.6,1.7 4,2.3 4,5.6
ribf cantilever pipe-drop M@pipe-steel 50-500 3.915 4.085 .17 5.15,5.5 5.15,5.55 4.55,6.15 4.15,6.15
box site pipe-foot D@steel 50 8.95 9.35 0 .04 .5 .9 p .08
slab site deck L@larch 50-500 .79/.79/.79/.68 .98 -2.5,-8 .5,-8 .5,-1.5 4,-1.5 4,1.5 -2.5,1.5
ribp site deck-light C@larch 50-200 .84 .93 .06/.06/.1/.2 .5,-8 .5,-1.5 4,-1.5 4,1.5
box site deck-beam-1 D@larch 50 -2.5 4 .59 .79 -1.3 -1.15
box site deck-beam-2 D@larch 50 .15 .3 .59 .79 -8 -1.3
box site post-1 D@larch 50 .15 .3 0 .59 -7.9 -7.75
box site post-2 D@larch 50 .15 .3 0 .59 -5.7 -5.55
box site post-3 D@larch 50 .15 .3 0 .59 -3.5 -3.35
box site post-4 D@larch 50 .15 .3 0 .59 -1.3 -1.15
box site post-5 D@larch 50 2 2.15 0 .59 -1.3 -1.15
box site post-6 D@larch 50 3.8 3.95 0 .59 -1.3 -1.15
plate site steps-e H@larch 50-100 -1.5 1.5 4,0 5.8,0 5.8,.16 5.5,.16 5.5,.33 5.2,.33 5.2,.49 4.9,.49 4.9,.65 4.6,.65 4.6,.82 4.3,.82 4.3,.98 4,.98
plate site steps-e H@larch 200-500 -1.5 1.5 4,0 5.73,0 5.73,.15 4.15,.98 4,.98
bar site steps-s H@larch 50-100 -2.5 .5 0,-8 0,-9.8 .16,-9.8 .16,-9.5 .33,-9.5 .33,-9.2 .49,-9.2 .49,-8.9 .65,-8.9 .65,-8.6 .82,-8.6 .82,-8.3 .98,-8.3 .98,-8
bar site steps-s H@larch 200-500 -2.5 .5 0,-8 0,-9.73 .15,-9.73 .98,-8.15 .98,-8
plate site entrance H@concrete 50-100 5 7 -9,0 -9,.98 -10.4,.98 -10.4,.82 -10.7,.82 -10.7,.65 -11,.65 -11,.49 -11.3,.49 -11.3,.33 -11.6,.33 -11.6,.16 -11.9,.16 -11.9,0
plate site entrance H@concrete 200-500 5 7 -9,0 -9,.98 -10.4,.98 -11.75,.15 -11.9,.15 -11.9,0
box site heat-pump D@unit-steel 50-500 -9.55 -9.1 0 1.05 -1.1 0 p .1/.1/.1/0
box site heat-pump-fan C@unit-steel 50 -9.55-K -9.55 .3 .8 -.8 -.3 f .15
""")
h.why=('the house stands on its site, so terrain, pool, veranda, the glass front with its sliding panes on their own bones, the loggia with glass rail and the one magenta pipe are single parts that each carry the architecture','das Haus steht auf seinem Grundstück: Gelände, Pool, Veranda, die Glasfront mit ihren Schiebescheiben an eigenen Knochen, die Loggia mit Glasgeländer und das eine magentafarbene Rohr sind Einzelteile, die je die Architektur tragen')
h.run(["A lit navy bar that hovers on a band of light and reaches over the lawn between two bridge beams with cyan port lights, held by one magenta pipe","Ein beleuchteter marineblauer Riegel, der auf einem Lichtband schwebt und zwischen zwei Brückenträgern mit cyanfarbenen Lichtluken über den Rasen greift, gehalten von einem magentafarbenen Rohr","Plan, levels and the 5 m cantilever of the house; corners cut at 45°, tip of the beams chamfered, the pipe bent in facets","Grundriss, Höhen und die 5 m Auskragung des Hauses; Ecken unter 45° geschnitten, Trägerspitze gefast, das Rohr in Facetten geknickt"],
[["Facade panels with open seams over a dark core, proud glass panes, stepped stairs","Fassadenplatten mit offenen Fugen über dunklem Kern, vorgesetzte Glasscheiben, gestufte Treppen","Rooms, wall layers, window frames, deck boards and joists","Räume, Wandschichten, Fensterrahmen, Dielen und Balken"],
["One panel per facade, one roof plate per wing, stairs stepped","Eine Platte je Fassade, eine Dachplatte je Flügel, Treppen gestuft","Deck posts, panel seams of the roof, interior","Deckpfosten, Plattenfugen des Dachs, Inneres"],
["One block per wing, glass front as one pane, stairs as chamfered ramps","Ein Block je Flügel, Glasfront als eine Scheibe, Treppen als gefaste Rampen","Facade panels, seams, door light, deck frame","Fassadenplatten, Fugen, Türlicht, Deckrahmen"],
["Massing blocks, the four port lights of each beam as two enlarged ones, ramps","Baumassen, die vier Lichtluken je Träger als zwei vergrößerte, Rampen","Small windows, door, seams, under-glow, deck edge light","Kleine Fenster, Tür, Fugen, Unterlicht, Deckkantenlicht"]])
