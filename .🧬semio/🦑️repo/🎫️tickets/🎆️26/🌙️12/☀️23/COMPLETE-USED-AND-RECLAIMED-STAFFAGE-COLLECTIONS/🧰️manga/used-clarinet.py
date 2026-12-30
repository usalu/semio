"""🎶️ A used clarinet lies in five black parts with white keys in its open black double case: white plush, the recesses of its missing twin empty and toned under a hard cast shadow, the toned lid standing open behind it with the dealer's white label, the bell with its white lip rising over the rim."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-clarinet"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M={"shell":"case-ply-leatherette","scuff":"leatherette-scuffed","plush":"plush-lining","nickel":"nickel-hardware","leather":"handle-leather","tape":"cloth-tape","wood":"grenadilla","polish":"grenadilla-polished","silver":"silver-plate-worn","bare":"nickel-silver-bare","cork":"cork-greased","ebonite":"ebonite","reed":"cane-reed","pp":"pp-tube","swab":"cotton-swab","paper":"paper-label"}
NOTES=text("A used clarinet lies in five black parts with white keys in its open black double case: white plush, the recesses of its missing twin empty and toned under a hard cast shadow, the toned lid open behind it with the dealer's white label, the bell with its white lip rising over the rim.","Eine gebrauchte Klarinette liegt in fünf schwarzen Teilen mit weißen Klappen in ihrem offenen schwarzen Doppeletui: weißer Plüsch, die Mulden der fehlenden zweiten leer und getönt unter hartem Schlagschatten, dahinter der offene, innen getönte Deckel mit dem weißen Händleretikett, der Becher mit weißem Rand über der Etuikante.")
DECISIONS=bilingual_decisions([
["Black leatherette with a white light plane on the lid edges and one end, the other end toned, two glints on the lid; white bed, tone and black cast shadow only in the empty recesses of the missing A clarinet; black turned parts with black greased corks, white rings, cups and touches, white tooth marks on the beak, white bell lip and one glint; white tape on the black handle, toned ragged corners and sticker ghost, white label with pen lines.","Schwarzes Kunstleder mit weißer Lichtfläche an den Deckelkanten und einem Ende, das andere Ende getönt, zwei Glanzlichter auf dem Deckel; weißes Bett, Ton und schwarzer Schlagschatten nur in den leeren Mulden der fehlenden A-Klarinette; schwarze Drehteile mit schwarzen gefetteten Korken, weißen Ringen, Deckeln und Drückern, weiße Bissspuren auf dem Schnabel, weißer Becherrand und ein Glanzlicht; weißes Band am schwarzen Griff, getönte ausgefranste Ecken und Aufkleberschatten, weißes Etikett mit Federstrichen."],
["Three recesses instead of nine; per joint a row of two or four white cups on solid black, white ligature and barrel band, white bell lip; label, handle tape and latches stay, corks and rods merge into the black.","Drei Mulden statt neun; je Stück eine Reihe von zwei oder vier weißen Deckeln auf vollem Schwarz, weiße Blattschraube und Birnenband, weißer Becherrand; Etikett, Griffband und Schlösser bleiben, Korken und Stangen gehen im Schwarz auf."],
["An open black tray with a white floor, five black parts on it, one white line of keys on each joint, the lid a white field in a black frame, one white band on each end.","Eine offene schwarze Schale mit weißem Boden, darauf fünf schwarze Teile, eine weiße Klappenlinie auf jedem Stück, der Deckel ein weißes Feld in schwarzem Rahmen, ein weißes Band an jedem Ende."],
["A sign: a black case with a white floor and white end bands, the clarinet as two rows of black strokes on it and the bell as a black cone, behind it the black lid with a white lining field and white ends.","Ein Zeichen: schwarzes Etui mit weißem Boden und weißen Endbändern, darauf die Klarinette als zwei Reihen schwarzer Striche und der Becher als schwarzer Kegel, dahinter der schwarze Deckel mit weißem Futterfeld und weißen Enden."]],
["True case, lid angle and part lengths; the three large cups are drawn 20 mm instead of 17 mm; the tooth marks are one patch of 10 by 8 mm; at 1:500 every part is a stroke 40 mm across and 75 mm high, the bell a cone of 80 mm, the case and lid slabs of 70 and 75 mm.","Wahres Etui, wahrer Deckelwinkel und wahre Teillängen; die drei großen Deckel sind 20 statt 17 mm groß; die Bissspuren sind ein Fleck von 10 mal 8 mm; bei 1:500 ist jedes Teil ein Strich von 40 mm Breite und 75 mm Höhe, der Becher ein Kegel von 80 mm, Etui und Deckel sind Platten von 70 und 75 mm."],
["Hinges, tone holes, rods, the trill and little-finger levers, the A flat cup, thumb ring and glue strokes; the wear of the touch pieces is carried by their white.","Scharniere, Tonlöcher, Stangen, Triller- und Kleinfingerhebel, As-Deckel, Daumenring und Klebestriche; den Abrieb der Drücker trägt ihr Weiß."])
VOLUME_DECISIONS=DECISIONS
PARTS="""
50 bottom case K shell body box -212.5,212.5 0,7 -145,145
50 wall-front case K shell body box -212.5,212.5 7,62 -145,-138
50 wall-back case K shell body box -212.5,212.5 7,62 138,145
50 wall-left case K shell body box -212.5,-205.5 7,62 -138,138
50 wall-right case K shell body box 205.5,212.5 7,62 -138,138
50 end-light case W shell texture box -213.5,-212.5 9,54 -136,136
50 end-shade case L shell texture box 212.5,213.5 17,55 -137,137
50 pad case W plush texture box -205.5,205.5 7,12 -138,138
50 floor-a-lower case L plush texture box -91,201 12,13 80,130
50 floor-a-upper case L plush texture box -49,201 12,13 9,55
50 floor-a-barrel case L plush texture box -116,-62 12,13 9,39
50 bed case W plush detail top 12,34 -205.5,-138 205.5,-138 205.5,138 -205.5,138 | -203,-131 71,-131 71,-78 -203,-78 | -201,-49 84,-49 84,-134 203,-134 203,-4 -201,-4 | -91,80 201,80 201,130 -91,130 | -49,9 201,9 201,55 -49,55 | -201,52 -104,52 -104,130 -201,130 | -201,9 -129,9 -129,39 -201,39 | -116,9 -62,9 -62,39 -116,39
50 shadow-a-lower case K plush texture top 12,14 -91,80 -81,80 -81,117 201,117 201,130 -91,130
50 shadow-a-upper case K plush texture top 12,14 -49,9 -39,9 -39,43 201,43 201,55 -49,55
50 shadow-a-barrel case K plush texture top 12,14 -116,9 -106,9 -106,28 -62,28 -62,39 -116,39
50 latch-1 case W nickel detail box -140,-110 34,62 -150,-145
50 latch-2 case W nickel detail box 110,140 34,62 -150,-145
50 handle-grip case K leather body turn 157.5,5 160,8 265,8 267.5,5
50 handle-tape case W tape detail turn 182.5,9.7 234.5,9.7
50 handle-post-1 case W nickel detail box -64,-50 27,41 -167,-145
50 handle-post-2 case W nickel detail box 50,64 27,41 -167,-145
50 scuff-corner-1 case L scuff texture face -145.5,-145 -207.5,5 -168,5 -180,12 -188,10 -193,22 -201,20 -204,34 -207.5,32
50 scuff-corner-2 case L scuff texture face -145.5,-145 184,5 207.5,5 207.5,30 202,23 197,26 192,12
50 scuff-edge case W scuff texture pen -150,4,-142,4 40,4,-143,0
50 scuff-end case W scuff texture pen 209,7,-120,5 212,5,70,0
50 sticker-ghost case L scuff texture face -145.5,-145 148,28 184,24 187,48 151,52
50 sticker-scrap case W paper texture face -146,-145.5 150.5,48 151,52 167,50 163,44 155,42
50 swab case W swab detail box -190,-114 12,30 60,122
50 swab-fold case K swab texture pen -182,30,72,3.5 -126,30,108,0
50 lid-top lid K shell body box 0,425 38,45 -290,0
50 lid-rim-front lid K shell body box 0,425 0,38 -290,-283
50 lid-rim-back lid K shell body box 0,425 0,38 -7,0
50 lid-rim-left lid K shell body box 0,7 0,38 -283,-7
50 lid-rim-right lid K shell body box 418,425 0,38 -283,-7
50 lid-light-front lid W shell texture box 9,416 8,37 -291,-290 @-180,343
50 lid-light-right lid W shell texture box 425,426 8,37 -281,-9
50 lid-light-left lid W shell texture box -1,0 8,37 -281,-9
50 lid-glint-wide lid W shell texture back 45,46 120,-128 170,-128 247,-270 197,-270 @0,336
50 lid-glint-thin lid W shell texture back 45,46 190,-128 206,-128 283,-270 267,-270 @0,336
50 lid-lining lid L plush texture box 7,418 33,38 -283,-7
50 lid-shadow lid K plush texture top 31,33 7,-7 7,-283 418,-283 418,-268 21,-268 21,-7
50 lid-crease lid K plush texture pen 40,33,-95,4 235,33,-76,0
50 inventory-label lid W paper detail box 290,380 31,33 -232,-172
50 label-line-1 lid K paper texture pen 303,31,-216,4 366,31,-216,2
50 label-line-2 lid K paper texture pen 303,31,-197,4 345,31,-197,0
50 hasp-1 lid K nickel body box 76.5,98.5 0,16 -294,-290 @-179,346
50 hasp-2 lid K nickel body box 326.5,348.5 0,16 -294,-290 @-179,346
50 grease-tube cork-grease W pp detail turn 0,8 2,9.5 40,9.5
50 grease-cap cork-grease K pp body turn 40,9.8 62,9.8
50 mouthpiece-body mouthpiece K ebonite detail beak 0,-9,0,1.5,6.5 30,-1.5,0,9.5,10.5 45,0,0,12.5,12.5 72,0,0,14,14
50 bite-marks mouthpiece W ebonite texture beak 6,-4.1,0,1,4 16,1.1,0,1,4 @15.5,0
50 mouthpiece-cork mouthpiece K cork detail turn 72,10.5 89,10.5
50 ligature mouthpiece W silver detail turn 24,13.2 48,15.4
50 reed mouthpiece W reed texture box 1,58 -13.5,-10.5 -6.2,6.2
50 barrel-body barrel K wood detail turn 0,16 12,15.3 32.5,18.4 53,15.3 65,16
50 barrel-ring-1 barrel W silver texture turn 6,18.8 15,18.8
50 barrel-ring-2 barrel W silver texture turn 50,18.8 59,18.8
50 upper-cork-1 upper-joint K cork detail turn -17,10.5 0,10.5
50 upper-cork-2 upper-joint K cork detail turn 185,10.5 203,10.5
50 upper-body upper-joint K wood detail turn 0,14.25 185,14.25
50 upper-ring-1 upper-joint W silver texture disc 98,0,7.5 13,17.6
50 upper-ring-2 upper-joint W silver texture disc 122,0,7.5 13,17.6
50 upper-cup upper-joint W silver texture disc 168,0,7 13,18
50 csharp-touch upper-joint W bare detail box 136,162 3,10 11,23
50 register-cup register-key W silver texture disc -46,0,6 -1.5,4
50 register-lever register-key W silver texture box -46,36 -1.5,1.5 -3,3
50 register-touch register-key W bare texture box 26,42 -2.5,1.5 -6.5,6.5
50 a-cup a-key W silver texture disc -18,0,6.5 -4,2
50 a-lever a-key W silver texture box -18,14 -1.5,1.5 -3,3
50 a-touch a-key W silver texture box 8,24 -1.5,2.5 -6,6
50 lower-body lower-joint K wood detail turn 0,16 10,16 14,15 237,15
50 lower-ring lower-joint W silver detail turn 3,17.4 16,17.4
50 lower-cork lower-joint K cork detail turn 237,10.5 255,10.5
50 lower-ring-1 lower-joint W silver texture disc 42,0,7.5 14,18.3
50 lower-ring-2 lower-joint W silver texture disc 68,0,7.5 14,18.3
50 lower-ring-3 lower-joint W silver texture disc 94,0,7.5 14,18.3
50 cup-fsharp lower-joint W silver texture disc 159,1,10 14,20
50 cup-e lower-joint W silver texture disc 187,1,10 14,20
50 cup-f lower-joint W silver texture disc 215,1,10 14,20
50 right-touches lower-joint W bare detail box 112,142 5,13 -23,-10
50 left-touches lower-joint W bare detail box 18,46 -4,9 12,24
50 thumb-rest lower-joint W silver texture box 60,86 -18.2,-14 -6.5,6.5
50 thumb-hook lower-joint K silver detail box 80,86 -27,-18 -6.5,6.5
50 polished-wood lower-joint D polish texture box 34,58 -15.8,-12 -7,7
50 bell-body bell K wood detail turn 0,16.5 18,16 50,17.5 75,24.5 89,32.5 | 89,28.5 75,20 50,12.5 22,11 0,11 @125,95
50 bell-ring bell W silver texture turn 6,17.9 15,17.9
50 bell-lip bell W wood detail turn 88,33 102,41 | 102,33 88,27
50 bell-bore bell K wood texture bore 102.1,32 102.2,32
50 bell-glint bell W wood texture pen 80,23.5,-8,3.5 30,14.5,-6,0 @100,96
100 bottom case K shell body box -212.5,212.5 0,7 -145,145
100 wall-front case K shell body box -212.5,212.5 7,62 -145,-138
100 wall-back case K shell body box -212.5,212.5 7,62 138,145
100 wall-left case K shell body box -212.5,-205.5 7,62 -138,138
100 wall-right case K shell body box 205.5,212.5 7,62 -138,138
100 end-light case W shell texture box -213.5,-212.5 13,51 -130,130
100 end-shade case L shell texture box 212.5,213.5 22,54 -130,130
100 pad case W plush texture box -205.5,205.5 7,12 -138,138
100 floor-a case L plush texture box -80,192 12,13 22,122
100 bed case W plush texture top 12,34 -205.5,-138 205.5,-138 205.5,138 -205.5,138 | -200,-133 200,-133 200,-3 -200,-3 | -80,22 192,22 192,122 -80,122 | -200,8 -102,8 -102,122 -200,122
100 shadow-a case K plush texture top 12,16 -80,22 -58,22 -58,98 192,98 192,122 -80,122
100 latch-1 case W nickel texture box -143,-107 34,60 -150,-145
100 latch-2 case W nickel texture box 107,143 34,60 -150,-145
100 handle-grip case K leather body turn 157.5,8 267.5,8
100 handle-tape case W tape detail turn 182.5,10 234.5,10
100 handle-post-1 case K nickel body box -62,-46 26,42 -167,-145
100 handle-post-2 case K nickel body box 46,62 26,42 -167,-145
100 scuff-corner case W scuff texture face -146,-145 160,9 203,9 203,46 194,40 188,22 170,19
100 scuff-end case W scuff texture pen 205,12,-120,8 211,11,80,0
100 swab case W swab detail box -186,-108 12,30 62,116
100 lid-top lid K shell body box 0,425 38,45 -290,0
100 lid-rim-front lid K shell detail box 0,425 0,38 -290,-283
100 lid-rim-back lid K shell detail box 0,425 0,38 -7,0
100 lid-rim-left lid K shell body box 0,7 0,38 -283,-7
100 lid-rim-right lid K shell body box 418,425 0,38 -283,-7
100 lid-light-front lid W shell texture box 12,413 9,36 -291,-290 @-180,343
100 lid-light-right lid W shell texture box 425,426 9,36 -278,-12
100 lid-light-left lid W shell texture box -1,0 9,36 -278,-12
100 lid-glint lid W shell texture back 45,48 130,-128 200,-128 280,-272 210,-272 @0,336
100 lid-lining lid L plush texture box 7,418 33,38 -283,-7
100 lid-shadow lid K plush texture top 29,33 7,-7 7,-283 418,-283 418,-262 28,-262 28,-7
100 inventory-label lid W paper detail box 280,376 29,33 -228,-164
100 label-line lid K paper texture box 298,346 26,29 -206,-186
100 hasp-1 lid K nickel body box 74.5,100.5 0,16 -294,-290 @-179,346
100 hasp-2 lid K nickel body box 324.5,350.5 0,16 -294,-290 @-179,346
100 grease-tube cork-grease K pp body turn 0,9.5 62,9.5
100 mouthpiece-body mouthpiece K ebonite detail beak 0,-8,0,2,7 35,-1,0,10.5,11 72,0,0,14,14 89,0,0,12,12
100 ligature mouthpiece W silver detail turn 24,14.5 50,16.5
100 barrel-body barrel K wood detail turn 0,16.5 32.5,17.8 65,16.5
100 barrel-band barrel W silver detail turn 19,20 46,20
100 upper-body upper-joint K wood detail turn -17,11 0,11 0,14.25 185,14.25 185,11 203,11
100 upper-cup-1 upper-joint W silver texture disc 62,0,10 12,19
100 upper-cup-2 upper-joint W silver texture disc 116,0,10 12,19
100 lower-body lower-joint K wood detail turn 0,16.5 12,16.5 12,15 237,15 237,11 255,11
100 lower-cup-1 lower-joint W silver texture disc 62,0,10 12,20
100 cup-fsharp lower-joint W silver texture disc 146,0,10.5 12,20
100 cup-e lower-joint W silver texture disc 179,0,10.5 12,20
100 cup-f lower-joint W silver texture disc 212,0,10.5 12,20
100 bell-body bell K wood detail turn 0,17 20,16 55,18.5 83,29 | 83,25 55,14 0,11 @125,95
100 bell-lip bell W wood detail turn 82,30 102,41 | 102,31 82,22
100 bell-bore bell K wood texture bore 102.1,30 102.2,30
200 bottom case K shell body box -212.5,212.5 0,7 -145,145
200 wall-front case K shell texture box -212.5,212.5 7,62 -145,-138
200 wall-back case K shell texture box -212.5,212.5 7,62 138,145
200 wall-left case K shell texture box -212.5,-205.5 7,62 -138,138
200 wall-right case K shell texture box 205.5,212.5 7,62 -138,138
200 pad case W plush texture box -205.5,205.5 7,13 -138,138
200 end-band-left case W shell texture box -215.5,-212.5 15,50 -118,118
200 end-band-right case W shell texture box 212.5,215.5 15,50 -118,118
200 handle-lug case K leather body box -55,55 19,49 -175,-145
200 lid-top lid K shell body box 0,425 38,45 -290,0
200 lid-rim-front lid K shell texture box 0,425 0,38 -290,-283
200 lid-rim-back lid K shell texture box 0,425 0,38 -7,0
200 lid-rim-left lid K shell texture box 0,7 0,38 -283,-7
200 lid-rim-right lid K shell texture box 418,425 0,38 -283,-7
200 lid-lining lid W plush texture box 7,418 32,38 -283,-7
200 lid-glint lid W shell texture back 45,49 120,-125 210,-125 285,-250 195,-250 @0,336
200 mouthpiece-body mouthpiece K ebonite texture beak 0,-6,0,5,8 40,0,0,15,15 72,0,0,15,15
200 barrel-body barrel K wood texture turn 0,17 32.5,18 65,17
200 upper-body upper-joint K wood texture turn 0,15 185,15
200 upper-keys upper-joint W silver texture box 52,128 12,19 -10,10
200 lower-body lower-joint K wood texture turn 0,16 237,15.5
200 lower-keys lower-joint W silver texture box 140,224 12,19 -10,10
200 bell-body bell K wood texture turn 0,16.5 30,16 75,24.5 101,40 | 101,36.5 75,20 30,11 0,11
500 tray case K shell body box -212.5,212.5 0,70 -145,145
500 tray-light case W plush texture box -205,205 70,76 -137,106
500 end-band-left case W shell texture box -214.5,-212.5 14,56 -120,120
500 end-band-right case W shell texture box 212.5,214.5 14,56 -120,120
500 handle-lug case K leather body box -55,55 0,75 -177,-102
500 lid-slab lid K shell detail box 0,425 -30,45 -290,0
500 lid-light lid W plush texture box 24,401 -38,-30 -262,-30
500 lid-end-left lid W shell texture box -2,0 -18,33 -262,-24
500 lid-end-right lid W shell texture box 425,427 -18,33 -262,-24
500 mouthpiece-bar mouthpiece K ebonite texture box 0,89 -21,54 -20,20
500 barrel-bar barrel K wood texture box 0,65 -24,51 -20,20
500 upper-bar upper-joint K wood texture box 0,185 -21,54 -20,20
500 lower-bar lower-joint K wood texture box 0,237 -24,51 -20,20
500 bell-cone bell K wood detail turn 0,20 60,24 101,40
"""
CASE=(-.2125,.034,-.167)
def pairs(cells):
    return [tuple(float(v)/1000 for v in cell.split(",")) for cell in cells]
def round_about(ring):
    """🔄️ A closed ring in counter-clockwise order."""
    return ring if sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(ring,ring[1:]+ring[:1]))>0 else ring[::-1]
def order(k,bone,points,reach=0):
    """🎚️ Nearest point to each view in rest-pose metres; the open lid is layered by its thickness in the side elevation and in the plan, because its surfaces lean: the lining lies over the lid top, the rims over the lining."""
    seen=[k.W(bone,(p[0],p[1],-.145) if bone=="lid" else p) for p in points]
    above=[k.W(bone,(p[0],p[1],-.29) if bone=="lid" else p) for p in points]
    world=[k.W(bone,p) for p in points]
    return [max(-p[2] for p in seen)+reach,max(p[0] for p in world)+reach,max(p[1] for p in above)+reach]
def carve(k,id,bone,ink,material,role,kind,fields):
    """🧊️ One solid typed in the frame of its bone."""
    if k.m:
        k.m.put(id,bone,SWATCH[ink],kind,fields,centre=k.W(bone,(0,0,0)),rot=(("x",105),) if bone=="lid" else (),role=role,material=material)
def trace(k,id,bone,ink,role,geometry,solid,depth):
    """🖊️ The same part as an outline in the frame of its bone with its placement, in the views that have a depth."""
    if k.a:
        for view,z in ((v,d) for v,d in zip(("elevation","front","plan"),depth) if d is not None):
            k.a.views[view].append({**geometry,"id":id,"bone":bone,"role":role,"z":round(z,5),"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],"solid":solid})
def fine(ring):
    return [[round(v,5) for v in p] for p in ring]
def poly(ring):
    return {"kind":"poly","points":fine(ring),"closed":True}
def sheet(k,id,bone,ink,material,role,low,high,rings,near,only=False):
    """🍪️ An outline (u, w) with holes, pushed through along the normal of its bone; the glint on the back of the open lid is drawn in the plan only, where the front edge of the lid covers it until the lid closes."""
    outer,*holes=[round_about(r) for r in rings]
    flip=lambda ring:round_about([(w,u) for u,w in ring])
    carve(k,id,bone,ink,material,role,"extrude",{"profile":fine(flip(outer)),"plane":"zx","from":round(low,5),"to":round(high,5),**({"holes":[fine(flip(h)[::-1]) for h in holes]} if holes else {})})
    depth=order(k,bone,[(u,v,w) for u,w in outer for v in (low,high)])
    if near is not None:
        depth[0],depth[2]=near
    if only:
        depth[0]=depth[1]=None
    path=" ".join("M "+" L ".join(f"{round(u,5)} {round(w,5)}" for u,w in ring)+" Z" for ring in [outer,*(h[::-1] for h in holes)])
    trace(k,id,bone,ink,role,{"kind":"path","d":path} if holes else poly(outer),{"kind":"extruded","sweep":"v","z0":round(low,5),"z1":round(high,5)},depth)
def turned(k,id,bone,ink,material,role,outer,inner,near,solid=True):
    """🏺️ A part turned about its bone; with an inner profile it is an open shell."""
    if solid:
        loop=[*outer,*inner,outer[0]] if inner else [(outer[0][0],0),*outer,(outer[-1][0],0)]
        carve(k,id,bone,ink,material,role,"revolve",{"profile":fine(loop),"axis":[1,0,0],"origin":[0,0,0]})
    depth=order(k,bone,[(u,a*r,b*r) for u,r in outer for a,b in ((1,0),(-1,0),(0,1),(0,-1))],0 if solid else .012)
    if near is not None:
        depth[0],depth[2]=near
    trace(k,id,bone,ink,role,poly([(outer[0][0],0),*outer,(outer[-1][0],0)]),{"kind":"revolved","axisBone":bone,"axis":"u","axisX":0,"axisZ":0,"mirror":True},depth)
def figure(k,s):
    """🗂️ One row per part in millimetres: `case` rows stand in the rest pose of the room, all others in the frame of their bone (u along it, v up from the keys, w across); `@a,b` sets the paint depth of elevation and plan, on a `beak` its reach."""
    for row in PARTS.strip().splitlines():
        scale,id,bone,ink,slot,role,kind,rest=row.split(maxsplit=7)
        if scale!=s:
            continue
        cells,near,material=rest.split(),None,M[slot]
        if cells[-1][0]=="@":
            near=pairs([cells.pop()[1:]])[0]
        x,y,z=CASE if bone=="case" else (0,0,0)
        if kind=="box":
            (a,b),(c,d),(e,f)=pairs(cells)
            sheet(k,id,bone,ink,material,role,c-y,d-y,[[(a-x,e-z),(b-x,e-z),(b-x,f-z),(a-x,f-z)]],near)
        elif kind in ("top","back"):
            rings=[pairs(part.split()) for part in " ".join(cells[1:]).split("|")]
            low,high=pairs(cells[:1])[0]
            sheet(k,id,bone,ink,material,role,low-y,high-y,[[(u-x,w-z) for u,w in ring] for ring in rings],near,kind=="back")
        elif kind=="disc":
            (u,w,r),(low,high)=pairs(cells)
            sheet(k,id,bone,ink,material,role,low,high,[[(u+r*math.cos(math.tau*n/16),w+r*math.sin(math.tau*n/16)) for n in range(16)]],near)
        elif kind=="face":
            low,high=pairs(cells[:1])[0]
            ring=round_about([(u-x,v-y) for u,v in pairs(cells[1:])])
            carve(k,id,bone,ink,material,role,"extrude",{"profile":fine(ring),"plane":"xy","from":round(low-z,5),"to":round(high-z,5)})
            trace(k,id,bone,ink,role,poly(ring),{"kind":"extruded","sweep":"w","z0":low,"z1":high},order(k,bone,[(u,v,w-z) for u,v in ring for w in (low,high)]))
        elif kind in ("turn","bore"):
            outer,_,inner=" ".join(cells).partition("|")
            turned(k,id,bone,ink,material,role,pairs(outer.split()),pairs(inner.split()),near,kind=="turn")
        elif kind=="beak":
            rows=pairs(cells)
            k.limb(id,bone,SWATCH[ink],rows,e=2,z=order(k,bone,[r[:3] for r in rows],near[0] if near else max(r[4] for r in rows)),role=role,material=material)
        else:
            a,b=[(u-x,v-y,w-z,r) for u,v,w,r in pairs(cells)]
            depth=order(k,bone,[a[:3],b[:3]],max(a[3],b[3]))
            if near is not None:
                depth[0],depth[2]=near
            k.cone(id,bone,SWATCH[ink],a[:3],b[:3],a[3],b[3],z=depth,role=role,local=True,material=material)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
