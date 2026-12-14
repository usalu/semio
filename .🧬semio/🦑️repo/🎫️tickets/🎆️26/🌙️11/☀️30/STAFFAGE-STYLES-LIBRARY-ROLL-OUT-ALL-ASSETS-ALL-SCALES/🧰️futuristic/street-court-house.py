"""🛸 Street court house: a dark tower base, a lit bridge storey reaching over the street, a ball court on the roof under seven magenta facet arches and a net of light"""
from house_studio import House
h=House("street-court-house",dict(D="concrete",H="cladding",L="cladding",V="glass",O="glass",C="glass",M="pipe-steel",G="glass"))
h.consts["R"]=(9.54,9.54,9.84,9.9)
h.cut("""
plate site soil D@soil 50-500 -8.5 8.5 -22,-2 18,-2 18,-.3 16.15,-.3 16,-.2 -13,-.2 -13,-.5 -22,-.5 g
box site garden V@lawn 50-500 -22 -13 -.5 -.3 -8.5 8.5 g
box site lawn-w V@lawn 50-500 -13 10 -.2 0 4.5 8.5 g
box site lawn-e V@lawn 50-500 -13 10 -.2 0 -8.5 -6.3 g
slab site paving H@paving 50-500 -.2 0 -13,-6.3 10,-6.3 10,-8.5 16,-8.5 16,8.5 10,8.5 10,4.5 -13,4.5 g
box site street D@asphalt 50-500 16.15 18 -.3 -.12 -8.5 8.5 g
box site street-line C@asphalt 50 17.05 17.05+E -.12 -.12+K -8.5 8.5 g
slab house block D@concrete 50-100 -.55 5.95 -9.94,-4.14 -9.64,-4.44 9.64,-4.44 9.94,-4.14 9.94,4.14 9.64,4.44 -9.64,4.44 -9.94,4.14
slab house base H@cladding 200-500 -.55 5.95 -10,-4.2 -9.7,-4.5 9.7,-4.5 10,-4.2 10,4.2 9.7,4.5 -9.7,4.5 -10,4.2
box house p-e-1 H@cladding 50 -9.64 -.03 0 3.02 -4.5 -4.44 e .15
box house p-e-2 H@cladding 50 .03 9.64 0 3.02 -4.5 -4.44 e .15
box house p-e-3 H@cladding 50 -9.64 -.03 3.08 5.95 -4.5 -4.44 e .15
box house p-e-4 H@cladding 50 .03 9.64 3.08 5.95 -4.5 -4.44 e .15
box house p-e H@cladding 100 -9.64 9.64 0 5.95 -4.5 -4.44 e .15
box house p-w-1 H@cladding 50 -9.64 -.03 0 3.02 4.44 4.5 e .15
box house p-w-2 H@cladding 50 .03 9.64 0 3.02 4.44 4.5 e .15
box house p-w-3 H@cladding 50 -9.64 -.03 3.08 5.95 4.44 4.5 e .15
box house p-w-4 H@cladding 50 .03 9.64 3.08 5.95 4.44 4.5 e .15
box house p-w H@cladding 100 -9.64 9.64 0 5.95 4.44 4.5 e .15
box house p-s H@cladding 50-100 -10 -9.94 0 5.95 -4.14 4.14 f .15
box house p-n H@cladding 50-100 9.94 10 0 5.7 -4.14 4.14 f .15
box house floor-line-e C@cladding 50 -9.6 9.6 3.02 3.08 -4.47 -4.44
box house floor-line-w C@cladding 50 -9.6 9.6 3.02 3.08 4.44 4.47
box house glass-e-1 V@glass 50-500 -7.5 -5.55 .15 2.45 -4.5-P -4.5 e .12
box sliding-door glass-slide V@glass 50-500 -5.65 -3.7 .15 2.45 -4.5-P-P -4.5-P e .12
box house glass-e-2 V@glass 50-100 1.2 3.6 1.05 2.35 -4.5-P -4.5 e .12
box house glass-e-3 V@glass 50-500 -8.6 -6.2 4.15 5.65 -4.5-P -4.5 e .12
box house glass-e-4 V@glass 50 -3.6 -2.4 4.75 5.65 -4.5-P -4.5 e .12
box house glass-e-5 V@glass 50-500 -.4 2 4.15 5.65 -4.5-P -4.5 e .12
box house glass-e-6 V@glass 50-100 3.8 5.2 4.15 5.65 -4.5-P -4.5 e .12
box house glass-e-7 V@glass 50-100 7 8.6 4.15 5.65 -4.5-P -4.5 e .12
box house glass-w-1 V@glass 50-500 -8.8 -6.6 .65 2.45 4.5 4.5+P e .12
box house glass-w-2 V@glass 50-500 -3.75 -2.65 1.2 5.2 4.5 4.5+P e .12
box house glass-w-3 V@glass 50-100 1 2.6 1.05 2.35 4.5 4.5+P e .12
box house glass-w-4 V@glass 50-100 6.8 8.6 1.05 2.35 4.5 4.5+P e .12
box house glass-w-5 V@glass 50-100 -8.8 -6.8 4.15 5.65 4.5 4.5+P e .12
box house glass-w-6 V@glass 50-500 1 3.4 4.15 5.65 4.5 4.5+P e .12
box house glass-w-7 V@glass 50 7.2 8.4 4.75 5.65 4.5 4.5+P e .12
box house glass-w-8 V@glass 50-100 -3.75 -2.65 7.15 8.65 4.5 4.5+P e .12
box house glass-s-1 V@glass 50-500 -10-P -10 .15 2.6 -3.7 3.7 f .12
box house glass-s-2 V@glass 50-100 -10-P -10 4.15 5.65 -3.4 -1 f .12
box house glass-s-3 V@glass 50-100 -10-P -10 4.15 5.65 1 3.4 f .12
box house glass-s-top V@glass 50-500 -6-P -6 6.4 8.75 -3.6 1.5 f .12
box house door D@door 50-100 10 10+P .15 2.4 1.5 2.6 f .12
box house door-light C@door 50 10 10+P 2.46 2.46+E 1.5 2.6
box house glass-n-2 V@glass 50 10 10+P 1.95 2.5 -3.6 -.6 f .12
box house glass-n-3 V@glass 50-500 10 10+P 4.15 5.35 -3.5 -.5 f .12
box house glass-n-4 V@glass 50 10 10+P 4.75 5.35 1.6 3.2 f .12
box house terrace H@court-surface 50-500 -10 -6 5.95 6.4 -4.5 4.5 p .3 0 0 .3
box house terrace-rail-s O@glass 50-500 -9.8-t -9.8+t 6.4 7.45 -4.3 4.3
box house terrace-rail-e O@glass 50-500 -9.8 -6 6.4 7.45 -4.3-t -4.3+t
box house terrace-rail-w O@glass 50-500 -9.8 -6 6.4 7.45 4.3-t 4.3+t
box house terrace-light C@glass 50 -9.8-t -9.8+t 7.45 7.45+E -4.3 4.3
slab house block-u D@concrete 50-100 5.95 9.5 -5.94,-4.14 -5.64,-4.44 10,-4.44 10,4.44 -5.64,4.44 -5.94,4.14
slab house top L@cladding 200-500 5.95 9.8 -6,-4.2 -5.7,-4.5 10,-4.5 10,4.5 -5.7,4.5 -6,4.2
box house u-e-1 L@cladding 50 -5.64 1.97 6 9.8 -4.5 -4.44 e .15
box house u-e-2 L@cladding 50 2.03 9.97 6 9.8 -4.5 -4.44 e .15
box house u-e L@cladding 100 -5.64 9.97 6 9.8 -4.5 -4.44 e .15
box house u-w-1 L@cladding 50 -5.64 1.97 6 9.8 4.44 4.5 e .15
box house u-w-2 L@cladding 50 2.03 9.97 6 9.8 4.44 4.5 e .15
box house u-w L@cladding 100 -5.64 9.97 6 9.8 4.44 4.5 e .15
box house u-s L@cladding 50-100 -6 -5.94 6.4 9.8 -4.14 4.14 f .15
box house port-e C@glass 50-200 -3.9 -3.5 7.15 7.55 -4.5-P -4.5 e .08 n=7,x,2.2
box house port-w C@glass 50-200 .5 .9 7.15 7.55 4.5 4.5+P e .08 n=5,x,2.2
box house port-e C@glass 500 -3.9 9.7 7.15 7.55 -4.5-P -4.5
box house port-w C@glass 500 .5 9.7 7.15 7.55 4.5 4.5+P
plate cantilever beam-e L@cladding 50-500 -4.5 -4.3 10+J,5.75 13.65,5.75 14,6.1 14,9.65 13.85,9.8 10+J,9.8
plate cantilever beam-w L@cladding 50-500 4.3 4.5 10+J,5.75 13.65,5.75 14,6.1 14,9.65 13.85,9.8 10+J,9.8
box cantilever block-c D@concrete 50-100 10 11.95 5.75 9.5 -4.3 4.3
box cantilever block-c H@court-surface 200-500 10 11.95 5.75 9.8 -4.3 4.3
box cantilever loggia-floor H@concrete 50-500 11.95 14 5.75 6.35 -4.3 4.3 e 0 .35 0 0
box cantilever loggia-roof H@concrete 50-500 11.95 14 9.05 9.5/9.5/9.8/9.8 -4.3 4.3
box cantilever tip-upstand L@cladding 50 13.6 14 9.5 9.8 -4.3 4.3
box cantilever loggia-glass O@glass 50-500 11.97-t 11.97+t 6.35 9.05 -4.3 4.3
box cantilever loggia-rail O@glass 50-500 13.8-t 13.8+t 6.35 7.4 -4.3 4.3
box cantilever loggia-rail-light C@glass 50 13.8-t 13.8+t 7.4 7.4+E -4.3 4.3
box cantilever port-ce-a C@glass 50-200 10.3 10.7 7.15 7.55 -4.5-P -4.5 e .08 n=2,x,.8
box cantilever port-ce-b C@glass 50-200 12.2 12.6 7.15 7.55 -4.5-P -4.5 e .08 n=2,x,.8
box cantilever port-cw-a C@glass 50-200 10.3 10.7 7.15 7.55 4.5 4.5+P e .08 n=2,x,.8
box cantilever port-cw-b C@glass 50-200 12.2 12.6 7.15 7.55 4.5 4.5+P e .08 n=2,x,.8
box cantilever port-ce C@glass 500 10.3 13.4 7.15 7.55 -4.5-P -4.5
box cantilever port-cw C@glass 500 10.3 13.4 7.15 7.55 4.5 4.5+P
box cantilever under-glow C@concrete 50-100 10.5 13.3 5.75-E 5.75 -3.8 3.8
box cantilever beam-line-e C@cladding 50 10.4 13.5 6.3 6.35 -4.5-K -4.5
box cantilever beam-line-w C@cladding 50 10.4 13.5 6.3 6.35 4.5 4.5+K
box house court H@court-surface 50-500 -5.55/-5.55/-5.7/-5.7 9.97 R-.04 R -4.05/-4.05/-4.2/-4.2 4.05/4.05/4.2/4.2 p .15
box cantilever court-c H@court-surface 50-500 10.03 13.55/13.55/13.7/13.7 R-.04 R -4.05/-4.05/-4.2/-4.2 4.05/4.05/4.2/4.2
box house line-e C@court-surface 50-200 -.3 13 R R+K -3.6 -3.6+E
box house line-w C@court-surface 50-200 -.3 13 R R+K 3.6-E 3.6
box house line-s C@court-surface 50 -.3 -.3+E R R+K -3.6 3.6
box house line-n C@court-surface 50 13-E 13 R R+K -3.6 3.6
ribp house line-arc C@court-surface 50-200 R R+K .05/.05/.08/.2 -.3,-3 3.5,-3 6.2,-1.2 6.2,1.2 3.5,3 -.3,3
box house hoop-post D@pipe-steel 50-200 -.5 -.38 9.5 12.55 -.06 .06
box house hoop-arm D@pipe-steel 50 -.38 .3 12.43 12.55 -.05 .05
box house hoop-board O@glass 50-200 .3-t .3+t 12.25 13.15 -.6 .6
box house hoop-ring M@pipe-steel 50 .34 .95 12.5 12.56 -.23 .23 p .12
box house frame-e-1 D@aluminium 50 -7.6 -3.6 .05 2.55 -4.5-P*.5 -4.5 e .15
box house frame-e-3 D@aluminium 50 -8.7 -6.1 4.05 5.75 -4.5-P*.5 -4.5 e .15
box house frame-e-5 D@aluminium 50 -.5 2.1 4.05 5.75 -4.5-P*.5 -4.5 e .15
box house frame-w-1 D@aluminium 50 -8.9 -6.5 .55 2.55 4.5 4.5+P*.5 e .15
box house frame-w-2 D@aluminium 50 -3.85 -2.55 1.1 5.3 4.5 4.5+P*.5 e .15
box house frame-w-6 D@aluminium 50 .9 3.5 4.05 5.75 4.5 4.5+P*.5 e .15
box house frame-s-1 D@aluminium 50 -10-P*.5 -10 .05 2.7 -3.8 3.8 f .15
box house frame-s-top D@aluminium 50 -6-P*.5 -6 6.4 8.85 -3.7 1.6 f .15
box house frame-n-3 D@aluminium 50 10 10+P*.5 4.05 5.45 -3.6 -.4 f .15
box cantilever tip-light C@cladding 50 14 14+K 9.6 9.65 -4.1 4.1
box house roof-seam C@court-surface 50 -5.5 -.4 R R+K -.03 .03
ribf court-fence arch M@pipe-steel 50-500 -.81 -.69/-.69/-.69/-.66 .12/.12/.12/.15 9.8,-4.3 11.3,-3.75 12.75,-2.3 13.44,-.9 13.44,.9 12.75,2.3 11.3,3.75 9.8,4.3 n=7,x,2.4167
box court-fence net-ridge C@net 50-200 -.75 13.75 13.38 13.38+E -E*.5 E*.5
box court-fence net-e C@net 50-200 -.75 13.75 12.72 12.72+E -2.42 -2.42+E
box court-fence net-w C@net 50-200 -.75 13.75 12.72 12.72+E 2.42-E 2.42
box court-fence net-low-e C@net 50 -.75 13.75 11.28 11.28+E -3.86 -3.86+E
box court-fence net-low-w C@net 50 -.75 13.75 11.28 11.28+E 3.86-E 3.86
box house hatch-up H@concrete 50-100 -4.62 -1.04 9.5 9.8 1.88 4.1 p .12
box house hatch-lid V@glass 50-500 -4.62 -1.04 9.8/9.8/9.84/9.9 9.86/9.86/9.94/10.05 1.88 4.2 p .12
box house heat-pump D@casing 50-500 -3.3 -2.2 9.5 10.45 -3.6 -3.1 e .1/.1/.1/0
box house heat-pump-fan C@casing 50 -3 -2.5 9.75 10.2 -3.6-K -3.6 e .15
box house deck L@larch 50-500 -13 -10 0 .15 -4.5 4.5
ribp house deck-light C@larch 50-100 .04 .12 .06/.06/.1/.2 -10,-4.5 -13,-4.5 -13,4.5 -10,4.5
box house steps H@larch 50-500 -13.6 -13 -.3 0 -4.5 4.5
box house deck-line C@larch 50 -11.52 -11.47 .15 .16 -4.3 4.3
""")
h.why=('the roof court keeps its seven magenta arches on the fence bone, the cantilever its wall pair, loggia and port lights, and every remaining window is one pane','der Dachplatz behält seine sieben magentafarbenen Bögen am Zaunknochen, die Auskragung ihr Wandpaar, die Loggia und die Lichtluken, und jedes verbleibende Fenster ist eine Scheibe')
h.run(["A dark tower base under a lit bridge storey with cyan port lights that reaches over the street, and a ball court on the roof under seven magenta facet arches and a net of light lines","Ein dunkler Turmsockel unter einem beleuchteten Brückengeschoss mit cyanfarbenen Lichtluken, das über die Straße greift, und ein Ballfeld auf dem Dach unter sieben magentafarbenen Facettenbögen und einem Netz aus Lichtlinien","Plan, storey levels, the 4 m cantilever and the arch span of the house; corners cut at 45°, arches as half octagons, tip of the bridge walls chamfered","Grundriss, Geschosshöhen, die 4 m Auskragung und die Bogenspannweite des Hauses; Ecken unter 45° geschnitten, Bögen als halbe Achtecke, Spitze der Brückenwände gefast"],
[["Facade panels per storey with open seams, proud panes, court lines and hoop, net as five light lines","Fassadenplatten je Geschoss mit offenen Fugen, vorgesetzte Scheiben, Feldlinien und Korb, Netz als fünf Lichtlinien","Rooms, stairs, wall layers, frames, net meshes","Räume, Treppen, Wandschichten, Rahmen, Netzmaschen"],
["One panel per facade, hoop without lights","Eine Platte je Fassade, Korb ohne Lichter","Storey seams, deck seam, fan light, rail lights","Geschossfugen, Deckfuge, Lüfterlicht, Geländerlichter"],
["One block per storey group, net as three light lines, court with side lines and arc","Ein Block je Geschossgruppe, Netz als drei Lichtlinien, Feld mit Seitenlinien und Bogen","Panels, small panes, hoop arm and ring, door light","Platten, kleine Scheiben, Korbarm und Ring, Türlicht"],
["Massing blocks, port lights as cyan bands, arches","Baumassen, Lichtluken als cyanfarbene Bänder, Bögen","Net lines, court lines, hoop, small windows, under-glow","Netzlinien, Feldlinien, Korb, kleine Fenster, Unterlicht"]])
