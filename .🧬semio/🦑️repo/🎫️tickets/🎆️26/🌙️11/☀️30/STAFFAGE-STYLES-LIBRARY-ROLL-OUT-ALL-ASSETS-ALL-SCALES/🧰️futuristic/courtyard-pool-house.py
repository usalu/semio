"""🛸 Courtyard pool house: a lit U on a cyan belt, its skin pressed with tall hologram hexagons, a free canopy over a stepped larch court, a bridge tip with three chosen lights hovering over the L-shaped holo pool and one magenta pipe round the roof terrace that comes down on both sides of its gate in the same arc"""
from house_studio import House, bend
h=House("courtyard-pool-house",dict(D="concrete",H="skin",L="skin",V="glass",O="glass",C="glass",M="magenta-steel",G="glass"))
steps=lambda x0,x1,y0,y1,n:" ".join(f"{x0+(x1-x0)*i/n:.3f},{y0+(y1-y0)*j/n:.3f}" for k in range(2*n+1) for i,j in [(k//2,(k+1)//2)])
pipe=bend([(15.09,4.5,11.1),(15.09,5.36,11.1),(20.35,5.36,11.1),(20.35,5.36,5.9),(11.45,5.36,5.9),(11.45,5.36,11.1),(13.89,5.36,11.1),(13.89,4.5,11.1)],.8,8)
h.ends="^loggia-(glass|slide)"
h.cut(f"""
box site soil D@soil 50-500 -7 26 -2.9 -G -16.75 16.75 g
box site lawn-a V@lawn 50-500 -7 26 -G 0 -16.75 -1.7 g
box site lawn-b V@lawn 50-500 -7 11.6 -G 0 -1.7 16.75 g
box site lawn-c V@lawn 50-500 11.6 16.9 -G 0 1.7 16.75 g
box site lawn-d V@lawn 50-500 16.9 20.2 -G 0 10.75 16.75 g
box site lawn-e V@lawn 50-500 20.2 26 -G 0 -1.7 16.75 g
box site path L@paving 50-500 -7 -2.7 0 K -1 1 g
slab site paving-court H@paving 50-500 0 K 10.6,-2.65 16.5,-2.65 16.5,-7.75 21,-7.75 21,11.75 16.9,11.75 16.9,10.75 20.2,10.75 20.2,-1.7 11.6,-1.7 11.6,1.7 16.9,1.7 16.9,2.65 10.6,2.65 g
slab site paving-breakfast H@paving 50-100 0 K 2.1,11.25 16.5,11.25 16.5,12.35 10.7,12.35 10.7,15.27 2.1,15.27 g
slab pool-water water O@water 50-500 -1.5 -.05 11.9,-1.4 19.9,-1.4 19.9,10.45 17.2,10.45 17.2,1.4 11.9,1.4
ribp site coping-1 L@stone 50-500 -.15 .05/.05/.07/.12 .3 11.75,1.7 11.75,-1.55 20.05,-1.55 20.05,10.75
ribp site coping-2 L@stone 50-500 -.15 .05/.05/.07/.12 .3 20.2,10.6 17.05,10.6 17.05,1.55 11.6,1.55
box pool-water pool-light C@water 50-100 12.3 19.5 -.05 -.04 0 E
box house cellar D@concrete 50-500 0 16.5 -2.4 -.8 -11.75 -.75
slab house base D@skin 50-500 -.8 .34 0,-11.75 16.5,-11.75 16.5,-5.75 7.5,-5.75 7.5,5.75 16.5,5.75 16.5,11.25 0,11.25
slab house belt C@concrete 50-500 .34 .42/.42/.46/.56 .04,-11.71 16.46,-11.71 16.46,-5.79 7.46,-5.79 7.46,5.79 16.46,5.79 16.46,11.21 .04,11.21
slab house heart G@concrete 50-500 .75/.75/.46/.56 3.5/3.5/3.64/3.64 .8,-10.9 15.7,-10.9 15.7,-6.6 6.65,-6.6 6.65,6.6 15.7,6.6 15.7,10.4 .8,10.4 v=
box east-cantilever heart-tip G@concrete 50-500 16.55 16.92 .85 3.75 6.2 10.8 v=
slab house block D@concrete 50-100 .42 3.64 .06,-11.39 .36,-11.69 16.14,-11.69 16.44,-11.39 16.44,-5.81 7.44,-5.81 7.44,5.81 16.5,5.81 16.5,11.19 .36,11.19 .06,10.89
slab house roof-core D@concrete 50-100 3.64 4.13 .06,-11.39 .36,-11.69 16.14,-11.69 16.44,-11.39 16.44,-3.81 9.44,-3.81 9.44,3.81 16.44,3.81 16.44,11.19 .36,11.19 .06,10.89
slab house shell L@skin 200-500 .46/.46/.46/.56 3.64 0,-11.45 .3,-11.75 16.2,-11.75 16.5,-11.45 16.5,-5.75 7.5,-5.75 7.5,5.75 16.5,5.75 16.5,11.25 .3,11.25 0,10.95
slab house roof-slab L@skin 200-500 3.64 4.45 0,-11.45 .3,-11.75 16.2,-11.75 16.5,-11.45 16.5,-3.75 9.5,-3.75 9.5,3.75 16.5,3.75 16.5,11.25 .3,11.25 0,10.95
box house wall-w L@skin 50-100 .36 16.14 .42 4.45 -11.75 -11.69
box house wall-end L@skin 50-100 16.44 16.5 .42 4.45 -11.39 -5.75
box house wall-e L@skin 50-100 .36 16.47 .42 4.45 11.19 11.25
box house wall-n L@skin 50-100 0 .06 .42 4.45 -11.39 10.89
slab house rim-corner-nw L@skin 50-100 4.13 4.45 0.00,-11.39 0.36,-11.75 0.36,-11.59 0.16,-11.39
slab house rim-corner-sw L@skin 50-100 4.13 4.45 16.50,-11.39 16.14,-11.75 16.14,-11.59 16.34,-11.39
slab house rim-corner-ne L@skin 50-100 4.13 4.45 0.00,10.89 0.36,11.25 0.36,11.09 0.16,10.89
box house wall-cw L@skin 50-100 7.5 16.44 .42 3.64 -5.81 -5.75
box house wall-cb L@skin 50-100 7.44 7.5 .42 3.64 -5.75 5.75
box house wall-ce L@skin 50-100 7.5 16.47 .42 3.64 5.75 5.81
box house canopy-w L@skin 50-100 9.5 16.5 3.6 4.45 -3.81 -3.75
box house canopy-n L@skin 50-100 9.44 9.5 3.6 4.45 -3.81 3.81
box house canopy-e L@skin 50-100 9.5 16.5 3.6 4.45 3.75 3.81
box house canopy-end-w L@skin 50-100 16.44 16.5 3.6 4.45 -5.75 -3.81
box house canopy-end-e L@skin 50-100 16.44 16.5 3.6 4.45 3.81 5.75
ribp house canopy-light C@skin 50-200 3.58/3.58/3.54 3.64 .06/.06/.1/.2 16.4,-3.95 9.3,-3.95 9.3,3.95 16.4,3.95
slab house roof H@roof-gravel 50-500 4.13/4.13/4.45/4.45 4.2/4.2/4.49/4.55 .4,-11.15 .6,-11.35 15.9,-11.35 16.1,-11.15 16.1,-4.15 9.1,-4.15 9.1,4.15 11.2,4.15 11.2,10.85 .6,10.85 .4,10.65
box house roof-e H@roof-gravel 50-500 11.2 16.1 4.13/4.13/4.45/4.45 4.2/4.2/4.49/4.55 4.15 5.7
box house kerb-w L@skin 50-100 11.3 11.5 4.13 4.45 5.75 11.19
box house kerb-s L@skin 50-100 11.5 16.5 4.13 4.45 5.75 5.95
box house balcony L@larch 50-500 11.5 16.5 4.13/4.13/4.45/4.45 4.24/4.24/4.5/4.56 6.05 10.95
box east-cantilever balcony-c L@larch 50-500 16.5 20.2 4.13/4.13/4.45/4.45 4.24/4.24/4.5/4.56 6.05 10.95
box house balcony-line D@larch 50 11.6 20 4.24 4.25 7 7.04 n=4,z,.95 r=body
slab site deck L@larch 50-500 .6 .87 7.5,-5.75 16.5,-5.75 16.5,-3.75 9.5,-3.75 9.5,3.75 16.5,3.75 16.5,5.75 7.5,5.75
box site deck-sleeper-w D@concrete 50-200 9.5 16.4 0 .6 -5.4 -4.1
box site deck-sleeper-e D@concrete 50-200 9.5 16.4 0 .6 4.1 5.4
box site deck-line D@larch 50 7.6 9.4 .87 .88 -4.6 -4.56 n=9,z,1.14 r=body
box site deck-breakfast L@larch 50-500 3.5 9.3 0 .87 11.25 13.87
slab site step-breakfast-a H@larch 50-100 0 .58 3.5,11.25 2.94,11.25 2.94,14.43 9.86,14.43 9.86,12.25 9.3,12.25 9.3,13.87 3.5,13.87
slab site step-breakfast-b H@larch 50-100 0 .29 2.94,11.25 2.38,11.25 2.38,14.99 10.42,14.99 10.42,12.25 9.86,12.25 9.86,14.43 2.94,14.43
slab site step-breakfast H@larch 200-500 0 .45 3.5,11.25 2.38,11.25 2.38,14.99 10.42,14.99 10.42,12.25 9.3,12.25 9.3,13.87 3.5,13.87
slab site step-1 H@larch 50 0 .7 9.5,-3.75 16.5,-3.75 16.5,-3.47 9.78,-3.47 9.78,3.47 16.5,3.47 16.5,3.75 9.5,3.75
slab site step-2 H@larch 50 0 .52 9.78,-3.47 16.5,-3.47 16.5,-3.19 10.06,-3.19 10.06,3.19 16.5,3.19 16.5,3.47 9.78,3.47
slab site step-3 H@larch 50 0 .35 10.06,-3.19 16.5,-3.19 16.5,-2.91 10.34,-2.91 10.34,2.91 16.5,2.91 16.5,3.19 10.06,3.19
slab site step-4 H@larch 50 0 .17 10.34,-2.91 16.5,-2.91 16.5,-2.63 10.62,-2.63 10.62,2.63 16.5,2.63 16.5,2.91 10.34,2.91
slab site step-a H@larch 100-500 0 .6 9.5,-3.75 16.5,-3.75 16.5,-3.19 10.06,-3.19 10.06,3.19 16.5,3.19 16.5,3.75 9.5,3.75
slab site step-b H@larch 100-500 0 .3 10.06,-3.19 16.5,-3.19 16.5,-2.63 10.62,-2.63 10.62,2.63 16.5,2.63 16.5,3.19 10.06,3.19
box house door D@oak 50-200 -P 0 .9 3.3 -.55 .55 f .12
box house door-light G@oak 50 -1.5 -.1 3.4-E 3.4 -1.1 1.1
box house entrance-canopy L@skin 50-500 -1.6 0 3.4 3.62 -1.2 1.2 p .2 0 0 .2
plate site entrance L@concrete 50 -1 1 0,0 0,.9 -1.5,.9 -1.5,.72 -1.8,.72 -1.8,.54 -2.1,.54 -2.1,.36 -2.4,.36 -2.4,.18 -2.7,.18 -2.7,0
plate site entrance L@concrete 100-500 -1 1 0,0 0,.9 -1.5,.9 -2.55,.15 -2.7,.15 -2.7,0
box site heat-pump D@appliance 50-100 -1 -.45 0 .85 1.75 2.95 p .1/.1/.1/0
box house frame-n-study D@frame 50-100 -.02 0 1.73 3.42 -5.67 -2.63 f .15
box house frame-n-kitchen D@frame 50-100 -.02 0 1.73 3.42 4.23 10.07 f .15
box house glass-n-corridor C@glass 50-200 -P 0 .9 3.3 -7.15 -6.35 f .12
box house glass-n-study V@glass 50-500 -P 0 1.85 3.3 -5.55 -2.75 f .12
box house glass-n-pantry C@glass 50-200 -P 0 2.4 3.3 1.95 2.75 f .12
box house glass-n-kitchen V@glass 50-500 -P 0 1.85 3.3 4.35 9.95 f .12
box house frame-w-child D@frame 50 .98 2.82 1.68 3.42 -11.77 -11.75 e .15 n=2,x,3.7
box house frame-w-bath D@frame 50 7.43 9.07 2.28 3.42 -11.77 -11.75 e .15 n=2,x,2.4
box house glass-w-child V@glass 50-500 1.1 2.7 1.8 3.3 -11.75-P -11.75 e .12 n=2,x,3.7
box house glass-w-bath C@glass 50-200 7.55 8.95 2.4 3.3 -11.75-P -11.75 e .12 n=2,x,2.4
box house frame-end D@frame 50-100 16.5 16.52 .78 3.42 -10.77 -6.73 f .15
box house glass-end V@glass 50-500 16.5 16.5+P .9 3.3 -10.65 -6.85 f .12
box house glass-cw-1 V@glass 50-500 8 9.55 .9 3.3 -5.75 -5.75+P e .12
box gallery-slider glass-cw-slide C@glass 50-500 9.45 11 .9 3.3 -5.75+P -5.75+P+P e .12
box house glass-cw-2 V@glass 50-500 12.5 14.05 .9 3.3 -5.75 -5.75+P e .12
box master-slider glass-cw-slide-2 C@glass 50-500 13.95 15.5 .9 3.3 -5.75+P -5.75+P+P e .12
box house glass-cb-1 V@glass 50 7.5 7.5+P .9 3.3 -5.4 -4.4 f .1
box house glass-cb-2 V@glass 50 7.5 7.5+P .9 3.3 -4.33 -3.33 f .1
box house glass-cb-3 V@glass 50 7.5 7.5+P .9 3.3 -3.26 -2.25 f .1
box house glass-cb-4 V@glass 50 7.5 7.5+P .9 3.3 -2.15 -1.2 f .1
box house glass-cb-5 V@glass 50 7.5 7.5+P .9 3.3 -1.15 .05 f .1
box house glass-cb-6 V@glass 50 7.5 7.5+P .9 3.3 1.3 2.25 f .1
box house glass-cb-7 V@glass 50 7.5 7.5+P .9 3.3 2.32 3.27 f .1
box house glass-cb-8 V@glass 50 7.5 7.5+P .9 3.3 3.34 4.29 f .1
box house glass-cb-9 V@glass 50 7.5 7.5+P .9 3.3 4.36 5.3 f .1
box house glass-cb-w V@glass 100 7.5 7.5+P .9 3.3 -5.4 -2.25 f .12
box house glass-cb-m V@glass 100 7.5 7.5+P .9 3.3 -2.13 .05 f .12
box house glass-cb-e V@glass 100 7.5 7.5+P .9 3.3 1.3 5.3 f .12
box house glass-cb V@glass 200-500 7.5 7.5+P .9 3.3 -5.4 5.3 f .12
box hall-slider glass-cb-slide C@glass 50-500 7.5+P 7.5+P+P .9 3.3 -.02 1.25
box house glass-ce-1 V@glass 50-500 8 9.55 .9 3.3 5.75-P 5.75 e .12
box living-slider glass-ce-slide C@glass 50-500 9.45 11 .9 3.3 5.75-P-P 5.75-P e .12
box house glass-ce-2 V@glass 50-500 12.5 15.5 .9 3.3 5.75-P 5.75 e .12
box house frame-e-kitchen D@frame 50 .88 3.12 1.68 3.42 11.25 11.27 e .15
box house frame-e-dining D@frame 50-100 3.93 6.77 .87 3.42 11.25 11.27 e .1
box house frame-e-living D@frame 50-100 7.18 9.22 .87 3.42 11.25 11.27 e .1
box house glass-e-kitchen V@glass 50-500 1 3 1.8 3.3 11.25 11.25+P e .12
box house glass-e-dining V@glass 50-500 4.05 5.4 .9 3.3 11.25 11.25+P e .12
box dining-slider glass-e-slide C@glass 50-500 5.3 6.65 .9 3.3 11.25+P 11.25+P+P e .12
box house glass-e-living V@glass 50-500 7.3 8.25 .9 3.3 11.25 11.25+P e .12
box morning-slider glass-e-slide-2 C@glass 50-500 8.15 9.1 .9 3.3 11.25+P 11.25+P+P e .12
box east-cantilever block-c D@concrete 50-500 16.5 17.45 .4 4.13 5.95 11.05
plate east-cantilever beam-c L@skin 50-500 5.75 5.95 16.5+J,.34 20.2,.34 20.5,.64 20.5,4.45 16.5+J,4.45
plate east-cantilever beam-e L@skin 50-500 11.05 11.25 16.5+J,.34 20.2,.34 20.5,.64 20.5,4.45 16.5+J,4.45
box east-cantilever win-c-low C@glass 50-500 18.15/18.15/18.05/17.9 18.75/18.75/18.85/19.2 1.7/1.7/1.6/1.5 2.3/2.3/2.4/2.7 5.75-P 5.75 e .08/.08/.1/.2
box east-cantilever win-c-high C@glass 50-200 19.45/19.45/19.35 19.85/19.85/19.95 2.2 2.8 5.75-P 5.75 e .08/.08/.1
box east-cantilever win-e C@glass 50-500 18.45/18.45/18.35/18.1 19.05/19.05/19.15/19.3 1.7/1.7/1.6/1.5 2.3/2.3/2.4/2.7 11.25 11.25+P e .08/.08/.1/.2
box east-cantilever frame-win-c-low D@frame 50 18.07 18.83 1.62 2.38 5.73 5.75 e .1
box east-cantilever frame-win-c-high D@frame 50 19.37 19.93 2.12 2.88 5.73 5.75 e .1
box east-cantilever frame-win-e D@frame 50 18.37 19.13 1.62 2.38 11.25 11.27 e .1
box east-cantilever loggia-floor L@skin 50-500 17.45 20.5 .34 .9 5.95 11.05 e 0 .3 0 0
box east-cantilever loggia-roof L@skin 50-500 17.45 20.5 3.7 4.13 5.95 11.05
box east-cantilever tip-upstand L@skin 50-500 20.3/20.3/20.25/20.2 20.5 4.13 4.45 5.95 11.05
box east-cantilever loggia-glass O@glass 50-500 17.47-t 17.47+t .9 3.7 5.95 8.55
box loggia-slider loggia-slide C@glass 50-500 17.47+t/17.47+t/17.5/17.5325 17.47+t+t+t/17.47+t+t+t/17.56/17.6575 .9 3.7 8.45 11.05
box east-cantilever loggia-rail O@safety-glass 50-500 20.43-t 20.43+t .9 2 5.95 11.05
box east-cantilever loggia-rail-light C@safety-glass 50 20.43-t 20.43+t 2 2+E 5.95 11.05
box east-cantilever under-glow C@skin 50-200 16.9 20.1 .34-E .34 6.25 10.75
box house rail-glass-gate-e O@safety-glass 50-200 15.3 19.55 4.45 5.3 11.1-t 11.1+t
box house rail-glass-gate-w O@safety-glass 50-200 12.25 13.7 4.45 5.3 11.1-t 11.1+t
ribp house rail-glass-se O@safety-glass 50-100 4.45 5.3 t+t 19.55,11.1 20.12,10.87 20.35,10.3
box house rail-glass-t O@safety-glass 50-500 20.35-t 20.35+t 4.45 5.3 6.7/6.7/6.2/6.2 10.3/10.3/10.8/10.8
ribp house rail-glass-sw O@safety-glass 50-100 4.45 5.3 t+t 20.35,6.7 20.12,6.13 19.55,5.9
box house rail-glass-c O@safety-glass 50-500 12.25/12.25/11.7/11.7 19.55/19.55/20.1/20.1 4.45 5.3 5.9-t 5.9+t
ribp house rail-glass-nw O@safety-glass 50-100 4.45 5.3 t+t 12.25,5.9 11.68,6.13 11.45,6.7
box house rail-glass-w O@safety-glass 50-500 11.45-t 11.45+t 4.45 5.3 6.7/6.7/6.2/6.2 10.3/10.3/10.8/10.8
ribp house rail-glass-ne O@safety-glass 50-100 4.45 5.3 t+t 11.45,10.3 11.68,10.87 12.25,11.1
pipe house pipe M@magenta-steel 50-500 .06/.075/.1/.15 2 {pipe}
plate house stair D@concrete 50 11.3 12.25 {steps(9.3,13.89,.87,4.18,18)} 15.54,4.18 15.54,4 13.89,4 9.6,.87
plate house stair D@concrete 100 11.3 12.25 {steps(9.3,13.89,.87,4.18,9)} 15.54,4.18 15.54,4 13.89,4 9.6,.87
plate house stair D@concrete 200-500 11.3 12.25 9.3,.87 9.35,1.1 13.7,4.18 15.54,4.18 15.54,3.98 13.89,3.98 9.6,.87
box house stair-pier D@concrete 50-200 15.24/15.24/15.2 15.44 0 4 11.35 12.2
plate house stair-guard O@safety-glass 50-500 12.25 12.25+t+t 9.3,.8 9.3,1.85 13.89,5.2 15.54,5.2 15.54,3.95 13.89,3.95 9.6,.8
box house stair-guard-head O@safety-glass 50-100 15.54 15.54+t 4 5.2 11.3 12.25
""")
west=[(.98,2.82,1.68,3.42),(4.68,6.52,1.68,3.42),(7.43,9.07,2.28,3.42),(9.83,11.47,2.28,3.42)]
north=[(-7.25,-6.25,.8,3.4),(-5.67,-2.63,1.73,3.42),(-1.2,1.2,0,3.62),(1.85,2.85,2.3,3.4),(4.23,10.07,1.73,3.42)]
east=[(.88,3.12,1.68,3.42),(3.93,6.77,.8,3.42),(7.18,9.22,.8,3.42),(3.5,9.3,0,.9),(2.38,3.5,0,.6)]
stair=[(9.3+.46*k,9.3+.46*k+.46,.4,1.4+.33*k) for k in range(10)]+[(13.89,15.6,.4,4.5)]
tip=[(18.07,18.83,1.62,2.38),(19.37,19.93,2.12,2.88)]
axes=lambda a,step,n:[a+step*i for i in range(n)]
tile,rows=(.33,.54),(1.08,1.98,2.88,3.78)
h.field("e","house","hex-w","O@skin","50",-11.78,-11.75,axes(.75,.79,20),rows,tile,west,"hexagon")
h.field("f","house","hex-n","O@skin","50",-.03,0,axes(-10.9,.8,27),rows,tile,north,"hexagon")
h.field("e","house","hex-e","O@skin","50",11.25,11.28,axes(.85,.8,20),rows,tile,east+stair,"hexagon")
h.field("e","east-cantilever","hex-tip-e","O@skin","50",11.25,11.28,axes(16.93,.77,5),rows,tile,[(18.37,19.13,1.62,2.38)],"hexagon")
h.field("e","east-cantilever","hex-tip-c","O@skin","50",5.72,5.75,axes(16.93,.77,5),rows,tile,tip,"hexagon")
h.field("f","house","hex-end","O@skin","50",16.5,16.53,[-11.07,-6.3],rows,(.25,.42),[(-10.77,-6.73,.78,3.42)],"hexagon",stagger=False,margin=.01)
h.field("e","house","hex-canopy-w","O@skin","50",-3.75,-3.72,axes(10,.87,8),(4.03,),(.22,.32),[],"hexagon")
h.field("e","house","hex-canopy-e","O@skin","50",3.72,3.75,axes(10,.87,8),(4.03,),(.22,.32),[],"hexagon")
h.field("f","house","hex-canopy-n","O@skin","50",9.5,9.53,axes(-3.05,.87,8),(4.03,),(.22,.32),[],"hexagon")
big,three=(.42,.68),(1.2,2.36,3.52)
h.field("e","house","hex-w","O@skin","100",-11.79,-11.75,axes(.9,1.05,15),three,big,west,"hexagon")
h.field("f","house","hex-n","O@skin","100",-.04,0,axes(-10.8,1.05,21),three,big,north,"hexagon")
h.field("e","house","hex-e","O@skin","100",11.25,11.29,axes(.9,1.05,15),three,big,east+stair,"hexagon")
h.field("e","east-cantilever","hex-tip-e","O@skin","100",11.25,11.29,axes(17.05,1,4),three,big,[(18.37,19.13,1.62,2.38)],"hexagon")
h.field("e","east-cantilever","hex-tip-c","O@skin","100",5.71,5.75,axes(17.05,1,4),three,big,tip,"hexagon")
h.why=('the courtyard with its free canopy, the seven glass leaves on their own bones, one pane per opening, the cantilever with loggia, the L-shaped pool and the roof terrace with its pipe are single parts that carry the architecture','der Hof mit seinem freien Vordach, die sieben Glasflügel an eigenen Knochen, eine Scheibe je Öffnung, die Auskragung mit Loggia, der L-förmige Pool und die Dachterrasse mit ihrem Rohr sind Einzelteile, die die Architektur tragen')
h.run(["A lit U on a cyan belt, its skin pressed with tall hologram hexagons, folds round a stepped larch court under a canopy without columns; its east arm reaches 4 m over the L-shaped holo pool with three chosen lights and a glass loggia, and one magenta pipe runs round the roof terrace and comes down on both sides of the gate in the same arc","Ein helles U auf einem cyanfarbenen Gürtel, in dessen Haut hohe Hologramm-Sechsecke gedrückt sind, legt sich um einen gestuften Lärchenhof unter einem Vordach ohne Stützen; sein Ostarm greift mit drei gewählten Lichtern und einer gläsernen Loggia 4 m über das L-förmige Holo-Becken, und ein magentafarbenes Rohr läuft um die Dachterrasse und kommt beidseits des Tors im gleichen Bogen herab","Plan, levels, the 4 m cantilever, the canopy, the pool and every opening of the house at its true place; outer corners cut at 45°, the pipe one line with bends of 0.8 m, the outside stair one straight flight on a pier","Grundriss, Höhen, die 4 m Auskragung, das Vordach, das Becken und jede Öffnung des Hauses am wahren Ort; Außenecken unter 45° geschnitten, das Rohr eine Linie mit Bögen von 0,8 m, die Außentreppe ein gerader Lauf auf einem Pfeiler"],
[["The pressed hexagons as figures about 1.7 times their size, whole ones only, in four staggered rows and one small row on the canopy edge; skin plates before a dark core, panes set back in dark frames, four court steps","Die gedrückten Sechsecke als etwa doppelt so große Figuren, nur ganze, in vier versetzten Reihen und einer kleinen Reihe an der Vordachkante; Hautplatten vor dunklem Kern, zurückgesetzte Scheiben in dunklen Rahmen, vier Hofstufen","Rooms, cellar fit-out, wall layers, sills, furniture","Räume, Kellerausbau, Wandschichten, Fensterbänke, Möbel"],
["The hexagons as fewer, larger figures in three rows, court glazing in three panes and its leaf, two court steps, the roof stair with nine steps","Die Sechsecke als wenige größere Figuren in drei Reihen, Hofverglasung in drei Scheiben und ihrem Flügel, zwei Hofstufen, die Dachtreppe mit neun Stufen","Hexagons of the canopy edge, board lines, small frames","Sechsecke der Vordachkante, Dielenlinien, kleine Rahmen"],
["One smooth shell and one roof slab, small windows enlarged at their place, stairs as ramps","Eine glatte Schale und eine Dachplatte, kleine Fenster an ihrem Ort vergrößert, Treppen als Rampen","Ornament, frames, mullions, heat pump","Ornament, Rahmen, Pfosten der Verglasung, Wärmepumpe"],
["Massing shell with the large panes, one enlarged light per bridge wall, the pipe as one thick line","Baumasse mit den großen Scheiben, ein vergrößertes Licht je Brückenwand, das Rohr als eine dicke Linie","Door, bath and pantry windows, under-glow, canopy light, stair pier","Tür, Bad- und Vorratsfenster, Unterlicht, Vordachlicht, Treppenpfeiler"]])
