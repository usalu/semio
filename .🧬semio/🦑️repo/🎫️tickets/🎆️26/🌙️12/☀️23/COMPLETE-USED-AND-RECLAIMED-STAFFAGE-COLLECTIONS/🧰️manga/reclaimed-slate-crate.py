"""🖋️ Rows of thin slates stand on edge in a white slatted crate as a dark tone combed by black strokes; fifteen of them lie as a stepped double-lap patch on five white boards."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-slate-crate"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["slate-clean","slate-weathered","pallet-timber","crate-timber","lath-timber","sarking-timber"]
NOTES=text("Rows of thin slates stand on edge in a white slatted crate as a dark tone combed by black strokes; fifteen of them lie as a stepped double-lap patch on five white boards.","Reihen dünner Schiefer stehen hochkant in einer weißen Lattenkiste, ein dunkler Ton, von schwarzen Strichen gekämmt; fünfzehn davon liegen als gestufte Doppeldeckung auf fünf weißen Brettern.")
DECISIONS=bilingual_decisions([["Rows in tone-dark with a tone-light strip for the weathered tails, combed by black wedges that taper from the crate wall to the spine; where a patch slate leaves its row a black slot stays. White slats, the turned-away walls toned, white cleats with black nail heads, a split slat end and three grain strokes. Patch slates toned with a dark lapped head, two black nail holes in the top course, chipped tail corners and white lichen. Black pallet boards on toned blocks.","Reihen dunkel getönt mit hell getöntem Streifen für die verwitterten Fußenden, gekämmt von schwarzen Keilen, die von der Kistenwand zur Mitte auslaufen; wo ein Schiefer der Deckfläche seine Reihe verlässt, bleibt ein schwarzer Schlitz. Weiße Latten, die abgewandten Wände getönt, weiße Leisten mit schwarzen Nagelköpfen, ein gespaltenes Lattenende und drei Maserstriche. Schiefer der Deckfläche getönt mit dunklem überdecktem Kopf, zwei schwarzen Nagellöchern in der obersten Reihe, abgestoßenen Ecken und weißen Flechten. Schwarze Palettenbretter auf getönten Klötzen."],["The same rows with a third of the black wedges; plain toned slates, the lapped heads dark only in the top course; white slats and cleats without nails, one split end; black pallet plate and runners with toned blocks.","Dieselben Reihen mit einem Drittel der schwarzen Keile; schlichte getönte Schiefer, der überdeckte Kopf nur in der obersten Reihe dunkel; weiße Latten und Leisten ohne Nägel, ein gespaltenes Ende; schwarze Palettenplatte und Kufen mit getönten Klötzen."],["A hollow white crate with black gap bands round four dark-toned rows, the one tone, each upper row combed over its whole length by ten black wedges, six of them the slots the patch slates leave; the fifteen slates as toned plates parted by their contours on white boards; black pallet on nine blocks.","Eine hohle weiße Kiste mit schwarzen Fugenbändern um vier dunkel getönte Reihen, der eine Ton, jede obere Reihe auf ganzer Länge von zehn schwarzen Keilen gekämmt, sechs davon die Schlitze, die die Schiefer der Deckfläche hinterlassen; die fünfzehn Schiefer als getönte Platten, durch ihre Kontur getrennt, auf weißen Brettern; schwarze Palette auf neun Klötzen."],["A sign: black pallet, white walls with one black gap band each round two toned slate blocks; the patch is one toned field, a strip per board, between white board ends.","Ein Zeichen: schwarze Palette, weiße Wände mit je einem schwarzen Fugenband um zwei getönte Schieferblöcke; die Deckfläche ist ein getöntes Feld, ein Streifen je Brett, zwischen weißen Brettenden."]],["True pallet, crate, rows, slates and boards; walls 45 mm at 1:200 and 75 mm at 1:500 instead of 20 mm slats on 25 mm cleats, boards 30 mm under a slate strip of 60 mm at 1:500.","Wahre Palette, Kiste, Reihen, Schiefer und Bretter; Wände 45 mm bei 1:200 und 75 mm bei 1:500 statt 20-mm-Latten auf 25-mm-Leisten, Bretter 30 mm unter einem Schieferstreifen von 60 mm bei 1:500."],["The single 5 mm slates of the rows, the chips of the packed slates, fork scuffs; the laths from 1:100, the fillet from 1:200, the lower rows at 1:500, which nothing shows.","Die einzelnen 5-mm-Schiefer der Reihen, die Abplatzungen der gestapelten Schiefer, Gabelspuren; die Latten der Lagen ab 1:100, die Keilleiste ab 1:200, die unteren Reihen bei 1:500, die nirgends sichtbar sind."])
VOLUME_DECISIONS=DECISIONS
SLATES=(("c0-0",78,359,-352.5),("c0-1",78,359,-149),("c0-2",78,359,54.5),("c1-0",78,359,-253.5),("c1-1",78,359,-50),("c1-2",78,359,153.5),("c2-0",422,359,-352.5),("c2-1",422,359,-149),("c2-2",422,359,54.5),("c3-0",422,359,-253.5),("c3-1",422,359,-50),("c3-2",422,359,153.5),("c4-0",78,144,-352.5),("c4-1",78,144,-149),("c4-2",78,144,54.5))
BOARDS=((378,144),(378,284),(378,424),(400,144),(400,284))
SLATS=((144,239),(337,432),(494,589))
BLOCK_X=(("rear",(0,100)),("mid",(327,473)),("front",(700,800)))
BLOCK_Z=(("right",(-600,-455)),("centre",(-73,73)),("left",(455,600)))
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body",views="efp",d3=True):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=tuple(depth if view in views else None for view,depth in zip("efp",(reach(2,-1),reach(0,1),reach(1,1)))),material=material,role=role,d3=d3)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture"):
    """🖌️ As the library stroke, with the same true depth for the side elevation."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def slab(k,id,bone,ink,slot,x,y,z,role="body",views="efp"):
    """🧱️ One sharp box from its three spans in millimetres, with its rectangle in the named views."""
    (x0,x1),(y0,y1),(z0,z1)=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    y0,y1=y0+k.lift[1],y1+k.lift[1]
    k.box(id,bone,SWATCH[ink],((x0+x1)/2,(y0+y1)/2,(z0+z1)/2),(x1-x0,y1-y0,z1-z0),material=M[slot],role=role)
    if "e" in views:
        k.el(id,bone,P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)]),SWATCH[ink],role=role,z=-z0)
    if "f" in views:
        k.fr(id,bone,P([(z0,y0),(z1,y0),(z1,y1),(z0,y1)]),SWATCH[ink],role=role,z=x1)
    if "p" in views:
        k.pl(id,bone,P([(x0,z0),(x1,z0),(x1,z1),(x0,z1)]),SWATCH[ink],role=role,z=y1)
def wedge(k,id,bone,x0,x1,y,h,z,peak,tip):
    """🪒 One comb stroke through a row: an upright blade, thick at the crate wall and thin at the spine."""
    profile(k,id,bone,"K","x",M[0],f"{x0},{y},{z},{h},{peak} {x1},{y},{z},{h},{tip}",exp=12,role="texture")
def slate(k,name,x,y,z,ink,head,slot=1,cut=None):
    """🪨 One patch slate on its own bone, plain or with lost tail corners; the front view draws its tail and its lapped head as parts of their own, so that the course above lies over them."""
    bone=f"slate-{name}"
    end={None:f"{x+300},{y+100},{z-2.5},100,2.5",
         "both":f"{x+280},{y+100},{z-2.5},100,2.5 {x+300},{y+100},{z-2.5},82,2.5",
         "upper":f"{x+276},{y+100},{z-2.5},100,2.5 {x+300},{y+88},{z-2.5},88,2.5",
         "lower":f"{x+276},{y+100},{z-2.5},100,2.5 {x+300},{y+113},{z-2.5},87,2.5"}[cut]
    profile(k,bone,bone,ink,"x",M[slot],f"{x},{y+100},{z-2.5},100,2.5 "+end,exp=12,views="ep")
    profile(k,bone,bone,ink,"x",M[slot],f"{x+200},{y+100},{z-2.5},100,2.5 "+end,exp=12,views="f",d3=False)
    for part,u0,u1 in (("head",0,200),) if name[1] in "34" else (("top",0,100),("middle",100,200)):
        profile(k,f"{bone}-{part}",bone,head,"x",M[0],f"{x+u0},{y+100},{z-2.5},100,2.5 {x+u1},{y+100},{z-2.5},100,2.5",exp=12,views="f",d3=False)
def dot(k,id,bone,ink,slot,x,y,z,r):
    """⚫ One round mark on the face of a slate."""
    profile(k,id,bone,ink,"z",M[slot],f"{x},{y},{z-6.5},{r},{r} {x},{y},{z-4.5},{r},{r}",exp=2,role="texture")
def board(k,n,x,y,back,face):
    profile(k,f"board-{n}",f"board-{n}","W","z",M[5],f"{(face+back)/2},{y+70},-520,{(back-face)/2},70 {(face+back)/2},{y+70},520,{(back-face)/2},70",exp=12)
def cleats(k):
    for name,x in (("rear",(30,55)),("front",(745,770))):
        for side,z in (("right",(-570,-500)),("mid",(-35,35)),("left",(500,570))):
            slab(k,f"cleat-{name}-{side}","crate","W",3,x,(144,589),z)
    for side,z in (("right",(-570,-545)),("left",(545,570))):
        for name,x in (("rear",(55,125)),("front",(675,745))):
            slab(k,f"cleat-{side}-{name}","crate","W",3,x,(144,589),z)
def slats(k):
    for n,y in enumerate(SLATS):
        slab(k,f"slat-right-{n+1}","crate","W",3,(55,745),y,(-545,-525))
        slab(k,f"slat-left-{n+1}","crate","L",3,(55,745),y,(525,545))
        slab(k,f"slat-rear-{n+1}","crate","W",3,(55,75),y,(-525,525))
        slab(k,f"slat-front-{n+1}","crate","L",3,(725,745),y,(-525,525))
def rows(k):
    for bone,x0,xt,x1,y0,y1 in (("row-t1-a",78,278,376,144,342),("row-t1-b",424,622,720,144,342),("row-t2-a",78,278,376,359,557),("row-t2-b",424,622,720,359,557)):
        slab(k,bone+"-pack",bone,"D",0,(x0,x1),(y0,y1),(-521,521))
        slab(k,bone+"-tails",bone,"L",1,(xt,x1+1),(y0,y1+1),(-522,522),role="texture")
def fifty(k):
    for name,x in BLOCK_X:
        slab(k,f"bottom-board-{name}","pallet","K",2,x,(0,22),(-600,600))
        for side,z in BLOCK_Z:
            slab(k,f"block-{name}-{side}","pallet","L",2,x,(22,100),z)
    for side,z in BLOCK_Z:
        slab(k,f"cross-board-{side}","pallet","K",2,(0,800),(100,122),z)
    for n,x in enumerate(((0,145),(186,286),(327,473),(514,614),(655,800))):
        slab(k,f"deck-board-{n+1}","pallet","K",2,x,(122,144),(-600,600))
    cleats(k)
    slats(k)
    for n,(y,dz) in enumerate(((198,10),(378,-9),(536,8))):
        for name,z in (("right",-535),("mid",0),("left",535)):
            slab(k,f"nail-front-{name}-{n+1}","crate","K",3,(770,771),(y-6,y+6),(z+dz-6,z+dz+6),role="texture")
        for name,x in (("rear",90),("front",710)):
            slab(k,f"nail-right-{name}-{n+1}","crate","K",3,(x+dz-6,x+dz+6),(y-6,y+6),(-571,-570),role="texture")
    profile(k,"slat-right-2-split","crate","K","x",M[3],"540,392,-546,1,1 675,398,-546,8,1",exp=12,role="texture")
    stroke(k,"slat-right-3-grain","crate","K",M[3],"170,556,-545,4 390,548,-545,0")
    stroke(k,"slat-right-1-grain","crate","K",M[3],"610,178,-545,4 350,186,-545,0")
    stroke(k,"slat-front-3-grain","crate","K",M[3],"745,530,-455,4 745,544,-180,0")
    stroke(k,"slat-front-1-grain","crate","K",M[3],"745,206,450,4 745,192,150,0")
    rows(k)
    for bone,near,far,y,zs in (
        ("row-t2-a",77,330,458.5,(-497,-452,-405,-355,-304,-256,-206,-151.5,-103,-52.5,-3,52,99,151,203,246,295,341,389,434,485)),
        ("row-t2-b",722,452,458.5,(-488,-446,-399,-355,-309,-256,-199,-151.5,-98,-52.5,5,52,104,151,196,243,287,338,382,431,493)),
        ("row-t1-a",77,350,243.5,(-484,-441,-396,-355,-300,-251,-203,-151.5,-101,-48,2,52,101,149,201,250,297,344,392,440,489)),
        ("row-t1-b",722,440,243.5,(-499,-455,-411,-361,-314,-262,-211,-158,-107,-59,-6,46,95,147,192,238,291,333,386,429,478))):
        for n,z in enumerate(zs):
            wedge(k,f"{bone}-comb-{n+1:02d}",bone,near,far,y,99.7,z,5.5,1.5)
    for row,x,y in (("t1-a",168,319),("t1-b",514,319)):
        slab(k,f"row-{row}-nail-hole",f"row-{row}","K",0,(x-7,x+7),(y-7,y+7),(-523,-521),role="texture")
    for n,x in enumerate((128,283,472,627)):
        slab(k,f"lath-{n+1}","laths","W",4,(x,x+45),(344,358),(-520,520))
    for n,(x,y) in enumerate(BOARDS):
        board(k,n,x,y,x+22,x)
    for n,x,y,a,b in ((0,378,190,-505,-380),(1,378,350,500,385),(2,378,470,-510,-400),(3,400,222,505,395),(4,400,326,-500,-375)):
        profile(k,f"board-{n}-grain",f"board-{n}","K","z",M[5],f"{x},{y},{min(a,b)},1.5,{4.5 if a<b else .5} {x},{y+6},{max(a,b)},1.5,{4.5 if a>b else .5}",exp=2,role="texture")
    profile(k,"fillet","fillet","K","z",M[5],"406,446.5,-520,6,22.5 406,446.5,520,6,22.5",exp=12)
    cuts={"c0-1":"both","c1-0":"upper","c1-2":"lower","c2-1":"upper","c3-1":"both","c4-1":"lower"}
    inks={"c0-2":"W","c1-1":"W","c3-2":"W","c2-0":"D"}
    for name,x,y,z in SLATES:
        slate(k,name,x,y,z,inks.get(name,"L"),"D",cut=cuts.get(name))
        profile(k,f"slate-{name}-lap",f"slate-{name}","D","x",M[0],f"{x+4},{y+100},{z-5},95,.6 {x+200},{y+100},{z-5},95,.6",exp=12,role="texture",views="ep")
    for name,x,y,z in SLATES[12:]:
        dot(k,f"slate-{name}-hole-1",f"slate-{name}","K",0,x+90,y+25,z,8)
        dot(k,f"slate-{name}-hole-2",f"slate-{name}","K",0,x+90,y+175,z,8)
    for name,du,dv,rx,ry in (("c0-0",252,58,26,13),("c0-1",246,132,20,15),("c1-0",262,46,22,12),("c1-2",240,120,27,14),("c2-0",256,140,24,16),("c2-2",246,62,21,13),("c3-1",250,42,25,12),("c4-0",248,150,23,15),("c4-2",262,70,28,13)):
        x,y,z=next(v[1:] for v in SLATES if v[0]==name)
        profile(k,f"slate-{name}-lichen",f"slate-{name}","W","z",M[1],f"{x+du},{y+dv},{z-6},{rx},{ry} {x+du},{y+dv},{z-4.5},{rx},{ry}",exp=2,role="texture")
def hundred(k):
    for name,x in BLOCK_X:
        slab(k,f"runner-{name}","pallet","K",2,x,(0,22),(-600,600))
        for side,z in BLOCK_Z:
            slab(k,f"block-{name}-{side}","pallet","L",2,x,(22,100),z)
    slab(k,"deck","pallet","K",2,(0,800),(100,144),(-600,600))
    cleats(k)
    slats(k)
    profile(k,"slat-right-2-split","crate","K","x",M[3],"470,390,-546,1,1 675,398,-546,11,1",exp=12,role="texture")
    rows(k)
    for bone,near,far,y,zs in (
        ("row-t2-a",77,330,458.5,(-440,-355,-256,-151.5,-52.5,52,151,262,370,455)),
        ("row-t2-b",722,452,458.5,(-455,-355,-256,-151.5,-52.5,52,151,248,344,440)),
        ("row-t1-a",77,350,243.5,(-440,-330,-215,-110,95,205,325,445)),
        ("row-t1-b",722,440,243.5,(-430,-320,-220,-105,110,215,330,435))):
        for n,z in enumerate(zs):
            wedge(k,f"{bone}-comb-{n+1:02d}",bone,near,far,y,99.7,z,10,2)
    for n,(x,y) in enumerate(BOARDS):
        board(k,n,x,y,x+22,x)
    profile(k,"fillet","fillet","K","z",M[5],"406,446.5,-520,6,22.5 406,446.5,520,6,22.5",exp=12)
    inks={"c0-2":"W","c1-1":"W","c3-2":"W"}
    for name,x,y,z in SLATES:
        slate(k,name,x,y,z,inks.get(name,"L"),"D" if name[1]=="4" else inks.get(name,"L"))
    for name,x,y,z in SLATES[12:]:
        profile(k,f"slate-{name}-lap",f"slate-{name}","D","x",M[0],f"{x+4},{y+100},{z-5.5},95,1.2 {x+200},{y+100},{z-5.5},95,1.2",exp=12,role="texture",views="ep")
def two_hundred(k):
    for name,x in BLOCK_X:
        for side,z in BLOCK_Z:
            slab(k,f"foot-{name}-{side}","pallet","K",2,x,(0,100),z)
    slab(k,"deck","pallet","K",2,(0,800),(100,144),(-600,600))
    slab(k,"wall-right","crate","W",3,(30,770),(144,589),(-570,-525))
    slab(k,"wall-left","crate","W",3,(30,770),(144,589),(525,570))
    slab(k,"wall-rear","crate","W",3,(30,75),(144,589),(-525,525))
    slab(k,"wall-front","crate","W",3,(725,770),(144,589),(-525,525))
    for n,y in enumerate(((239,337),(432,494))):
        slab(k,f"gap-right-{n+1}","crate","K",3,(125,675),y,(-576,-570),role="texture")
        slab(k,f"gap-left-{n+1}","crate","K",3,(125,675),y,(570,576),role="texture")
        for bay,z in (("right",(-500,-35)),("left",(35,500))):
            slab(k,f"gap-rear-{bay}-{n+1}","crate","K",3,(24,30),y,z,role="texture")
            slab(k,f"gap-front-{bay}-{n+1}","crate","K",3,(770,776),y,z,role="texture")
    for bone,x,y in (("row-t1-a",(78,376),(144,344)),("row-t1-b",(424,722),(144,344)),("row-t2-a",(78,376),(344,556)),("row-t2-b",(424,722),(344,556))):
        slab(k,bone+"-pack",bone,"D",0,x,y,(-521,521))
    for n,z in enumerate((-452,-355,-256,-151.5,-52.5,52,151,262,358,455)):
        wedge(k,f"row-t2-a-comb-{n+1:02d}","row-t2-a",77,340,450,108,z,20,4)
    for n,z in enumerate((-460,-355,-256,-151.5,-52.5,52,151,248,350,446)):
        wedge(k,f"row-t2-b-comb-{n+1:02d}","row-t2-b",723,462,450,108,z,20,4)
    for n,(x,y) in enumerate(BOARDS):
        board(k,n,x,y,x+22,x)
    for name,x,y,z in SLATES:
        slate(k,name,x,y,z,"D","D")
def sign(k):
    slab(k,"pallet-slab","pallet","K",2,(0,800),(0,144),(-600,600))
    slab(k,"wall-right","crate","W",3,(30,770),(144,589),(-570,-495))
    slab(k,"wall-left","crate","W",3,(30,770),(144,589),(495,570))
    slab(k,"wall-rear","crate","W",3,(30,105),(144,589),(-495,495))
    slab(k,"wall-front","crate","W",3,(695,770),(144,589),(-495,495))
    slab(k,"gap-right","crate","K",3,(160,640),(315,415),(-585,-570),role="texture")
    slab(k,"gap-left","crate","K",3,(160,640),(315,415),(570,585),role="texture")
    slab(k,"gap-rear","crate","K",3,(15,30),(315,415),(-450,450),role="texture")
    slab(k,"gap-front","crate","K",3,(770,785),(315,415),(-450,450),role="texture")
    slab(k,"row-t2-a-pack","row-t2-a","D",0,(105,396),(144,570),(-495,495))
    slab(k,"row-t2-b-pack","row-t2-b","D",0,(404,695),(144,570),(-495,495))
    for n,(x,y) in enumerate(BOARDS):
        board(k,n,x,y,x+22,x-8)
        u0,u1=((45,140),(0,140),(0,140),(0,140),(0,85))[n]
        profile(k,f"cover-{n}",f"board-{n}","D","z",M[1],f"{x-38},{y+(u0+u1)/2},-353,30,{(u1-u0)/2} {x-38},{y+(u0+u1)/2},353,30,{(u1-u0)/2}",exp=12,role="texture")
def figure(k,s):
    {"50":fifty,"100":hundred,"200":two_hundred,"500":sign}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
