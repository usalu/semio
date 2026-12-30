"""🎏️ A used Highland bagpipe lies flat on the shelf: a white pillow with a swan neck under a bold toned tartan, threadbare to plain white on the arm side with its darning strokes, and out of it a fan of black pipes in a rhythm of white collars, tied by one black cord; one bell has lost its white cap, the black fringe is torn."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-bagpipes"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M={"cover":"tartan-cover","worn":"tartan-worn","leather":"leather","wood":"blackwood","nickel":"nickel-silver","ivory":"imitation-ivory","cord":"cord-wool","plastic":"plastic-black"}
NOTES=text("A used Highland bagpipe drawn as a white pillow with a swan neck under a bold toned tartan, threadbare to plain white on the arm side, and a fan of black pipes with white collars, tied by one black cord; one bell has lost its white cap and the black fringe is torn.","Ein gebrauchter Dudelsack, gezeichnet als weißes Kissen mit Schwanenhals unter einem kräftigen, getönten Tartan, auf der Armseite bis aufs Weiß abgewetzt, und ein Fächer schwarzer Pfeifen mit weißen Manschetten, von einer schwarzen Kordel gehalten; einem Schalltrichter fehlt die weiße Kappe, die schwarze Franse ist eingerissen.")
DECISIONS=bilingual_decisions([
["White bag with three toned bands across and one along, dark where they cross, thin black lines between them; the worn patch is plain white with black darning strokes. Black pipes with white ferrules, mounts, sole and caps, hollow black bells with one glint, white finger holes with a thin white worn ring between them, the capless bell ending in a bare black step; black cord, white tassels with a black hem, black jagged fringe with its gap.","Weißer Sack mit drei getönten Bahnen quer und einer längs, dunkel an den Kreuzungen, dazwischen dünne schwarze Linien; die abgewetzte Stelle ist reines Weiß mit schwarzen Stopfstichen. Schwarze Pfeifen mit weißen Zwingen, Wülsten, Sohle und Kappen, hohle schwarze Schalltrichter mit einem Glanzlicht, weiße Grifflöcher mit je einem dünnen weißen abgegriffenen Ring dazwischen, der Trichter ohne Kappe endet in einem blanken schwarzen Absatz; schwarze Kordel, weiße Quasten mit schwarzem Saum, schwarze Zackenfranse mit ihrer Lücke."],
["Two broad toned bands and a cross of black lines, the worn patch plain white; each collar one white piece, three finger holes, black tassels, hollow bells with white caps, one of them missing.","Zwei breite getönte Bahnen und ein Kreuz aus schwarzen Linien, die abgewetzte Stelle reines Weiß; jede Manschette ein weißes Stück, drei Grifflöcher, schwarze Quasten, hohle Schalltrichter mit weißen Kappen, eine davon fehlt."],
["A white bag with a black cross of the tartan broken by the worn patch, five black pipes with one or two white collars, white caps on two of three drones, the torn fringe as two black strips.","Ein weißer Sack mit einem schwarzen Tartankreuz, das die abgewetzte Stelle unterbricht, fünf schwarze Pfeifen mit einer oder zwei weißen Manschetten, weiße Kappen auf zwei von drei Bordunen, die eingerissene Franse als zwei schwarze Streifen."],
["A sign: a white pillow with one black band, a black neck and five black strokes fanning out of it.","Ein Zeichen: ein weißes Kissen mit einem schwarzen Band, ein schwarzer Hals und fünf schwarze Striche, die sich daraus auffächern."]],
["True bag, lean and length of every pipe; the wood is 25 mm thick at 1:50 and 1:100, widened to 30 mm at 1:200 and to 75 mm at 1:500, where the pipes are raised so that they lie on the shelf.","Wahrer Sack, wahre Neigung und Länge jeder Pfeife; das Holz ist bei 1:50 und 1:100 25 mm dick, bei 1:200 auf 30 mm und bei 1:500 auf 75 mm verbreitert, wo die Pfeifen angehoben auf dem Brett liegen."],
["Combing of the wood, thumb hole, the stitches of the neck; the dull nickel and the yellowed ivory are both white.","Rillen des Holzes, Daumenloch, die Naht am Hals; das matte Neusilber und das vergilbte Elfenbein sind beide weiß."])
VOLUME_DECISIONS=DECISIONS
CORE={
"50":"-310,0,13,32 -299,0,24,66 -275,0,33,92 -244,0,37.5,108 -208,0,38.8,118 -118,0,38.8,125.5 -82,0,38.8,126 8,1,38.8,120 44,5,38.8,112 90,15,38.5,97 130,28,37.5,80 170,45,36,61 212,74,32,39",
"100":"-310,0,15,36 -285,0,31,84 -240,0,37.5,109 -180,0,38.8,122 -110,0,38.8,126 -20,0,38.8,123 50,7,38.8,109 120,26,37.5,84 212,73,33,41",
"200":"-310,0,19,44 -262,0,35,100 -170,0,38.8,122 -70,0,38.8,127 40,5,38.8,112 130,29,37,80 212,72,34,45",
"500":"-310,0,36,58 -225,0,38.8,114 -60,0,38.8,127 90,16,38.8,100 205,62,38,52"}
MIDDLE={
"50":"-299,0,9.5,37 -275,0,27,78 -244,0,31.5,100 -208,0,32.8,111 -118,0,32.8,118 -82,0,32.8,119 8,1,32.8,113 44,5,32.8,105 90,15,32.5,90 130,28,31.5,68 170,45,18.5,41 196,60,9,30",
"100":"-285,0,22.5,60 -240,0,31.5,101 -180,0,32.8,115 -110,0,32.8,119 -20,0,32.8,116 50,7,32.8,102 120,26,31.5,72 170,51,16,45 200,67,9,30",
"200":"-262,0,26,89 -170,0,30,115 -70,0,30,120 40,5,30,105 130,29,28,60 185,57,10,38"}
CHEEK={
"50":"-262,0,10,38 -244,0,20,62 -208,0,30,76 -118,0,32.8,97 -82,0,32.8,98 8,1,32.8,89 44,5,31,73 90,15,21,56 118,24,9,45",
"100":"-258,0,9,40 -240,0,19,61 -180,0,32.8,83 -110,0,32.8,97 -20,0,32.8,93 50,7,27,68 100,20,10,50",
"200":"-262,0,9,44 -170,0,30,88 -70,0,30,99 40,5,28,72 100,20,9,50",
"500":"-270,0,6,40 -225,0,23,68 -60,0,30,99 90,16,27,62 170,46,5,40"}
ACROSS={"50":"L,-244,-208 L,-118,-82 L,8,44 K,-168,-158 K,-42,-32 K,85,95","100":"L,-180,-110 L,-20,50 K,-75,-55","200":"K,-215,-175 K,-15,25","500":"K,-105,-15"}
ALONG={"50":"L,0,18 K,-62,5 K,62,5","100":"K,0,10","200":"K,0,20","500":""}
CROSSINGS={"50":"-244,-208 -118,-82 8,44"}
PATCH={"50":"-172,-14 -150,-24 -141,-43 -94,-50 -80,-41 -48,-36 -40,-18 -21,-6 -34,8 -42,24 -88,31 -102,26 -140,25 -152,8","100":"-150,-10 -122,-40 -78,-44 -44,-27 -34,4 -58,27 -118,31","200":"-150,-38 -110,-52 -60,-40 -44,6 -70,42 -136,34"}
DARNS="-160,-26,-133,-13 -122,-56,-112,-36 -60,-46,-56,-26 -30,16,-52,10 -104,36,-98,16"
PROUD={"50":1.2,"100":1.2,"200":1.2,"500":1.5}
INSET={"50":6,"100":9,"200":14,"500":25}
PARTS="""
50 neck bag W cover body tube 160,0,46,37 205,0,79,37.5 238,0,119,35 250,0,143,32
50 collar bag K leather detail tube 243,0,128,34.8 254,0,152,32.5 262,0,172,28.5
50 fringe-a bag K cover texture top -39,-34 -238,96 -104,100 -104,130 -112,157 -124,142 -138,157 -152,141 -168,157 -184,141 -200,156 -216,140 -230,152
50 fringe-b bag K cover texture top -39,-34 -58,100 60,96 58,150 48,157 36,141 22,157 8,141 -8,157 -24,142 -38,157 -46,140
50 thread bag K cover texture pen -88,-36,118,3 -78,-37,152,1.5
50 chanter-stock chanter K wood detail turn -60,17 31,17
50 chanter-ferrule chanter W nickel detail turn 30,19.5 47,19.5
50 chanter-body chanter K wood detail turn 47,12 52,16.5 68,17.5 82,13.5 90,11 370,14
50 chanter-bell chanter K wood detail turn 369,14 395,17 412,23 | 412,11 369,8.5
50 chanter-sole chanter W ivory detail turn 411,30 420,30 | 420,11 411,11
50 chanter-bore chanter K wood texture bore 420.1,11 420.2,11
50 hole-1 chanter W wood texture hole 150,12.4,6
50 hole-2 chanter W wood texture hole 178,12.7,6
50 hole-3 chanter W wood texture hole 206,13,6
50 hole-4 chanter W wood texture hole 234,13.3,6
50 hole-5 chanter W wood texture hole 268,13.7,6
50 hole-6 chanter W wood texture hole 296,14,6
50 hole-7 chanter W wood texture hole 324,14.3,6
50 wear-1 chanter W wood texture turn 161.5,12.6 166.5,12.6
50 wear-2 chanter W wood texture turn 189.5,12.9 194.5,12.9
50 wear-3 chanter W wood texture turn 217.5,13.2 222.5,13.2
50 wear-4 chanter W wood texture turn 248.5,13.5 253.5,13.5
50 wear-5 chanter W wood texture turn 279.5,13.9 284.5,13.9
50 wear-6 chanter W wood texture turn 307.5,14.2 312.5,14.2
50 blow-stock blowpipe K wood detail turn 0,16.5 91,16.5
50 blow-ferrule blowpipe W nickel detail turn 90,19 107,19
50 blow-mount blowpipe W ivory detail turn 108,14 111,21 124,21 128,12
50 blow-tube blowpipe K wood detail turn 128,11.5 323,10.5
50 blow-tape blowpipe W plastic detail turn 165,13.2 207,13
50 blow-ring blowpipe W nickel detail turn 322,12.5 335,12.5
50 mouthpiece blowpipe K plastic detail turn 335,9.5 375,8 390,6.5
50 mid-stock drones K wood detail turn -30,16.5 91,16.5
50 mid-stock-glint drones W wood texture pen 8,13.5,-9,.6 78,13.5,-9,2.6
50 mid-ferrule drones W nickel detail turn 90,19 107,19
50 mid-mount drones W ivory detail turn 108,14 111,22 127,22 132,13
50 mid-bottom drones K wood detail turn 131,12.5 262,12.5
50 mid-ring drones W nickel detail turn 261,14.5 275,14.5
50 mid-pin drones K wood detail turn 275,9.5 297,9.5
50 mid-head drones-top W ivory detail turn 0,16.5 15,16.5 18,22 32,22 37,13.5
50 mid-top drones-top K wood detail turn 36,13.2 160,14.2
50 mid-wrap drones-top K cord detail turn 41,21 49,21
50 mid-bell drones-top K wood detail turn 159,14.2 185,20 205,25.5 223,26.5 | 223,11 200,16 175,9 159,8
50 mid-bell-glint drones-top W wood texture pen 166,12.2,-8.6,.5 208,20.2,-14.6,3.2
50 mid-cap drones-top W ivory detail turn 222,28.5 232,28.5 | 232,11 222,11
50 mid-bore drones-top K wood texture bore 232.1,11 232.2,11
50 cord-a drones K cord detail tube 337,0,112,4.5 329,0,58,4.5 340,0,0,4.5
50 cord-b drones K cord detail tube 340,0,0,4.5 345,0,-64,4.5 367,0,-123,4.5
50 outer-stock tenor-outer K wood detail turn -30,16.5 91,16.5
50 outer-stock-glint tenor-outer W wood texture pen 8,13.5,-9,.6 78,13.5,-9,2.6
50 outer-ferrule tenor-outer W nickel detail turn 90,19 107,19
50 outer-mount tenor-outer W ivory detail turn 108,14 111,22 127,22 132,13
50 outer-bottom tenor-outer K wood detail turn 131,12.5 262,12.5
50 outer-ring tenor-outer W nickel detail turn 261,14.5 275,14.5
50 outer-pin tenor-outer K wood detail turn 275,9.5 297,9.5
50 outer-head tenor-outer-top W ivory detail turn 0,16.5 15,16.5 18,22 32,22 37,13.5
50 outer-top tenor-outer-top K wood detail turn 36,13.2 160,14.2
50 outer-wrap tenor-outer-top K cord detail turn 41,21 49,21
50 outer-bell tenor-outer-top K wood detail turn 159,14.2 185,20 205,25.5 214,26.5 | 214,11 200,16 175,9 159,8
50 outer-bell-glint tenor-outer-top W wood texture pen 166,12.2,-8.6,.5 206,20,-14.4,3.2
50 outer-tenon tenor-outer-top K wood detail turn 213,19 222,19 | 222,11 213,11
50 outer-bore tenor-outer-top K wood texture bore 222.1,11 222.2,11
50 bass-stock bass K wood detail turn -30,16.5 101,16.5
50 bass-stock-glint bass W wood texture pen 8,13.5,-9,.6 88,13.5,-9,2.6
50 bass-ferrule bass W nickel detail turn 100,19 117,19
50 bass-mount bass W ivory detail turn 118,14 121,23 137,23 142,13
50 bass-bottom bass K wood detail turn 141,13 292,13
50 bass-ring bass W nickel detail turn 291,15 305,15
50 bass-pin bass K wood detail turn 305,9.5 327,9.5
50 bass-mid-head bass-mid W ivory detail turn 0,17 15,17 18,23 32,23 37,14
50 bass-mid-joint bass-mid K wood detail turn 36,13.5 232,13.5
50 bass-wrap bass-mid K cord detail turn 43,22 51,22
50 bass-mid-ring bass-mid W nickel detail turn 231,15 245,15
50 bass-mid-pin bass-mid K wood detail turn 245,9.5 272,9.5
50 bass-top-head bass-top W ivory detail turn 0,17 15,17 18,23 32,23 37,14
50 bass-top-joint bass-top K wood detail turn 36,13.5 215,15
50 bass-bell bass-top K wood detail turn 214,15 245,21.5 270,27.5 291,28.5 | 291,12 265,17.5 235,9.5 214,8.5
50 bass-bell-glint bass-top W wood texture pen 222,12.8,-9,.5 274,22,-16,3.4
50 bass-cap bass-top W ivory detail turn 290,30 300,30 | 300,12 290,12
50 bass-bore bass-top K wood texture bore 300.1,12 300.2,12
50 tassel-a-cord tassel-a K cord detail tube 0,0,0,4.5 198,0,0,4.5
50 tassel-a-knot tassel-a K cord detail turn 194,5 200,9.5 212,9.5 217,6
50 tassel-a-skirt tassel-a W cord detail turn 215,6 225,11 290,12.2
50 tassel-a-hem tassel-a K cord detail turn 289,12.3 300,12.4
50 tassel-b-cord tassel-b K cord detail tube 0,0,0,4.5 178,0,0,4.5
50 tassel-b-knot tassel-b K cord detail turn 174,5 180,9.5 192,9.5 197,6
50 tassel-b-skirt tassel-b W cord detail turn 195,6 205,11 260,12.2
50 tassel-b-hem tassel-b K cord detail turn 259,12.3 270,12.4
100 neck bag W cover body tube 160,0,46,37 212,0,87,37 250,0,143,32
100 collar bag K leather detail tube 241,0,124,35 262,0,172,29
100 fringe-a bag K cover texture top -39,-33 -238,96 -108,100 -108,156 -140,130 -172,156 -204,130 -236,154
100 fringe-b bag K cover texture top -39,-33 -56,100 60,96 58,154 28,130 -2,156 -32,130 -54,156
100 chanter-stock chanter K wood detail turn -60,17 29,17
100 chanter-collar chanter W nickel detail turn 28,20.5 50,20.5
100 chanter-body chanter K wood detail turn 49,16 70,17.5 90,12 370,14
100 chanter-bell chanter K wood detail turn 369,14 390,17 406,23 | 406,11 369,8.5
100 chanter-sole chanter W ivory detail turn 405,30 420,30 | 420,11 405,11
100 chanter-bore chanter K wood texture bore 420.1,11 420.2,11
100 hole-1 chanter W wood texture hole 165,13.6,8
100 hole-2 chanter W wood texture hole 230,14.3,8
100 hole-3 chanter W wood texture hole 295,15,8
100 blow-stock blowpipe K wood detail turn 0,16.5 89,16.5
100 blow-collar blowpipe W ivory detail turn 88,19 105,19 107,22 127,22
100 blow-tube blowpipe K wood detail turn 127,12 390,8
100 blow-tape blowpipe W plastic detail turn 168,14 212,14
100 mid-stock drones K wood detail turn -30,16.5 89,16.5
100 mid-collar drones W ivory detail turn 88,19 105,19 107,23 130,23
100 mid-bottom drones K wood detail turn 130,12.5 297,12.5
100 mid-head drones-top W ivory detail turn 0,17 13,17 15,23 38,23
100 mid-top drones-top K wood detail turn 38,13.5 160,14.5
100 mid-bell drones-top K wood detail turn 159,14.5 190,21.5 215,26.5 | 215,11 195,15 159,8
100 mid-cap drones-top W ivory detail turn 214,29 232,29 | 232,11 214,11
100 mid-bore drones-top K wood texture bore 232.1,11 232.2,11
100 cord-a drones K cord detail tube 337,0,112,5 329,0,58,5 340,0,0,5
100 cord-b drones K cord detail tube 340,0,0,5 345,0,-64,5 367,0,-123,5
100 outer-stock tenor-outer K wood detail turn -30,16.5 89,16.5
100 outer-collar tenor-outer W ivory detail turn 88,19 105,19 107,23 130,23
100 outer-bottom tenor-outer K wood detail turn 130,12.5 297,12.5
100 outer-head tenor-outer-top W ivory detail turn 0,17 13,17 15,23 38,23
100 outer-top tenor-outer-top K wood detail turn 38,13.5 160,14.5
100 outer-bell tenor-outer-top K wood detail turn 159,14.5 190,21.5 215,26.5 222,26.5 | 222,11 195,15 159,8
100 bass-stock bass K wood detail turn -30,16.5 99,16.5
100 bass-collar bass W ivory detail turn 98,19 115,19 117,24 141,24
100 bass-bottom bass K wood detail turn 141,13 327,13
100 bass-mid-head bass-mid W ivory detail turn 0,17 13,17 15,24 39,24
100 bass-mid-joint bass-mid K wood detail turn 39,13.5 272,13.5
100 bass-top-head bass-top W ivory detail turn 0,17 13,17 15,24 39,24
100 bass-top-joint bass-top K wood detail turn 39,13.5 215,15
100 bass-bell bass-top K wood detail turn 214,15 250,23 282,28.5 | 282,12 255,16 214,8.5
100 bass-cap bass-top W ivory detail turn 281,30 300,30 | 300,12 281,12
100 bass-bore bass-top K wood texture bore 300.1,12 300.2,12
100 tassel-a-cord tassel-a K cord detail tube 0,0,0,5 205,0,0,5
100 tassel-a-skirt tassel-a K cord detail turn 200,8 214,11 300,12.4
100 tassel-b-cord tassel-b K cord detail tube 0,0,0,5 185,0,0,5
100 tassel-b-skirt tassel-b K cord detail turn 180,8 194,11 270,12.4
200 neck bag W cover body tube 160,0,46,37 216,0,91,37 262,0,172,31
200 fringe-a bag K cover texture top -39,-31 -238,92 -108,96 -108,155 -238,150
200 fringe-b bag K cover texture top -39,-31 -58,96 60,92 60,152 -58,155
200 chanter-pipe chanter K wood texture turn -30,18 62,18 90,15 370,15 398,26
200 chanter-collar chanter W nickel detail turn 14,22 60,22
200 chanter-sole chanter W ivory detail turn 386,30 420,30 | 420,12 386,12
200 chanter-bore chanter K wood texture bore 420.1,12 420.2,12
200 blow-pipe blowpipe K wood texture tube 0,0,0,17 200,1,0,15 390,9,0,15
200 blow-collar blowpipe W ivory detail turn 90,22 136,22
200 mid-pipe drones K wood texture turn -30,16.5 100,16.5 130,15 455,15 490,24
200 mid-collar drones W ivory detail turn 92,23 140,23
200 mid-head drones W ivory detail turn 292,23 340,23
200 mid-cap drones W ivory detail turn 488,29 527,29 | 527,12 488,12
200 mid-bore drones K wood texture bore 527.1,12 527.2,12
200 outer-pipe tenor-outer K wood texture turn -30,16.5 100,16.5 130,15 455,15 500,26.5 517,26.5 | 517,12 490,12 480,2 -30,2
200 outer-collar tenor-outer W ivory detail turn 92,23 140,23
200 outer-head tenor-outer W ivory detail turn 292,23 340,23
200 bass-pipe bass K wood texture turn -30,16.5 110,16.5 140,15 810,15 858,26
200 bass-collar bass W ivory detail turn 100,24 148,24
200 bass-mid-head bass W ivory detail turn 322,24 370,24
200 bass-top-head bass W ivory detail turn 592,24 640,24
200 bass-cap bass W ivory detail turn 855,30 895,30 | 895,12 855,12
200 bass-bore bass K wood texture bore 895.1,12 895.2,12
500 neck bag K cover texture tube 170,0,50,37 215,0,92,38 262,0,172,38
500 chanter-pipe chanter K wood texture tube -15,7.5,0,37.5 420,8.5,0,38.5
500 blow-pipe blowpipe K wood texture tube 0,0,0,37.5 390,31.5,0,37.5
500 mid-pipe drones K wood texture tube -15,7.5,0,37.5 527,9,0,39
500 outer-pipe tenor-outer K wood texture tube -15,7.5,0,37.5 517,9,0,39
500 bass-pipe bass K wood texture tube -15,7.5,0,37.5 895,9,0,39
"""
AHEAD=[.5,.5,.5,.5]
def pairs(cells):
    return [tuple(float(v)/1000 for v in cell.split(",")) for cell in cells]
def round_about(ring):
    """🔄️ A closed ring in counter-clockwise order."""
    return ring if sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(ring,ring[1:]+ring[:1]))>0 else ring[::-1]
def fine(ring):
    return [[round(v,5) for v in p] for p in ring]
def order(k,bone,points,over=0):
    """🎚️ Nearest point to each view in rest-pose metres."""
    world=[k.W(bone,p) for p in points]
    return [max(-p[2] for p in world)+over,max(p[0] for p in world)+over,max(p[1] for p in world)+over]
def trace(k,id,bone,ink,role,geometry,depth,solid=None):
    """🖊️ One outline in the frame of its bone, in the views that have a depth."""
    if k.a and depth:
        for view,z in zip(("elevation","front","plan"),depth):
            if z is not None:
                k.a.views[view].append({**geometry,"id":id,"bone":bone,"role":role,"z":round(z,5),"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],**({"solid":solid} if solid else {})})
def sheet(k,id,bone,ink,material,role,low,high,ring,depth=None,d3=True):
    """🍪️ An outline (u, w) pushed through along the normal of its bone."""
    ring=round_about(ring)
    if k.m and d3:
        k.m.put(id,bone,SWATCH[ink],"extrude",{"profile":fine(round_about([(w,u) for u,w in ring])),"plane":"zx","from":round(low,5),"to":round(high,5)},centre=k.W(bone,(0,0,0)),role=role,material=material)
    trace(k,id,bone,ink,role,{"kind":"poly","points":fine(ring),"closed":True},depth or order(k,bone,[(u,v,w) for u,w in ring for v in (low,high)]),{"kind":"extruded","sweep":"v","z0":round(low,5),"z1":round(high,5)})
def turned(k,id,bone,ink,material,role,outer,inner,solid,over=0,depth=None):
    """🏺️ A part turned about its bone; with an inner profile it is an open shell. Returns its depth per view."""
    if k.m and solid:
        k.rev(id,bone,SWATCH[ink],k.W(bone,(0,0,0)),k.frames[bone]["u"],[*outer,*inner,outer[0]] if inner else [(outer[0][0],0),*outer,(outer[-1][0],0)],material=material,role=role)
    depth=depth or order(k,bone,[(u,a*r,b*r) for u,r in outer for a,b in ((1,0),(-1,0),(0,1),(0,-1))],over if solid else .02)
    trace(k,id,bone,ink,role,{"kind":"poly","points":fine([(outer[0][0],0),*outer,(outer[-1][0],0)]),"closed":True},depth,{"kind":"revolved","axisBone":bone,"axis":"u","axisX":0,"axisZ":0,"mirror":True})
    return depth
def cloth(k,id,share,side,ink,rows,exp,depth,role="texture",hull=None,d3=True,d2=True):
    """🎈️ A loft along the bag, sections (u, half height, w, half width) in metres, carried by `share` of the way the air pushes the cheek of its side out."""
    cheek=f"cheek-{side}"
    bone=cheek if share==1 else "bag"
    weights=[(cheek,share),("bag",1-share)] if 0<share<1 else None
    if k.m and d3:
        o=k.W("bag",(0,0,0))
        k.m.loft(id,bone,SWATCH[ink],"x",[(o[0]+u,o[1],o[2]+w,h,b) for u,h,w,b in rows],exponent=exp,role=hull or role,material=M["cover"],weights=weights)
    if d2:
        trace(k,id,bone,ink,role,{"kind":"loft","sections":[{"at":[round(u,5),0,round(w,5)],"rx":round(h,5),"ry":round(b,5),"exponent":exp,"rotation":AHEAD} for u,h,w,b in rows],**({"weights":[{"bone":b,"weight":w} for b,w in weights]} if weights else {})},depth)
def between(rows,u):
    """📈️ Half height, middle and half width of the bag at u."""
    for a,b in zip(rows,rows[1:]):
        if a[0]<=u<=b[0]:
            t=(u-a[0])/(b[0]-a[0])
            return [p+(q-p)*t for p,q in zip(a[1:],b[1:])]
def tartan(k,s,id,share,side,rows,depth,faces):
    """🏁️ The bands of the cover on one layer: hoops across it, blades along it and dark crossings, each a little proud of the cloth."""
    p,exp=PROUD[s]/1000,2.6
    for n,cell in enumerate(ACROSS[s].split()):
        ink,a,b=cell.split(",")
        a,b=float(a)/1000,float(b)/1000
        if between(rows,a) and between(rows,b):
            i=INSET[s]/1000
            hoop=lambda up,out:[(u,h+up,w,r+out) for u in (a,*(q[0] for q in rows if a<q[0]<b),b) for h,w,r in [between(rows,u)]]
            cloth(k,f"{id}-across-{n+1}",share,side,ink,hoop(p,p),exp,None,d3=share!=.5 or ink=="L" or s!="50",d2=False)
            for up,out,near in (((p,-i,[depth[0]-.0004,None,depth[2]+.0002]),) if share==0 else ((p,p,[depth[0]+.0002,None,None]),(-i,p,[None,None,depth[2]+.0002]))):
                cloth(k,f"{id}-across-{n+1}",share,side,ink,hoop(up,out),exp,near,d3=False)
    for n,cell in enumerate(ALONG[s].split() if faces else ()):
        ink,off,half=cell.split(",")
        off,half=float(off)/1000,float(half)/1000
        rise=lambda h,w,r:h*(1-min(1,abs(off)/r)**exp)**(1/exp)
        cloth(k,f"{id}-along-{n+1}",share,side,ink,[(u,rise(h,w,r)+p*1.3,w+off,half) for u,h,w,r in rows[1:-1] if r>abs(off)+.012],8,[depth[0]+.0003,None,None] if share else [None,None,depth[2]+.0003])
    for n,cell in enumerate(CROSSINGS.get(s,"").split() if faces else ()):
        a,b=pairs([cell])[0]
        h,w,_=between(rows,(a+b)/2)
        cloth(k,f"{id}-crossing-{n+1}",share,side,"D",[(u,h+p*1.9,w,.018) for u in (a,b)],12,[depth[0]+.0004,None,None] if share else [None,None,depth[2]+.0004])
def contour(k,id,share,side,rows,exp,views,depth):
    """✒️ Three black leaves through the middle of a layer, one across each line of sight, with the key line: under all the white cloth they are the one outline round the bag, flat or blown."""
    wide=max(rows,key=lambda q:q[3])
    leaves={"end":[(wide[0]+d,*wide[1:]) for d in (-.002,.002)],"edge":[(u,h,w,.002) for u,h,w,r in rows],"face":[(u,.002,w,r) for u,h,w,r in rows]}
    for name,cut in leaves.items():
        cloth(k,f"{id}-{name}",share,side,"K",cut,exp,[z if name in views[n] else None for n,z in enumerate(depth)],role="body",d3=False)
def bag(k,s):
    """🎒️ The pillow and, inside it while it is empty, the layers the air carries out to a round bag; in the body only the pillow and the last layer have a contour."""
    core,cheek=[[(u,h,w,r) for u,w,h,r in pairs(t[s].split())] for t in (CORE,CHEEK)]
    middle=[(u,h,w,r) for u,w,h,r in pairs(MIDDLE[s].split())] if s in MIDDLE else None
    top=order(k,"bag",[(u,h,w-r) for u,h,w,r in core])
    contour(k,"bag",0,"outer",core,2.6,(("edge","face"),("end",),("edge","face")),[z-.0003 for z in top])
    cloth(k,"bag",0,"outer","W",core,2.6,top,hull="body")
    tartan(k,s,"bag",0,"outer",core,top,True)
    for side in ("outer","inner"):
        for name,share,rows in (("middle",.5,middle),("cheek",1,cheek)):
            if not rows:
                continue
            low=[top[0]-.03+share*.004,rows[0][0]+share*.004,top[2]-.03+share*.004]
            contour(k,f"{side}-{name}",share,side,rows,2.4,((),("end",),("edge",)),[z-.02 for z in low])
            cloth(k,f"{side}-{name}",share,side,"W",rows,2.4,low,hull="body" if name=="cheek" else None)
            tartan(k,s,f"{side}-{name}",share,side,rows,low,name=="cheek")
    if s in PATCH:
        ring=pairs(PATCH[s].split())
        p=PROUD[s]/1000
        for id,bone,rows in (("patch","bag",core),("cheek-patch","cheek-outer",cheek)):
            h=max(q[1] for q in rows)
            sheet(k,id,bone,"W",M["worn"],"texture",h-.006,h+p*2.5,ring,[top[0]-.0004,-.3,top[2]+.003] if bone=="bag" else [top[0]-.02,None,None])
            for n,cell in enumerate(DARNS.split() if s=="50" else ()):
                a,b,c,d=(float(v)/1000 for v in cell.split(","))
                k.cone(f"{id}-darn-{n+1}",bone,"black",(a,h-.002,b),(c,h-.002,d),.0045,.0008,z=[top[0]-.0004,None,top[2]+.004] if bone=="bag" else [top[0]-.019,None,None],local=True,material=M["worn"])
def figure(k,s):
    """🗂️ One row per part in millimetres of the frame of its bone (u along it, v up, w across); the worn rings lie on the chanter in every view, the finger holes are round studs a millimetre proud of it, drawn as discs in the plan."""
    bag(k,s)
    seat={}
    for row in PARTS.strip().splitlines():
        scale,id,bone,ink,slot,role,kind,rest=row.split(maxsplit=7)
        if scale!=s:
            continue
        cells,material=rest.split(),M[slot]
        if kind=="top":
            low,high=pairs(cells[:1])[0]
            sheet(k,id,bone,ink,material,role,low,high,pairs(cells[1:]))
        elif kind in ("turn","bore"):
            outer,_,inner=" ".join(cells).partition("|")
            seat[id]=turned(k,id,bone,ink,material,role,pairs(outer.split()),pairs(inner.split()),kind=="turn",-.012 if id.endswith("-pipe") else 0,[z+.0005 for z in seat["chanter-body"]] if id.startswith("wear-") else None)
        elif kind=="tube":
            rows=pairs(cells)
            k.limb(id,bone,SWATCH[ink],[(*p,p[-1],2) for p in rows],e=2,z=order(k,bone,[q for u,v,w,r in rows for q in ((u,v+r,w),(u,v,w-r),(u,v,w+r))],-.012 if id.endswith("-pipe") else 0),role=role,material=material,turn=False)
        elif kind=="hole":
            u,v,r=pairs(cells)[0]
            sheet(k,id,bone,ink,material,role,v-.004,v,[(u+r*math.cos(n*math.pi/6),r*math.sin(n*math.pi/6)) for n in range(12)],[None,None,seat["chanter-body"][2]+.001],d3=False)
            if k.m:
                k.cone(id,bone,SWATCH[ink],(u-.0012,v+.001-r,0),(u+.0012,v+.001-r,0),r,r,z=[0,0,0],role=role,local=True,material=material)
        else:
            a,b=pairs(cells)
            k.cone(id,bone,SWATCH[ink],a[:3],b[:3],a[3],b[3],z=order(k,bone,[(u,v+r,w) for u,v,w,r in (a,b)]),role=role,local=True,material=material)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
