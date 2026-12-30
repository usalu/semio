"""🐴️ A board-built rocking horse stands on a folded blanket: black bow rockers with bare tips, white leg boards on black hooves, a round white barrel under a black saddle band, a flat head held high with a black handle through it and a toned yarn mane."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-rocking-horse"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["beech-painted","beech-bare","softwood-painted","vinyl-foam","wool-yarn","sisal","felt-blanket","zinc-steel"]
NOTES=text("A board-built rocking horse on a folded blanket: black bow rockers with bare tips, white leg boards on black hooves, a round barrel under a black saddle band, a flat head with a black handle through it and a toned yarn mane.","Ein Schaukelpferd aus Brettern auf einer gefalteten Decke: schwarze Bogenkufen mit blanken Spitzen, weiße Beinbretter auf schwarzen Hufen, ein runder Rumpf unter schwarzem Sattelband, ein flacher Kopf mit schwarzem Griffstab und getönter Garnmähne.")
DECISIONS=bilingual_decisions([["Black rockers with bare white tips and a worn white sole, white steel plate with two bolts on the right rocker, white leg boards on black hooves with the far legs toned, round white barrel with a black belly crescent and saddle band, flat head with eye, chipped ear and dapples, toned mane wider than the board with yarn strokes, black handle and footrest dowels, toned rope tail with a black whipping, cracks on the saddle, scuffs on legs and muzzle.","Schwarze Kufen mit blanken weißen Spitzen und abgewetzter weißer Sohle, weiße Stahllasche mit zwei Schrauben an der rechten Kufe, weiße Beinbretter auf schwarzen Hufen mit getönten hinteren Beinen, runder weißer Rumpf mit schwarzer Bauchsichel und Sattelband, flacher Kopf mit Auge, abgeplatztem Ohr und Apfelflecken, getönte Mähne breiter als das Brett mit Garnstrichen, schwarze Griff- und Fußstäbe, getönter Seilschweif mit schwarzem Takling, Risse im Sattel, Schrammen an Beinen und Maul."],["Rockers with bare tips and the white plate, legs on black hooves, barrel with belly crescent and saddle, head with eye, ear and one dapple, toned mane and tail, one saddle crack.","Kufen mit blanken Spitzen und weißer Lasche, Beine auf schwarzen Hufen, Rumpf mit Bauchsichel und Sattel, Kopf mit Auge, Ohr und einem Apfelfleck, getönte Mähne und Schweif, ein Sattelriss."],["White horse on black rockers: white legs, barrel and head, black saddle band, mane, tail and dowels; the blanket is the one tone.","Weißes Pferd auf schwarzen Kufen: weiße Beine, Rumpf und Kopf, schwarzes Sattelband, Mähne, Schweif und Stäbe; die Decke ist der einzige Ton."],["A sign: black rockers and legs, white barrel and head, black handle and tail on the toned blanket.","Ein Zeichen: schwarze Kufen und Beine, weißer Rumpf und Kopf, schwarzer Griff und Schweif auf getönter Decke."]],["True 0.98 m rockers, 26 mm boards, 34 mm head board, 60 mm mane and 260 mm handle; the horse stands 0.78 m high on the 20 mm blanket.","Wahre Kufen von 0,98 m, Bretter von 26 mm, Kopfbrett von 34 mm, Mähne von 60 mm und Griff von 260 mm; das Pferd steht 0,78 m hoch auf der Decke von 20 mm."],["Staples of the mane, screws, the rake of the crossbars, the crack under the plate.","Klammern der Mähne, Schrauben, die Neigung der Querhölzer, der Riss unter der Lasche."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50 rocker rocker-* K x/12 0 -445,135,139,28,13 -296,89,139,29,13 -136,59,139,29,13 24,49,139,29,13 184,59,139,29,13 344,89,139,29,13 493,135,139,28,13
50 tip-rear rocker-* W x/12 0 -472,146,139,15,13 -445,135,139,28,13
50 tip-front rocker-* W x/12 0 493,135,139,28,13 520,146,139,15,13
50 sole rocker-* W x/12 0 -136,35,139,6,14 24,26,139,6,14 184,35,139,6,14
50 plate rocker-r W x/12 7 -232,74,-153.5,16,1.5 -120,56,-153.5,16,1.5
50 bolt-a rocker-r K z/2 7 -214,71,-156.5,5,5 -214,71,-155,5,5
50 bolt-b rocker-r K z/2 7 -138,59,-156.5,5,5 -138,59,-155,5,5
50 crossbar-f crossbar-f K z/12 0 438,118,-126,33,10 438,118,126,33,10
50 crossbar-r crossbar-r K z/12 0 -390,118,-126,33,10 -390,118,126,33,10
50 hoof-fr leg-fr K y/12 2 305,66,-113,32,13.5 297,100,-113,33,13.5
50 leg-fr leg-fr W y/12 2 296,100,-113,30,13 276,150,-113,24,13 240,250,-113,24,13 190,370,-113,30,13 146,445,-113,46,13
50 hoof-fl leg-fl K y/12 2 305,66,113,32,13.5 297,100,113,33,13.5
50 leg-fl leg-fl L y/12 2 296,100,113,30,13 276,150,113,24,13 240,250,113,24,13 190,370,113,30,13 146,445,113,46,13
50 hoof-rr leg-rr K y/12 2 -293,66,-113,31,13.5 -289,100,-113,32,13.5
50 leg-rr leg-rr W y/12 2 -288,100,-113,29,13 -257,150,-113,21,13 -216,250,-113,26,13 -182,370,-113,40,13 -146,445,-113,46,13
50 hoof-rl leg-rl K y/12 2 -293,66,113,31,13.5 -289,100,113,32,13.5
50 leg-rl leg-rl L y/12 2 -288,100,113,29,13 -257,150,113,21,13 -216,250,113,26,13 -182,370,113,40,13 -146,445,113,46,13
50 belly barrel K x/3 2 -268,414,0,45,53 -215,414,0,80,96 0,414,0,85,100 215,414,0,80,96 268,414,0,50,58
50 barrel barrel W x/3 2 -275,420,0,45,55 -215,420,0,80,98 0,420,0,85,102 215,420,0,80,98 275,420,0,50,60
50 saddle saddle K x/3 3 -98,420,0,92,109 98,420,0,92,109
50 neck head W y/12 2 196,430,0,69,17 192,490,0,92,17 210,560,0,88,17 240,668,0,60,17 272,736,0,22,17
50 face head W x/12 2 290,644,0,92,17 362,604,0,58,17 405,566,0,42,17 440,544,0,18,17 448,549,0,6,17
50 ear head W y/12 2 267,734,0,17,17 262,768,0,10,17 262,777,0,6,17
50 chip head K y/12 2 273,754,0,8,18 268,777,0,3,18
50 eye head K z/2 2 318,684,-18.5,9,9 318,684,18.5,9,9
50 mane mane L y/12 4 101,495,0,19,30 133,590,0,22,30 187,680,0,25,30 232,728,0,27,30 248,755,0,8,30
50 forelock mane L x/12 4 272,734,0,14,22 300,722,0,14,22 330,695,0,6,22
50 handle handle K z/2 1 328,635,-130,12,12 328,635,130,12,12
50 footrest footrest K z/2 1 245,235,-180,13,13 245,235,180,13,13
50 tail tail L y/2 5 -333,207,0,10,12 -327,231,0,22,26 -310,294,0,27,30 -274,429,0,20,20 -266,458,0,12,12
50 whipping tail K y/2 5 -272,436,0,21,21 -269,448,0,19,19
50 dapple-neck-a head L z/2 2 178,532,-18.5,20,20 178,532,-17,20,20
50 dapple-neck-b head L z/2 2 232,612,-18.5,18,18 232,612,-17,18,18
50 dapple-neck-c head L z/2 2 190,560,17,20,20 190,560,18.5,20,20
50 dapple-neck-d head L z/2 2 240,640,17,18,18 240,640,18.5,18,18
50 dapple-rump leg-rr L z/2 2 -172,404,-127.5,18,18 -172,404,-126,18,18
50 dapple-shoulder leg-fr L z/2 2 170,404,-127.5,18,18 170,404,-126,18,18
100 rocker rocker-* K x/12 0 -445,135,139,28,13 -296,89,139,29,13 -136,59,139,29,13 24,49,139,29,13 184,59,139,29,13 344,89,139,29,13 493,135,139,28,13
100 tip-rear rocker-* W x/12 0 -474,147,139,14,13 -445,135,139,28,13
100 tip-front rocker-* W x/12 0 493,135,139,28,13 522,147,139,14,13
100 plate rocker-r W x/12 7 -236,75,-155,18,3 -116,56,-155,18,3
100 crossbar-f crossbar-f K z/12 0 438,118,-126,33,10 438,118,126,33,10
100 crossbar-r crossbar-r K z/12 0 -390,118,-126,33,10 -390,118,126,33,10
100 hoof-fr leg-fr K y/12 2 305,66,-113,33,14 296,104,-113,34,14
100 leg-fr leg-fr W y/12 2 295,104,-113,30,13 268,170,-113,24,13 202,350,-113,28,13 146,445,-113,46,13
100 hoof-fl leg-fl K y/12 2 305,66,113,33,14 296,104,113,34,14
100 leg-fl leg-fl L y/12 2 295,104,113,30,13 268,170,113,24,13 202,350,113,28,13 146,445,113,46,13
100 hoof-rr leg-rr K y/12 2 -293,66,-113,32,14 -288,104,-113,33,14
100 leg-rr leg-rr W y/12 2 -287,104,-113,29,13 -250,170,-113,22,13 -190,350,-113,36,13 -146,445,-113,46,13
100 hoof-rl leg-rl K y/12 2 -293,66,113,32,14 -288,104,113,33,14
100 leg-rl leg-rl L y/12 2 -287,104,113,29,13 -250,170,113,22,13 -190,350,113,36,13 -146,445,113,46,13
100 belly barrel K x/3 2 -266,412,0,46,54 -200,412,0,82,98 200,412,0,82,98 266,412,0,50,58
100 barrel barrel W x/3 2 -275,420,0,46,56 -200,420,0,83,101 200,420,0,83,101 275,420,0,50,60
100 saddle saddle K x/3 3 -98,420,0,93,110 98,420,0,93,110
100 neck head W y/12 2 196,430,0,69,17 192,490,0,92,17 225,620,0,75,17 272,736,0,22,17
100 face head W x/12 2 290,644,0,92,17 362,604,0,58,17 410,562,0,38,17 447,548,0,8,17
100 ear head W y/12 2 267,734,0,17,17 262,777,0,7,17
100 eye head K z/2 2 318,684,-19,10,10 318,684,19,10,10
100 mane mane L y/12 4 101,495,0,19,30 140,600,0,22,30 205,700,0,26,30 246,755,0,10,30
100 forelock mane L x/12 4 272,734,0,14,22 330,698,0,8,22
100 handle handle K z/2 1 328,635,-130,12,12 328,635,130,12,12
100 footrest footrest K z/2 1 245,235,-180,13,13 245,235,180,13,13
100 tail tail L y/2 5 -333,207,0,12,14 -312,290,0,27,30 -266,458,0,13,13
100 dapple-neck head L z/2 2 192,550,-20,35,35 192,550,-17,35,35
200 rocker rocker-* K x/12 0 -470,140,139,24,13 -223,70,139,29,13 24,49,139,29,13 271,70,139,29,13 518,140,139,24,13
200 crossbar-f crossbar-f K z/12 0 438,118,-126,33,10 438,118,126,33,10
200 crossbar-r crossbar-r K z/12 0 -390,118,-126,33,10 -390,118,126,33,10
200 leg-fr leg-fr W y/12 2 305,66,-113,32,13 250,225,-113,24,13 146,445,-113,46,13
200 leg-fl leg-fl W y/12 2 305,66,113,32,13 250,225,113,24,13 146,445,113,46,13
200 leg-rr leg-rr W y/12 2 -293,66,-113,31,13 -228,225,-113,24,13 -146,445,-113,46,13
200 leg-rl leg-rl W y/12 2 -293,66,113,31,13 -228,225,113,24,13 -146,445,113,46,13
200 barrel barrel W x/3 2 -275,420,0,50,60 -200,420,0,83,100 200,420,0,83,100 275,420,0,52,62
200 saddle saddle K x/3 3 -98,420,0,95,112 98,420,0,95,112
200 neck head W y/12 2 196,430,0,69,17 200,545,0,90,17 272,740,0,24,17 262,777,0,7,17
200 face head W x/12 2 290,644,0,92,17 380,590,0,50,17 447,548,0,10,17
200 mane mane K y/12 4 101,495,0,19,30 187,680,0,25,30 248,755,0,8,30
200 handle handle K z/2 1 328,635,-130,12,12 328,635,130,12,12
200 footrest footrest K z/2 1 245,235,-180,13,13 245,235,180,13,13
200 tail tail K y/2 5 -333,207,0,12,12 -310,294,0,27,30 -266,458,0,14,14
500 rocker rocker-* K x/12 0 -470,140,139,24,13 -223,70,139,29,13 24,49,139,29,13 271,70,139,29,13 518,140,139,24,13
500 leg-fr leg-fr K y/12 2 305,66,-113,30,13 146,445,-113,40,13
500 leg-fl leg-fl K y/12 2 305,66,113,30,13 146,445,113,40,13
500 leg-rr leg-rr K y/12 2 -293,66,-113,30,13 -146,445,-113,40,13
500 leg-rl leg-rl K y/12 2 -293,66,113,30,13 -146,445,113,40,13
500 barrel barrel W x/3 2 -275,420,0,60,70 0,420,0,86,103 275,420,0,60,70
500 neck head W y/12 2 196,430,0,69,17 200,545,0,90,17 262,777,0,10,17
500 face head W x/12 2 290,644,0,92,17 447,548,0,12,17
500 handle handle K z/2 1 328,635,-130,12,12 328,635,130,12,12
500 tail tail K y/2 5 -333,207,0,16,16 -266,458,0,16,16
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
    """🧱️ A razor-edged slab between six planes in millimetres: a box in the body, a rectangle in each view."""
    a,b,c,d,e,f=(v/1000 for v in (x0,x1,y0,y1,z0,z1))
    k.box(id,bone,SWATCH[ink],((a+b)/2,(c+d)/2,(e+f)/2),(b-a,d-c,f-e),material=material)
    k.el(id,bone,P([(a,c),(b,c),(b,d),(a,d)]),SWATCH[ink],z=-e)
    k.fr(id,bone,P([(e,c),(f,c),(f,d),(e,d)]),SWATCH[ink],z=b)
    k.pl(id,bone,P([(a,e),(b,e),(b,f),(a,f)]),SWATCH[ink],z=d)
def figure(k,s):
    slab(k,"blanket","blanket","L",M[6],-556,604,0,20,-250,250)
    plates(k,s,M,PLATES)
    if s=="50":
        stroke(k,"fold","blanket","K",M[6],"-540,20,205,6 590,20,215,0")
        stroke(k,"crack-side","saddle","W",M[3],"-34,462,-105,5 12,398,-110,0")
        stroke(k,"crack-branch","saddle","W",M[3],"-10,432,-110,4 -40,410,-110,0")
        stroke(k,"crack-top","saddle","W",M[3],"-40,512,30,5 30,512,-30,0")
        stroke(k,"yarn-a","mane","K",M[4],"120,575,-31,4 108,515,-31,0")
        stroke(k,"yarn-b","mane","K",M[4],"168,668,-31,4 146,606,-31,0")
        stroke(k,"yarn-c","mane","K",M[4],"222,730,-31,4 196,690,-31,0")
        stroke(k,"muzzle-scuff","head","K",M[2],"436,566,-18,5 404,538,-18,0")
        stroke(k,"scuff-fr-a","leg-fr","K",M[2],"268,215,-127,4 252,170,-127,0")
        stroke(k,"scuff-fr-b","leg-fr","K",M[2],"244,264,-127,4 252,222,-127,0")
        stroke(k,"scuff-rr","leg-rr","K",M[2],"-244,225,-127,4 -232,180,-127,0")
        stroke(k,"fray-a","tail","K",M[5],"-336,206,0,5 -346,172,0,0")
        stroke(k,"fray-b","tail","K",M[5],"-328,206,6,4 -326,178,10,0")
    if s=="100":
        stroke(k,"crack-side","saddle","W",M[3],"-34,462,-106,10 12,398,-111,0")
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
