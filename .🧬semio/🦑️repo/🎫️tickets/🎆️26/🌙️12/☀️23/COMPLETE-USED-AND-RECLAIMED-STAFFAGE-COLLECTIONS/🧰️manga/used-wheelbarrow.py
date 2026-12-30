"""🛒️ A steel wheelbarrow rests on its two leg bows: the open white raked tray with a toned inside and front wall rides on two long black handle tubes that run down to one fat black tyre with a white rim; a black dent and rust runs on the right wall, a bent front lip, the left handle bent down and out, white tape wads on the black grips."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-wheelbarrow"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["steel-tray-weathered","steel-frame-painted","tyre-rubber","steel-rim-painted","grip-pvc-taped"]
NOTES=text("A steel wheelbarrow rests on its two leg bows: the open white raked tray with a toned inside and front wall rides on two long black handle tubes that run down to one fat black tyre with a white rim; a black dent and rust runs on the right wall, a bent front lip, the left handle bent down and out, white tape wads on the black grips.","Eine Stahlschubkarre steht auf ihren zwei Fußbügeln: die offene weiße, geneigte Mulde mit getöntem Inneren und getönter Stirnwand liegt auf zwei langen schwarzen Holmrohren, die zu einem dicken schwarzen Reifen mit weißer Felge hinunterlaufen; eine schwarze Delle und Rostläufer an der rechten Wand, eine verbogene Vorderkante, der linke Holm nach unten und außen verbogen, weiße Klebebandwülste auf den schwarzen Griffen.")
DECISIONS=bilingual_decisions([["Open white tray of a floor plate and four raked walls, toned inside below the white rim, a dark crust on the floor and three scrape strokes on the front slope, the raked front wall toned outside; black dent wedge and three rust runs under the rim on the right wall, the bent lip as a black notch; black handle tubes with their bend, the left one bent down and out, black grips with white tape wads, nose bow, leg bows, struts, brackets and the bowed brace rod; black tyre with white rim disc, black hub and valve.","Offene weiße Mulde aus Bodenplatte und vier geneigten Wänden, innen unter dem weißen Rand getönt, dunkle Kruste am Boden und drei Kratzstriche auf der Stirnschräge, die geneigte Stirnwand außen getönt; schwarzer Dellenkeil und drei Rostläufer unter dem Rand an der rechten Wand, die verbogene Kante als schwarze Kerbe; schwarze Holmrohre mit ihrem Knick, der linke nach unten und außen verbogen, schwarze Griffe mit weißen Klebebandwülsten, Bugbügel, Fußbügel, Streben, Achslaschen und die durchgebogene Querstange; schwarzer Reifen mit weißer Felgenscheibe, schwarzer Nabe und Ventil."],["Open white tray of floor plate and four walls with toned inside, crust and toned front wall, one dent wedge and one rust run; black handles with the bent left one, grips with one white tape wad on the left, nose bow, leg bows and struts; black tyre, white rim, black hub.","Offene weiße Mulde aus Bodenplatte und vier Wänden mit getöntem Inneren, Kruste und getönter Stirnwand, ein Dellenkeil und ein Rostläufer; schwarze Holme mit dem verbogenen linken, Griffe mit einem weißen Klebebandwulst links, Bugbügel, Fußbügel und Streben; schwarzer Reifen, weiße Felge, schwarze Nabe."],["Open white tray of four walls round the toned floor and front slope; handles with their bend, nose bow and V legs as black strokes at true width; black tyre with a white rim disc.","Offene weiße Mulde aus vier Wänden um den getönten Boden und die getönte Stirnschräge; Holme mit Knick, Bugbügel und V-Füße als schwarze Striche in wahrer Breite; schwarzer Reifen mit weißer Felgenscheibe."],["A sign: the white wedge with a toned top over one black disc, two black strokes from the grips to the axle and one black leg stroke per side.","Ein Zeichen: der weiße Keil mit getönter Oberseite über einer schwarzen Scheibe, zwei schwarze Striche von den Griffen zur Achse und je ein schwarzer Fußstrich."]],["True 1.46 m length, 0.68 m height and 0.68 m width; the tray rim overhangs the 400 mm wheel, the front wall is raked at 37 degrees, the handles splay from 170 mm at the axle to 600 mm at the grips; the left grip hangs 32 mm lower and 28 mm further out than the right.","Wahre Länge 1,46 m, Höhe 0,68 m und Breite 0,68 m; der Muldenrand kragt über das 400-mm-Rad, die Stirnwand ist um 37 Grad geneigt, die Holme spreizen von 170 mm an der Achse auf 600 mm an den Griffen; der linke Griff hängt 32 mm tiefer und 28 mm weiter außen als der rechte."],["Rolled rim bead, bolts, axle nuts, tyre tread and shoulders, the pressed dish of the rim, the rounded floor edge; the tray sheet is drawn 10, 20 and 30 mm thick, and at 1:500 the inside of the tray is a flat toned plane.","Randwulst, Schrauben, Achsmuttern, Reifenprofil und Schultern, die gepresste Felgenschüssel, die gerundete Bodenkante; das Muldenblech ist 10, 20 und 30 mm dick gezeichnet, und bei 1:500 ist das Innere der Mulde eine flache getönte Fläche."])
VOLUME_DECISIONS=DECISIONS
TRAY=((262,342,0,22,205),(162,470,0,272,250),(250,680,0,462,336))
SHELL={"50":"""
floor L body x - -110,475,0,5,244 262,347,0,5,199
front W body y - 254,342,0,8,203 704,680,0,8,334
rear W body y - -105,470,0,5,248 -207,680,0,5,334
side-r W body y - 262,342,-200,3,5 162,470,-245,272,5 250,680,-331,462,5
side-l W body y - 262,342,200,3,5 162,470,245,272,5 250,680,331,462,5
front-inside L texture y .681 262,356,0,2.5,198 677.5,668,0,2.5,319
rear-inside L texture y .681 -104.3,482,0,1.5,243 -190.8,660,0,1.5,316
side-r-inside L texture y .681 246,352,-197,13,1.5 158,470,-238.5,258,1.5 238.5,660,-316.3,431,1.5
side-l-inside L texture y .681 246,352,197,13,1.5 158,470,238.5,258,1.5 238.5,660,316.3,431,1.5
""","100":"""
floor L body x - -110,480,0,10,238 262,352,0,10,193
front W body y - 246,342,0,16,203 696,680,0,16,334
rear W body y - -100,470,0,10,248 -202,680,0,10,334
side-r W body y - 262,342,-195,3,10 162,470,-240,272,10 250,680,-326,462,10
side-l W body y - 262,342,195,3,10 162,470,240,272,10 250,680,326,462,10
front-inside L texture y .681 259.5,366,0,2.5,191 651,660,0,2.5,306
rear-inside L texture y .681 -98,492,0,2.5,237 -174,648,0,2.5,301
side-r-inside L texture y .681 229,364,-190,31,2.5 155,470,-227.5,245,2.5 230.5,648,-300.4,407,2.5
side-l-inside L texture y .681 229,364,190,31,2.5 155,470,227.5,245,2.5 230.5,648,300.4,407,2.5
""","200":"""
floor L body x - -110,485,0,15,232 262,357,0,15,187
front W body y - 237,342,0,25,203 687,680,0,25,334
rear W body y - -95,470,0,15,248 -197,680,0,15,334
side-r W body y - 262,342,-190,3,15 162,470,-235,272,15 250,680,-321,462,15
side-l W body y - 262,342,190,3,15 162,470,235,272,15 250,680,321,462,15
front-inside L texture y .681 258.6,380,0,4,186 604.8,640,0,4,288
"""}
CRUST={"50":((20,436.3,10,1,36),(85,413.9,-12,1,96),(160,388.1,6,1,82),(222,366.8,-4,1,34)),"100":((20,446.3,10,1,36),(85,423.9,-12,1,96),(160,398.1,6,1,82),(222,376.8,-4,1,34))}
SCRAPES=(((390,455,-150),(460,507.5,-50)),((450,500,-120),(537.5,565.7,5)),((520,552.6,-80),(576,594.6,0)))
TUBES="""
50/100/200 handle-r-0 chassis K 1 16 -710,580,-290 -330,530,-290
50/100/200 handle-r-1 chassis K 1 16 -330,530,-290 450,260,-85
50/100/200 handle-l-0 chassis K 1 16 -710,548,318 -330,530,290
50/100/200 handle-l-1 chassis K 1 16 -330,530,290 450,260,85
500 handle-r chassis K 1 16 -700,572,-300 450,265,-100
500 handle-l chassis K 1 16 -700,556,306 450,265,100
50 nose-r-0 chassis K 1 16 450,260,-85 690,260,-85
50 nose-r-1 chassis K 1 16 690,260,-85 718,260,-52
50 nose-l-0 chassis K 1 16 450,260,85 690,260,85
50 nose-l-1 chassis K 1 16 690,260,85 718,260,52
50 bow-cross chassis K 1 16 718,260,-52 718,260,52
100 nose-r chassis K 1 16 450,260,-85 718,260,-70
100 nose-l chassis K 1 16 450,260,85 718,260,70
100 bow-cross chassis K 1 16 718,260,-70 718,260,70
200 nose-r chassis K 1 16 450,260,-85 718,260,-85
200 nose-l chassis K 1 16 450,260,85 718,260,85
200 bow-cross chassis K 1 16 718,260,-85 718,260,85
50/100 leg-r-0 chassis K 1 13.5 -190,452,-245 -135,13.5,-245
50/100 leg-r-1 chassis K 1 13.5 -135,13.5,-245 -5,13.5,-215
50/100 leg-r-2 chassis K 1 13.5 -5,13.5,-215 90,356,-175
50/100 leg-l-0 chassis K 1 13.5 -190,452,245 -135,13.5,245
50/100 leg-l-1 chassis K 1 13.5 -135,13.5,245 -5,13.5,215
50/100 leg-l-2 chassis K 1 13.5 -5,13.5,215 90,356,175
200 leg-r-0 chassis K 1 15 -190,452,-245 -70,15,-230
200 leg-r-1 chassis K 1 15 -70,15,-230 90,356,-175
200 leg-l-0 chassis K 1 15 -190,452,245 -70,15,230
200 leg-l-1 chassis K 1 15 -70,15,230 90,356,175
500 leg-r chassis K 1 13.5 -150,455,-240 -70,13.5,-235
500 leg-l chassis K 1 13.5 -150,455,240 -70,13.5,235
50/100 strut-r chassis K 1 12.5 510,260,-85 572,566,-120
50/100 strut-l chassis K 1 12.5 510,260,85 572,566,120
50 brace-r chassis K 1 5 -152,149,-245 -138,137,30
50 brace-l chassis K 1 5 -138,137,30 -152,149,245
50/100 grip-r chassis K 4 19 -710,580,-290 -596,565,-290
50/100 grip-l chassis K 4 19 -710,548,318 -595.5,542.6,309.6
50 tape-r-0 chassis W 4 22.5 -700,578.7,-290 -670,574.7,-290
50 tape-r-1 chassis W 4 22.5 -611,567,-290 -589,564.1,-290
50 tape-l-0 chassis W 4 22.5 -706,547.8,317.7 -660,545.6,314.3
50 tape-l-1 chassis W 4 22.5 -625,544,311.8 -585.5,542.1,308.9
100 tape-l-0 chassis W 4 22.5 -692,547.1,316.7 -640,544.7,312.8
50/100 axle-rod axle K 1 10 450,200,-100 450,200,100
200 axle-rod axle K 1 15 450,200,-100 450,200,100
500 axle-rod axle K 1 16 450,200,-100 450,200,100
"""
AHEAD={"strut-r":.73,"strut-l":.73}
def part(k,id,bone,ink,axis,slot,rows,exp=12,role="body",over=(None,None,None)):
    """🥖️ One loft typed in rest-pose millimetres `(x, y, z, half, half)`, painted in the side elevation as it is seen from the right; `over` replaces the paint order of a view for a part that lies on another one."""
    rows=[(x/1000,y/1000+k.lift[1],z/1000,r/1000,t/1000) for x,y,z,r,t in rows]
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    order=tuple(v if o is None else o for v,o in zip((reach(2,-1),reach(0,1),reach(1,1)),over))
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=order,material=M[slot],role=role)
def tube(k,id,bone,ink,slot,a,b,r,t=None,role="body",over=(None,None,None)):
    """🥢️ A round member between two typed points in rest-pose millimetres at its true radius; with an end radius of zero a tapered pen stroke."""
    t=r if t is None else t
    a,b=[(p[0]/1000,p[1]/1000+k.lift[1],p[2]/1000) for p in (a,b)]
    r,t=r/1000,t/1000
    order=tuple(v if o is None else o for v,o in zip((max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),over))
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=order,role=role,material=M[slot])
def tubes(k,s,table):
    """🗂️ The frame as a table of round members: scales, id, bone, ink, material, radius and two ends."""
    for row in table.strip().splitlines():
        limits,id,bone,ink,slot,r,a,b=row.split()
        if s in limits.split("/"):
            tube(k,id,bone,ink,int(slot),[float(v) for v in a.split(",")],[float(v) for v in b.split(",")],float(r),over=(None,AHEAD.get(id),None))
def flank(y):
    """🧭️ How far the right wall of the tray stands out at a height above the floor edge."""
    return 250+(y-470)*86/210
def tray(k,s):
    """🛁️ The open raked tray as a toned floor plate and four white walls with toned inner skins below the white rim (1:500: one wedge with a toned top), with the traces of use on the right wall, the floor and the lip."""
    if s=="500":
        part(k,"tray","tray","W","y",0,TRAY,exp=12)
        part(k,"hollow","tray","L","y",0,[(250,680,0,425,300),(250,700,0,425,300)],role="texture")
        return
    for row in SHELL[s].strip().splitlines():
        id,ink,role,axis,above,*rows=row.split()
        part(k,"tray-"+id,"tray",ink,axis,0,[tuple(float(v) for v in section.split(",")) for section in rows],role=role,over=(None,None,None if above=="-" else float(above)))
    if s in ("50","100"):
        h={"50":8,"100":12}[s]
        part(k,"front-wall","tray","L","y",0,[(445-h/2,478,0,h,240),(659-h/2,640,0,h,306)],role="texture",over=(None,.716,None))
        part(k,"crust","tray","D","x",0,CRUST[s],exp=3,role="texture",over=(None,None,.5))
        part(k,"dent","tray","K","y",0,[(206,500,-flank(500)-2,5,4),(182,545,-flank(545)-2,40,4),(192,585,-flank(585)-2,5,4)],exp=3,role="texture",over=(.345,None,None))
        tube(k,"rust-run-0","tray","K",0,(40,662,-flank(662)-3),(46,585,-flank(585)-3),{"50":6,"100":10}[s],0,role="texture",over=(.346,None,None))
    if s=="50":
        tube(k,"rust-run-1","tray","K",0,(-40,664,-flank(664)-3),(-36,618,-flank(618)-3),5,0,role="texture",over=(.346,None,None))
        tube(k,"rust-run-2","tray","K",0,(420,664,-flank(664)-3),(424,604,-flank(604)-3),5,0,role="texture",over=(.346,None,None))
        tube(k,"lip-r","tray","K",0,(708,670,0),(706,677,-80),12,0,role="texture")
        tube(k,"lip-l","tray","K",0,(708,670,0),(706,677,80),12,0,role="texture")
        for i,(a,b) in enumerate(SCRAPES):
            tube(k,f"scrape-{i}","tray","K",0,a,b,5,0,role="texture",over=(None,None,.683))
def wheel(k,s):
    """🛞️ The one fat tyre as a black disc with a white rim disc proud of both sidewalls, hub and valve, all on the bone of the wheel."""
    ahead=(None,.725,None)
    if s in ("50","100"):
        part(k,"tyre","wheel","K","z",2,[(450,200,-50,172,172),(450,200,-28,200,200),(450,200,28,200,200),(450,200,50,172,172)],exp=2,over=ahead)
        part(k,"rim","wheel","W","z",3,[(450,200,-52,120,120),(450,200,52,120,120)],exp=2)
        part(k,"hub","wheel","K","z",3,[(450,200,-58,27,27),(450,200,58,27,27)],exp=2)
    else:
        part(k,"tyre","wheel","K","z",2,[(450,200,-50,200,200),(450,200,50,200,200)],exp=2,over=ahead)
    if s=="200":
        part(k,"rim","wheel","W","z",3,[(450,200,-57,115,115),(450,200,57,115,115)],exp=2)
    if s=="50":
        tube(k,"valve","wheel","K",2,(450,308,-53),(450,272,-53),6,0,role="texture")
        for name,z in (("r",-85),("l",85)):
            part(k,"bracket-"+name,"chassis","K","y",1,[(450,178,z,20,4),(450,262,z,20,4)])
def figure(k,s):
    wheel(k,s)
    tubes(k,s,TUBES)
    tray(k,s)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
