"""📯️ A sousaphone lies on the floor as a big white ring with a horn at its side: a fat white coil that thins into a black tail, a small black valve cluster inside the ring, a white bell with a black mouth and a toned throat on a thick white neck."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-sousaphone"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["brass-lacquer","brass-worn","brass-patch","nickel-plate","silver-plate"]
NOTES=text("A sousaphone lies on the floor as a big white ring with a horn at its side: a fat white coil that thins into a black tail, a small black valve cluster inside the ring, a white bell with a black mouth and a toned throat on a thick white neck.","Ein Sousaphon liegt als großer weißer Ring mit einem Horn an der Seite auf dem Boden: eine dicke weiße Windung, die in einen schwarzen Schwanz ausläuft, eine kleine schwarze Ventilgruppe im Ring, ein weißer Schallbecher mit schwarzem Mund und getöntem Schlund auf einem dicken weißen Hals.")
DECISIONS=bilingual_decisions([
["Three white branches of the coil between black ferrules, black leadpipe, main slide and hairpin slides at true width, black casings with white caps and black buttons, black collar with two thumb screws, white elbow and white open flare with a black rim bead and a black inside, a dark-toned tarnished throat and a black hole; the dent as a black wedge with a crease, the soldered patch as a toned sleeve between black seams, bare brass as dark-toned bands on the shoulder bow, under the hand and round the bell rim, a white mouthpiece cup on a black shank.","Drei weiße Äste der Windung zwischen schwarzen Zwingen, Mundrohr, Hauptzug und Ventilzüge schwarz in wahrer Breite, schwarze Ventilbüchsen mit weißen Deckeln und schwarzen Knöpfen, schwarze Schelle mit zwei Flügelschrauben, weißer Bogen und weißer offener Trichter mit schwarzem Randwulst und schwarzem Inneren, dunkel getöntem angelaufenem Schlund und schwarzem Loch; die Beule als schwarzer Keil mit Falte, der gelötete Flicken als getönte Hülse zwischen schwarzen Nähten, blankes Messing als dunkel getönte Bänder am Schulterbogen, unter der Hand und um den Becherrand, weißer Mundstückkessel auf schwarzem Schaft."],
["The two fat branches stay white, the thin last turn is a black stroke riding on them; one black ferrule, the three slides become one black deck behind three black casings with their buttons, the bell inside is one black funnel with a black rim band, patch, both worn bands and the dent wedge stay.","Die beiden dicken Äste bleiben weiß, die dünne letzte Windung reitet als schwarzer Strich darauf; eine schwarze Zwinge, die drei Züge werden ein schwarzes Deck hinter drei schwarzen Büchsen mit ihren Knöpfen, das Becherinnere ist ein schwarzer Trichter mit schwarzem Randband, Flicken, beide blanken Bänder und der Beulenkeil bleiben."],
["A white ring that turns into a black tail, a white neck with a black collar, the white open bell with its black inside, one black valve block under one button bar, leadpipe and main slide as black strokes, the patch as the one tone.","Ein weißer Ring, der in einen schwarzen Schwanz übergeht, ein weißer Hals mit schwarzer Schelle, der weiße offene Becher mit schwarzem Inneren, ein schwarzer Ventilblock unter einer Knopfleiste, Mundrohr und Hauptzug als schwarze Striche, der Flicken als einziger Ton."],
["A sign: a black ring with a black neck and elbow, the white open flare with its black mouth, one black valve mass and the leadpipe as a black stroke.","Ein Zeichen: schwarzer Ring mit schwarzem Hals und Bogen, der weiße offene Trichter mit schwarzem Mund, eine schwarze Ventilmasse und das Mundrohr als schwarzer Strich."]],
["True ring of 0.72 m, tube growing from 28 to 148 mm over one and a half turns, bell of 0.66 m, true sections of all small tubing; at 1:200 leadpipe and main slide are widened to 40 mm, at 1:500 the leadpipe to 76 mm and the thin last turn to 72 mm.","Wahrer Ring von 0,72 m, Rohr wächst über anderthalb Windungen von 28 auf 148 mm, Becher 0,66 m, wahre Querschnitte aller dünnen Rohre; bei 1:200 sind Mundrohr und Hauptzug auf 40 mm verbreitert, bei 1:500 das Mundrohr auf 76 mm und die dünne letzte Windung auf 72 mm."],
["Braces, knuckles, tuning bits, valve caps below, the bore of the bell spigot; yellowed lacquer and dull nickel are not drawn.","Streben, Knie, Stimmbögen, untere Ventildeckel, die Bohrung des Becherzapfens; vergilbter Lack und stumpfes Nickel sind nicht gezeichnet."])
VOLUME_DECISIONS=DECISIONS
TUBES="""
50 branch-large-back body W 0 body -360,0,0,74 -338,8,-123,71.8 -276,16,-231,69.6 -180,24,-312,67.3
50 branch-large-front body W 0 body -180,24,-312,67.3 -63,32,-355,65.1 63,39,-355,62.9 180,46,-312,60.7 276,53,-231,58.4 338,60,-123,56.2 360,66,0,54
50 branch-middle-front body W 0 body 360,66,0,54 338,72,123,51.8 276,78,231,49.6 180,84,312,47.3 63,89,355,45.1 -63,94,355,42.9 @-.31
50 branch-middle-back body W 0 body -63,94,355,42.9 -180,99,312,40.7 -276,104,231,38.4 -338,108,123,36.2 -360,112,0,34 @-.31
50 branch-small-back body W 0 body -360,112,0,34 -338,116,-123,31.8 -276,120,-231,29.6
50 branch-small-front body W 0 body -276,120,-231,29.6 -180,123,-312,27.3 -63,126,-355,25.1 63,129,-355,22.9 180,132,-312,20.7 276,134,-231,18.4 338,136,-123,16.2 360,138,0,14
50 ferrule-large body K 3 texture 360,65,-16,57.3 360,67,16,56.7 @,.1901,.4335
50 ferrule-middle body K 3 texture -360,111,16,37.3 -360,112,-16,36.7 @,.252
50 ferrule-small body K 3 texture -282,120,-224,32.6 -270,120,-238,32 @.24,.252
50 patch body L 2 texture -222,21,-284,71.2 -185,24,-309,70.4 -146,27,-329,69.7 @.416,.1975
50 patch-seam-a body K 2 texture -230,20,-277,72.4 -222,21,-284,72.2 @.37,.198,-.06
50 patch-seam-b body K 2 texture -146,27,-329,70.7 -136,27,-333,70.5 @.37,.198
50 wear-shoulder body D 1 texture 111,87,342,47.5 38,90,358,46.2 -38,93,358,44.8 -111,96,342,43.5 @,.233,.42
50 wear-hand body D 1 texture 329,58,-146,58.2 349,62,-87,57.1 359,65,-25,55.9 @.416,.19,.433
50 neck-tube body W 0 body -360,0,-8,74 -360,2,42,75 -359,20,125,76 -355,64,208,77 -347,180,356,80 -338,297,506,82
50 ferrule-neck body K 3 texture -360,0,12,78 -360,1,42,78
50 leadpipe body K 0 body 163,254,228,8.5 255,229,200,8.5 288,213,188,8.5 292,196,184,9 262,172,181,9 165,128,170,9 141,108,158,9.5 138,90,130,9.5 150,45,75,9.5 157,30,54,9.5 158,38,36,9.5 153,66,18,9.5
50 main-slide body K 0 body 202,142,-62,15 216,170,-82,15 240,180,-88,15 296,160,-66,15 313,155,-40,15 313,155,108,15 322,152,128,15 350,141,130,15 360,138,112,15 360,138,0,14.5
50 bell-elbow bell W 0 body -190,-320,0,80 -190,-250,0,82 -190,-190,0,85 -184,-141,0,88 -165,-95,0,91 -134,-56,0,95 -95,-25,0,98 -49,-6,0,102 0,0,0,105
50 slide-1 valve-1 K 3 body 22,10,13,9.5 22,24,13,9.5 16,36,13,9.5 2,42,13,9.5 -94,42,13,9.5 -109,42,6,9.5 -109,42,-6,9.5 -94,42,-13,9.5 -52,42,-13,9.5 -38,36,-13,9.5 -30,24,-13,9.5 -30,10,-13,9.5
50 slide-2 valve-2 K 3 body 22,10,13,9.5 22,24,13,9.5 16,36,13,9.5 2,42,13,9.5 -64,42,13,9.5 -79,42,6,9.5 -79,42,-6,9.5 -64,42,-13,9.5 -52,42,-13,9.5 -38,36,-13,9.5 -30,24,-13,9.5 -30,10,-13,9.5
50 slide-3 valve-3 K 3 body 22,10,13,9.5 22,24,13,9.5 16,36,13,9.5 2,42,13,9.5 -109,42,13,9.5 -124,42,6,9.5 -124,42,-6,9.5 -109,42,-13,9.5 -52,42,-13,9.5 -38,36,-13,9.5 -30,24,-13,9.5 -30,10,-13,9.5
100 branch-large-back body W 0 body -360,0,0,74 -312,12,-180,70.7 -180,24,-312,67.3
100 branch-large-front body W 0 body -180,24,-312,67.3 0,36,-360,64 180,46,-312,60.7 312,56,-180,57.3 360,66,0,54
100 branch-middle-front body W 0 body 360,66,0,54 312,75,180,50.7 180,84,312,47.3 0,92,360,44 @-.31
100 branch-middle-back body W 0 body 0,92,360,44 -180,99,312,40.7 -312,106,180,37.3 -360,112,0,34 @-.31
100 branch-small-back body K 0 body -360,112,0,34 -312,118,-180,30.7 -180,123,-312,27.3
100 branch-small-front body K 0 body -180,123,-312,27.3 0,128,-360,24 180,132,-312,20.7 312,135,-180,17.3 360,138,0,14
100 ferrule-large body K 3 texture 359,65,-22,58.4 359,67,22,57.6 @,.1901,.4335
100 patch body L 2 texture -227,21,-280,72.3 -185,24,-309,71.4 -141,27,-331,70.6 @.4204,.1975
100 wear-shoulder body D 1 texture 123,86,338,48.7 0,92,360,46.5 -123,96,338,44.3 @,.234,.42
100 wear-hand body D 1 texture 324,58,-158,59.4 349,62,-87,58.1 360,65,-13,56.7 @.4204,.19,.433
100 neck-tube body W 0 body -360,0,-8,74 -360,4,60,75 -358,30,150,76 -353,80,230,78 -338,297,506,82
100 ferrule-neck body K 3 texture -360,0,8,79 -360,2,46,79
100 leadpipe body K 0 body 150,258,232,10 270,224,196,10 290,200,185,10 240,165,180,10 150,115,165,10 138,85,125,10 156,34,58,10 153,66,18,10
100 main-slide body K 0 body 202,142,-62,15 226,180,-88,15 300,160,-64,15 313,155,-30,15 313,155,115,15 345,144,130,15 360,138,105,15 360,138,0,15
100 bell-elbow bell W 0 body -190,-320,0,80 -190,-190,0,85 -176,-120,0,90 -134,-56,0,95 -70,-13,0,100 0,0,0,105
200 branch-large-back body W 0 body -360,0,0,74 -312,12,-180,70.7 -180,24,-312,67.3
200 branch-large-front body W 0 body -180,24,-312,67.3 0,36,-360,64 180,46,-312,60.7 312,56,-180,57.3 360,66,0,54 312,75,180,50.7 180,84,312,47.3 0,92,360,44
200 branch-small-back body K 0 body 0,92,360,47 -180,99,312,43.7 -312,106,180,40.3 -360,112,0,37 -312,118,-180,33.7 -180,123,-312,30.3
200 branch-small-front body K 0 body -180,123,-312,30.3 0,128,-360,27 180,132,-312,23.7 312,135,-180,20.3 360,138,0,17
200 patch body L 2 texture -250,19,-259,74.9 -185,24,-309,73.4 -111,29,-342,72 @.4204
200 neck-tube body W 0 body -360,0,-8,74 -359,18,120,76 -353,80,230,78 -338,297,506,82
200 leadpipe body K 0 body 150,258,232,20 280,220,192,20 140,120,170,20 156,34,58,20 153,66,18,20
200 main-slide body K 0 body 202,142,-62,20 230,184,-88,20 313,155,-55,20 313,155,125,20 360,138,125,20 360,138,0,20
200 bell-elbow bell W 0 body -190,-320,0,80 -190,-190,0,85 -150,-72,0,93 -62,-10,0,100 0,0,0,105
500 coil body K 0 body -360,0,0,74 -312,12,-180,71 -180,24,-312,67 0,36,-360,64 180,46,-312,61 312,56,-180,57 360,66,0,54 312,75,180,51 180,83,312,47 0,92,360,44 -180,99,312,41 -312,106,180,38 -359,112,19,36
500 coil-tail body K 0 body -360,112,0,36 -180,122,-312,36 180,133,-312,36 360,138,0,36
500 neck-tube body K 0 body -360,0,-8,75 -358,24,135,77 -352,90,245,79 -338,297,506,83
500 leadpipe body K 0 body 104,271,246,38 285,218,190,38 140,122,172,38 155,78,60,38
500 bell-elbow bell K 0 body -190,-320,0,82 -190,-180,0,86 -130,-52,0,95 0,0,0,105
"""
REVOLVES="""
50 casing-1 valve-1 K 3 body 0 -68,14 -62,18.5 54,18.5
50 cap-1 valve-1 W 3 texture 0 54,19.5 62,19.5 66,15
50 piston-1 piston-1 K 3 body 0 0,4.5 25,4.5 25,12.5 33,12.5
100 casing-1 valve-1 K 3 body 0 -68,18.5 64,18.5
100 piston-1 piston-1 K 3 body 0 0,5 22,5 22,13 33,13
50 casing-2 valve-2 K 3 body 0 -68,14 -62,18.5 54,18.5
50 cap-2 valve-2 W 3 texture 0 54,19.5 62,19.5 66,15
50 piston-2 piston-2 K 3 body 0 0,4.5 25,4.5 25,12.5 33,12.5
100 casing-2 valve-2 K 3 body 0 -68,18.5 64,18.5
100 piston-2 piston-2 K 3 body 0 0,5 22,5 22,13 33,13
50 casing-3 valve-3 K 3 body 0 -68,14 -62,18.5 54,18.5
50 cap-3 valve-3 W 3 texture 0 54,19.5 62,19.5 66,15
50 piston-3 piston-3 K 3 body 0 0,4.5 25,4.5 25,12.5 33,12.5
100 casing-3 valve-3 K 3 body 0 -68,18.5 64,18.5
100 piston-3 piston-3 K 3 body 0 0,5 22,5 22,13 33,13
50 bell bell W 0 body 3 0,105 70,115 130,133 185,162 230,195 268,234 298,270 322,302 340,323 350,330
50 bell-inside bell K 0 texture 2 130,129 185,158 230,191 268,230 296,264 @-.49,.67,.33
50 bell-rim bell K 0 body 8 341,329 346,334 351,335 354,331 @-.478,.7,.318
50 tarnish-throat bell D 1 texture 2 8,102 70,111 130,129 @-.492,.665,.331
50 bell-throat bell K 0 texture 0 3,100 8,100 @-.495,.66,.332
50 wear-bell-rim bell D 1 texture 2 318,300 332,317 343,328 @-.479,.684,.31
50 collar neck K 3 body 0 -15,84 -11,89 11,89 15,84
50 mouthpiece-shank mouthpiece K 4 body 0 0,6.5 34,7.5 50,11
50 mouthpiece-cup mouthpiece W 4 body 0 50,12 66,20.5 78,22.5 85,21.5
100 bell bell W 0 body 5 0,105 90,119 175,156 245,210 300,272 335,317 350,330
100 bell-inside bell K 0 texture 4 8,99 90,113 175,150 245,204 296,261 @-.49,.67,.33
100 bell-throat bell K 0 texture 0 3,97 8,97 @-.495,.66,.322
100 wear-bell-rim bell K 1 texture 3 320,302 351,336 @-.479,.684,.31
100 collar neck K 3 body 0 -15,89 15,89
100 mouthpiece mouthpiece K 4 body 0 0,10 40,10 66,21 85,22
200 bell bell W 0 body 8 0,105 150,143 270,236 350,330
200 bell-inside bell K 0 texture 6 10,96 150,134 262,220 @-.49,.67,.33
200 bell-throat bell K 0 texture 0 2,94 10,94 @-.495,.66,.322
200 collar neck K 3 body 0 -22,92 22,92
200 mouthpiece mouthpiece K 4 body 0 0,20 60,20 68,24 85,24
500 bell bell W 0 body 12 0,105 170,154 290,262 352,332
500 bell-inside bell K 0 texture 10 12,92 170,141 280,238 @-.49,.67,.33
"""
SLABS="""
100 slide-deck valve-2 K 3 body -122,22,42,10,0,58
200 valve-block valve-2 K 3 body -76,66,16,36,0,66
200 button-bar piston-2 K 3 body 0,33,0,20,0,59
500 valve-mass valve-2 K 3 body -96,96,18,44,5,73
"""
STROKES="""
50 dent-wedge body K 0 254,59,-325,12 351,68,-219,2 @.417,.1905,.434
50 dent-crease body K 0 278,83,-298,6 336,91,-235,1.5 @.418,.191,.435
50 screw-a neck K 3 0,0,84,6 0,0,112,4
50 screw-b neck K 3 0,0,-84,6 0,0,-112,4
50 shade-bell bell K 0 150,-102,-102,9 262,-162,-162,0
100 dent-wedge body K 0 241,58,-332,14 357,68,-206,0 @.421,.1905,.434
100 shade-bell bell K 0 150,-102,-102,11 262,-162,-162,0
"""
def pairs(cells):
    return [tuple(float(v)/1000 for v in cell.split(",")) for cell in cells]
def listed(table,s,count):
    for row in table.strip().splitlines():
        cells=row.split(maxsplit=count)
        if cells[0]==s:
            yield cells[1:]
def split(cells):
    """🔖️ The stations of a row and its typed places in the side elevation, the plan and the front, where it has them."""
    cells=cells.split()
    return (cells[:-1],[float(v) if v else None for v in (cells[-1][1:]+",,").split(",")[:3]]) if cells[-1][0]=="@" else (cells,(None,None,None))
def placed(k,id,bone,ink,role,points,solid,depth):
    """🧭️ One flat outline in the frame of its bone that the drawing pushes or turns, so it stands right in every view and pose."""
    if k.a:
        for view,z in zip(("elevation","front","plan"),depth):
            k.a.views[view].append({"kind":"poly","id":id,"bone":bone,"role":role,"z":round(z,5),"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],"points":[[round(v,5) for v in p] for p in points],"closed":True,"solid":solid})
def order(k,bone,points,reach):
    """🎚️ The paint order of a part typed in the frame of its bone: nearest to each view in grounded rest-pose metres."""
    world=[k.W(bone,p) for p in points]
    return tuple(max(sign*p[axis] for p in world)+reach for axis,sign in ((2,-1),(0,1),(1,1)))
def turn(k,id,bone,ink,material,role,wall,rows,near):
    """🏺️ A turned part, along and across the first axis of its bone in millimetres; with a wall it is an open shell in the body and in the drawing, so a view into its mouth orders what lies inside by depth and no lid closes it."""
    frame=k.frames[bone]
    low,high=rows[0][0],rows[-1][0]
    inner=[(u,r-wall) for u,r in rows[::-1]]
    solid=[*rows,*inner] if wall else [(low,0),*rows,(high,0)]
    if k.m:
        k.rev(id,bone,SWATCH[ink],k.W(bone,(0,0,0)),frame["u"],[*rows,*inner,rows[0]] if wall else solid,material=material,role=role)
    depth=[max(v) for v in zip(*(order(k,bone,[(u,0,0)],0) for u in (low,high)))]
    across=max(r for _,r in rows)
    depth=[d+across*math.sqrt(max(0,1-frame["u"][axis]**2)) for d,axis in zip(depth,(2,0,1))]
    for view,z in zip((0,2,1),near):
        depth[view]=depth[view] if z is None else z
    placed(k,id,bone,ink,role,solid,{"kind":"revolved","axisBone":bone,"axis":"u","axisX":0,"axisZ":0,"mirror":True},depth)
def slab(k,id,bone,ink,material,box,role):
    """🧱️ A box typed in the frame of its bone in millimetres: from u to u, centre and half thickness across v, centre and half width across w."""
    u0,u1,v,hv,w,hw=[float(n)/1000 for n in box.split(",")]
    corners=[(u,v+a*hv,w+b*hw) for u in (u0,u1) for a in (-1,1) for b in (-1,1)]
    k.limb(id,bone,SWATCH[ink],[(u0,v,w,hv,hw),(u1,v,w,hv,hw)],e=12,z=order(k,bone,corners,0),role=role,material=material)
def typed(depth,near):
    """🪜️ The paint order of a part in the elevation, the front and the plan: its typed place where the row has one, else its nearest point."""
    return tuple(depth[view] if near[place] is None else near[place] for view,place in ((0,0),(1,2),(2,1)))
def tube(k,id,bone,ink,material,path,role,near):
    """➰️ A bent tube typed in the frame of its bone in millimetres: per station u, v, w and the radius, or the half width and half height of a flat band."""
    rows=pairs(path)
    k.limb(id,bone,SWATCH[ink],[(r[0],r[1],r[2],r[3],r[-1],2) for r in rows],e=2,z=typed(order(k,bone,[r[:3] for r in rows],max(r[-1] for r in rows)),near),role=role,material=material,turn=False)
def figure(k,s):
    for id,bone,ink,slot,role,wall,rest in listed(REVOLVES,s,7):
        rest,near=split(rest)
        turn(k,id,bone,ink,M[int(slot)],role,float(wall)/1000,pairs(rest),near)
    for id,bone,ink,slot,role,path in listed(TUBES,s,6):
        path,near=split(path)
        tube(k,id,bone,ink,M[int(slot)],path,role,near)
    for id,bone,ink,slot,role,box in listed(SLABS,s,6):
        slab(k,id,bone,ink,M[int(slot)],box,role)
    for id,bone,ink,slot,ends in listed(STROKES,s,5):
        ends,near=split(ends)
        a,b=pairs(ends)
        k.cone(id,bone,SWATCH[ink],a[:3],b[:3],a[3],b[3],z=typed(order(k,bone,[a[:3],b[:3]],max(a[3],b[3])),near),local=True,material=M[int(slot)])
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
