"""🛸 Hillside badminton house: three lit bridge storeys that step out of the 40 % slope over a dark base, each tip hovering on a cyan glow, the roof a court under seven asymmetric magenta facet arches"""
from house_studio import House
h=House("hillside-badminton-house",dict(D="concrete",H="concrete",L="concrete",V="glass",O="glass",C="glass",M="emerald-steel",G="glass"))
h.cut("""
bar site hill-w D@soil 50-500 -11 -6.5 -2,-18.5 -2,18.5 10.8-G,18.5 -G,-8.5 -G,-18.5 g
bar site hill-e D@soil 50-500 6.5 11 -2,-18.5 -2,18.5 10.8-G,18.5 -G,-8.5 -G,-18.5 g
bar site lawn-w V@lawn 50-500 -11 -6.5 -G,-14.5 -G,-8.5 10.8-G,18.5 10.8,18.5 0,-8.5 0,-14.5 g
bar site lawn-e V@lawn 50-500 6.5 11 -G,-14.5 -G,-8.5 10.8-G,18.5 10.8,18.5 0,-8.5 0,-14.5 g
box site street H@asphalt 50-500 -11 11 -G 0 -18.5 -14.5 g
box site forecourt-soil D@soil 50-500 -6.5 6.5 -2 -G -18.5 .5 g
box site forecourt L@paving 200-500 -6.5 6.5 -G 0 -14.5 .5 g
box site forecourt-a L@paving 50-100 -6.5 6.5 -G 0 -14.5 -8.5 g
box site forecourt-b L@paving 50-100 -6.1 6.1 -G 0 -8.5 .5 g
bar site flank-w D@soil 50-100 -6.5 -4.5 -2,.5 -2,18.5 10.8-G,18.5 3.6-G,.5 g
bar site flank-e D@soil 50-100 4.5 6.5 -2,.5 -2,18.5 10.8-G,18.5 3.6-G,.5 g
bar site flank-lawn-w V@lawn 50-500 -6.5 -4.5 3.6-G,.5 10.8-G,18.5 10.8,18.5 3.6,.5 g
bar site flank-lawn-e V@lawn 50-500 4.5 6.5 3.6-G,.5 10.8-G,18.5 10.8,18.5 3.6,.5 g
bar site core D@soil 50-100 -4.5 4.5 -2,.5 -2,18.5 10.8-G,18.5 9.04-G,14.1 8.2-G,12 5.7,12 5.7,9 2.7,9 2.7,7.5 -.35,7.5 -.35,.5 g
bar site soil D@soil 200-500 -6.5 6.5 -2,.5 -2,18.5 10.8-G,18.5 3.6-G,.5 g
bar site veranda-gravel H@gravel 50-500 -4.5 4.5 8.2-G,12 9.04-G,14.1 9.04,14.1 8.2,12 g
bar site garden-lawn V@lawn 50-500 -4.5 4.5 9.04-G,14.1 10.8-G,18.5 10.8,18.5 9.04,14.1 g
bar site garden-stair L@paving 50-500 7 8.2 0,-8.5 .1,-8.5 8.92,13.55 8.82,13.55 g
bar house retaining-w H@concrete 50-500 -6.5 -6.1 -.2,-8.5 3.3,-8.5 3.8,-8 3.8,.5 -.2,.5
bar house retaining-e H@concrete 50-500 6.1 6.5 -.2,-8.5 3.3,-8.5 3.8,-8 3.8,.5 -.2,.5
box house retaining-fw H@concrete 50-500 -6.1 -4.5 -.2 3.8 .1 .5
box house retaining-fe H@concrete 50-500 4.5 6.1 -.2 3.8 .1 .5
box house retaining-light-w C@concrete 50-100 -6.5 -6.1 3.8 3.8+K -7.8 .4
box house retaining-light-e C@concrete 50-100 6.1 6.5 3.8 3.8+K -7.8 .4
box house cellar D@concrete 50-500 -4.5 4.5 -.35 2.7 .5 7.5
box house garage-door H@frame 50-200 -3.7 -.3 .1 2.4 .5-P .5 e .12
box house garage-seam-1 D@frame 50 -3.6 -.4 .85 .87 .5-P-K .5-P
box house garage-seam-2 D@frame 50 -3.6 -.4 1.62 1.64 .5-P-K .5-P
box house garage-light C@frame 50 -3.7 -.3 2.46 2.46+E .5-P .5
box house entrance-door L@frame 50-200 1.3 2.4 .1 2.3 .5-P .5 e .12
box house entrance-light C@frame 50 1.3 2.4 2.36 2.36+E .5-P .5
box house heat-pump D@steel 50-100 4.8 5.9 0 .9 -.5 .1
box house block-g D@concrete 50-100 -4.3 4.3 2.7 5.7 -.5 9
box house block-g H@concrete 200-500 -4.3 4.3 2.7 5.7 -.5 9
bar house wall-g-w L@concrete 50-500 -4.5 -4.3 2.7,-2.15 3.05,-2.5 5.7-J,-2.5 5.7-J,9 2.7,9
bar house wall-g-e L@concrete 50-500 4.3 4.5 2.7,-2.15 3.05,-2.5 5.7-J,-2.5 5.7-J,9 2.7,9
box house loggia-floor-g H@concrete 50-500 -4.3 4.3 2.7 3.1 -2.5 -.5
box house glow-g C@concrete 50-200 -3.8 3.8 2.7-E 2.7 -2.2 .2
box house front-g O@glass 100-500 -4.3 4.3 3.1 5.7 -.5-t-t-t -.5
box house front-g-1 O@glass 50 -4.3 -2.17 3.1 5.7 -.5-t-t-t -.5
box house front-g-2 O@glass 50 -2.13 -.02 3.1 5.7 -.5-t-t-t -.5
box house front-g-3 O@glass 50 .02 2.13 3.1 5.7 -.5-t-t-t -.5
box house front-g-4 O@glass 50 2.17 4.3 3.1 5.7 -.5-t-t-t -.5
box house rail-g O@glass 50-200 -4.3 4.3 3.1 4.2 -2.46 -2.46+t+t+t
box house block-u D@concrete 50-100 -4.3 4.3 5.7 8.7 -3.5 12
box house block-u H@concrete 200-500 -4.3 4.3 5.7 8.7 -3.5 12
bar house wall-u-w L@concrete 50-500 -4.5 -4.3 5.7,-5.15 6.05,-5.5 8.7-J,-5.5 8.7-J,12 5.7,12
bar house wall-u-e L@concrete 50-500 4.3 4.5 5.7,-5.15 6.05,-5.5 8.7-J,-5.5 8.7-J,12 5.7,12
box house loggia-floor-u H@concrete 50-500 -4.3 4.3 5.7 6.1 -5.5 -3.5
box house glow-u C@concrete 50-200 -3.8 3.8 5.7-E 5.7 -5.2 -2.8
box house front-u O@glass 100-500 -4.3 4.3 6.1 8.7 -3.5-t-t-t -3.5
box house front-u-1 O@glass 50 -4.3 -2.17 6.1 8.7 -3.5-t-t-t -3.5
box house front-u-2 O@glass 50 -2.13 -.02 6.1 8.7 -3.5-t-t-t -3.5
box house front-u-3 O@glass 50 .02 2.13 6.1 8.7 -3.5-t-t-t -3.5
box house front-u-4 O@glass 50 2.17 4.3 6.1 8.7 -3.5-t-t-t -3.5
box house rail-u O@glass 50-200 -4.3 4.3 6.1 7.2 -5.46 -5.46+t+t+t
box house block-t D@concrete 50-100 -4.3 4.3 8.7 12.15 -9.5 12
box house block-t H@concrete 200-500 -4.3 4.3 8.7 12.15 -9.5 12
bar house wall-t-w L@concrete 50-500 -4.5 -4.3 8.7,-11.15 9.05,-11.5 12.3,-11.5 12.45,-11.35 12.45,12 8.7,12
bar house wall-t-e L@concrete 50-500 4.3 4.5 8.7,-11.15 9.05,-11.5 12.3,-11.5 12.45,-11.35 12.45,12 8.7,12
box house loggia-floor-t H@concrete 50-500 -4.3 4.3 8.7 9.1 -11.5 -9.5
box house loggia-roof-t H@concrete 50-500 -4.3 4.3 11.7 12.15 -11.5 -9.5
box house parapet-s L@concrete 50-100 -4.3 4.3 12.15 12.45 -11.5 -11.3/-11.3/-11.3/-11.2
box house parapet-nw L@concrete 50-100 -4.3 .56 12.15 12.45 11.8/11.8/11.8/11.7 12
box house parapet-ne L@concrete 50-100 1.66 4.3 12.15 12.45 11.8/11.8/11.8/11.7 12
box house glow-t C@concrete 50-200 -3.8 3.8 8.7-E 8.7 -11.2 -5.8
box house front-t-w O@glass 50-500 -4.3 -2.11 9.1 11.7 -9.5-t-t-t -9.5
box slide-top front-t-slide O@glass 50-500 -2.11 0 9.1 11.7 -9.5-t-t-t-t-t-t -9.5-t-t-t
box house front-t-e O@glass 100-500 0 4.3 9.1 11.7 -9.5-t-t-t -9.5
box house front-t-3 O@glass 50 0 2.13 9.1 11.7 -9.5-t-t-t -9.5
box house front-t-4 O@glass 50 2.17 4.3 9.1 11.7 -9.5-t-t-t -9.5
box house rail-t O@glass 50-500 -4.3 4.3 9.1 10.2 -11.46 -11.46+t+t+t
box house rail-t-light C@glass 50 -4.3 4.3 10.2 10.2+E -11.46 -11.46+t+t+t
box house garden-fixed V@glass 50-500 .94 2 9.1 11.3 12 12+P e .12
box slide-garden garden-slide V@glass 50-500 0 1 9.1 11.3 12+P 12+P+P e .12
box house court H@concrete 50-200 -3.05 3.05 12.15 12.15+K -9 4.4
box house court-line-w C@concrete 50-200 -3.05 -3.05+E 12.15+K 12.15+K+K -9 4.4
box house court-line-e C@concrete 50-200 3.05-E 3.05 12.15+K 12.15+K+K -9 4.4
box house court-line-s C@concrete 50-100 -3.05+E 3.05-E 12.15+K 12.15+K+K -9 -9+E
box house court-line-n C@concrete 50-100 -3.05+E 3.05-E 12.15+K 12.15+K+K 4.4-E 4.4
box house court-line-a C@concrete 50 -3.05+E 3.05-E 12.15+K 12.15+K+K -4.3 -4.3+E
box house court-line-b C@concrete 50 -3.05+E 3.05-E 12.15+K 12.15+K+K -.35 -.35+E
box house net-post L@steel 50-100 -3.08 -3.01 12.15 13.7 -2.33 -2.26 n=2,x,6.09
box house court-net O@net 50-200 -3.01 3.01 12.94 13.7 -2.3-t -2.3+t
ribe house arch M@emerald-steel 50-500 -11.06 -10.94/-10.94/-10.94/-10.91 .12/.12/.12/.15 4.35,12.45 3.85,15.6 2.4,17.85 1,18.45 -1.4,17.8 -3.5,15.6 -4.35,12.45 n=7/7/7/4,z,2.9/2.9/2.9/5.8
box house net-ridge C@net 50-200 1-E*.5 1+E*.5 18.39-E 18.39 -11 6.4
box house net-e C@net 50-100 3.75-E 3.75 15.55 15.55+E -11 6.4
box house net-w C@net 50-100 -3.4 -3.4+E 15.55 15.55+E -11 6.4
box house net-high-e C@net 50 2.33-E 2.33 17.72-E 17.72 -11 6.4
box house net-high-w C@net 50 -1.36 -1.36+E 17.68-E 17.68 -11 6.4
box house veranda L@larch 50-500 -4.5 2 8.84 9.04 12 14.1
box house veranda-light C@larch 50 -4.4 1.9 8.9 8.9+E 14.1 14.1+K
box house veranda-post D@larch 50 -4.4 -4.2 8.2 8.84 12.3 12.5 n=2,x,6.1
box house veranda-step-1 H@larch 50 2 2.35 8.2 8.9 12.1 13.3
box house veranda-step-2 H@larch 50 2.35 2.7 8.2 8.76 12.1 13.3
box house veranda-step-3 H@larch 50 2.7 3.05 8.2 8.62 12.1 13.3
plate house veranda-steps H@larch 100 12.1 13.3 2,8.2 3.05,8.2 3.05,8.55 2,8.9
plate house court-stair H@steel 50-500 12.05 13 -4.2,9.04 -3.75,9.04 .5,11.8 1.66,11.8 1.66,12.15 .4,12.15 -4.2,9.3
plate house court-stair-rail O@glass 50-200 13 13+t+t+t -4.2,9.4 .4,12.25 1.66,12.25 1.66,13.15 .56,13.15 -4.2,10.2
ribe house court-stair-line C@steel 50 12.05-K 12.05 .05 -4,9.25 .45,12 1.6,12
""")
ROWS=dict(g=(4.85,dict(e=[1.25],w=[1.05])),u=(7.85,dict(e=[-1.75,-.25,1.25,2.75,7.25,8.75],w=[-1.95,-.45,1.05,2.55,4.05,7.05,8.55])),t=(10.85,dict(e=[-7.75+1.5*i for i in range(13)],w=[-7.95,-6.45,-4.95,-3.45,-1.95,-.45,2.55,4.05,5.55,8.55,10.05])))
SIDE=dict(w="-4.5-P -4.5",e="4.5 4.5+P")
ports=""
for row,(y,sides) in ROWS.items():
    for side,centres in sides.items():
        first=-7.75 if side=="e" else -7.95
        every=[z for z in centres if round((z-first)/1.5)%2==0] if row!="g" else centres
        ports+="".join(f"box house port-{row}-{side}-{i+1} C@glass 50 {SIDE[side]} {y-.25:g} {y+.25:g} {z-.25:g} {z+.25:g} f .08\n" for i,z in enumerate(centres))
        ports+="".join(f"box house port-{row}-{side}-{i+1} C@glass 100-200 {SIDE[side]} {y-.35:g} {y+.35:g} {z-.35:g} {z+.35:g} f .1\n" for i,z in enumerate(every) if row!="g" or True)
        if row!="g": ports+=f"box house port-{row}-{side} C@glass 500 {SIDE[side]} {y-.25:g} {y+.25:g} {centres[0]-.25:g} {centres[-1]+.25:g}\n"
h.cut(ports)
h.why=('three stepping storeys with wall pair, loggia floor, front, rail and glow each, their rows of port lights as the house has them (every second place of the row from 1:100, one band at 1:500), the court under the magenta arches (seven, four at 1:500), the two sliding panes on their own bones and the slope in thirteen parts cannot merge further without losing the stepping bridges','drei gestaffelte Geschosse mit je Wandpaar, Loggiaboden, Front, Geländer und Schein, ihre Reihen von Lichtluken, wie das Haus sie hat (ab 1:100 jeder zweite Platz der Reihe, bei 1:500 ein Band), das Feld unter den magentafarbenen Bögen (sieben, bei 1:500 vier), die zwei Schiebescheiben an eigenen Knochen und der Hang in dreizehn Teilen lassen sich nicht weiter verschmelzen, ohne die gestaffelten Brücken zu verlieren')
h.run(["Three lit bridge storeys with rows of cyan port lights that step out of the 40 % slope over a dark base, each tip hovering on a cyan glow over the valley with a holo loggia front, the roof a badminton court under seven asymmetric magenta facet arches and a net of light lines","Drei beleuchtete Brückengeschosse mit Reihen cyanfarbener Lichtluken, die über einem dunklen Sockel aus dem 40-%-Hang treten, jede Spitze schwebt auf einem cyanfarbenen Schein über dem Tal mit einer Holo-Loggiafront, das Dach ein Badmintonfeld unter sieben asymmetrischen magentafarbenen Facettenbögen und einem Netz aus Lichtlinien","Plan, levels, the slope of 40 %, the overhangs of 3, 3 and 6 m and the court of the house; arches as six facets with the peak off centre, wall tips chamfered, the court stair as one floating flight","Grundriss, Höhen, das Gefälle von 40 %, die Überstände von 3, 3 und 6 m und das Spielfeld des Hauses; Bögen in sechs Facetten mit dem Scheitel außermittig, Wandspitzen gefast, die Feldtreppe als ein schwebender Lauf"],
[["Loggia fronts as four panes, court lines, net as five light lines, veranda steps and posts, garage seams","Loggiafronten in vier Scheiben, Feldlinien, Netz als fünf Lichtlinien, Verandastufen und -pfosten, Fugen des Garagentors","Rooms, stairs inside, partitions, wall layers, net mesh","Räume, Innentreppen, Trennwände, Wandschichten, Netzmaschen"],
["One pane per loggia front, court with outline","Eine Scheibe je Loggiafront, Feld mit Umriss","Service lines, high net lines, posts, rail light, garage seams","Aufschlaglinien, obere Netzlinien, Pfosten, Geländerlicht, Garagenfugen"],
["One block per storey, court with side lines, veranda steps as one ramp","Ein Block je Geschoss, Feld mit Seitenlinien, Verandastufen als eine Rampe","Door lights, wall lights, veranda light, stair line","Türlichter, Mauerlichter, Verandalicht, Treppenlinie"],
["Massing blocks, each row of port lights as one cyan band","Baumassen, jede Reihe Lichtluken als ein cyanfarbenes Band","Court, net, glow, doors, heat pump","Feld, Netz, Schein, Türen, Wärmepumpe"]])
