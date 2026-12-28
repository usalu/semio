"""🛸 Garden veranda house: a navy L on a light band, its skin pressed with one field of teal rhombi, a cantilever over the lawn with three chosen lights, a glass loggia, a larch veranda in its inner corner and one magenta pipe that rises plumb from the garden and rails the roof terrace in three equal bends"""
from house_studio import House, bend
h=House("garden-veranda-house",dict(D="concrete",H="skin",L="skin",V="glass",O="glass",C="glass",M="pipe-steel",G="glass"))
steps=lambda x0,x1,y0,y1,n:" ".join(f"{x0+(x1-x0)*i/n:.3f},{y0+(y1-y0)*j/n:.3f}" for k in range(2*n+1) for i,j in [(k//2,(k+1)//2)])
flight=steps(-3.6,1.36,.98,4.15,18)
flight9=steps(-3.6,1.36,.98,4.15,9)
pipe=bend([(9.3,.02,10.1),(9.3,5.15,10.1),(9.3,5.15,2.6),(1,5.15,2.6),(1,5.15,8.48)],1.6,8)
h.ends="^front-glass"
h.cut(f"""
box site soil D@soil 50-500 -17 17 -1.3 -G -16 16 g
box site lawn V@lawn 50-500 -17 17 -G 0 -16 16 g
box site path L@paving 50-500 -5.6 -3.6 0 K 11.8 16 g
slab site gravel H@gravel 50-100 0 K -10.4,-9.9 -3.4,-9.9 -3.4,-11.9 .9,-11.9 .9,-1.9 5.8,-1.9 5.8,2 9.9,2 9.9,9.3 2,9.3 2,10.3 -3.2,10.3 -3.2,9.3 -10.4,9.3 g
slab house plinth D@concrete 50-500 -.8 .45 -9.47,-9.97 -3.03,-9.97 -3.03,2.43 4.5,2.43 4.5,8.87 -9.47,8.87
slab house light-band C@concrete 50-500 .45/.45/.4/.3 .55 -9.44,-9.94 -3.06,-9.94 -3.06,2.46 4.5,2.46 4.5,8.84 -9.44,8.84
slab house block D@concrete 50-100 .55 4.15 -9.44,-9.64 -9.14,-9.94 -3.36,-9.94 -3.06,-9.64 -3.06,2.46 4.5,2.46 4.5,8.84 -9.14,8.84 -9.44,8.54
slab house bar H@skin 200-500 .55 4.65 -9.5,2.4 .8,2.4 .8,8.9 -9.2,8.9 -9.5,8.6
box house bar-terrace H@skin 200-500 .8 4.5 .55 4.3 2.4 8.9
slab house wing H@skin 200-500 .55 4.65 -9.5,-9.7 -9.2,-10 -3.3,-10 -3,-9.7 -3,2.4 -9.5,2.4
box house roof-bar L@roof-finish 200-500 -9.1 .4 4.65 4.65+K 2.8 8.5 p .2
box house roof-wing L@roof-finish 200-500 -9.1 -3.4 4.65 4.65+K -9.6 2.8 p .2
slab house heart G@concrete 50-500 .85/.85/.55/.55 3.55 -8.7,-9.2 -3.8,-9.2 -3.8,3.2 3.7,3.2 3.7,8.1 -8.7,8.1 v=
box cantilever heart-tip G@concrete 50-500 5.3 7.42/7.42/7.45/7.35 .95 3.75 2.95 8.31 v=
box cantilever block-c D@concrete 50-100 4.5 7.9 .55 4.15 2.6 8.7
box cantilever block-c D@concrete 200-500 4.5 7.9/7.9/7.85/7.75 .55 4.15 2.6 8.7
box house wall-s-wing H@skin 50-100 -9.14 -3.36 .55 4.65 -10 -9.94 e .15 .15 0 0
box house wall-w H@skin 50-100 -9.5 -9.44 .55 4.65 -9.64 8.54 f .15 0 0 .15
slab house rim-corner-sw H@skin 50-100 4.15 4.65 -9.50,-9.64 -9.14,-10.00 -9.14,-9.84 -9.34,-9.64
slab house rim-corner-se H@skin 50-100 4.15 4.65 -3.00,-9.64 -3.36,-10.00 -3.36,-9.84 -3.16,-9.64
slab house rim-corner-nw H@skin 50-100 4.15 4.65 -9.50,8.54 -9.14,8.90 -9.14,8.74 -9.34,8.54
box house wall-n H@skin 50-100 -9.14 .8 .55 4.65 8.84 8.9 e .15 0 0 0
box house wall-n-stair H@skin 50-100 .8 4.5 .55 4.13 8.84 8.9
box house wall-e-wing H@skin 50-100 -3.06 -3 .55 4.65 -9.64 2.46 f .15 0 0 .15
box house wall-s-bar H@skin 50-100 -3 .8 .55 4.65 2.4 2.46
box house wall-s-terrace H@skin 50-100 .8 4.5 .55 4.3 2.4 2.46
box house guard-n-west H@skin 50-500 .8 1.34 4.13/4.13/4.65/4.65 5.3 8.5 8.9
box house guard-n-east H@skin 50-500 2.34 4.5 4.13/4.13/4.3/4.3 5.3 8.5 8.9
box house kerb-w H@skin 50-100 .8 1.2 4.15 4.3 2.46 8.5
box cantilever beam-s H@skin 50-500 4.5+J 9.5 .55 4.3 2.4 2.6 e 0 .3 0 0
plate cantilever beam-n H@skin 50-500 8.7 8.9 4.5+J,.55 9.2,.55 9.5,.85 9.5,4.3 9.22,4.3 9.22,5.3 4.5+J,5.3
box cantilever loggia-floor D@concrete 50-500 8/8/7.85/7.75 9.5 .55 1 2.6 8.7 e 0 .3 0 0
box cantilever loggia-roof L@skin 50-500 8/8/7.85/7.75 9.5 3.7 4.3 2.6 8.7
box house terrace-h L@paving 50-100 1.2 4.47 4.15 4.19 2.8 8.5 p 1.4 0 0 .15
box cantilever terrace-c L@paving 50-100 4.53 9.1 4.15 4.19/4.19/4.35/4.45 2.8 8.5 p 0 1.4 .15 0
box cantilever terrace-c L@paving 200-500 1.2 9.1 4.15 4.35/4.35/4.35/4.45 2.8 8.5 p 1.4 1.4 0 0
box house roof-bar L@roof-finish 50-100 -9.1 .77 4.15 4.19 2.78 8.5 p 0 0 .15 .15
box house roof-wing L@roof-finish 50-100 -9.1 -3.4 4.15 4.19 -9.6 2.72 p .15 .15 0 0
box cantilever front-glass-1 O@glass 50-500 8-t 8+t 1 3.7 2.6 4.65
box loggia-slider front-glass-2 C@glass 50-500 8-3*t 8-t 1 3.7 4.6 6.7
box cantilever front-glass-3 O@glass 50-500 8-t 8+t 1 3.7 6.65 8.7
box cantilever loggia-rail O@rail-glass 50-500 9.3-t 9.3+t 1 2.1 2.6 8.7
box cantilever loggia-rail-light C@rail-glass 50 9.3-t 9.3+t 2.1 2.1+E 2.6 8.7
box cantilever loggia-bench L@oak 50 8.2 8.65 1 1.45 3 4.6 e .08
box cantilever under-glow C@concrete 50-200 4.9 9.1 .55-E .55 2.9 8.4
box cantilever win-s-read C@glass 50-200 5.95/5.95/5.8/5.8 6.55/6.55/6.7/6.7 2.2/2.2/2/2 2.6/2.6/2.7/2.7 2.4-P 2.4 e .08/.08/.1/.1
box cantilever win-s-seat C@glass 50-500 8.2/8.2/8.05/7.7 8.8/8.8/8.95/8.8 1.6/1.6/1.45/1.3 2.2/2.2/2.35/2.4 2.4-P 2.4 e .08/.08/.1/.2
box cantilever win-n-seat C@glass 50-500 6.9/6.9/6.7/6.55 7.5/7.5/7.6/7.45 1.6/1.6/1.45/1.3 2.2/2.2/2.35/2.4 8.9 8.9+P e .08/.08/.1/.2
box cantilever win-s-read-frame D@frame 50 5.87 6.63 2.12 2.68 2.38 2.4 e .1
box cantilever win-s-seat-frame D@frame 50 8.12 8.88 1.52 2.28 2.38 2.4 e .1
box cantilever win-n-seat-frame D@frame 50 6.82 7.58 1.52 2.28 8.9 8.92 e .1
box house door L@larch 50-200 -5.3 -4.2 1 3.4 8.9 8.9+P e .12
box house door-side C@glass 50-100 -4.16 -3.7 1 3.4 8.9 8.9+P e .08
box house canopy L@concrete 50-200 -5.7 -3.5 3.46 3.6/3.6/3.65/3.7 8.9 10.3 p 0 0 .2 .2
box house canopy-light G@concrete 50 -5.4 -3.8 3.46-E 3.46 9.1 9.15
box house frame-n D@frame 50 -8.3 -6.7 1.7 3.5 8.9 8.92 e .15
box house glass-n O@glass 50-500 -8.2/-8.2/-8.2/-8.3 -6.8/-6.8/-6.8/-6.7 1.8 3.4 8.9 8.9+P e .12/.12/.12/.2
box house frame-s D@frame 50-100 -2.12 3.62 .88 3.52 2.38 2.4 e .15
box house glass-s-fixed O@glass 50-500 -2 .77 1 3.4 2.4-P 2.4 e .12
box slider glass-s-slide C@glass 50-500 .7 3.5 1 3.4 2.4-P-P 2.4-P e .12
box house frame-wing-s D@frame 50-100 -6.67 -3.83 .88 3.52 -10.02 -10 e .15
box house glass-wing-s O@glass 50-500 -6.55 -3.95 1 3.4 -10-P -10 e .12
box house frame-e-bed D@frame 50 -3 -2.98 .88 3.5 -8.7 -6.9 f .15
box house frame-e-gallery D@frame 50 -3 -2.98 .88 3.5 -5.15 -2.95 f .15
box house frame-e-door D@frame 50 -3 -2.98 .88 3.5 -2.15 -.95 f .1
box house frame-e-hall D@frame 50 -3 -2.98 .88 3.5 -.15 2.05 f .15
box house glass-e-bed O@glass 50-500 -3 -3+P 1 3.4 -8.6 -7 f .12
box house glass-e-gallery O@glass 50-500 -3 -3+P 1 3.4 -5.05 -3.05 f .12
box house glass-e-door C@glass 50-200 -3 -3+P 1 3.4 -2.05 -1.05 f .08
box house glass-e-hall O@glass 50-500 -3 -3+P 1 3.4 -.05 1.95 f .12
box house frame-w-child-2 D@frame 50 -9.52 -9.5 1.7 3.5 -3.1 -1.5 f .15
box house frame-w-child-1 D@frame 50 -9.52 -9.5 1.7 3.5 -.1 1.5 f .15
box house frame-w-study D@frame 50 -9.52 -9.5 1.7 3.5 6.4 8 f .15
box house glass-w-child-2 O@glass 50-500 -9.5-P -9.5 1.8 3.4 -3/-3/-3/-3.1 -1.6/-1.6/-1.6/-1.5 f .12
box house glass-w-child-1 O@glass 50-500 -9.5-P -9.5 1.8 3.4 0/0/0/-.1 1.4/1.4/1.4/1.5 f .12
box house glass-w-study O@glass 50-500 -9.5-P -9.5 1.8 3.4 6.5/6.5/6.5/6.4 7.9/7.9/7.9/8 f .12
box house glass-w-master-bath C@glass 50-200 -9.5-P -9.5 2.2 3.4 -7.2 -6.4 f .1
box house glass-w-bath C@glass 50-200 -9.5-P -9.5 2.2 3.4 -4.2 -3.4 f .1
box house glass-w-technical C@glass 50-200 -9.5-P -9.5 2.2 3.4 3.8 4.6 f .1
box cantilever rail-s O@rail-glass 50-500 2.6/2.6/2.6/1.8 7.7/7.7/7.7/8.5 4.3 5.07 2.6-t 2.6+t
ribp cantilever rail-sw O@rail-glass 50-200 4.3 5.07 2*t 1,4.2 1.47,3.07 2.6,2.6
ribp cantilever rail-se O@rail-glass 50-200 4.3 5.07 2*t 7.7,2.6 8.83,3.07 9.3,4.2
box cantilever rail-w O@rail-glass 50-500 1-t 1+t 4.3 5.07 4.2/4.2/4.2/3.4 8.48
box cantilever rail-e O@rail-glass 50-500 9.3-t 9.3+t 4.3 5.07 4.2/4.2/4.2/3.4 8.6
pipe cantilever pipe M@pipe-steel 50-500 .085/.085/.1/.15 2 {pipe}
box site pipe-foot D@concrete 50-200 8.85 9.75 0/0/0/0 .04/.04/.06/.1 9.65 10.55 p .15
slab site deck L@larch 50-500 .49/.49/.49/0 .98 -3,-10 0,-10 0,-.6 4.5,-.6 4.5,2.4 -3,2.4
slab site seat-step H@larch 50-500 0/0/0/0 .49 -3,-10.9 .9,-10.9 .9,-1.5 5.4,-1.5 5.4,2.4 -3,2.4
ribp site deck-light C@larch 50-200 .84 .93 .06/.06/.1/.2 0,-10 0,-.6 4.5,-.6 4.5,2.4
box site deck-line-1 D@larch 50 -2.99 -.02 .98 .99 -9.98 -9.94 n=10,z,1 r=body
box site deck-line-2 D@larch 50 .5 .54 .98 .99 -.58 2.38 n=4,x,1 r=body
box site deck-line-1 D@larch 100 -2.99 -.02 .98 1 -9.3 -9.22 n=6,z,1.6 r=body
box site deck-line-2 D@larch 100 .6 .68 .98 1 -.58 2.38 n=3,x,1.4 r=body
box site table O@oak 50-200 1.5 3.5 1.62/1.62/1.55/1.5 1.74 .3 1.2 p .1
box site table-foot D@oak 50-200 2.1 2.9 .98 1.62/1.62/1.55/1.5 .55 .95
box site bench-s O@oak 50-200 1.6 3.4 .98 1.43 -.35 .05 p .08
box site bench-n O@oak 50-200 1.6 3.4 .98 1.43 1.45 1.85 p .08
box site step-e-upper L@larch 50-200 4.5 5.1 .49 .82 0 1.8
box site step-e-lower L@larch 50-200 5.4 6 0 .33 0 1.8
box site step-s-upper L@larch 50-200 -2.4 -.6 .49 .82 -10.6 -10
box site step-s-lower L@larch 50-500 -2.4 -.6 0 .33 -11.5 -10.9
bar site entrance L@concrete 50-100 -5.6 -3.6 0,8.9 .98,8.9 .98,10.3 .82,10.3 .82,10.6 .65,10.6 .65,10.9 .49,10.9 .49,11.2 .33,11.2 .33,11.5 .16,11.5 .16,11.8 0,11.8
bar site entrance L@concrete 200-500 -5.6 -3.6 0,8.9 .98,8.9 .98,10.3 .15,11.65 .15,11.8 0,11.8
plate house roof-stair L@concrete 50 8.9 9.9 {flight} 2.36,4.15 2.36,3.95 1.3,3.95 -3.3,.98
plate house roof-stair L@concrete 100 8.9 9.9 {flight9} 2.36,4.15 2.36,3.95 1.3,3.95 -3.3,.98
plate house roof-stair L@concrete 200-500 8.9 9.9 -3.6,.98 -3.3,.98 1.3,3.9 2.36,3.9 2.36,4.15 1.3,4.15 -3.45,1.2
box house stair-foot L@concrete 50-200 -3.6 -3.3 0 .98 8.9 9.9
plate house stair-guard O@rail-glass 50-500 9.9 9.9+t+t -3.6,.98 -3.6,2.1 1.3,5.15 2.38,5.15 2.38,3.9 1.3,3.9 -3.3,.98
box house stair-guard-end O@rail-glass 50-100 2.36 2.36+t 4.15 5.15 8.9 9.9
box site heat-pump D@unit-steel 50-500 -10.05 -9.6 0 1.05 3.15 4.25 p .1/.1/.1/0
box site heat-pump-fan C@unit-steel 50 -10.05-K -10.05 .3 .8 3.45 3.95 f .15
""")
south=[(-2.12,3.62,.88,3.52),(5.87,6.63,2.12,2.68),(8.12,8.88,1.52,2.28)]
north=[(-8.3,-6.7,1.7,3.5),(-5.7,-3.5,.88,3.6),(6.82,7.58,1.52,2.28)]
west=[(-7.3,-6.3,2.1,3.5),(-4.3,-3.3,2.1,3.5),(-3.1,-1.5,1.7,3.5),(-.1,1.5,1.7,3.5),(3.7,4.7,2.1,3.5),(6.4,8,1.7,3.5),(3.15,4.25,.5,1.05)]
east=[(-8.7,-6.9,.88,3.5),(-5.15,-2.95,.88,3.5),(-2.15,-.95,.88,3.5),(-.15,2.05,.88,3.5),(-10,2.4,.4,1)]
stair=[(-3.6,-2.6,.5,1.9),(-2.6,-1.6,.5,2.5),(-1.6,-.6,.5,3.2),(-.6,.4,.5,3.8),(.4,2.4,.5,4.5)]
rows=(1.25,2.03,2.81,3.59)
axes=lambda a,step,n:[a+step*i for i in range(n)]
gem=(.42,.64)
h.field("e","house","rh-s-wing","V@skin","50",-10.03,-10,axes(-8.7,1.05,6),rows,gem,[(-6.67,-3.83,.88,3.52)])
h.field("e","house","rh-s-bar-end","V@skin","50",2.37,2.4,[-2.56,4.06],(2.03,3.59),(.36,.62),stagger=False)
h.field("e","cantilever","rh-s-bar","V@skin","50",2.37,2.4,axes(5,.98,5),rows,gem,south)
h.field("e","house","rh-n-west","V@skin","50",8.9,8.93,axes(-8.7,1.05,10),rows,gem,north+stair)
h.field("e","house","rh-n-stair","V@skin","50",8.9,8.93,[1.85,2.9,3.95],rows,gem,[(.4,2.4,.5,3.4)])
h.field("e","cantilever","rh-n-tip","V@skin","50",8.9,8.93,axes(5,.98,5),rows,gem,north)
h.field("f","house","rh-w","V@skin","50",-9.53,-9.5,axes(-9.1,1.05,18),rows,gem,west)
h.field("f","house","rh-e-wing","V@skin","50",-3,-2.97,axes(-9.2,1.05,12),rows,gem,east)
big,two=(.55,.85),(1.45,2.45,3.4)
h.field("e","house","rh-s-wing","V@skin","100",-10.04,-10,[-8.5,-7.35,-5.95,-4.55],two,big,[(-6.67,-3.83,.88,3.52)])
h.field("e","cantilever","rh-s-bar","V@skin","100",2.36,2.4,[5.15,6.55,7.95],two,big,south)
h.field("e","house","rh-n-west","V@skin","100",8.9,8.94,[-8.55,-7.4,-6,-4.6,-3.2,-1.8,-.4],two,big,north+stair)
h.field("e","house","rh-n-stair","V@skin","100",8.9,8.94,[2.45,3.85],two,big,[(.4,2.4,.5,3.4)])
h.field("e","cantilever","rh-n-tip","V@skin","100",8.9,8.94,[5.2,6.6,8,9.4],two,big,north+[(9.4,10,0,6)])
h.field("f","house","rh-w","V@skin","100",-9.54,-9.5,axes(-8.9,1.4,13),two,big,west)
h.field("f","house","rh-e-wing","V@skin","100",-3,-2.96,axes(-9.1,1.4,8),two,(.5,.85),east)
h.why=('the house stands on its plot: terrain, veranda with its seating step, the roof stair, one pane per chosen window, the glass leaves on their sliding bones, the loggia and the one pipe are single parts that each carry the architecture','das Haus steht auf seinem Grundstück: Gelände, Veranda mit Sitzstufe, die Dachtreppe, eine Scheibe je gewähltem Fenster, die Glasflügel an ihren Schiebeknochen, die Loggia und das eine Rohr sind Einzelteile, die je die Architektur tragen')
h.run(["A navy L on a band of light, its concrete skin pressed with one field of teal rhombi; the day bar reaches 5 m over the lawn with three small lights, each placed for a seat, and ends in a glass loggia; a larch veranda with a seating step fills the inner corner, and one magenta pipe rises plumb from the garden, bends over the corner and rails the roof terrace","Ein marineblaues L auf einem Lichtband, in dessen Betonhaut ein Feld petrolfarbener Rauten gedrückt ist; der Tagesriegel greift mit drei kleinen Lichtern, jedes für einen Sitzplatz gesetzt, 5 m über den Rasen und endet in einer gläsernen Loggia; eine Lärchenveranda mit Sitzstufe füllt die Innenecke, und ein magentafarbenes Rohr steigt lotrecht aus dem Garten, biegt über die Ecke und umfasst die Dachterrasse","Plan, levels, the 5 m cantilever and every opening of the house at its true place; corners cut at 45°, the tip of the bridge walls chamfered below, the pipe one line with three equal bends of 1.6 m","Grundriss, Höhen, die 5 m Auskragung und jede Öffnung des Hauses am wahren Ort; Ecken unter 45° geschnitten, die Spitze der Brückenwände unten gefast, das Rohr eine Linie mit drei gleichen Bögen von 1,6 m"],
[["The pressed rhombi of the skin as figures about twice their size on one plane, whole ones only, in four staggered rows round the house; skin panels before a dark core; panes set back in dark frames","Die gedrückten Rauten der Haut als etwa doppelt so große Figuren in einer Ebene, nur ganze, in vier versetzten Reihen um das Haus; Hautplatten vor dunklem Kern; zurückgesetzte Scheiben in dunklen Rahmen","Rooms, wall layers, sills, single deck boards","Räume, Wandschichten, Fensterbänke, einzelne Dielen"],
["The rhombi as fewer, larger figures between the openings, the roof stair with nine steps, wider deck lines","Die Rauten als wenige größere Figuren zwischen den Öffnungen, die Dachtreppe mit neun Stufen, breitere Dielenlinien","Most window frames, canopy light, bench of the loggia","Die meisten Fensterrahmen, Licht des Vordachs, Bank der Loggia"],
["One block per wing in the colour of the skin, small windows enlarged at their place, stairs as chamfered ramps","Ein Block je Flügel in der Farbe der Haut, kleine Fenster an ihrem Ort vergrößert, Treppen als gefaste Rampen","Ornament, frames, deck lines, gravel","Ornament, Rahmen, Dielenlinien, Kies"],
["Massing blocks with the large panes, one enlarged light per bridge wall, the pipe as one thick line","Baumassen mit den großen Scheiben, ein vergrößertes Licht je Brückenwand, das Rohr als eine dicke Linie","Small windows, door, canopy, furniture, under-glow, deck light","Kleine Fenster, Tür, Vordach, Möbel, Unterlicht, Decklicht"]])
