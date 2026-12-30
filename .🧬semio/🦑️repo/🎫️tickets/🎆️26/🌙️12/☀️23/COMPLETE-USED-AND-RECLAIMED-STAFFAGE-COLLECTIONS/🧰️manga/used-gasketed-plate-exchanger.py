"""🧲️ A gasketed plate heat exchanger stands on two grey bearers: a tall white frame plate with four primed blanks, a short bright pack, and a long black cage of bar, column and six tie bolts behind it."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-gasketed-plate-exchanger"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["painted-steel","stainless-plates","zinc-plated-steel","primed-steel","spruce-weathered"]
NOTES=text("A gasketed plate heat exchanger stands on two grey bearers: a tall white frame plate with four primed blanks, a short bright pack, and a long black cage of bar, column and six tie bolts behind it.","Ein geschraubter Plattenwärmeübertrager steht auf zwei grauen Kanthölzern: hohe weiße Gestellplatte mit vier grundierten Blindflanschen, kurzes helles Plattenpaket und dahinter ein langer schwarzer Käfig aus Tragstange, Stütze und sechs Spannbolzen.")
DECISIONS=bilingual_decisions([["White frame plate with four toned blanks, each casting a black crescent down to the right; black bolt heads, type plate, chalk mark and rust runs; white pack in three bundles parted by black plate edges; black pressure plate with white nuts; white carrying bar with chips over a black cage of column, guide bar and tie bolts; lime below the lower ports.","Weiße Gestellplatte mit vier getönten Blindflanschen, jeder wirft eine schwarze Sichel nach rechts unten; schwarze Schraubenköpfe, Typenschild, Kreidezeichen und Rostläufer; weißes Paket in drei Bündeln, getrennt durch schwarze Plattenkanten; schwarze Druckplatte mit weißen Muttern; weiße Tragstange mit Abplatzern über schwarzem Käfig aus Stütze, Führungsstange und Spannbolzen; Kalk unter den unteren Anschlüssen."],["Frame plate, toned blanks with crescents, type plate, two chalk strokes and two rust runs; the pack as white, black, white bundle; black pressure plate with white nuts, white bar, black cage.","Gestellplatte, getönte Blindflansche mit Sicheln, Typenschild, zwei Kreidestriche und zwei Rostläufer; das Paket als weißes, schwarzes, weißes Bündel; schwarze Druckplatte mit weißen Muttern, weiße Stange, schwarzer Käfig."],["White plate and white pack with four black blanks and one rust run; pressure plate, bar, column and bolts as black strokes on white bearers.","Weiße Platte und weißes Paket mit vier schwarzen Blindflanschen und einem Rostläufer; Druckplatte, Stange, Stütze und Bolzen als schwarze Striche auf weißen Kanthölzern."],["A sign: white slab with four black discs before a white pack, black pressure plate, black bar and column, black bearers.","Ein Zeichen: weiße Scheibe mit vier schwarzen Punkten vor weißem Paket, schwarze Druckplatte, schwarze Stange und Stütze, schwarze Kanthölzer."]],["True 480 by 1000 mm frame plate, 120 mm pack, 900 mm frame on 100 mm bearers; the emptiness behind the pressure plate is kept. At 1:500 bar, column and pressure plate are 75 mm.","Wahre Gestellplatte 480 mal 1000 mm, Paket 120 mm, Gestell 900 mm auf 100 mm Kanthölzern; die Leere hinter der Druckplatte bleibt. In 1:500 sind Stange, Stütze und Druckplatte 75 mm stark."],["Herringbone pressing, single plates, gaskets, threads, rivets of the type plate; coarser than 1:50 also feet, hanger lugs and flange bolts, at 1:500 the tie bolts and the guide bar.","Fischgrätprägung, einzelne Platten, Dichtungen, Gewinde, Nieten des Typenschilds; gröber als 1:50 auch Füße, Aufhängelaschen und Flanschschrauben, in 1:500 die Spannbolzen und die Führungsstange."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50/100 bearer-rear-timber bearer-rear L y/12 4 50,0,0,50,240 50,100,0,50,240
50/100 bearer-front-timber bearer-front L y/12 4 850,0,0,50,240 850,100,0,50,240
50 column frame K y/12 0 20,112,0,20,30 20,1100,0,20,30
50 column-foot frame K y/12 0 50,100,0,50,80 50,112,0,50,80
50 frame-foot-l frame K y/12 0 817,100,200,25,40 817,112,200,25,40
50 frame-foot-r frame K y/12 0 817,100,-200,25,40 817,112,-200,25,40
50 guide-bar frame K x/12 0 40,150,0,20,15 842,150,0,20,15
50 carrying-bar frame W x/12 0 40,1070,0,30,20 842,1070,0,30,20
50 bar-shadow frame K x/12 0 44,1037,0,4,21 696,1037,0,4,21
50 tie-bolt-l1 frame K x/2 2 90,300,220,12,12 842,300,220,12,12
50 tie-head-l1 frame K x/2 2 872,300,220,20,20 887,300,220,20,20
50 tie-nut-l1 pressure-plate W x/2 2 675,300,220,20,20 697,300,220,20,20
50 tie-bolt-r1 frame K x/2 2 90,300,-220,12,12 842,300,-220,12,12
50 tie-head-r1 frame K x/2 2 872,300,-220,20,20 887,300,-220,20,20
50 tie-nut-r1 pressure-plate W x/2 2 675,300,-220,20,20 697,300,-220,20,20
50 tie-bolt-l2 frame K x/2 2 90,600,220,12,12 842,600,220,12,12
50 tie-head-l2 frame K x/2 2 872,600,220,20,20 887,600,220,20,20
50 tie-nut-l2 pressure-plate W x/2 2 675,600,220,20,20 697,600,220,20,20
50 tie-bolt-r2 frame K x/2 2 90,600,-220,12,12 842,600,-220,12,12
50 tie-head-r2 frame K x/2 2 872,600,-220,20,20 887,600,-220,20,20
50 tie-nut-r2 pressure-plate W x/2 2 675,600,-220,20,20 697,600,-220,20,20
50 tie-bolt-l3 frame K x/2 2 90,900,220,12,12 842,900,220,12,12
50 tie-head-l3 frame K x/2 2 872,900,220,20,20 887,900,220,20,20
50 tie-nut-l3 pressure-plate W x/2 2 675,900,220,20,20 697,900,220,20,20
50 tie-bolt-r3 frame K x/2 2 90,900,-220,12,12 842,900,-220,12,12
50 tie-head-r3 frame K x/2 2 872,900,-220,20,20 887,900,-220,20,20
50 tie-nut-r3 pressure-plate W x/2 2 675,900,-220,20,20 697,900,-220,20,20
50 pack-rear pack-rear W x/8 1 722,605,0,435,200 753,605,0,435,200
50 pack-rear-edge pack-rear K x/8 1 753,605,0,435,200 761,605,0,435,200
50 pack-mid pack-mid W x/8 1 761,605,0,435,200 792,605,0,435,200
50 pack-mid-edge pack-mid K x/8 1 792,605,0,435,200 800,605,0,435,200
50 pack-front pack-front W x/8 1 800,605,0,435,200 842,605,0,435,200
50 pack-rear-hanger-l pack-rear K y/12 1 737.5,1040,32.5,15.5,12.5 737.5,1075,32.5,15.5,12.5
50 pack-rear-hanger-r pack-rear K y/12 1 737.5,1040,-32.5,15.5,12.5 737.5,1075,-32.5,15.5,12.5
50 pack-mid-hanger-l pack-mid K y/12 1 776.5,1040,32.5,15.5,12.5 776.5,1075,32.5,15.5,12.5
50 pack-mid-hanger-r pack-mid K y/12 1 776.5,1040,-32.5,15.5,12.5 776.5,1075,-32.5,15.5,12.5
50 pack-front-hanger-l pack-front K y/12 1 821,1040,32.5,21,12.5 821,1075,32.5,21,12.5
50 pack-front-hanger-r pack-front K y/12 1 821,1040,-32.5,21,12.5 821,1075,-32.5,21,12.5
50 plate-shade frame K x/12 0 841,600,241,499,2.5 873,600,241,499,2.5
50 blank-primary-in-shadow frame K x/2 0 872,950,145,92.5,92.5 876,950,145,92.5,92.5
50 blank-primary-in frame D x/2 3 872,960,135,92.5,92.5 890,960,135,92.5,92.5
50 blank-primary-in-bolt-1 frame K x/2 2 890,1011,186,13,13 900,1011,186,13,13
50 blank-primary-in-bolt-2 frame K x/2 2 890,1011,84,13,13 900,1011,84,13,13
50 blank-primary-in-bolt-3 frame K x/2 2 890,909,84,13,13 900,909,84,13,13
50 blank-primary-in-bolt-4 frame K x/2 2 890,909,186,13,13 900,909,186,13,13
50 blank-primary-out-shadow frame K x/2 0 872,230,145,92.5,92.5 876,230,145,92.5,92.5
50 blank-primary-out frame D x/2 3 872,240,135,92.5,92.5 890,240,135,92.5,92.5
50 blank-primary-out-bolt-1 frame K x/2 2 890,291,186,13,13 900,291,186,13,13
50 blank-primary-out-bolt-2 frame K x/2 2 890,291,84,13,13 900,291,84,13,13
50 blank-primary-out-bolt-3 frame K x/2 2 890,189,84,13,13 900,189,84,13,13
50 blank-primary-out-bolt-4 frame K x/2 2 890,189,186,13,13 900,189,186,13,13
50 blank-secondary-in-shadow frame K x/2 0 872,230,-125,92.5,92.5 876,230,-125,92.5,92.5
50 blank-secondary-in frame D x/2 3 872,240,-135,92.5,92.5 890,240,-135,92.5,92.5
50 blank-secondary-in-bolt-1 frame K x/2 2 890,291,-84,13,13 900,291,-84,13,13
50 blank-secondary-in-bolt-2 frame K x/2 2 890,291,-186,13,13 900,291,-186,13,13
50 blank-secondary-in-bolt-3 frame K x/2 2 890,189,-186,13,13 900,189,-186,13,13
50 blank-secondary-in-bolt-4 frame K x/2 2 890,189,-84,13,13 900,189,-84,13,13
50 blank-secondary-out-shadow frame K x/2 0 872,950,-125,92.5,92.5 876,950,-125,92.5,92.5
50 blank-secondary-out frame D x/2 3 872,960,-135,92.5,92.5 890,960,-135,92.5,92.5
50 blank-secondary-out-bolt-1 frame K x/2 2 890,1011,-84,13,13 900,1011,-84,13,13
50 blank-secondary-out-bolt-2 frame K x/2 2 890,1011,-186,13,13 900,1011,-186,13,13
50 blank-secondary-out-bolt-3 frame K x/2 2 890,909,-186,13,13 900,909,-186,13,13
50 blank-secondary-out-bolt-4 frame K x/2 2 890,909,-84,13,13 900,909,-84,13,13
50 type-plate frame K x/12 0 872,700,0,40,60 874,700,0,40,60
50 lime-run-primary-out frame L y/12 0 873,104,115,1.5,8 873,152,115,1.5,18
50 lime-run-secondary-in frame L y/12 0 873,104,-155,1.5,8 873,152,-155,1.5,18
50 paint-chip-edge frame K y/12 0 873,330,-231,1.5,9 873,410,-236,1.5,4
50 bar-paint-chip-1 frame K x/12 0 250,1084,-21,7,1.5 340,1090,-21,3,1.5
50 bar-paint-chip-2 frame K x/12 0 500,1056,-21,6,1.5 580,1052,-21,2,1.5
50 bar-top-chip frame K x/12 0 360,1100,4,1.5,9 440,1100,-6,1.5,4
50 column-rust frame L y/12 0 20,130,-31,18,1.5 20,340,-31,6,1.5
100 column frame K y/12 0 20,100,0,20,30 20,1100,0,20,30
100 guide-bar frame K x/12 0 40,150,0,20,15 842,150,0,20,15
100 carrying-bar frame W x/12 0 40,1070,0,30,20 842,1070,0,30,20
100 tie-bolt-l1 frame K x/2 2 90,300,220,12,12 842,300,220,12,12
100 tie-head-l1 frame K x/2 2 872,300,220,20,20 892,300,220,20,20
100 tie-nut-l1 pressure-plate W x/2 2 675,300,220,20,20 697,300,220,20,20
100 tie-bolt-r1 frame K x/2 2 90,300,-220,12,12 842,300,-220,12,12
100 tie-head-r1 frame K x/2 2 872,300,-220,20,20 892,300,-220,20,20
100 tie-nut-r1 pressure-plate W x/2 2 675,300,-220,20,20 697,300,-220,20,20
100 tie-bolt-l2 frame K x/2 2 90,600,220,12,12 842,600,220,12,12
100 tie-head-l2 frame K x/2 2 872,600,220,20,20 892,600,220,20,20
100 tie-nut-l2 pressure-plate W x/2 2 675,600,220,20,20 697,600,220,20,20
100 tie-bolt-r2 frame K x/2 2 90,600,-220,12,12 842,600,-220,12,12
100 tie-head-r2 frame K x/2 2 872,600,-220,20,20 892,600,-220,20,20
100 tie-nut-r2 pressure-plate W x/2 2 675,600,-220,20,20 697,600,-220,20,20
100 tie-bolt-l3 frame K x/2 2 90,900,220,12,12 842,900,220,12,12
100 tie-head-l3 frame K x/2 2 872,900,220,20,20 892,900,220,20,20
100 tie-nut-l3 pressure-plate W x/2 2 675,900,220,20,20 697,900,220,20,20
100 tie-bolt-r3 frame K x/2 2 90,900,-220,12,12 842,900,-220,12,12
100 tie-head-r3 frame K x/2 2 872,900,-220,20,20 892,900,-220,20,20
100 tie-nut-r3 pressure-plate W x/2 2 675,900,-220,20,20 697,900,-220,20,20
100 pack-rear pack-rear W x/12 1 722,605,0,435,200 761,605,0,435,200
100 pack-mid pack-mid K x/12 1 761,605,0,435,200 800,605,0,435,200
100 pack-front pack-front W x/12 1 800,605,0,435,200 842,605,0,435,200
100 plate-shade frame K x/12 0 840,600,242,498,3 874,600,242,498,3
100 blank-primary-in-shadow frame K x/2 0 872,946,147,92.5,92.5 877,946,147,92.5,92.5
100 blank-primary-in frame D x/2 3 872,960,135,92.5,92.5 900,960,135,92.5,92.5
100 blank-primary-out-shadow frame K x/2 0 872,226,147,92.5,92.5 877,226,147,92.5,92.5
100 blank-primary-out frame D x/2 3 872,240,135,92.5,92.5 900,240,135,92.5,92.5
100 blank-secondary-in-shadow frame K x/2 0 872,226,-123,92.5,92.5 877,226,-123,92.5,92.5
100 blank-secondary-in frame D x/2 3 872,240,-135,92.5,92.5 900,240,-135,92.5,92.5
100 blank-secondary-out-shadow frame K x/2 0 872,946,-123,92.5,92.5 877,946,-123,92.5,92.5
100 blank-secondary-out frame D x/2 3 872,960,-135,92.5,92.5 900,960,-135,92.5,92.5
100 type-plate frame K x/12 0 872,700,0,40,60 876,700,0,40,60
100 bar-paint-chip-1 frame K x/12 0 240,1082,-22,11,2 400,1092,-22,4,2
200 bearer-rear-timber bearer-rear W y/12 4 50,0,0,50,240 50,100,0,50,240
200 bearer-front-timber bearer-front W y/12 4 850,0,0,50,240 850,100,0,50,240
200 column frame K y/12 0 20,100,0,20,30 20,1100,0,20,30
200 guide-bar frame K x/12 0 40,150,0,20,15 842,150,0,20,15
200 carrying-bar frame K x/12 0 40,1070,0,30,20 842,1070,0,30,20
200 tie-bolt-l1 frame K x/2 2 90,300,220,12,12 842,300,220,12,12
200 tie-bolt-r1 frame K x/2 2 90,300,-220,12,12 842,300,-220,12,12
200 tie-bolt-l2 frame K x/2 2 90,600,220,12,12 842,600,220,12,12
200 tie-bolt-r2 frame K x/2 2 90,600,-220,12,12 842,600,-220,12,12
200 tie-bolt-l3 frame K x/2 2 90,900,220,12,12 842,900,220,12,12
200 tie-bolt-r3 frame K x/2 2 90,900,-220,12,12 842,900,-220,12,12
200 pack-rear pack-rear W x/12 1 722,605,0,435,200 762,605,0,435,200
200 pack-mid pack-mid W x/12 1 762,605,0,435,200 802,605,0,435,200
200 pack-front pack-front W x/12 1 802,605,0,435,200 842,605,0,435,200
200 plate-shade frame K x/12 0 838,600,244,496,4 876,600,244,496,4
200 blank-primary-in frame K x/2 3 872,960,135,92.5,92.5 900,960,135,92.5,92.5
200 blank-primary-out frame K x/2 3 872,240,135,92.5,92.5 900,240,135,92.5,92.5
200 blank-secondary-in frame K x/2 3 872,240,-135,92.5,92.5 900,240,-135,92.5,92.5
200 blank-secondary-out frame K x/2 3 872,960,-135,92.5,92.5 900,960,-135,92.5,92.5
500 bearer-rear-timber bearer-rear K y/12 4 50,0,0,50,240 50,100,0,50,240
500 bearer-front-timber bearer-front K y/12 4 850,0,0,50,240 850,100,0,50,240
500 column frame K y/12 0 37.5,100,0,37.5,37.5 37.5,1100,0,37.5,37.5
500 carrying-bar frame K x/12 0 75,1062.5,0,37.5,37.5 797,1062.5,0,37.5,37.5
500 pack-rear pack-rear W x/12 1 722,597.5,0,427.5,200 797,597.5,0,427.5,200
500 blank-primary-in frame K x/2 3 825,960,135,92.5,92.5 900,960,135,92.5,92.5
500 blank-primary-out frame K x/2 3 825,240,135,92.5,92.5 900,240,135,92.5,92.5
500 blank-secondary-in frame K x/2 3 825,240,-135,92.5,92.5 900,240,-135,92.5,92.5
500 blank-secondary-out frame K x/2 3 825,960,-135,92.5,92.5 900,960,-135,92.5,92.5
"""
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body"):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=material,role=role)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture"):
    """🖌️ As the library stroke, with the same true depth for the side elevation."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def slab(k,id,bone,ink,material,x0,x1,y0,y1,z0,z1):
    """🧱️ A razor-edged steel plate between six planes in millimetres: a box in the body, a rectangle in each view."""
    a,b,c,d,e,f=(v/1000 for v in (x0,x1,y0,y1,z0,z1))
    k.box(id,bone,SWATCH[ink],((a+b)/2,(c+d)/2,(e+f)/2),(b-a,d-c,f-e),material=material)
    k.el(id,bone,P([(a,c),(b,c),(b,d),(a,d)]),SWATCH[ink],z=-e)
    k.fr(id,bone,P([(e,c),(f,c),(f,d),(e,d)]),SWATCH[ink],z=b)
    k.pl(id,bone,P([(a,e),(b,e),(b,f),(a,f)]),SWATCH[ink],z=d)
def figure(k,s):
    plates(k,s,M,PLATES)
    if s=="500":
        slab(k,"pressure-plate","pressure-plate","K",M[0],647,722,170,1025,-240,240)
        slab(k,"frame-plate","frame","W",M[0],797,872,100,1100,-240,240)
    else:
        slab(k,"pressure-plate","pressure-plate","K",M[0],692 if s=="200" else 697,722,170,1040,-240,240)
        slab(k,"frame-plate","frame","W",M[0],842,872,100,1100,-240,240)
    if s=="50":
        stroke(k,"chalk-number-1","frame","K",M[0],"873,590,-52,5 873,510,-30,0")
        stroke(k,"chalk-number-2","frame","K",M[0],"873,590,-8,5 873,510,-30,0")
        stroke(k,"chalk-number-3","frame","K",M[0],"873,590,-8,5 873,510,22,0")
        stroke(k,"chalk-number-4","frame","K",M[0],"873,590,48,5 873,510,22,0")
        stroke(k,"rust-run-primary-in","frame","K",M[3],"873,862,146,6 873,715,152,0")
        stroke(k,"rust-run-secondary-out","frame","K",M[3],"873,862,-124,6 873,745,-118,0")
        stroke(k,"bearer-rear-grain","bearer-rear","K",M[4],"72,14,-241,4 52,88,-241,0")
        stroke(k,"bearer-front-grain","bearer-front","K",M[4],"824,18,-241,4 848,90,-241,0")
        stroke(k,"bearer-front-rings","bearer-front","K",M[4],"901,44,-190,4 901,52,60,0")
    if s=="100":
        stroke(k,"chalk-number-1","frame","K",M[0],"874,600,-50,10 874,500,-10,0")
        stroke(k,"chalk-number-2","frame","K",M[0],"874,600,30,10 874,500,-10,0")
        stroke(k,"rust-run-primary-in","frame","K",M[3],"874,860,150,10 874,700,156,0")
        stroke(k,"rust-run-secondary-out","frame","K",M[3],"874,860,-120,10 874,740,-114,0")
    if s=="200":
        stroke(k,"rust-run-primary-in","frame","K",M[3],"874,880,135,20 874,660,142,0")
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
