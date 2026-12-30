"""🎷️ A white alto saxophone leans on a thin black stand before its toned case: the slim cone, the tight bow, the open bell with a black inside, black cups with white pearls down the front and a white guard with two black windows."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-saxophone"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["brass-lacquer","brass-worn","nickel-plate","pearl","ebonite","cork","nylon-strap","neoprene-pad","steel-black","foam-rubber","case-ply-tolex","tolex-worn","foam-plush","nickel-steel","handle-pvc"]
NOTES=text("A white alto saxophone leans on a thin black stand before its closed, toned case: slim cone, tight bow, open bell with a black inside, black cups with white pearls, a white guard with two black windows, the black mouthpiece on the swung neck.","Ein weißes Altsaxophon lehnt auf einem dünnen schwarzen Ständer vor seinem geschlossenen, getönten Koffer: schlanker Konus, enger Bogen, offener Becher mit schwarzem Inneren, schwarze Deckel mit weißen Perlen, ein weißer Schutzkorb mit zwei schwarzen Fenstern, das schwarze Mundstück am geschwungenen S-Bogen.")
DECISIONS=bilingual_decisions([
["White tubes parted by black seam rings, the hollow bell with a black inside and floor, six black cups with white pearls on their own keys, black hinge rod, brace, thumb hook and side plates, a white guard with two black windows, black mouthpiece with a white ligature, bare brass as three toned bands; the stand, strap and pad are black strokes at true section; the hollow case is the dark tone with black shadow sides and seam, white latches, a pale sticker ghost and a scuffed edge, plush as the light tone.","Weiße Rohre, durch schwarze Nahtringe getrennt, der hohle Becher mit schwarzem Inneren und Boden, sechs schwarze Deckel mit weißen Perlen auf eigenen Klappen, schwarze Achse, Strebe, Daumenhaken und Seitenplatten, ein weißer Schutzkorb mit zwei schwarzen Fenstern, schwarzes Mundstück mit weißer Blattschraube, blankes Messing als drei getönte Bänder; Ständer, Gurt und Polster sind schwarze Striche im wahren Querschnitt; der hohle Koffer trägt den dunklen Ton mit schwarzen Schattenseiten und Fuge, weißen Schlössern, hellem Aufkleberschatten und Scheuerkante, Plüsch im hellen Ton."],
["White cone, bow and hollow bell with one black seam each, six black cups on the body, the guard with its two windows, black mouthpiece, two toned wear bands; black stand and strap; the hollow toned case with shadow sides, latches and sticker ghost.","Weißer Konus, Bogen und hohler Becher mit je einer schwarzen Naht, sechs schwarze Deckel am Korpus, der Schutzkorb mit zwei Fenstern, schwarzes Mundstück, zwei getönte Scheuerbänder; schwarzer Ständer und Gurt; der hohle getönte Koffer mit Schattenseiten, Schlössern und Aufkleberschatten."],
["A black J at true width with the white hollow bell, black neck with mouthpiece, strap and stand as black strokes, the hollow white case with a black shadow end under the seam and the lid top as the one tone.","Ein schwarzes J in wahrer Breite mit weißem hohlem Becher, schwarzer S-Bogen mit Mundstück, Gurt und Ständer als schwarze Striche, der hohle weiße Koffer mit schwarzer Schattenstirn unter der Fuge und dem Deckelspiegel als dem einen Ton."],
["A black J with its bell on a black tripod sign before the white case, parted from its lid by one black line.","Ein schwarzes J mit Becher auf einem schwarzen Dreibeinzeichen vor dem weißen Koffer, vom Deckel durch eine schwarze Linie getrennt."]],
["True height, lean, bow, bell flare, tube sections and case outline.","Wahre Höhe, Neigung, Bogen, Becherweite, Rohrquerschnitte und Kofferumriss."],
["Tone-hole chimneys, posts, springs, octave touch, table keys, reed, hinges and latch rust.","Tonlochkamine, Säulchen, Federn, Oktavdrücker, Tischklappen, Blatt, Scharniere und Rost an den Schlössern."])
VOLUME_DECISIONS=DECISIONS
OUTER={
"50":[(-383,83),(208,83),(247,99),(263,138),(263,286),(237,350),(173,376),(-378,376),(-410,363),(-423,331),(-423,123),(-411,95)],
"100":[(-383,83),(208,83),(263,138),(263,286),(237,350),(173,376),(-378,376),(-423,331),(-423,123)],
"200":[(-395,83),(224,83),(263,122),(263,312),(199,376),(-391,376),(-423,344),(-423,111)],
"500":[(-423,83),(263,83),(263,286),(173,376),(-423,376)]}
INNER={
"50":[(-383,95),(208,95),(239,108),(251,138),(251,286),(228,341),(173,364),(-378,364),(-401,354),(-411,331),(-411,123),(-403,103)],
"100":[(-378,95),(203,95),(251,143),(251,281),(228,341),(168,364),(-373,364),(-411,326),(-411,128)],
"200":[(-389,97),(218,97),(249,128),(249,306),(193,362),(-385,362),(-409,338),(-409,117)]}
def box(x0,z0,x1,z1):
    return [(x0,z0),(x1,z0),(x1,z1),(x0,z1)]
EXTRUSIONS=[
("50/100","case-floor","case","D",10,"body",(0,6),"inner",None),
("50/100","case-wall","case","D",10,"body",(0,89),"outer","inner"),
("50/100","case-valance","case","K",13,"body",(89,95),"outer","inner"),
("50/100","case-bed","case","L",12,"body",(6,20),"inner",None),
("50/100","lid-wall","lid","D",10,"body",(95,158),"outer","inner"),
("50/100","lid-top","lid","D",10,"body",(152,158),"inner",None),
("50/100","lid-pad","lid","L",12,"body",(144,152),"inner",None),
("200","case-floor","case","W",10,"body",(0,8),"inner",None),
("200","case-wall","case","W",10,"body",(0,95),"outer","inner"),
("200","case-bed","case","W",12,"body",(8,24),"inner",None),
("200","lid-wall","lid","W",10,"body",(95,158),"outer","inner"),
("200","lid-top","lid","D",10,"body",(150,158),"inner",None),
("200","lid-pad","lid","W",12,"body",(140,150),"inner",None),
("50","case-shade-left","case","K",10,"texture",(0,95),box(-378,376,173,378),None),
("50","case-shade-ahead","case","K",10,"texture",(0,95),box(263,138,265,286),None),
("50","lid-shade-left","lid","K",10,"texture",(95,158),box(-378,376,173,378),None),
("50","lid-shade-ahead","lid","K",10,"texture",(95,158),box(263,138,265,286),None),
("100","case-shade-left","case","K",10,"texture",(0,95),box(-378,376,173,379),None),
("100","case-shade-ahead","case","K",10,"texture",(0,95),box(263,138,266,286),None),
("100","lid-shade-left","lid","K",10,"texture",(95,158),box(-378,376,173,379),None),
("100","lid-shade-ahead","lid","K",10,"texture",(95,158),box(263,138,266,286),None),
("50","sticker-ghost","lid","L",11,"texture",(158,159.5),box(-149,185,-40,260),None),
("100","sticker-ghost","lid","L",11,"texture",(158,161),box(-152,182,-38,262),None),
("50","scuff-edge","case","L",11,"texture",(0,22),box(34,81.5,171,83),None),
("50","latch-a","case","W",13,"body",(64,95),box(-289,80,-255,83),None),
("50","latch-b","case","W",13,"body",(64,95),box(93,80,127,83),None),
("100","latch-a","case","W",13,"body",(58,95),box(-292,79,-252,83),None),
("100","latch-b","case","W",13,"body",(58,95),box(90,79,130,83),None),
("200","case-shade-ahead","case","K",10,"texture",(0,95),box(263,122,271,312),None),
("200","handle","case","K",14,"body",(60,84),box(-146,45,-14,83),None),
("500","case","case","W",10,"body",(0,95),"outer",None),
("500","lid","lid","W",10,"body",(95,158),"outer",None)]
REVOLVES=[
("50","bell","bell","W",0,"body",3,"0,34 60,36.2 120,38.8 180,42 235,46.3 270,50.5 295,55 312,59 322,61.2 325,61.5"),
("50","bell-inside","bell","K",0,"texture",3,"14,30 60,32.2 120,34.8 180,38 235,42.3 270,46.5 295,51 314,55.5"),
("50","wear-bell","bell","D",1,"texture",1.5,"262,50.6 285,54.3 302,57.9"),
("100","bell","bell","W",0,"body",4,"0,34 120,39 235,46.5 295,55 325,61.5"),
("100","bell-inside","bell","K",0,"texture",4,"16,29 120,34 235,41.5 310,53"),
("100","wear-bell","bell","D",1,"texture",2,"240,48.5 285,55 304,59"),
("200","bell","bell","W",0,"body",6,"0,34 235,47 325,61.5"),
("200","bell-inside","bell","K",0,"texture",4,"20,27 235,40 305,48")]
KEYS=[("b",435,10,14.8,5),("a",400,11.5,16,6),("g",355,13,17.6,6.5),("f",235,15.5,21.8,7.5),("e",190,16.5,23.4,8),("d",140,17.5,25.1,8.5)]
CUPS=[("b",435,11,14.8),("a",400,12,16),("g",355,13,17.6),("f",235,15.5,21.8),("e",190,16.5,23.4),("d",140,17.5,25.1)]
TUBES=[
("50","body","sax","W",0,"body","0,0,0,30 505,0,0,12.4"),
("50","socket","sax","K",0,"body","505,0,0,15 520,0,0,15"),
("50","bow","sax","W",0,"body","8,0,0,30 0,0,0,30 -26,-7,0,30.7 -45,-26,0,31.3 -52,-52,0,32 -45,-78,0,32.7 -26,-97,0,33.3 0,-104,0,34 8,-105,0,34"),
("50","seam-body","sax","K",0,"body","-4,0,0,31.5 6,0,0,31.5"),
("50","seam-bell","sax","K",0,"body","-4,-104.5,0,35.5 6,-105.5,0,35.5"),
("50","hinge-rod","sax","K",2,"body","120,-14,-29,3.5 455,-14,-17,3.5"),
("50","low-c","sax","K",2,"body","-44,-66,-32,18 -44,-66,-43,18"),
("50","brace","sax","K",0,"body","215,-21,0,4 215,-93,0,4"),
("50","strap-ring","sax","K",0,"body","265,19,0,4 265,31,0,4"),
("50","wear-thumb","sax","D",1,"texture","132,0,0,26.9 172,0,0,25.5"),
("50","wear-bow","sax","D",1,"texture","-45,-26,0,32.8 -52,-52,0,33.5 -45,-78,0,34.2"),
("50","bell-floor","bell","K",0,"texture","10,0,0,31 14,0,0,31"),
("50","low-b","bell","K",2,"body","92,0,-37,19 92,0,-62.5,19"),
("50","low-b-flat","bell","K",2,"body","153,0,-40,19 153,0,-62.5,19"),
("50","neck","neck","W",0,"body","0,0,0,12.2 14,0,0,11.7 35.2,3.7,0,11 53.9,14.5,0,10.3 67.7,31,0,9.6 75.1,51.2,0,8.9 84,102,0,7.2"),
("50","octave-lever","octave-key@neck","K",2,"body","18,-16,0,3.5 63,3,0,3.5 84,36,0,3.5"),
("50","mouthpiece","mouthpiece","K",4,"body","0,0,0,13 40,0,0,12.8 52,0,0,11.8 75,0,0,8.5 92,0,0,4"),
("50","ligature","mouthpiece","W",2,"texture","22,0,0,14.3 38,0,0,14.3"),
("50","hook","strap","K",6,"body","0,0,0,5 12,0,0,5"),
("50","cord-right","strap","K",6,"body","8,0,0,3 400,0,-58,3"),
("50","cord-left","strap","K",6,"body","8,0,0,3 400,0,58,3"),
("50","neck-pad","strap","K",7,"body","395,0,-60,8 440,0,-45,8 460,0,0,8 440,0,45,8 395,0,60,8"),
("50","hub","stand","K",8,"body","0,78,0,14 0,122,0,14"),
("50","column","stand","K",8,"body","0,122,0,9 0,415,0,9"),
("50","leg-ahead","stand","K",8,"body","0,100,0,8 138,17,0,8 150,12.5,0,12.5"),
("50","leg-left","stand","K",8,"body","0,100,0,8 -252,18,140,8 -270,12.5,150,12.5"),
("50","leg-right","stand","K",8,"body","0,100,0,8 -252,18,-140,8 -270,12.5,-150,12.5"),
("50","yoke-bar","stand","K",8,"body","0,408,-62,7 0,408,62,7"),
("50","prong-left","stand","K",9,"body","0,408,62,6 -48,408,62,6 -52,408,62,10 -112,408,62,10"),
("50","prong-right","stand","K",9,"body","0,408,-62,6 -48,408,-62,6 -52,408,-62,10 -112,408,-62,10"),
("50","cradle-arm","stand","K",8,"body","0,100,0,7 -196,104,0,7"),
("50","grip","case@floor","K",14,"body","-146,72,55,8 -14,72,55,8"),
("50","grip-post-a","case@floor","K",14,"body","-146,72,55,6 -146,72,83,6"),
("50","grip-post-b","case@floor","K",14,"body","-14,72,55,6 -14,72,83,6"),
("100","body","sax","W",0,"body","0,0,0,30 502,0,0,13"),
("100","socket","sax","K",0,"body","502,0,0,16 522,0,0,16"),
("100","bow","sax","W",0,"body","16,0,0,30 0,0,0,30 -37,-15,0,31 -52,-52,0,32 -37,-89,0,33 0,-104,0,34"),
("100","seam-body","sax","K",0,"body","-10,0,0,32 10,0,0,32"),
("100","seam-bell","sax","K",0,"body","-10,-103,0,36 10,-106,0,36"),
("100","low-c","sax","K",2,"body","-44,-66,-32,19 -44,-66,-46,19"),
("100","wear-bow","sax","D",1,"texture","-37,-15,0,33 -52,-52,0,34 -37,-89,0,35"),
("100","bell-floor","bell","K",0,"texture","10,0,0,30 16,0,0,30"),
("100","low-b","bell","K",2,"body","92,0,-37,20 92,0,-65,20"),
("100","low-b-flat","bell","K",2,"body","153,0,-40,20 153,0,-65,20"),
("100","neck","neck","W",0,"body","0,0,0,12.2 14,0,0,11.7 45,8,0,10.6 70,36,0,9.3 84,102,0,7.3"),
("100","mouthpiece","mouthpiece","K",4,"body","0,0,0,13 45,0,0,12.5 92,0,0,4"),
("100","cord-right","strap","K",6,"body","4,0,0,3 400,0,-58,3"),
("100","cord-left","strap","K",6,"body","4,0,0,3 400,0,58,3"),
("100","neck-pad","strap","K",7,"body","395,0,-60,9 455,0,0,9 395,0,60,9"),
("100","hub","stand","K",8,"body","0,78,0,14 0,122,0,14"),
("100","column","stand","K",8,"body","0,122,0,9 0,415,0,9"),
("100","leg-ahead","stand","K",8,"body","0,100,0,8 150,10,0,10"),
("100","leg-left","stand","K",8,"body","0,100,0,8 -270,10,150,10"),
("100","leg-right","stand","K",8,"body","0,100,0,8 -270,10,-150,10"),
("100","yoke-bar","stand","K",8,"body","0,408,-62,7 0,408,62,7"),
("100","prong-left","stand","K",9,"body","0,408,62,8 -112,408,62,8"),
("100","prong-right","stand","K",9,"body","0,408,-62,8 -112,408,-62,8"),
("100","cradle-arm","stand","K",8,"body","0,100,0,7 -196,104,0,7"),
("100","grip","case@floor","K",14,"body","-146,72,53,10 -14,72,53,10"),
("100","grip-post-a","case@floor","K",14,"body","-146,72,53,10 -146,72,83,10"),
("100","grip-post-b","case@floor","K",14,"body","-14,72,53,10 -14,72,83,10"),
("200","body","sax","K",0,"body","0,0,0,30 520,0,0,14"),
("200","bow","sax","K",0,"body","18,0,0,30 0,0,0,30 -36,-16,0,31 -52,-52,0,32 -36,-88,0,33 0,-104,0,34"),
("200","bell-floor","bell","K",0,"texture","10,0,0,28 20,0,0,28"),
("200","neck","neck","K",0,"body","0,0,0,13 14,0,0,12 53,14,0,11 75,51,0,10 84,102,0,10"),
("200","mouthpiece","neck@mouthpiece","K",4,"body","0,0,0,13 92,0,0,5"),
("200","cord","strap","K",6,"body","4,0,0,4 400,0,0,4"),
("200","neck-pad","strap","K",7,"body","410,0,-62,10 410,0,62,10"),
("200","column","stand","K",8,"body","0,100,0,9 0,415,0,9"),
("200","leg-ahead","stand","K",8,"body","0,100,0,8 150,8,0,8"),
("200","leg-left","stand","K",8,"body","0,100,0,8 -270,8,150,8"),
("200","leg-right","stand","K",8,"body","0,100,0,8 -270,8,-150,8"),
("200","yoke-bar","stand","K",8,"body","0,408,-62,7 0,408,62,7"),
("200","cradle-arm","stand","K",8,"body","0,100,0,8 -196,116,0,10"),
("500","body","sax","K",0,"body","0,0,0,31 520,0,0,16"),
("500","bow","sax","K",0,"body","6,0,0,31 -40,-20,0,32 -40,-84,0,34 6,-105,0,35"),
("500","bell","sax@bell","K",0,"body","0,0,0,35 235,0,0,47 325,0,0,62"),
("500","neck","neck","K",0,"body","0,0,0,14 14,0,0,13 60,20,0,12 84,102,0,12"),
("500","mouthpiece","neck@mouthpiece","K",4,"body","0,0,0,13 92,0,0,7"),
("500","strap","strap","K",6,"body","4,0,0,5 440,0,0,5"),
("500","column","stand","K",8,"body","0,100,0,9 0,415,0,9"),
("500","leg-ahead","stand","K",8,"body","0,100,0,8 150,8,0,8"),
("500","leg-left","stand","K",8,"body","0,100,0,8 -270,8,150,8"),
("500","leg-right","stand","K",8,"body","0,100,0,8 -270,8,-150,8"),
("500","yoke-bar","stand","K",8,"body","0,408,-62,7 0,408,62,7"),
("500","cradle-arm","stand","K",8,"body","0,100,0,8 -196,116,0,10")]
SLABS=[
("50","guard","bell","W",2,"body","60,185,0,30,-59,1.5"),
("50","palm-plate","sax","K",2,"body","385,430,6,9,22,2"),
("50","side-plate","sax","K",2,"body","250,305,-4,8,-28,2"),
("50","cradle-pad","stand","K",9,"body","-218,-174,121,9,0,22"),
("100","guard","bell","W",2,"body","58,187,0,31,-61,2"),
("100","cradle-pad","stand","K",9,"body","-220,-172,120,10,0,22")]
STROKES=[
("50","bell-shade","bell","K",0,"30,-35,0,5 235,-47,0,0"),
("50","thumb-hook","sax","K",0,"150,24,0,5 168,44,0,2"),
("50","column-chip","stand","W",8,"0,250,-9.5,4 0,300,-9.5,0"),
("100","bell-shade","bell","K",0,"40,-36,0,10 230,-46,0,0")]
RIDES={"wear-bell":"bell","wear-thumb":"body","wear-bow":"bow"}
INSET={"50":7,"100":12}
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def pairs(cells):
    return [tuple(float(v)/1000 for v in cell.split(",")) for cell in cells]
def listed(table,s):
    return [row[1:] for row in table if s in row[0].split("/")]
def framed(k,name,points):
    """🧭️ A part bound to one bone and typed in the frame of another, written `bone@frame`: its stations in the frame of the bone it moves with."""
    bone,_,frame=name.partition("@")
    return bone,[(*k.local(bone,k.W(frame,p[:3])),*p[3:]) for p in points] if frame else points
def rank(k,id,depth):
    """🪜️ The paint order of a part; a trace of use rides one millimetre above the part that carries it, so the host never covers it."""
    k.ranks=getattr(k,"ranks",{})
    k.ranks[id]=tuple(d+0.001 for d in k.ranks[RIDES[id]]) if id in RIDES else tuple(depth)
    return k.ranks[id]
def placed(k,id,bone,ink,role,points,solid,depth,hole=None):
    """📌️ One flat outline in the frame of its bone that the drawing pushes or turns, so it stands right in every view and pose; a wall is one outline that runs round the outside, crosses once and runs back round the inside, so it is a ring seen along its push and a closed side seen across it."""
    if k.a:
        ring=[*points,points[0],hole[0],*hole[:0:-1],hole[0]] if hole else points
        for view,z in zip(("elevation","front","plan"),rank(k,id,depth)):
            k.a.views[view].append({"kind":"poly","id":id,"bone":bone,"role":role,"z":round(z,5),"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],"points":[[round(v,5) for v in p] for p in ring],"closed":True,"solid":solid})
def order(k,bone,points,reach):
    """🎚️ The paint order of a part typed in the frame of its bone: nearest to each view in grounded rest-pose metres."""
    world=[k.W(bone,p) for p in points]
    return tuple(max(sign*p[axis] for p in world)+reach for axis,sign in ((2,-1),(0,1),(1,1)))
def push(k,id,bone,ink,material,role,span,points,hole):
    """🔪️ A sharp plan outline (x, z) in millimetres of the rest pose between two heights, with a hole for a wall."""
    a,b=(v/1000 for v in span)
    points,hole=([(x/1000,z/1000) for x,z in ring] if ring else None for ring in (points,hole))
    corners=[(x,h,z) for x,z in points for h in (a,b)]
    depth=[max(-c[2] for c in corners),max(c[0] for c in corners),max(c[1] for c in corners)]
    turned=lambda ring:clockwise([(z,x) for x,z in ring])
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],"top",turned(points),a,b,material=material,role=role,**({"holes":[turned(hole)]} if hole else {}))
    flat=lambda ring:[tuple(k.local(bone,(x,a,z))[::2]) for x,z in ring]
    ends=sorted(k.local(bone,(0,h,0))[1] for h in (a,b))
    placed(k,id,bone,ink,role,flat(points),{"kind":"extruded","sweep":"v","z0":ends[0],"z1":ends[1]},depth,flat(hole) if hole else None)
def turn(k,id,bone,ink,material,role,wall,rows,inset):
    """🏺️ A turned part along and across the first axis of its bone in millimetres: an open shell with a wall, in the body and in the drawing; a trace of use stands proud in the body and is drawn inside the contour of its host by `inset`."""
    frame=k.frames[bone]
    shell=lambda cut:[*((u,r-cut) for u,r in rows),*((u,r-cut-wall) for u,r in rows[::-1])]
    if k.m:
        k.rev(id,bone,SWATCH[ink],k.W(bone,(0,0,0)),frame["u"],[*shell(0),rows[0]],material=material,role=role)
    depth=[max(v) for v in zip(*(order(k,bone,[(u,0,0)],0) for u in (rows[0][0],rows[-1][0])))]
    across=max(r for _,r in rows)
    depth=[d+across*math.sqrt(max(0,1-frame["u"][axis]**2)) for d,axis in zip(depth,(2,0,1))]
    placed(k,id,bone,ink,role,shell(inset),{"kind":"revolved","axisBone":bone,"axis":"u","axisX":0,"axisZ":0,"mirror":True},depth)
def slab(k,id,bone,ink,material,box,role):
    """🧱️ A box typed in the frame of its bone in millimetres: from u to u, centre and half thickness across v, centre and half width across w."""
    u0,u1,v,hv,w,hw=[float(n)/1000 for n in box.split(",")]
    corners=[(u,v+a*hv,w+b*hw) for u in (u0,u1) for a in (-1,1) for b in (-1,1)]
    k.limb(id,bone,SWATCH[ink],[(u0,v,w,hv,hw),(u1,v,w,hv,hw)],e=12,z=order(k,bone,corners,0),role=role,material=material)
def tube(k,id,name,ink,material,path,role,inset=0):
    """➰️ A round tube in millimetres: per station u, v, w and the radius; a trace of use stands proud in the body and is drawn inside the contour of its host by `inset`."""
    bone,rows=framed(k,name,pairs(path.split()))
    round_=lambda cut:[(r[0],r[1],r[2],r[3]-cut,r[3]-cut,2) for r in rows]
    z=rank(k,id,order(k,bone,[r[:3] for r in rows],max(r[3] for r in rows)))
    k.limb(id,bone,SWATCH[ink],round_(0),e=2,z=None if inset else z,role=role,material=material,turn=False)
    if inset:
        k.limb(id,bone,SWATCH[ink],round_(inset),e=2,z=z,role=role,material=material,turn=False,d3=False)
def figure(k,s):
    for id,bone,ink,slot,role,span,points,hole in listed(EXTRUSIONS,s):
        push(k,id,bone,ink,M[slot],role,span,OUTER[s] if points=="outer" else INNER[s] if points=="inner" else points,INNER[s] if hole else None)
    for id,bone,ink,slot,role,wall,rows in listed(REVOLVES,s):
        turn(k,id,bone,ink,M[slot],role,wall/1000,pairs(rows.split()),INSET[s]/1000 if id in RIDES else 0)
    for id,bone,ink,slot,role,path in listed(TUBES,s):
        tube(k,id,bone,ink,M[slot],path,role,INSET[s]/1000 if id in RIDES else 0)
    for id,bone,ink,slot,role,box in listed(SLABS,s):
        slab(k,id,bone,ink,M[slot],box,role)
    for id,bone,ink,slot,ends in listed(STROKES,s):
        a,b=pairs(ends.split())
        k.cone(id,bone,SWATCH[ink],a[:3],b[:3],a[3],b[3],z=order(k,bone,[a[:3],b[:3]],max(a[3],b[3])),local=True,material=M[slot])
    if s=="50":
        for name,u,cup,body,pearl in KEYS:
            tube(k,"cup-"+name,"key-"+name+"@sax","K",M[2],f"{u},{-body-2},0,{cup} {u},{-body-11},0,{cup}","body")
            tube(k,"pearl-"+name,"key-"+name+"@sax","W",M[3],f"{u},{-body-11},0,{pearl} {u},{-body-14},0,{pearl}","texture")
            tube(k,"arm-"+name,"key-"+name+"@sax","K",M[2],f"{u},-14,{-body-3},3.5 {u},{-body-7},{2-cup},3.5","body")
    if s=="100":
        for name,u,cup,body in CUPS:
            tube(k,"cup-"+name,"sax","K",M[2],f"{u},{-body-2},0,{cup} {u},{-body-14},0,{cup}","body")
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
