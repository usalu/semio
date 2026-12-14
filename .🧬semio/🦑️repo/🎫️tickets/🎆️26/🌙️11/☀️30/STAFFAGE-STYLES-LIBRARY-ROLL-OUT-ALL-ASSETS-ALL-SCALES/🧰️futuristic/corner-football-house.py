"""🛸 Corner football house: a lit bridge storey cut along the 75° plot corner that hovers 8 m over the forecourt, its roof a pitch under seven magenta facet arches and a net of light"""
from house_studio import House
h=House("corner-football-house",dict(D="concrete",H="render",L="render",V="glass",O="glass",C="glass",M="steel-turquoise",G="glass"))
h.consts["Q"]=(.031,.031,.052,.104)
h.consts["c"]=(.05,.05,.05,.0625)
h.consts["T"]=(6.71,6.71,6.67,6.6)
h.cut("""
slab site soil D@soil 50-500 -3 -G -9,-17.1 40.569,-17.1 30.735,19.6 -9,19.6 g
slab site street H@paving 50-500 -G -.12 -9,-17.1 40.569,-17.1 30.735,19.6 27.112,19.6 36.008,-13.6 -9,-13.6 g
slab site kerb L@paving 50-500 -G 0 -9,-13.6 36.008,-13.6 27.112,19.6 26.957,19.6 35.812,-13.45 -9,-13.45 g
slab site lawn-w V@lawn 50-500 -G 0 -9,-13.45 35.812,-13.45 34.245,-7.6 -9,-7.6 g
box site lawn-n V@lawn 50-500 -9 3 -G 0 -7.6 7.6 g
slab site lawn-front V@lawn 50-500 -G 0 17.828,2 31.672,2 30.172,7.6 16.327,7.6 g
slab site lawn-e V@lawn 50-500 -G 0 -9,7.6 3,7.6 3,12.6 9.6,12.6 9.6,11.6 16.327,11.6 16.327,7.6 30.172,7.6 26.957,19.6 -9,19.6 g
slab site forecourt H@gravel 50-500 -G 0 20.4,-7.6 34.245,-7.6 31.672,2 17.828,2 g
slab site terrace-nw L@paving 200-500 -G 0 3,7.6 8.7,7.6 8.7,8.8 4.3,8.8 4.3,12.6 3,12.6 g
slab site terrace-se L@paving 200-500 -G 0 8.7,7.6 9.6,7.6 9.6,12.6 4.3,12.6 4.3,11.6 8.7,11.6 g
box site terrace-n L@paving 50-100 3 4.3 -G 0 7.6 12.6 g
box site terrace-s L@paving 50-100 8.7 9.6 -G 0 7.6 12.6 g
box site terrace-w L@paving 50-100 4.3 8.7 -G 0 7.6 8.8 g
box site terrace-e L@paving 50-100 4.3 8.7 -G 0 11.6 12.6 g
box site pool-box D@concrete 50-500 4.3 8.7 -1.65 -1.45 8.8 11.6
box pool-water water O@water 50-500 4.5 8.5 -1.45 -.1/-.1/-.1/-.05 9 11.4 g
box pool-water pool-light C@water 50-100 4.9 8.1 -.14 -.1 10.2 10.2+E g
slab house gf-core D@concrete 50 -.3 2.75 3.06,-7.54 20.322,-7.54 16.281,7.54 3.06,7.54
slab house gf H@render 100-500 -.3 2.75 3,-7.6 20.4,-7.6 16.327,7.6 3,7.6
box house p-g-w H@render 50 3.36 20 -.25 2.7 -7.6 -7.54 e .15
box house p-g-n H@render 50 3 3.06 -.25 2.7 -7.54 7.54 f .15
box house p-g-e H@render 50 3.36 9.5 -.25 2.7 7.54 7.6 e .15
slab house p-g-s H@render 50 -.25 2.7 20.258,-7.3 20.32,-7.3 16.408,7.3 16.346,7.3
box house annex H@render 50-500 9.6 16.327 -.3 3.7 7.6 11.6
box house annex-roof D@roof-gravel 50 9.9 16 3.7 3.74 7.9 11.3 p .15
box house glass-gn-1 V@glass 50-200 3-P 3 1.05 2.45 -6.3 -4.3 f .12
box house glass-gn-2 V@glass 50-100 3-P 3 .15 2.35 -2.4 -1.4 f .12
box house glass-gn-3 V@glass 50-500 3-P 3 .15 2.55 1.2 6.2 f .12
box house glass-gw-1 V@glass 50-500 4.3 6.7 1.05 2.45 -7.6-P -7.6 e .12
box house glass-gw-2 V@glass 50 8.35 9.15 1.75 2.35 -7.6-P -7.6 e .12
box house glass-gw-3 V@glass 50-500 14.35 16.75 1.05 2.45 -7.6-P -7.6 e .12
box house glass-ge V@glass 50-500 6.35 8.9 .15 2.55 7.6 7.6+P e .12
box sliding-door glass-slide V@glass 50-500 3.9 6.45 .15 2.55 7.6+P 7.6+P+P e .12
slab house glass-gs V@glass 50-500 .15 2.55 18.042,1.2 18.042+Q,1.2 16.702+Q,6.2 16.702,6.2
slab house door D@timber 50-200 .15 2.35 18.886,-1.95 18.886+Q,-1.95 18.591+Q,-.85 18.591,-.85
slab house door-light C@timber 50 2.41 2.41+E 18.886,-1.95 18.886+Q,-1.95 18.591+Q,-.85 18.591,-.85
box house glass-an-1 V@glass 50-100 9.6-P 9.6 1.05 2.45 8.4 9.4 f .12
box house glass-an-2 V@glass 50-100 9.6-P 9.6 .15 2.35 9.7 10.7 f .12
box house glass-ae V@glass 50-100 11.8 14.8 1.95 2.55 11.6 11.6+P e .12
box house glass-as V@glass 50-100 16.327 16.327+P 1.05 2.45 8.8 10 f .12
slab house block-u D@concrete 50-100 2.75 T .06,-7.2 25.093,-7.2 21.234,7.2 .06,7.2
slab house block-u H@concrete 200-500 2.75 T .12/.12/.12/.3,-7.2 25.093,-7.2 21.234,7.2 .12/.12/.12/.3,7.2
plate house wall-u-w L@render 50-500 -7.6 -7.2 0,2.75 27.95,2.75 28.3,3.1 28.3,7.7 28.15,7.85 .15,7.85 0,7.7
plate house wall-u-e L@render 50-500 7.2 7.6 0,2.75 24.03,2.75 24.38,3.1 24.38,7.7 24.23,7.85 .15,7.85 0,7.7
box house wall-u-n L@render 50-500 0 .06/.06/.12/.3 2.75 7.85 -7.2 7.2 f .15/.15/.15/0
box house glass-un-1 V@glass 50-500 -P 0 3.4 6 -6.6 -3.3 f .12
box house glass-un-2 V@glass 50-200 -P 0 3.4 6 -2.2 -.5 f .12
box house glass-un-3 V@glass 50-500 -P 0 3.4 6 1.2 6.2 f .12
box house port-w-a C@glass 50 1.6 2 4.4 4.8 -7.6-P -7.6 e .08 n=20,x,1.2
box house port-w-a C@glass 100-200 1.5 2.1 4.3 4.9 -7.6-P -7.6 e .1 n=10,x,2.4
box house port-w-b C@glass 50 1.6 2 5.3 5.7 -7.6-P -7.6 e .08 n=20,x,1.2
box house port-w-b C@glass 100-200 1.5 2.1 5.2 5.8 -7.6-P -7.6 e .1 n=10,x,2.4
box house port-e-a C@glass 50 1.6 2 4.4 4.8 7.6 7.6+P e .08 n=16,x,1.2
box house port-e-a C@glass 100-200 1.5 2.1 4.3 4.9 7.6 7.6+P e .1 n=8,x,2.4
box house port-e-b C@glass 50 1.6 2 5.3 5.7 7.6 7.6+P e .08 n=16,x,1.2
box house port-e-b C@glass 100-200 1.5 2.1 5.2 5.8 7.6 7.6+P e .1 n=8,x,2.4
box house port-w-a C@glass 500 1.6 24.8 4.4 4.8 -7.6-P -7.6
box house port-w-b C@glass 500 1.6 24.8 5.3 5.7 -7.6-P -7.6
box house port-e-a C@glass 500 1.6 20 4.4 4.8 7.6 7.6+P
box house port-e-b C@glass 500 1.6 20 5.3 5.7 7.6 7.6+P
box house line-w C@render 50 .5 27.6 3.1 3.15 -7.6-K -7.6
box house line-e C@render 50 .5 23.7 3.1 3.15 7.6 7.6+K
slab house under-glow C@render 50-200 2.75-E 2.75 20.97,-6.6 27.33,-6.6 23.79,6.6 17.43,6.6
slab house loggia-floor H@concrete 50-500 2.75 3.4 25.093,-7.2 28.293,-7.2 24.434,7.2 21.234,7.2
slab house loggia-roof H@concrete 50-500 6.2 T 25.093,-7.2 27.879,-7.2 24.02,7.2 21.234,7.2
slab house nose L@render 50-500 6.2 6.75 27.879,-7.2 28.293,-7.2 24.434,7.2 24.02,7.2
slab house front-w O@glass 50-500 3.4 6.2 25.093,-7.2 25.093+t+t+t,-7.2 23.197+t+t+t,-.125 23.197,-.125
slab house front-e O@glass 50-500 3.4 6.2 23.13,.125 23.13+t+t+t,.125 21.234+t+t+t,7.2 21.234,7.2
box house spine-fin L@concrete 50-500 23.3 25.9 3.4 6.2 -.125 .125
slab house loggia-rail-w O@glass 50-500 3.4 4.5 28.23-t-t-t,-7.2 28.23,-7.2 26.334,-.125 26.334-t-t-t,-.125
slab house loggia-rail-e O@glass 50-500 3.4 4.5 26.267-t-t-t,.125 26.267,.125 24.371,7.2 24.371-t-t-t,7.2
slab house roof-rail O@glass 50-500 6.75 7.85 28.23-t-t-t,-7.2 28.23,-7.2 24.371,7.2 24.371-t-t-t,7.2
slab house roof-rail-light C@glass 50 7.85 7.85+E 28.23-t-t-t,-7.2 28.23,-7.2 24.371,7.2 24.371-t-t-t,7.2
slab house turf V@roof-turf 50-500 T 6.75 .4,-7.2 27.879,-7.2 24.02,7.2 .4,7.2
box house pitch-line-w C@roof-turf 50-200 1.4 21.6 6.75 6.75+K -6 -6+E
box house pitch-line-e C@roof-turf 50-200 1.4 21.6 6.75 6.75+K 6-E 6
box house pitch-line-n C@roof-turf 50-100 1.4 1.4+E 6.75 6.75+K -6+E 6-E
box house pitch-line-s C@roof-turf 50-100 21.6-E 21.6 6.75 6.75+K -6+E 6-E
box house pitch-line-m C@roof-turf 50-200 11.5-E*.5 11.5+E*.5 6.75 6.75+K -6+E 6-E
ribp house pitch-circle-a C@roof-turf 50-100 6.75 6.75+K E 13.5,-.83 13.5,.83 12.33,2 10.67,2 9.5,.83
ribp house pitch-circle-b C@roof-turf 50-100 6.75 6.75+K E 9.5,.83 9.5,-.83 10.67,-2 12.33,-2 13.5,-.83
ribp house pitch-box-n C@roof-turf 50 6.75 6.75+K E 1.45,-2.5 3.4,-2.5 3.4,2.5 1.45,2.5
ribp house pitch-box-s C@roof-turf 50 6.75 6.75+K E 21.55,-2.5 19.6,-2.5 19.6,2.5 21.55,2.5
box house goal-n-post L@steel-white 50-100 1.56 1.64 6.75 8.67 -1.54 -1.46 n=2,z,3
box house goal-n-bar L@steel-white 50-100 1.56 1.64 8.67 8.75 -1.54 1.54
box house goal-s-post L@steel-white 50-100 21.56 21.64 6.75 8.67 -1.54 -1.46 n=2,z,3
box house goal-s-bar L@steel-white 50-100 21.56 21.64 8.67 8.75 -1.54 1.54
box house goal-n L@steel-white 200-500 1.5 1.7 6.75 8.75 -1.54 1.54
box house goal-s L@steel-white 200-500 21.5 21.7 6.75 8.75 -1.54 1.54
ribf house rib M@steel-turquoise 50-500 .14 .26/.26/.26/.3 .1/.1/.1/.15 7.85,-7.4 9.9,-5.9 10.69,-2.6 10.69,2.6 9.9,5.9 7.85,7.4 n=7,x,3.7667
box house net-ridge C@net 50-200 .3 22.8 10.64-E 10.64 -E*.5 E*.5
box house net-w C@net 50-100 .3 22.8 9.8-E 9.8 -5.85 -5.85+E
box house net-e C@net 50-100 .3 22.8 9.8-E 9.8 5.85-E 5.85
box house net-low-w C@net 50 .3 22.8 8.7 8.7+E -6.72 -6.72+E
box house net-low-e C@net 50 .3 22.8 8.7 8.7+E 6.72-E 6.72
box house stair-column M@steel-turquoise 50-200 26.05-c 26.05+c 3.4 6.2 -5.6-c -5.6+c
box house stair-post M@steel-turquoise 50-100 26.05-c 26.05+c 6.79 7.77 -5.6-c -5.6+c
box house tread-1 L@timber 50 26.1 27.05 4 4.06 -5.75 -5.45
box house tread-2 L@timber 50 25.9 26.2 4.7 4.76 -6.55 -5.65
box house tread-3 L@timber 50 25.05 26 5.4 5.46 -5.75 -5.45
box house tread-4 L@timber 50 25.9 26.2 6.1 6.16 -5.55 -4.65
box house stair-landing L@timber 50-200 24.9 26.4 6.75 6.79 -6.1 -4.7
ribp house stair-hoop-a M@steel-turquoise 50 7.77 7.83 .06 27.25,-6.1 27.25,-5.1 26.55,-4.4 25.55,-4.4 24.85,-5.1
ribp house stair-hoop-b M@steel-turquoise 50 7.77 7.83 .06 24.85,-5.1 24.85,-6.1 25.55,-6.8 26.55,-6.8 27.25,-6.1
box swing-seat seat L@timber 50-500 21.8 22.2 .44/.44/.4/.38 .5 3.23 3.77
box swing-seat rope-a C@rope 50-500 22-r 22+r .5 2.75 3.28-r 3.28+r
box swing-seat rope-b C@rope 50-500 22-r 22+r .5 2.75 3.72-r 3.72+r
""")
h.why=('the two rows of port lights on each long side (every second from 1:100, one band each at 1:500), the pitch with goals under seven magenta arches, the skewed loggia with its fin, the swing on its own bone and the pool are the house','die je zwei Reihen Lichtluken an den Längsseiten (ab 1:100 jede zweite, bei 1:500 je ein Band), das Spielfeld mit Toren unter sieben magentafarbenen Bögen, die schräge Loggia mit ihrer Finne, die Schaukel am eigenen Knochen und der Pool sind das Haus')
h.run(["A lit bridge storey cut along the 75° plot corner that hovers 8 m over the forecourt with two rows of cyan port lights per side, its roof a pitch under seven magenta facet arches and a net of light lines, a swing on two ropes of light under the cantilever and a holo plunge pool","Ein beleuchtetes Brückengeschoss, entlang der 75°-Grundstücksecke geschnitten, das 8 m über dem Vorplatz schwebt, mit zwei Reihen cyanfarbener Lichtluken je Seite, sein Dach ein Spielfeld unter sieben magentafarbenen Facettenbögen und einem Netz aus Lichtlinien, eine Schaukel an zwei Lichtseilen unter der Auskragung und ein Holo-Tauchbecken","Plan with the skewed south side, levels, the 8 m cantilever and the pitch of 20 x 12 m; cage arches as five facets, wall tips chamfered, spiral stair as column with four treads","Grundriss mit der schrägen Südseite, Höhen, die 8 m Auskragung und das Spielfeld von 20 x 12 m; Käfigbögen in fünf Facetten, Wandspitzen gefast, Wendeltreppe als Säule mit vier Stufen"],
[["Facade panels over a dark core, proud panes, pitch lines with circle and boxes, net as five light lines, stair treads","Fassadenplatten über dunklem Kern, vorgesetzte Scheiben, Feldlinien mit Kreis und Strafräumen, Netz als fünf Lichtlinien, Treppenstufen","Rooms, stairs inside, wall layers, footings, net mesh, plant","Räume, Innentreppen, Wandschichten, Fundamente, Netzmaschen, Technik"],
["Pitch without penalty boxes, net as three light lines","Spielfeld ohne Strafräume, Netz als drei Lichtlinien","Small panes, rail light, low net lines","Kleine Scheiben, Geländerlicht, untere Netzlinien"],
["One block per storey, pitch with side and centre lines","Ein Block je Geschoss, Spielfeld mit Seiten- und Mittellinie","Panels, treads, hoop, door light, beam light lines","Platten, Stufen, Reif, Türlicht, Lichtlinien der Träger"],
["Massing blocks, each row of port lights as one cyan band, goals as plates","Baumassen, jede Reihe Lichtluken als ein cyanfarbenes Band, Tore als Platten","Net and pitch lines, stair, under-glow, pool light, annex panes","Netz- und Feldlinien, Treppe, Unterlicht, Beckenlicht, Scheiben des Anbaus"]])
