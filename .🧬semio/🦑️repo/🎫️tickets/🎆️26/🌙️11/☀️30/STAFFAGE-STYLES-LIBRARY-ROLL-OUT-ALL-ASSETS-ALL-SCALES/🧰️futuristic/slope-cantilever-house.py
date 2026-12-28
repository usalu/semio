"""🛸 Slope cantilever house: a lit skin with dark upright ribs in an irregular beat, a bridge storey that shoots ten metres out of the hill with seven and six chosen cyan lights, a magenta pipe that rises plumb from the slope and sweeps in one quarter ellipse to its tip, a swing on two light ropes and a holo pool at the terrace edge"""
import math
from house_studio import House, beat
h=House("slope-cantilever-house",dict(D="concrete",H="skin",L="skin",V="glass",O="glass",C="glass",M="red-steel",G="glass"))
pipe=" ".join(f"{9.3+3.5*math.cos(math.pi*k/36):.3f},{-2.31+5.03*math.sin(math.pi*k/36):.3f},-1.8" for k in range(19))+" 8.9,2.72,-1.8"
h.ends="^front-"
h.cut(f"""
plate site soil-a D@soil 50-200 -7 -5.6 -11,-3.85 14,-3.85 14,-2.75-G -11,3.5-G g
plate site soil-b D@soil 50-200 -5.6 -3 -11,-3.85 14,-3.85 14,-2.75-G 6,-.75-G 6,-G 0,-G 0,.75-G -11,3.5-G g
plate site soil-up D@soil 50-200 -3 12 -11,-3.85 -8,-3.85 -8,2.75-G -11,3.5-G g
plate site soil-terrace D@soil 50-100 -3 3.75 0,-3.85 14,-3.85 14,-2.75-G 6,-.75-G 6,-G 0,-G g
plate site soil-pool D@soil 50-100 3.75 11.25 0,-3.85 14,-3.85 14,-2.75-G 6,-.75-G 6,-1.67 2.5,-1.67 2.5,-G 0,-G g
plate site soil-end D@soil 50-100 11.25 12 0,-3.85 14,-3.85 14,-2.75-G 6,-.75-G 6,-G 0,-G g
plate site soil-down D@soil 200 -3 12 0,-3.85 14,-3.85 14,-2.75-G 6,-.75-G 6,-G 0,-G g
plate site soil-d D@soil 50-200 12 14.6 -11,-3.85 14,-3.85 14,-2.75-G 6,-.75-G 6,-G 0,-G 0,.75-G -11,3.5-G g
plate site soil-e D@soil 50-200 14.6 15.6 -11,-3.85 14,-3.85 14,-2.75-G -11,3.5-G g
plate site lawn-a V@lawn 50-200 -7 -5.6 -11,3.5-G 14,-2.75-G 14,-2.75 -11,3.5 g
plate site lawn-b V@lawn 50-200 -5.6 -3 -11,3.5-G 0,.75-G 0,.75 -11,3.5 g
plate site lawn-up V@lawn 50-200 -3 12 -11,3.5-G -8,2.75-G -8,2.75 -11,3.5 g
plate site lawn-d V@lawn 50-200 12 14.6 -11,3.5-G 0,.75-G 0,.75 -11,3.5 g
plate site lawn-e V@lawn 50-200 14.6 15.6 -11,3.5-G 14,-2.75-G 14,-2.75 -11,3.5 g
plate site lawn-down V@lawn 50-200 -5.6 14.6 6,-.75-G 14,-2.75-G 14,-2.75 6,-.75 g
plate site soil-a V@lawn 500 -7 -5.6 -11,-3.85 14,-3.85 14,-2.75 -11,3.5 g
plate site soil-b V@lawn 500 -5.6 -3 -11,-3.85 0,-3.85 0,.75 -11,3.5 g
plate site soil-up V@lawn 500 -3 12 -11,-3.85 -8,-3.85 -8,2.75 -11,3.5 g
plate site soil-d V@lawn 500 12 14.6 -11,-3.85 0,-3.85 0,.75 -11,3.5 g
plate site soil-e V@lawn 500 14.6 15.6 -11,-3.85 14,-3.85 14,-2.75 -11,3.5 g
plate site soil-down V@lawn 500 -5.6 14.6 0,-3.85 14,-3.85 14,-2.75 6,-.75 6,-G 0,-G g
slab site terrace-paving L@paving 50-500 -G 0 0,-3 2.4,-3 2.4,-5.6 3.6,-5.6 3.6,3 6,3 6,3.75 2.5,3.75 2.5,11.25 6,11.25 6,13.75 0,13.75 g
box site path-w L@paving 50-500 2.4 3.6 -G .15/.15/.17/.2 -7 -5.6 g
box site terrace-nw V@lawn 50-500 0 2.4 -G 0 -5.6 -3 g
box site terrace-sw V@lawn 50-500 3.6 6 -G 0 -5.6 -3 g
box site terrace-e V@lawn 50-500 0 6 -G 0 13.75 14.6 g
box site steps-path L@paving 50-100 3.6 6 0 K -5 -3.8 g
box site forecourt-gravel H@gravel 50-500 3.6 6 -G 0 -3 3 g
box site lower-path L@paving 50-200 9.52 10.52 -1.825 -1.6 -3.8 4 g
box site lower-seat L@paving 50-200 9.02 11.02 -1.825 -1.6 4 7 g
box site garden-wall-w H@concrete 50-200 0 .25 0 .9 -5.6 -3 g
box site garden-wall-e H@concrete 50-200 0 .25 0 .9 12 14.6 g
box site terrace-wall-w H@concrete 50-200 5.75 6 -1.2 .02 -5.6 3.75 g
box site terrace-wall-e H@concrete 50-200 5.75 6 -1.2 .02 11.25 14.6 g
plate site side-wall-w H@concrete 50-100 -5.6 -5.35 .25,-.45 2.4,-.45 2.4,.3 .25,.9 g
plate site side-wall-e H@concrete 50-100 14.35 14.6 .25,-.45 3,-.45 5.75,-1.1 5.75,.02 3.6,.02 3,.16 .25,.9 g
plate site garden-steps L@concrete 50-100 -5 -3.8 6,-.426 6.88,-.426 6.88,-.853 7.76,-.853 7.76,-1.279 8.64,-1.279 8.64,-1.6 10.52,-1.6 10.52,-2.33 6,-1.2 g
plate site garden-steps L@concrete 200 -5 -3.8 6,-.2 9.5,-1.6 10.52,-1.6 10.52,-2.33 6,-1.2 g
plate site steps-rail D@steel 50-200 -5 -4.92 5.8,.96 9.82,-.95 9.82,-.85 5.8,1.04
box site steps-post D@steel 50-200 5.84 5.9 -.2 .96 -4.98 -4.92 r=body
box site steps-post-2 D@steel 50-200 9.72 9.78 -1.7 -.86 -4.98 -4.92 r=body
box site pool-trough C@water 50-200 6 6.45 -1.25 -.8 3.75 11.25 g
box site pipe-footing L@concrete 50-200 12.35 13.25 -3.34 -2.31 -2.25 -1.35 p .15
box pool-water water O@water 50-500 2.75 5.9 -1.42 .01/.01/.02/.05 4 11 g
box pool-water pool-light C@water 50-100 4.3 4.3+E 0 .02 4.4 10.6 g
box house heart G@concrete 50-500 -7 -.9 .05 2.65 -2 11.1 v=
slab house heart-upper G@concrete 50-500 3.4 6 -7,-1.9 5.8,-1.9 5.8,-2.5/-2.5/-2.51/-2.55 6.9,-2.5/-2.5/-2.51/-2.55 6.9,2.5/2.5/2.51/2.55 5.8,2.5/2.5/2.51/2.55 5.8,1.9 -7,1.9 v=
box house tower-core D@concrete 50-100 -7.94 -.06 -3.35 2.95 -2.94 2.94
box house tower L@skin 200-500 -8 0 -3.35 2.95 -3 3
box house wing-core D@concrete 50-100 -7.94 -.06 -.25 3.35 2.9 11.94
box house wing L@skin 200-500 -8 0 -.25 3.7 3 12 p 0 0 .3 0
box house wall-t-s L@skin 50-100 -.06 0 0 2.9 -3 3
box house wall-b-s L@skin 50-100 -.06 0 0 3.7 3 11.94
box house wall-b-e L@skin 50-100 -8 0 -.25 3.7 11.94 12
box house wall-b-n L@skin 50-100 -8 -7.94 2.4 3.7 3 11.94
box house roof-wing H@roof-gravel 50-500 -7.7 -.3 3.35/3.35/3.7/3.7 3.42/3.42/3.74/3.8 3.02 11.7 p 0 0 .2 .2
box house rooflight O@glass 50-500 -6.17 -4.73 3.42/3.42/3.7/3.7 3.72/3.72/3.95/4 3.88 6.52 p .15
box house rooflight-line C@glass 50 -5.5 -5.4 3.72 3.73 4.1 6.3
box house wall-w L@skin 50 -8 -.03 0 6.65 -3 -2.9
plate house bridge-w L@skin 50 -3 -2.8 0,2.89 9.65,2.89 10,3.24 10,6.65 0,6.65
box house wall-w L@skin 100 -8 -.03 0 6.65 -3 -2.9
plate house bridge-w L@skin 100 -3 -2.8 0,2.89 9.65,2.89 10,3.24 10,6.65 0,6.65
plate house bridge-w L@skin 200-500 -3 -2.8 -8,2.95 9.65,2.95 10,3.3 10,6.65 -8,6.65
plate house bridge-e L@skin 50-500 2.8 3 -8,2.95 9.65,2.95 10,3.3 10,6.65 -8,6.65
box house wall-u-n L@skin 50-500 -8 -7.9/-7.9/-7.88/-7.7 2.4 6.65 -2.8 2.8
box house block-u D@concrete 50-500 -7.9 7.45/7.45/7.4/7.3 2.95 6.42 -2.8 2.8
box house loggia-floor L@skin 50-500 7.45/7.45/7.4/7.3 10 2.89 3.35 -2.8 2.8 e 0 .35 0 0
box house loggia-roof L@skin 50-500 7.45/7.45/7.4/7.3 10 6.05 6.42 -2.8 2.8
box house fascia L@skin 50-500 9.7 10 6.42 6.65 -2.8 2.8
box house roof-u H@roof-gravel 50-500 -7.7 9.6 6.42 6.48/6.48/6.55/6.58 -2.75 2.75 p .2
box house under-glow C@skin 50-200 .6 9.3 2.89-E 2.89 -2.3 2.3
box house frame-hall D@aluminium 50 0 .02 .05 2.65 -1.3 1.4 f .15
box house frame-dining D@aluminium 50-100 0 .02 .05 2.65 3.13 6.92 f .15
box house frame-living D@aluminium 50-100 0 .02 .05 2.65 7.08 11.32 f .15
box house glass-entrance O@glass 50-500 0 P .15 2.55 -1.2 -.1 f .12
box house door D@oak 50-200 0 P .15 2.55 .2 1.3 f .12
box house door-light G@oak 50 0 P 2.68 2.68+E .2 1.3
box house glass-dining-1 O@glass 50-500 0 P .15 2.55 3.25 5.03 f .12
box house glass-dining-2 C@glass 50-500 0 P .15 2.55 5.03 6.8 f .12
box house glass-living-1 C@glass 50-500 0 P .15 2.55 7.2 9.2 f .12
box house glass-living-2 O@glass 50-500 0 P .15 2.55 9.2 11.2 f .12
box house glass-living-e O@glass 50-500 -3.4 -1 1.55 2.55 12 12+P e .12
box house glass-bath C@glass 50-200 -8-P -8 4.75 5.75 -1.9 -1.1 f .12
box house frame-child D@frame 50-100 -5.9 -4.5 4.15 5.55 3 3.02 e .15 n=2,x,3
box house glass-child O@glass 50-500 -5.8 -4.6 4.25 5.45 3 3+P e .12 n=2,x,3
box house win-w-1 C@glass 50-200 -7.2/-7.2/-7.35 -6.8/-6.8/-6.65 4.75/4.75/4.6 5.15/5.15/5.3 -3-P -3 e .06/.06/.1
box house win-w-2 C@glass 50-100 -4.75 -4.35 4.55 5.15 -3-P -3 e .06
box house win-w-3 C@glass 50-500 -3.25/-3.25/-3.4/-4.3 -2.85/-2.85/-2.7/-3.2 4.55/4.55/4.5/4.3 5.15/5.15/5.2/5.4 -3-P -3 e .06/.06/.1/.2
box house win-w-4 C@glass 50-200 1.35/1.35/1.2 1.75/1.75/1.9 4.75/4.75/4.6 5.15/5.15/5.3 -3-P -3 e .06/.06/.1
box house win-w-5 C@glass 50-200 4.15/4.15/4 4.55/4.55/4.7 4.75/4.75/4.6 5.15/5.15/5.3 -3-P -3 e .06/.06/.1
box house win-w-6 C@glass 50-200 6.3/6.3/6.2 6.9/6.9/7 4.15/4.15/4.05 4.75/4.75/4.85 -3-P -3 e .08/.08/.1
box house win-w-7 C@glass 50-500 8.5/8.5/8.4/8.2 9.1/9.1/9.2/9.3 4.15/4.15/4.05/4 4.75/4.75/4.85/5.1 -3-P -3 e .08/.08/.1/.2
box house win-e-3 C@glass 50-200 2.2/2.2/2.05 2.6/2.6/2.75 4.75/4.75/4.6 5.15/5.15/5.3 3 3+P e .06/.06/.1
box house win-e-4 C@glass 50-200 4/4/3.95 4.6/4.6/4.65 4.25/4.25/4.1 4.65/4.65/4.8 3 3+P e .06/.06/.1
box house win-e-5 C@glass 50-200 6.3/6.3/6.2 6.9/6.9/7 4.15/4.15/4.05 4.75/4.75/4.85 3 3+P e .08/.08/.1
box house win-e-6 C@glass 50-500 8.5/8.5/8.4/8.2 9.1/9.1/9.2/9.3 4.15/4.15/4.05/4 4.75/4.75/4.85/5.1 3 3+P e .08/.08/.1/.2
box house front-fixed-w O@glass 50-500 7.56-t 7.56+t 3.35 6.05 -2.8 -1.3
box house front-fixed-e O@glass 50-500 7.56-t 7.56+t 3.35 6.05 1.3 2.8
box glazing-panel-east front-slide-e C@glass 50-500 7.56-t-t-t/7.56-t-t-t/7.47/7.37 7.56-t/7.56-t/7.53/7.495 3.35 6.05 0 1.31
box glazing-panel-west front-slide-w C@glass 50-500 7.56-t-t-t/7.56-t-t-t/7.47/7.37 7.56-t/7.56-t/7.53/7.495 3.35 6.05 -1.31 0
box house roof-guard-n O@safety-glass 50-200 -7.96-t -7.96+t 3.73 4.3 3 11.96
box house roof-guard-e O@safety-glass 50-200 -7.96 -6 3.73 4.3 11.96-t 11.96+t
box house loggia-rail O@safety-glass 50-500 9.9-t 9.9+t 3.35 4.45 -2.8 2.8
box house loggia-rail-light C@safety-glass 50 9.9-t 9.9+t 4.45 4.45+E -2.8 2.8
pipe pipe red-pipe M@red-steel 50-500 .1365/.1365/.15/.2 2 {pipe}
box swing-seat seat L@oak 50-500 4.42 4.98 .5 .56/.56/.62/.65 -.11 .11
box swing-seat rope-a C@rope 50-500 4.48-r 4.48+r .56 2.89 -r r
box swing-seat rope-b C@rope 50-500 4.92-r 4.92+r .56 2.89 -r r
""")
west=[(-7.2,-6.8,4.75,5.15),(-4.75,-4.35,4.55,5.15),(-3.25,-2.85,4.55,5.15),(1.35,1.75,4.75,5.15),(4.15,4.55,4.75,5.15),(6.3,6.9,4.15,4.75),(8.5,9.1,4.15,4.75)]
east=[(-5.9,-4.5,4.15,5.55),(-2.9,-1.5,4.15,5.55),(2.2,2.6,4.75,5.15),(4,4.6,4.25,4.65),(6.3,6.9,4.15,4.75),(8.5,9.1,4.15,4.75)]
hill=lambda x:.75-.25*x
gaps,widths=(.46,.62,.38,.74,.5,.34,.68,.56,.42),(.1,.18,.1,.14,.22,.1,.16)
wide,broad=(1.05,.8,1.3,.9,1.15),(.24,.32,.2,.28)
for span,d,g,w in (("50",.03,gaps,widths),("100",.05,wide,broad)):
    h.ribs("e","house","rib-w","H@skin",span,-3-d,-3,beat(-7.8,-.1,g,w),(hill,6.65),west)
    h.ribs("e","house","rib-bw","H@skin",span,-3-d,-3,beat(.2,9.6,g,w),(2.89,6.65),west)
    h.ribs("e","house","rib-e","H@skin",span,3,3+d,beat(-7.7,-.1,g,w),(3.8,6.65),east,least=.6)
    h.ribs("e","house","rib-be","H@skin",span,3,3+d,beat(.3,9.6,g,w),(2.95,6.65),east)
    h.ribs("f","house","rib-n","H@skin",span,-8-d,-8,beat(-2.75,2.75,g,w),(2.75,6.65),[(-1.9,-1.1,4.75,5.75)])
    h.ribs("f","house","rib-bn","H@skin",span,-8-d,-8,beat(3.3,11.7,g,w),(2.75,3.7))
    h.ribs("e","house","rib-be-end","H@skin",span,12,12+d,beat(-7.7,-.3,g,w),(hill,3.7),[(-3.4,-1,1.55,2.55)])
    h.ribs("f","house","rib-s","H@skin",span,0,d,beat(3.4,11.75,g,w),(0,3.7),[(3.13,6.92,0,2.65),(7.08,11.32,0,2.65)])
    h.ribs("f","house","rib-ts","H@skin",span,0,d,beat(-2.7,2.8,g,w),(0,2.89),[(-1.3,1.4,0,2.7)])
h.why=('the section of the slope, the terrace walls, the pool, the two sliding panes and the swing on their own bones, one pane per chosen window and the ribs that make the facade are single parts','der Schnitt des Hangs, die Terrassenmauern, das Becken, die zwei Schiebescheiben und die Schaukel an eigenen Knochen, eine Scheibe je gewähltem Fenster und die Rippen, die die Fassade ausmachen, sind Einzelteile')
h.run(["A lit skin with dark upright ribs in an irregular beat wraps the living bar and the bedroom bridge; the bridge shoots ten metres out of the hill with a few cyan lights set for bath, corridor, bed and lounger, and one magenta pipe rises plumb from the slope and sweeps in a quarter ellipse to its tip; a swing on two ropes of light and a holo pool lie below","Eine helle Haut mit dunklen stehenden Rippen in unregelmäßigem Takt umhüllt den Wohnriegel und die Schlafbrücke; die Brücke schießt mit wenigen cyanfarbenen Lichtern für Bad, Flur, Bett und Liege zehn Meter aus dem Hang, und ein magentafarbenes Rohr steigt lotrecht aus dem Hang und schwingt in einer Viertelellipse zu ihrer Spitze; darunter eine Schaukel an zwei Lichtseilen und ein Holo-Becken","Plan, levels, the slope of 25 %, the 10 m cantilever and every opening of the house at its true place; the lower edge of the bridge tip chamfered, the pipe one smooth quarter ellipse","Grundriss, Höhen, das Gefälle von 25 %, die 10 m Auskragung und jede Öffnung des Hauses am wahren Ort; die Unterkante der Brückenspitze gefast, das Rohr eine glatte Viertelellipse"],
[["The cast ribs as about a third as many, broader strips, cut at the openings; skin plates before a dark core, panes set back in their openings, frames at the large openings","Die gegossenen Rippen als etwa ein Drittel so viele, breitere Streifen, an den Öffnungen unterbrochen; Hautplatten vor dunklem Kern, zurückgesetzte Scheiben, Rahmen an den großen Öffnungen","Rooms, stairs, furniture, cellar fit-out, wall layers, pool steps","Räume, Treppen, Möbel, Kellerausbau, Wandschichten, Beckenstufen"],
["Half as many ribs, twice as broad","Halb so viele Rippen, doppelt so breit","Door light, rooflight line, loggia rail light","Türlicht, Linie des Oberlichts, Licht des Loggiageländers"],
["One smooth block per volume in the colour of the skin, small windows enlarged at their place, garden steps as a ramp","Ein glatter Block je Baukörper in der Farbe der Haut, kleine Fenster an ihrem Ort vergrößert, Gartentreppe als Rampe","Ribs, frames, one corridor window, side walls of the terrace","Rippen, Rahmen, ein Flurfenster, Seitenmauern der Terrasse"],
["Massing blocks with the large panes, two enlarged lights in the west wall and one in the east, the pipe as one thick arc","Baumassen mit den großen Scheiben, zwei vergrößerte Lichter in der Westwand und eines in der Ostwand, das Rohr als ein dicker Bogen","Under-glow, door, roof guards, lower path, garden steps, garden walls, pipe footing","Unterlicht, Tür, Dachgeländer, unterer Weg, Gartentreppe, Gartenmauern, Rohrfundament"]])
