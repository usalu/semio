"""📯️ A used three-part alphorn lies taken apart on two white notched bearers: long tubes bound in toned rattan with black turns between, black brass at the joints, the bare white gap of the left hand, a white tape band, the white bell hooking out of the bundle with its open black mouth and its rubbed black flower band."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-alphorn"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M={"wood":"spruce-oiled","cane":"rattan-binding","brass":"brass-tarnished","maple":"maple-turned","tape":"linen-tape","paint":"paint-worn","raw":"softwood-raw"}
NOTES=text("A used three-part alphorn lies taken apart on two white notched bearers: long tubes bound in toned rattan with black turns between, black brass at the joints, the bare white gap of the left hand, a white tape band, the white bell hooking out of the bundle with its open black mouth and its rubbed black flower band.","Ein gebrauchtes dreiteiliges Alphorn liegt zerlegt auf zwei weißen gekerbten Lagerhölzern: lange Rohre in getöntem Peddigrohr mit schwarzen Windungen dazwischen, schwarzes Messing an den Stößen, die blanke weiße Lücke der linken Hand, ein weißes Klebeband, und der weiße Becher, der mit offenem schwarzem Mund und abgeriebenem schwarzem Blumenband aus dem Bündel hakt.")
DECISIONS=bilingual_decisions([
["Toned binding over a black core, so that the core shows as turns of uneven spacing, tight at the joints and wide between; bare white grip with frayed black ends, white tape, white wood on bell and foot; black ferrules, tenons and bell mouth with one white gleam; the black flower band is rubbed through to white in its middle.","Getönte Wicklung über schwarzem Kern, der als Windungen mit ungleichem Abstand durchscheint, dicht an den Stößen und weit dazwischen; blanke weiße Griffstelle mit ausgefransten schwarzen Enden, weißes Klebeband, weißes Holz an Becher und Fuß; schwarze Zwingen, Zapfen und Bechermund mit einem weißen Glanzlicht; das schwarze Blumenband ist in der Mitte bis aufs Weiß durchgerieben."],
["One ink per tube: hand tube black with a white grip, middle tube white and bell tube toned, each with a few black turns; ferrules, mouthpiece and core merge into the black.","Eine Farbe je Rohr: Handrohr schwarz mit weißem Griff, Mittelrohr weiß und Becherrohr getönt, je mit wenigen schwarzen Windungen; Zwingen, Mundstück und Kern gehen im Schwarz auf."],
["A black hand tube with its white grip, a white middle tube with black ends, a white bell tube and bell with one black ring, one black band and the black mouth.","Ein schwarzes Handrohr mit weißem Griff, ein weißes Mittelrohr mit schwarzen Enden, ein weißes Becherrohr mit einem schwarzen Ring, einem schwarzen Band und dem schwarzen Mund am Becher."],
["A sign: three black bars on white bearers, the last one hooks and opens into a white bell.","Ein Zeichen: drei schwarze Balken auf weißen Lagern, der letzte hakt aus und öffnet sich in einen weißen Becher."]],
["True lengths, tapers, bend and bell rim; the bell lip is drawn wider inwards at 1:100 and 1:200 so that its white ring stays; at 1:500 hand and middle tube and the bearers are 75 mm wide.","Wahre Längen, Verjüngungen, Bogen und Becherrand; die Becherlippe ist bei 1:100 und 1:200 nach innen verbreitert, damit ihr weißer Ring bleibt; bei 1:500 sind Hand- und Mittelrohr und die Lagerhölzer 75 mm breit."],
["Glue seams, single canes, pencil marks and the flowers of the painted band; saw marks only at 1:50, the foot not at 1:500.","Leimfugen, einzelne Rohrfäden, Bleistiftmarken und die Blumen des gemalten Bands; Sägespuren nur bei 1:50, der Fuß nicht bei 1:500."])
VOLUME_DECISIONS=DECISIONS
DEPTH={"bearer-a":(.010,-.335,.0900),"bearer-b":(.010,.085,.0900),"hand":(-.316,.470,.1240),"mouthpiece":(-.315,.469,.1250),"middle":(-.236,.480,.1340),"bell":(-.032,.490,.1480),"foot":(-.120,.210,.1180),"bell-cup":(.2865,.657,.2000)}
INSET={"50":.0045,"100":.0085,"200":.014,"500":0}
LAP={"50":.004,"100":.008,"200":0,"500":0}
TUBES="""
50 bearer-a bearer-a W raw body notch efp -25,25 0,-10 0,390 86,390 90,386 90,358 72,340 90,322 90,299.5 60.5,270 90,240.5 90,122 48,80 90,38 90,-6 86,-10
50 bearer-b bearer-b W raw body notch efp -25,25 0,-10 0,390 86,390 90,386 90,361 69,340 90,319 90,304 56,270 90,236 90,134.2 35.8,80 90,25.8 90,-6 86,-10
50 bearer-shade-a bearer-a L raw texture notch f 25,26 0,-10 0,390 86,390 90,386 90,358 72,340 90,322 90,299.5 60.5,270 90,240.5 90,122 48,80 90,38 90,-6 86,-10
50 bearer-shade-b bearer-b L raw texture notch f 25,26 0,-10 0,390 86,390 90,386 90,361 69,340 90,319 90,304 56,270 90,236 90,134.2 35.8,80 90,25.8 90,-6 86,-10
50 bearer-ring-1 bearer-a K raw texture pen e -14,18,-10,4.5 6,74,-10,0
50 bearer-ring-2 bearer-a K raw texture pen e 6,14,-10,4 15,48,-10,0
50 bearer-ring-3 bearer-b K raw texture pen e -10,16,-10,4.5 12,76,-10,0
50 saw-1 bearer-b K raw texture pen f 26,14,148,4.5 26,72,190,0
50 saw-2 bearer-b K raw texture pen f 26,14,172,4.5 26,62,207,0
50 saw-3 bearer-b K raw texture pen f 26,14,196,4 26,44,217,0
50 hand-ferrule-mouth hand K brass body turn efp 0,16.5 30,16.7
50 hand-core-a hand K cane body turn efp 30,18.2 420,20.1
50 hand-cane-1 hand L cane texture wrap efp 38,19.0 92,19.3
50 hand-cane-2 hand L cane texture wrap efp 101,19.4 214,19.9
50 hand-cane-3 hand L cane texture wrap efp 223,20.0 318,20.4
50 hand-cane-4 hand L cane texture wrap efp 327,20.5 372,20.7
50 hand-cane-5 hand L cane texture wrap efp 381,20.8 412,20.9
50 hand-grip hand W wood body turn efp 420,17.1 520,17.7
50 hand-core-b hand K cane body turn efp 520,20.6 1120,23.7
50 hand-cane-6 hand L cane texture wrap efp 529,21.5 566,21.7
50 hand-cane-7 hand L cane texture wrap efp 575,21.7 640,22.0
50 hand-cane-8 hand L cane texture wrap efp 649,22.1 806,22.9
50 hand-cane-9 hand L cane texture wrap efp 815,22.9 948,23.6
50 hand-cane-10 hand L cane texture wrap efp 957,23.6 1040,24.0
50 hand-cane-11 hand L cane texture wrap efp 1049,24.1 1082,24.3
50 hand-cane-12 hand L cane texture wrap efp 1091,24.3 1113,24.4
50 hand-ferrule-end hand K brass body turn efp 1120,22.2 1180,22.5
50 hand-tenon hand K brass body turn efp 1180,14.8 1230,14.8 | 1230,12.6 1186,12.6 1186,0
50 fray-1 hand K cane texture pen ep 416,11,-13,4.5 456,11,-13.4,0
50 fray-2 hand K cane texture pen e 416,-5,-17,4.5 440,-5,-17,0
50 fray-3 hand K cane texture pen ep 524,14,-10,4.5 478,14,-10,0
50 fray-4 hand K cane texture pen e 524,-1,-17.5,4.5 497,-1,-17.4,0
50 fray-5 hand K cane texture pen p 416,17,5,4.5 436,17,5,0
50 fray-6 hand K cane texture pen p 524,16.5,6,4.5 500,16.5,6,0
50 hand-shadow hand K cane texture pen e 1108,-13,-20.5,5 600,-12,-18.5,0
50 mouthpiece-cup mouthpiece W maple body turn efp -55,15 -52,16 -36,16 -26,11.5 | -26,0 -49,0 -49,10 -55,10
50 mouthpiece-neck mouthpiece K maple body turn efp -27,11 -12,8.5 0,8.5
50 mouthpiece-bore mouthpiece K maple texture solid - -50,0 -50,8.6 -54.5,8.6 -54.5,9.9 -49,9.9 -49,0
50 middle-socket middle K brass body turn efp 0,23.8 50,24.2 | 50,0 45,0 45,15.6 0,15.2
50 middle-core-a middle K cane body turn efp 50,25.4 1140,33.7
50 middle-cane-1 middle L cane texture wrap efp 60,26.3 98,26.6
50 middle-cane-2 middle L cane texture wrap efp 107,26.6 168,27.1
50 middle-cane-3 middle L cane texture wrap efp 177,27.2 300,28.1
50 middle-cane-4 middle L cane texture wrap efp 309,28.2 452,29.3
50 middle-cane-5 middle L cane texture wrap efp 461,29.3 540,29.9
50 middle-cane-6 middle L cane texture wrap efp 549,30.0 590,30.3
50 middle-tape middle W tape texture wrap efp 600,31.2 670,31.7
50 middle-cane-7 middle L cane texture wrap efp 680,31.0 722,31.3
50 middle-cane-8 middle L cane texture wrap efp 731,31.4 806,31.9
50 middle-cane-9 middle L cane texture wrap efp 815,32.0 968,33.2
50 middle-cane-10 middle L cane texture wrap efp 977,33.2 1068,33.9
50 middle-cane-11 middle L cane texture wrap efp 1077,34.0 1106,34.2
50 middle-cane-12 middle L cane texture wrap efp 1115,34.3 1131,34.4
50 middle-ferrule-end middle K brass body turn efp 1140,32.2 1200,32.6
50 middle-tenon middle W brass body turn efp 1200,24.8 1250,24.8 | 1250,14 1206,14 1206,0
50 middle-bore middle K brass texture solid - 1206,0 1206,14 1249,14 1249,12.5 1207.5,12.5 1207.5,0
50 middle-bore middle K brass texture disc fp 1250,13.5 1250.4,13.5
50 tape-end middle K tape texture pen ep 604,16,-27,3.5 664,21,-24,0
50 middle-shadow middle K cane texture pen e 1128,-18,-29.5,6 690,-17,-26.5,0
50 middle-glint middle W brass texture pen ep 1150,16,-28.5,4.5 1192,16,-28.7,1
50 bell-socket bell K brass body turn efp 0,33.6 60,34.7 | 60,0 54,0 54,26 0,25
50 bell-core bell K cane body turn efp 60,36.2 636,48
50 bell-cane-1 bell L cane texture wrap efp 72,37.3 116,38.2
50 bell-cane-2 bell L cane texture wrap efp 126,38.4 190,39.7
50 bell-cane-3 bell L cane texture wrap efp 200,39.9 322,42.4
50 bell-cane-4 bell L cane texture wrap efp 332,42.6 470,45.4
50 bell-cane-5 bell L cane texture wrap efp 480,45.6 556,47.2
50 bell-cane-6 bell L cane texture wrap efp 566,47.4 604,48.1
50 bell-cane-7 bell L cane texture wrap efp 614,48.3 630,48.7
50 bend-core bell K cane body arc efp 0,60 46
50 bend-cane-1 bell L cane texture arc efp 1.4,9 49.4
50 bend-cane-2 bell L cane texture arc efp 11,22.5 49.4
50 bend-cane-3 bell L cane texture arc efp 24.5,41 49.4
50 bend-cane-4 bell L cane texture arc efp 43,52.5 49.4
50 bend-cane-5 bell L cane texture arc efp 54.5,58.6 49.4
50 bell-shadow bell K cane texture pen e 628,-40,26,7 210,-34,20,0
50 bell-glint bell W brass texture pen ep 8,17,-29.5,5 50,17,-30.5,1
50 foot foot W maple body flat efp -18,18 0,40 100,40 100,84.2 12,127 0,118
50 foot-sole foot K maple texture flat efp -18.6,18.6 0,104 13,111 100,69 100,84.2 12,127 0,118
50 foot-wear foot L maple texture flat ep -18.8,18.8 0,96 13,103 34,93 34,101 13,111 0,104
50 bell-ring bell-cup K maple body turn efp -7,49 -1,53 7,53 13,49
50 bell-cup bell-cup W wood body turn efp 0,46 80,50.5 150,60.5 200,73.5 235,90 250,100 | 250,86 235,80 200,64 150,51 80,42 40,38 0,38
50 band-throat bell-cup K paint texture turn efp 95,53.4 113,55.9
50 rubbed-strip bell-cup W wood texture veil efp 113,55.2 137,58.6
50 band-flare bell-cup K paint texture turn efp 137,59.4 150,61.3 165,65.2
50 bell-flare bell-cup W wood texture veil efp 165,64.4 200,73.5 235,90 246,97.3
50 fleck-1 bell-cup K paint texture pen p 110,50,25,6 133,53,26,0
50 fleck-2 bell-cup K paint texture pen p 140,56,-19,6 117,53,-18,0
50 fleck-3 bell-cup K paint texture pen e 110,-49,-26,6 131,-52,-28,0
50 fleck-4 bell-cup K paint texture pen p 140,30,51,6 119,28,48,0
50 cup-shadow bell-cup K wood texture tube p 14,23,39.5,1 80,25,43.5,6 150,30,52,9 200,36.5,63,8 236,45,78,1
50 cup-underside bell-cup K wood texture tube e 14,-23,39.5,1 80,-25,43.5,6 150,-30,52,9 200,-36.5,63,8 236,-45,78,1
50 bell-mouth bell-cup K wood texture solid - 34,0 34,38.5 80,42 150,51 200,64 235,80 249,85 249,82 235,77 200,61 150,48 80,39 38,35.5 38,0
50 bell-mouth bell-cup K wood texture disc efp 250,84.5 250.4,84.5
50 bell-gleam bell-cup W wood texture pen e 226,-40,58,9 160,-27,40,0
100 bearer-a bearer-a W raw body notch efp -25,25 0,-10 0,390 90,390 90,358 72,340 90,322 90,300 60,270 90,240 90,122 48,80 90,38 90,-10
100 bearer-b bearer-b W raw body notch efp -25,25 0,-10 0,390 90,390 90,361 69,340 90,319 90,304 56,270 90,236 90,134 36,80 90,26 90,-10
100 hand-core hand K cane body turn efp 0,18.2 1180,24 1180,15 1230,15
100 hand-grip hand W wood texture wrap ep 420,20.8 520,21.3
100 mouthpiece mouthpiece K maple body turn efp -55,16 -34,16 -18,10 0,10
100 middle-socket middle K brass body turn efp 0,25 50,25.4 | 50,0 45,0 45,15.6 0,15.2
100 middle-core middle K cane body turn efp 50,25.4 1140,33.5
100 middle-cane-1 middle W cane texture wrap efp 60,26.7 176,27.6
100 middle-cane-2 middle W cane texture wrap efp 198,27.8 384,29.2
100 middle-cane-3 middle W cane texture wrap efp 406,29.4 578,30.6
100 middle-tape middle W tape texture wrap efp 600,31.8 672,32.3
100 middle-cane-4 middle W cane texture wrap efp 694,31.5 872,32.8
100 middle-cane-5 middle W cane texture wrap efp 894,33 1064,34.3
100 middle-cane-6 middle W cane texture wrap efp 1086,34.4 1130,34.8
100 middle-end middle K brass body turn efp 1140,34 1200,34 1200,25 1250,25
100 bell-socket bell K brass body turn efp 0,35.5 60,36.2 | 60,0 54,0 54,26 0,25
100 bell-core bell K cane body turn efp 60,36.2 636,48
100 bell-cane-1 bell L cane texture wrap efp 72,37.9 188,40.3
100 bell-cane-2 bell L cane texture wrap efp 210,40.7 404,44.7
100 bell-cane-3 bell L cane texture wrap efp 426,45.2 588,48.5
100 bell-cane-4 bell L cane texture wrap efp 610,49 631,49.4
100 bend-core bell K cane body arc efp 0,60 46
100 bend-cane-1 bell L cane texture arc efp 3,20 50.5
100 bend-cane-2 bell L cane texture arc efp 24,43 50.5
100 bend-cane-3 bell L cane texture arc efp 47,56 50.5
100 foot foot W maple body flat efp -18,18 0,40 100,40 100,84.2 12,127 0,118
100 foot-sole foot K maple texture flat efp -19.5,19.5 0,104 12,113 100,61 100,84.2 12,127 0,118
100 bell-ring bell-cup K maple body turn efp -10,51 14,51
100 bell-cup bell-cup W wood body turn efp 0,46 80,50.5 150,60.5 205,75.5 250,100 | 250,76 205,60 150,50 80,42 0,38
100 band-throat bell-cup K paint texture turn efp 90,53.4 114,57
100 rubbed-strip bell-cup W wood texture veil efp 114,55.4 137,58.6
100 band-flare bell-cup K paint texture turn efp 137,60.3 150,62.2 172,68.5
100 bell-flare bell-cup W wood texture veil efp 172,66.5 205,75.5 242,95.6
100 cup-shadow bell-cup K wood texture tube p 24,24,41.5,1 90,26,45,8 160,31.5,54.5,12 236,45,78,1
100 cup-underside bell-cup K wood texture tube e 24,-24,41.5,1 90,-26,45,8 160,-31.5,54.5,12 236,-45,78,1
100 bell-mouth bell-cup K wood texture solid - 40,0 40,39 80,42 150,50 205,60 249,75 249,71 205,56 150,46 80,38 46,35 46,0
100 bell-mouth bell-cup K wood texture disc efp 250,75 250.6,75
200 bearer-a bearer-a W raw body notch efp -25,25 0,-10 0,390 90,390 90,-10
200 bearer-b bearer-b W raw body notch efp -25,25 0,-10 0,390 90,390 90,-10
200 hand-tube hand K cane body turn efp -55,15.5 0,17.5 120,21.5 1180,24 1180,20 1230,20
200 hand-grip hand W wood texture wrap ep 420,26.5 520,26.5
200 middle-socket middle K brass body turn efp 0,26 50,26 | 50,0 40,0 40,16 0,16
200 middle-core middle K cane body turn efp 50,26 1140,33.5
200 middle-tube middle W cane texture wrap efp 58,29 1136,36.5
200 middle-end middle K brass body turn efp 1140,34 1200,34 1200,25 1250,25
200 bell-socket bell K brass body turn efp 0,37 60,37 | 60,0 50,0 50,26 0,25
200 bell-core bell K cane body turn efp 60,37 636,48
200 bend-core bell K cane body arc efp 0,60 46
200 bell-tube bell W cane texture wrap efp 68,40 636,50
200 bend-tube bell W cane texture arc efp 0,56 51
200 foot foot K maple body flat efp -18,18 0,40 100,40 100,84.2 12,127 0,118
200 bell-ring bell-cup K maple body turn efp -20,51 20,51
200 bell-cup bell-cup W wood body turn efp 0,46 140,59 210,77 250,100 | 250,64 210,56 140,48 0,38
200 flower-band bell-cup K paint texture turn efp 92,58 140,63 162,69
200 bell-flare bell-cup W wood texture veil efp 162,65 210,77 236,92
200 bell-mouth bell-cup K wood texture solid - 40,0 40,41 140,48 210,56 249,63 249,57 210,50 140,42 50,36 50,0
200 bell-mouth bell-cup K wood texture disc efp 250,63 251,63
500 bearer-a bearer-a W raw body notch efp -37.5,37.5 0,-10 0,390 90,390 90,-10
500 bearer-b bearer-b W raw body notch efp -37.5,37.5 0,-10 0,390 90,390 90,-10
500 hand-tube hand K cane body tube efp -55,23,0,37.5 1230,0,0,37.5
500 middle-tube middle K cane body turn efp 0,37.5 1250,37.5
500 bell-tube bell K cane body turn efp 0,41 636,48
500 bend-tube bell K cane body arc efp 0,60 48
500 bell-cup bell-cup W wood body turn efp 0,48 170,64 250,100 | 250,74 170,44 30,30 30,0
"""
def pairs(cells):
    return [tuple(float(v)/1000 for v in cell.split(",")) for cell in cells]
def fine(rows):
    return [[round(v,5) for v in row] for row in rows]
def ring_about(ring):
    """🔄️ A closed ring in counter-clockwise order."""
    return ring if sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(ring,ring[1:]+ring[:1]))>0 else ring[::-1]
def bend(degrees):
    """🌙️ A point of the centre line of the 300 mm bend and its place on the bell bone."""
    f=math.radians(degrees)
    return (.636+.3*math.sin(f),0,-.3*(1-math.cos(f)))
def trace(k,id,bone,ink,role,points,solid,depth):
    """🖊️ One outline in the frame of its bone that the drawing pushes or turns, so it stands right in every view and pose."""
    for view,z in depth.items():
        k.a.views[view].append({"kind":"poly","id":id,"bone":bone,"role":role,"z":z,"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],"points":fine(points),"closed":True,"solid":solid})
def figure(k,s):
    """🗂️ One row per part in millimetres of the frame of its bone (u towards the bell, v up, w left). From ahead the later row of a tube covers the earlier one, from above the earlier one the later, as the raised hand end does; a `wrap` lies on a black core and carries the contour in the drawing, where neighbours close up to one pen line; a `veil` is the drawing of a stretch of the bell that hides the far side of the ring before it."""
    for rank,row in enumerate(TUBES.strip().splitlines()):
        scale,id,bone,ink,slot,role,kind,views,rest=row.split(maxsplit=8)
        if scale!=s:
            continue
        outer,_,inner=rest.partition("|")
        cells=outer.split()
        material=M[slot]
        steps={"elevation":rank,"front":rank,"plan":(rank-400 if bone=="bell-cup" else -300-rank) if role=="body" else 300-rank if kind in ("wrap","arc") else 300+rank}
        names=[v for v,c in zip(("elevation","front","plan"),"efp") if c in views]
        depth={v:round(DEPTH[bone][("elevation","front","plan").index(v)]+steps[v]*1e-5,6) for v in names}
        order=tuple(depth.get(v) for v in ("elevation","front","plan"))
        if kind in ("notch","flat"):
            (low,high),*ring=pairs(cells)
            ring=ring_about(ring)
            if k.m:
                k.m.put(id,bone,SWATCH[ink],"extrude",{"profile":fine(ring if kind=="notch" else ring_about([(w,u) for u,w in ring])),"plane":"yz" if kind=="notch" else "zx","from":low,"to":high},centre=k.W(bone,(0,0,0)),role=role,material=material)
            if k.a:
                trace(k,id,bone,ink,role,ring,{"kind":"extruded","sweep":"u" if kind=="notch" else "v","z0":low,"z1":high},depth)
        elif kind in ("turn","wrap","veil","solid","disc"):
            rows=pairs(cells)
            loop=rows if kind=="solid" else [*rows,*pairs(inner.split())] if inner else [(rows[0][0],0),*rows,(rows[-1][0],0)]
            if k.m and kind not in ("disc","veil"):
                k.rev(id,bone,SWATCH[ink],k.W(bone,(0,0,0)),k.frames[bone]["u"],[*loop,loop[0]] if inner or kind=="solid" else loop,material=material,role=role)
            if k.a and kind!="solid":
                if kind=="veil":
                    rows=[(u,r-INSET[s]) for u,r in rows]
                if kind=="wrap":
                    role="body"
                    rows=[(rows[0][0]-LAP[s],rows[0][1]),*rows[1:-1],(rows[-1][0]+LAP[s],rows[-1][1])]
                trace(k,id,bone,ink,role,[(rows[0][0],0),*rows,(rows[-1][0],0)],{"kind":"revolved","axisBone":bone,"axis":"u","axisX":0,"axisZ":0,"mirror":True},depth)
        elif kind=="arc":
            a,b=(float(v) for v in cells[0].split(","))
            r=float(cells[1])/1000
            if k.m:
                hoop=[(round(r*math.sin(math.tau*i/16),5),round(.3+r*math.cos(math.tau*i/16),5)) for i in range(16)]
                k.m.put(id,bone,SWATCH[ink],"revolve",{"profile":fine([*hoop,hoop[0]]),"axis":[0,-1,0],"origin":[0,0,0],"sweepRad":round(math.radians(b-a),5)},centre=k.W(bone,(.636,0,-.3)),rot=(("y",b-90),),role=role,material=material)
                continue
            if role=="texture":
                a,b,role=a-math.degrees(LAP[s]/.3),b+math.degrees(LAP[s]/.3),"body"
            n=max(2,round((b-a)/10))
            k.limb(id,bone,SWATCH[ink],[(*bend(a+(b-a)*i/n),r,r,2) for i in range(n+1)],e=2,z=order,role=role,material=material,turn=False)
        elif kind=="tube":
            k.limb(id,bone,SWATCH[ink],[(*p,p[-1],2) for p in pairs(cells)],e=2,z=order,role=role,material=material,turn=False)
        else:
            a,b=pairs(cells)
            k.cone(id,bone,SWATCH[ink],a[:3],b[:3],a[3],b[3],z=order,role=role,local=True,material=material)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
