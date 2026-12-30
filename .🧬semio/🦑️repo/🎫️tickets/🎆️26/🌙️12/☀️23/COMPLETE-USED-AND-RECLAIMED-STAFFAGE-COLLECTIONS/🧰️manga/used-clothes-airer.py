"""🧺️ A folded wing airer leans on its laundry basket: a flat grid of black rails in a white frame between black wings and black legs over a white slotted tub; opened, the level grid stands on a black X of legs and six cloths hang from it, white tea towels with black stripes, toned terry towels and a pillowcase with a dark hem."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-clothes-airer"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["steel-coated","wire-pvc","pp-yellowed","pp-basket","cloth-tape","zinc-steel","beech-peg","rust","cotton-woven","cotton-terry","cotton-percale"]
NOTES=text("A folded wing airer leans on its laundry basket: a flat grid of black rails in a white frame between black wings and black legs over a white slotted tub; opened, the level grid stands on a black X of legs and six cloths hang from it, white tea towels with black stripes, toned terry towels and a pillowcase with a dark hem.","Ein zusammengeklappter Flügelwäscheständer lehnt an seinem Wäschekorb: ein flaches Gitter schwarzer Stäbe in einem weißen Rahmen zwischen schwarzen Flügeln und schwarzen Beinen vor einer weißen Wanne mit Schlitzen; geöffnet steht das waagrechte Gitter auf einem schwarzen X aus Beinen und sechs Tücher hängen daran, weiße Geschirrtücher mit schwarzen Streifen, getönte Frotteetücher und ein Kissenbezug mit dunklem Saum.")
DECISIONS=bilingual_decisions([["White rack frame between black wings and black legs, all with bent corners; eleven rack rails of which one sags and nine wing rails with one gap; white hinge knuckles, saddles, rivets and sleeves, one black taped foot and a white tape winding; white basket with a black line under its rim, slots, toned shadow sides and a notch; cloths with stripes, borders, a hem and tapered folds.","Weißer Rahmen zwischen schwarzen Flügeln und schwarzen Beinen, alle mit gebogenen Ecken; elf Stäbe im Mittelteil, davon einer durchhängend, und neun Flügelstäbe mit einer Lücke; weiße Gelenkknöpfe, Sättel, Niete und Fußhülsen, ein schwarz umklebter Fuß und eine weiße Bandwicklung; weißer Korb mit schwarzer Linie unter dem Rand, Schlitzen, getönten Schattenseiten und einer Kerbe; Tücher mit Streifen, Borten, Saum und spitz zulaufenden Falten."],["White rack frame between black wings and black legs with cut corners, six rack rails and nine wing rails, black knuckles and saddles; white basket with four slots; each cloth with one stripe or border and the tea towels with one fold.","Weißer Rahmen zwischen schwarzen Flügeln und schwarzen Beinen mit abgeschrägten Ecken, sechs Stäbe im Mittelteil und neun an den Flügeln, schwarze Gelenke und Sättel; weißer Korb mit vier Schlitzen; jedes Tuch mit einem Streifen oder einer Borte, die Geschirrtücher mit einer Falte."],["White rack frame between straight black wings and legs, five rack rails and two per wing where the cloths hang; white tub with a black rim and a black floor; white cloths, toned terry towels, one black hem.","Weißer Rahmen zwischen geraden schwarzen Flügeln und Beinen, fünf Stäbe im Mittelteil und zwei je Flügel, wo die Tücher hängen; weiße Wanne mit schwarzem Rand und schwarzem Boden; weiße Tücher, getönte Frotteetücher, ein schwarzer Saum."],["A sign: three white plates with one black bar on six black strokes, a white tub with a black inside, four white cloths and two black ones.","Ein Zeichen: drei weiße Platten mit einem schwarzen Balken auf sechs schwarzen Strichen, eine weiße Wanne mit schwarzem Inneren, vier weiße Tücher und zwei schwarze."]],["True 1.82 m opened length, 0.55 m width and 0.90 m height on tubes of 20 and 16 mm; the rails are drawn at least 6 mm thick so that the grid carries, the white rack frame 32 mm at 1:200; seen from above only the rails that stay apart in the folded pack are drawn.","Wahre 1,82 m Länge geöffnet, 0,55 m Breite und 0,90 m Höhe auf Rohren von 20 und 16 mm; die Stäbe sind mindestens 6 mm dick gezeichnet, damit das Gitter trägt, der weiße Rahmen 32 mm bei 1:200; von oben sind nur die Stäbe gezeichnet, die im gefalteten Paket getrennt bleiben."],["Terry pattern, cable tie; from 1:100 on pegs, rivets, foot sleeves, tape, rust, notch and sag, from 1:200 on slots, stripes, folds and bent corners, at 1:500 the single rails and knuckles.","Frotteemuster, Kabelbinder; ab 1:100 Klammern, Niete, Fußhülsen, Klebeband, Rost, Kerbe und Durchhang, ab 1:200 Schlitze, Streifen, Falten und gebogene Ecken, bei 1:500 einzelne Stäbe und Gelenke."])
VOLUME_DECISIONS=DECISIONS
FAR=-.6
def mm(p):
    return tuple(v/1000 for v in p)
def reach(k,bone,a,b,r):
    """📏️ The foremost point ahead of a member, its paint order in the front view."""
    return max(k.W(bone,mm(a))[0],k.W(bone,mm(b))[0])+r/1000
def bar(k,id,bone,ink,slot,a,b,r,near,over,role="detail"):
    """🥢️ A round tube between two points `(u, v, w)` of its bone in millimetres; `near` orders the side view, `over` the plan."""
    k.cone(id,bone,SWATCH[ink],mm(a),mm(b),r/1000,r/1000,z=(near,reach(k,bone,a,b,r),over),role=role,local=True,material=M[slot])
def plain(k,id,bone,ink,slot,a,b,r,near,over):
    """🖤️ A tube at its true width: no key line in the drawing, an outline in the body."""
    bar(k,id,bone,ink,slot,a,b,r,near,over,role="detail" if k.m else "texture")
def drum(k,id,bone,ink,slot,a,b,r,near,over,role="body"):
    """🛢️ A round fitting with flat ends."""
    k.limb(id,bone,SWATCH[ink],[(*mm(p),r/1000,r/1000) for p in (a,b)],e=2,z=(near,reach(k,bone,a,b,r)+.001,over),material=M[slot],turn=False,role=role)
def slab(k,id,bone,ink,slot,u0,u1,v,w,hv,hw,near,over,role="body"):
    """📦️ A square part along the frame of its bone."""
    k.limb(id,bone,SWATCH[ink],[(u/1000,v/1000,w/1000,hv/1000,hw/1000) for u in (u0,u1)],e=12,z=(near,reach(k,bone,(u0,v,w),(u1,v,w),0)+.001,over),material=M[slot],role=role)
def plate(k,id,bone,u0,u1,v,hv,hw,near,over,edge,end):
    """⬜️ A tube frame as one white plate; from the front, where it stands on edge, it is a black stroke."""
    rows=[(u/1000,v/1000,0,hv/1000,hw/1000) for u in (u0,u1)]
    k.limb(id,bone,"white",rows,e=12,z=(near,None,over),role="body" if k.m else edge,material=M[0])
    k.limb(id,bone,"black",rows,e=12,z=(None,reach(k,bone,(u0,v,0),(u1,v,0),0)+.001,None),role=end,d3=False,material=M[0])
def pair(call,k,id,bone,ink,slot,a,b,r,near,over):
    """👯️ The same member on the far left and the near right side."""
    call(k,id+"-l",bone,ink,slot,a,b,r,FAR+near,over)
    call(k,id+"-r",bone,ink,slot,(a[0],a[1],-a[2]),(b[0],b[1],-b[2]),r,near,over)
def quarter(points,cx=0,cz=0):
    """⭕️ The closed outline of four mirrored corners, one typed as `(x, z)` in millimetres."""
    ring=[]
    for sx,sz,step in ((1,1,1),(-1,1,-1),(-1,-1,1),(1,-1,-1)):
        ring+=[((cx+sx*x)/1000,(cz+sz*z)/1000) for x,z in points[::step]]
    return ring
def ring(k,id,ink,outer,inner,y0,y1,taper=None,role="body"):
    """🪣️ A wall of the basket pushed up about its centre, open inside when `inner` is given."""
    if k.m:
        turn=lambda pts:[(z,x) for x,z in quarter(pts)]
        k.m.ext(id,"basket",SWATCH[ink],"top",turn(outer),y0/1000,y1/1000,taper=taper,holes=[turn(inner)] if inner else None,centre=(-.16,0,.0665),material=M[3],role=role)
def sheet(k,id,ink,z,el=None,fr=None,pl=None,role="body"):
    """✏️ The drawing of a basket part: polygons in millimetres `(x, y)`, `(z, y)` and a mirrored plan corner."""
    if el: k.el(id,"basket",P([mm(p) for p in el]),SWATCH[ink],role=role,z=z)
    if fr: k.fr(id,"basket",P([mm(p) for p in fr]),SWATCH[ink],role=role,z=z)
    if pl: k.pl(id,"basket",P(quarter(pl,-160,66.5)),SWATCH[ink],role=role,z=z)
def slot(k,id,a,b,r,el=None,fr=None):
    """🕳️ A ventilation slot as a black groove on the leaning wall."""
    k.cone(id,"basket","black",mm(a),mm(b),r/1000,r/1000,z=(el,fr,None),material=M[3])
def plane(k,id,ink,axis,rows,el=None,fr=None,pl=None):
    """🌗️ A thin hard plane lying on the basket."""
    k.loft(id,"basket",SWATCH[ink],axis,[mm(r) for r in rows],e=12,z=(el,fr,pl),role="texture",material=M[3])
LYING={"tea-towel-1":(-160,6,66.5,250,175,-.50),"guest-towel-1":(-240,15,96.5,150,125,-.48),"tea-towel-2":(-160,24,66.5,250,175,-.49),"pillowcase":(-190,31,86.5,200,150,-.47),"tea-towel-3":(-160,38,66.5,250,175,-.45),"guest-towel-2":(-90,47,36.5,150,125,-.46)}
def cloth(k,id,ink,material,hy,plan="body"):
    """🧻️ A cloth lying in the basket; its far edge there is its upper edge on the rail; `plan` is its contour seen from above."""
    x,y,z,hx,hz,near=LYING[id]
    y=max(y,hy)
    rows=[mm((x+d,y,z,hy,hz)) for d in (-hx,hx)]
    k.loft(id,id,SWATCH[ink],"x",rows,e=12,z=(near,-.5+y/1000,None),material=M[material])
    k.loft(id,id,SWATCH[ink],"x",rows,e=12,z=(None,None,-.2+y/1000),role=plan,d3=False,material=M[material])
def mark(k,id,name,ink,material,dx,z0,z1,r0,r1,hy,dx1=None,e=12):
    """🪡️ A stripe, hem or fold across a cloth through both faces, from `z0` to `z1` below its centre line."""
    x,y,z,hx,hz,near=LYING[id]
    y=max(y,hy)
    rows=[mm((x+dx,y,z+z0,r0,hy)),mm((x+(dx if dx1 is None else dx1),y,z+z1,r1,hy))]
    k.loft(id+"-"+name,id,SWATCH[ink],"z",rows,e=e,z=(near+.002,None,-.199+y/1000),role="texture",material=M[material])
RIM50=((318,150),(313,176),(298,198),(276,213),(250,218))
WALL50=((310,150),(305,173),(292,192),(273,205),(250,210))
HOLE50=((304,150),(299,171),(288,188),(271,199),(250,204))
def basket50(k):
    ring(k,"floor","D",((276,134),(271,154),(260,170),(243,181),(223,185)),None,0,3)
    ring(k,"wall","W",WALL50,HOLE50,0,250,[.894,1])
    ring(k,"rim-shadow","K",((314,150),(309,175),(295,195),(275,209),(250,214)),HOLE50,238,250)
    ring(k,"rim","W",RIM50,HOLE50,250,270)
    sheet(k,"wall","W",-.3,el=[(-437,0),(117,0),(150,250),(-470,250)],fr=[(-121,0),(254,0),(276.5,250),(-143.5,250)])
    sheet(k,"rim-shadow","K",-.29,el=[(-474,238),(154,238),(154,250),(-474,250)],fr=[(-147.5,238),(280.5,238),(280.5,250),(-147.5,250)],role="texture")
    sheet(k,"rim","W",-.28,el=[(-478,250),(158,250),(158,270),(-478,270)],fr=[(-151.5,250),(284.5,250),(284.5,270),(-151.5,270)],pl=RIM50)
    sheet(k,"well","W",-.27,pl=HOLE50)
    sheet(k,"floor","D",-.26,pl=((271,134),(267,153),(257,168),(242,178),(223,182)))
    plane(k,"shade-front","L","y",((121,8,66.5,2,130),(149.5,238,66.5,2,146)),fr=-.295)
    plane(k,"shade-side","L","y",((31,8,-122,29,2),(44,238,-142.5,42,2)),el=-.295)
    plane(k,"shade-well","L","y",((-428,6,66.5,3,120),(-459,236,66.5,3,142)))
    plane(k,"shade-back","L","y",((-160,8,255,220,2),(-160,238,275.5,246,2)))
    for n,(a,b) in enumerate(((-362,-374),(-300,-309),(-238,-244),(-176,-179),(-114,-114),(-52,-49),(10,16))):
        slot(k,f"slot-{n+1}",(a,66,-125),(b,186,-135.5),7,el=-.294)
        slot(k,f"slot-back-{n+1}",(a,66,258),(b,186,268.5),7)
    for n,(a,b) in enumerate(((-31,-35),(17.5,15.5),(66.5,66.5),(115.5,117.5),(164,168))):
        slot(k,f"slot-front-{n+1}",(125,66,a),(137.5,164,b),7,fr=-.294)
    plane(k,"grip-front","K","z",((144,207,16,6,13),(144,207,117,6,13)),fr=-.293)
    plane(k,"notch","K","x",((-60,263,281,8,5),(-10,263,281,8,5)),pl=-.27)
    plane(k,"tie","K","x",((-46,258,-149,14,5),(-36,258,-149,14,5)),el=-.27,pl=-.265)
def linen50(k):
    for id in ("tea-towel-1","tea-towel-2","tea-towel-3"): cloth(k,id,"W",8,3)
    for id in ("guest-towel-1","guest-towel-2"): cloth(k,id,"L",9,6)
    cloth(k,"pillowcase","W",10,4)
    for n,x in enumerate((-226,-200,200,226)): mark(k,"tea-towel-1",f"stripe-{n+1}","K",8,x,-175,175,6,6,4)
    for n,x in enumerate((-205,205)): mark(k,"tea-towel-2",f"stripe-{n+1}","K",8,x,-175,175,14,14,4)
    for n,z in enumerate((112,138)): mark(k,"tea-towel-3",f"stripe-{n+1}","K",8,0,z-6,z+6,250,250,4)
    mark(k,"tea-towel-1","fold","K",8,-80,-172,60,8,1,4.2,-104)
    mark(k,"tea-towel-2","fold","K",8,60,-172,90,8,1,4.2,96)
    mark(k,"tea-towel-3","fold-1","K",8,-150,-172,40,9,1,4.2,-184)
    mark(k,"tea-towel-3","fold-2","K",8,128,-172,-20,7,1,4.2,150)
    mark(k,"tea-towel-3","shade","L",8,232,-172,104,3,18,3.8)
    for id in ("guest-towel-1","guest-towel-2"):
        mark(k,id,"border-1","K",9,0,70,84,150,150,7)
        mark(k,id,"border-2","W",9,0,92,106,150,150,7)
        mark(k,id,"fold","K",9,-62,-122,20,8,1,7.2,-80)
    mark(k,"pillowcase","hem","D",10,172,-150,150,26,26,5)
    mark(k,"pillowcase","seam","K",10,140,-150,150,5,5,5.4)
    mark(k,"pillowcase","fold","K",10,-60,-147,50,8,1,5.2,-92)
def airer50(k):
    pair(bar,k,"leg-a-side","leg-a","K",0,(-15,0,243),(1087.8,0,243),10,.01,.01)
    pair(bar,k,"leg-a-bend-1","leg-a","K",0,(1087.8,0,243),(1109,0,234.2),10,.01,.01)
    pair(bar,k,"leg-a-bend-2","leg-a","K",0,(1109,0,234.2),(1117.8,0,213),10,.01,.01)
    bar(k,"leg-a-floor","leg-a","K",0,(1117.8,0,-213),(1117.8,0,213),10,.01,.01)
    pair(bar,k,"leg-b-side","leg-b","K",0,(-528.9,0,221),(528.9,0,221),10,0,0)
    pair(bar,k,"leg-b-bend-1","leg-b","K",0,(-528.9,0,221),(-550.1,0,212.2),10,0,0)
    pair(bar,k,"leg-b-bend-2","leg-b","K",0,(-550.1,0,212.2),(-558.9,0,191),10,0,0)
    bar(k,"leg-b-floor","leg-b","K",0,(-558.9,0,-191),(-558.9,0,191),10,0,0)
    pair(bar,k,"catch-arm","leg-b","K",2,(528.9,0,221),(550,16,221),8,0,0)
    pair(bar,k,"frame-side","airer","W",0,(-480,0,265),(480,0,265),10,.02,.03)
    bar(k,"frame-end-a","airer","W",0,(-510,0,-235),(-510,0,235),10,.02,.03)
    bar(k,"frame-end-b","airer","W",0,(510,0,-235),(510,0,235),10,.02,.03)
    pair(bar,k,"bend-a-1","airer","W",0,(-480,0,265),(-501.2,0,256.2),10,.02,.03)
    pair(bar,k,"bend-a-2","airer","W",0,(-501.2,0,256.2),(-510,0,235),10,.02,.03)
    pair(bar,k,"bend-b-1","airer","W",0,(480,0,265),(501.2,0,256.2),10,.02,.03)
    pair(bar,k,"bend-b-2","airer","W",0,(501.2,0,256.2),(510,0,235),10,.02,.03)
    for side,w,far in (("l",1,FAR),("r",-1,0)):
        slab(k,"catch-"+side,"leg-b","K",2,538,562,20,w*243,6,29,far+.005,.02)
        slab(k,"saddle-"+side,"airer","W",2,-377,-343,-8,w*254,24,24,far+.04,.05)
        drum(k,"sleeve-a-"+side,"leg-a","W" if w>0 else "K",2 if w>0 else 4,(1117.8,0,w*112),(1117.8,0,w*198),13,far+.015,.015)
        drum(k,"sleeve-b-"+side,"leg-b","W",2,(-558.9,0,w*92),(-558.9,0,w*178),13,far+.006,.006)
        drum(k,"rivet-"+side,"leg-a","W",5,(558.9,0,w*209),(558.9,0,w*257),9,far+.017,.017)
    drum(k,"tape","leg-a","W",4,(296,0,-243),(364,0,-243),13,.016,.016)
    for i,w in enumerate((-176,-132,-88,-44,0,44,88,132,176,220)):
        bar(k,f"rail-{i+1}","airer","K",1,(-505,0,w),(505,0,w),3,.018,.028,role="texture")
    bar(k,"rail-sag-a","airer","K",1,(-505,0,-220),(0,-14,-220),3,.018,.028,role="texture")
    bar(k,"rail-sag-b","airer","K",1,(0,-14,-220),(505,0,-220),3,.018,.028,role="texture")
    for i,w in enumerate((88,176,220,-88)):
        bar(k,f"rust-{i+1}","airer","D",7,(462,0,w),(496,0,w),7,.019,None,role="texture")
    for i,(u,w,near) in enumerate(((300,176,-.495),(340,176,-.495),(-100,-132,.006))):
        slab(k,f"peg-{i+1}","airer","K",6,u-6,u+6,-28,w,36,7,near,.04)
    for bone,q,rails in (("wing-a",10,((-198,None),(-110,.038),(-22,.038),(66,None))),("wing-b",-10,((-198,None),(-110,.038),(-22,.038),(74,.038),(162,.038)))):
        pair(bar,k,f"{bone}-arm",bone,"K",0,(0,q,257),(345,q,257),8,.03,.04)
        pair(bar,k,f"{bone}-bend-1",bone,"K",0,(345,q,257),(362.7,q,249.7),8,.03,.04)
        pair(bar,k,f"{bone}-bend-2",bone,"K",0,(362.7,q,249.7),(370,q,232),8,.03,.04)
        bar(k,f"{bone}-outer",bone,"K",0,(370,q,-232),(370,q,232),8,.03,.04)
        bar(k,f"{bone}-rod",bone,"K",0,(18,q,-250),(18,q,250),3,.027,.029,role="texture")
        for i,(w,over) in enumerate(rails):
            bar(k,f"{bone}-rail-{i+1}",bone,"K",1,(18,q,w),(366,q,w),3,.027,over,role="texture")
        pair(drum,k,f"{bone}-hinge",bone,"W",2,(0,0,247),(0,0,283),20,.05,.06)
def airer100(k):
    pair(plain,k,"leg-a-side","leg-a","K",0,(-15,0,243),(1087.8,0,243),10,.01,.01)
    pair(plain,k,"leg-a-bend","leg-a","K",0,(1087.8,0,243),(1117.8,0,213),10,.01,.01)
    plain(k,"leg-a-floor","leg-a","K",0,(1117.8,0,-213),(1117.8,0,213),10,.01,.01)
    pair(plain,k,"leg-b-side","leg-b","K",0,(-528.9,0,221),(528.9,0,221),10,0,0)
    pair(plain,k,"leg-b-bend","leg-b","K",0,(-528.9,0,221),(-558.9,0,191),10,0,0)
    plain(k,"leg-b-floor","leg-b","K",0,(-558.9,0,-191),(-558.9,0,191),10,0,0)
    pair(plain,k,"catch-arm","leg-b","K",2,(528.9,0,221),(550,16,221),8,0,0)
    pair(bar,k,"frame-side","airer","W",0,(-480,0,265),(480,0,265),10,.02,.03)
    bar(k,"frame-end-a","airer","W",0,(-510,0,-235),(-510,0,235),10,.02,.03)
    bar(k,"frame-end-b","airer","W",0,(510,0,-235),(510,0,235),10,.02,.03)
    pair(bar,k,"bend-a","airer","W",0,(-480,0,265),(-510,0,235),10,.02,.03)
    pair(bar,k,"bend-b","airer","W",0,(480,0,265),(510,0,235),10,.02,.03)
    for side,w,far in (("l",1,FAR),("r",-1,0)):
        slab(k,"catch-"+side,"leg-b","K",2,538,562,20,w*243,8,29,far+.005,.02,role="detail")
        slab(k,"saddle-"+side,"airer","K",2,-380,-340,-8,w*254,24,24,far+.04,.05,role="detail")
    for i,(w,over) in enumerate(((-220,.028),(-132,.028),(-44,.028),(22,None),(88,.028),(176,.028))):
        bar(k,f"rail-{i+1}","airer","K",1,(-505,0,w),(505,0,w),5,.018,over,role="texture")
    for bone,q,rails in (("wing-a",10,((-198,None),(-110,.038),(22,.038),(66,None))),("wing-b",-10,((-198,None),(-110,.038),(22,.038),(66,None),(154,.038)))):
        pair(plain,k,f"{bone}-arm",bone,"K",0,(0,q,257),(345,q,257),8,.03,.04)
        pair(plain,k,f"{bone}-bend",bone,"K",0,(345,q,257),(370,q,232),8,.03,.04)
        plain(k,f"{bone}-outer",bone,"K",0,(370,q,-232),(370,q,232),8,.03,.04)
        bar(k,f"{bone}-rod",bone,"K",0,(18,q,-250),(18,q,250),5,.027,.029,role="texture")
        for i,(w,over) in enumerate(rails):
            bar(k,f"{bone}-rail-{i+1}",bone,"K",1,(18,q,w),(366,q,w),5,.027,over,role="texture")
        for side,w,far in (("l",1,FAR),("r",-1,0)):
            drum(k,f"{bone}-hinge-{side}",bone,"K",2,(0,0,w*247),(0,0,w*283),20,far+.05,.06,role="detail")
def airer200(k):
    pair(plain,k,"leg-a-side","leg-a","K",0,(-10,0,243),(1117.8,0,243),10,.01,.01)
    plain(k,"leg-a-floor","leg-a","K",0,(1117.8,0,-243),(1117.8,0,243),10,.01,.01)
    pair(plain,k,"leg-b-side","leg-b","K",0,(-558.9,0,221),(535,14,221),10,0,0)
    plain(k,"leg-b-floor","leg-b","K",0,(-558.9,0,-221),(-558.9,0,221),10,0,0)
    pair(bar,k,"frame-side","airer","W",0,(-510,0,265),(510,0,265),16,.02,.03)
    bar(k,"frame-end-a","airer","W",0,(-510,0,-265),(-510,0,265),16,.02,.03)
    bar(k,"frame-end-b","airer","W",0,(510,0,-265),(510,0,265),16,.02,.03)
    for side,w,far in (("l",1,FAR),("r",-1,0)):
        slab(k,"catch-"+side,"leg-b","K",2,538,562,22,w*243,14,29,far+.005,.02,role="texture" if k.a else "detail")
        slab(k,"saddle-"+side,"airer","K",2,-380,-340,-8,w*254,24,24,far+.04,.05,role="texture" if k.a else "detail")
    for i,(w,over) in enumerate(((-132,None),(-44,None),(22,.028),(88,None),(176,None))):
        bar(k,f"rail-{i+1}","airer","K",1,(-505,0,w),(505,0,w),10,.018,over,role="texture")
    for bone,q,rails in (("wing-a",10,((-110,.038),(66,None))),("wing-b",-10,((-110,.038),(96,.038)))):
        pair(plain,k,f"{bone}-arm",bone,"K",0,(0,q,257),(370,q,257),8,.03,.04)
        plain(k,f"{bone}-outer",bone,"K",0,(370,q,-257),(370,q,257),8,.03,.04)
        bar(k,f"{bone}-rod",bone,"K",0,(18,q,-250),(18,q,250),7,.027,.029,role="texture")
        for i,(w,over) in enumerate(rails):
            bar(k,f"{bone}-rail-{i+1}",bone,"K",1,(18,q,w),(366,q,w),10,.027,over,role="texture")
        for side,w,far in (("l",1,FAR),("r",-1,0)):
            slab(k,f"{bone}-hinge-{side}",bone,"K",2,-20,20,0,w*263,20,20,far+.05,.06,role="texture" if k.a else "detail")
RIM100=((318,150),(300,200),(250,218))
HOLE100=((302,150),(286,190),(250,202))
def basket100(k):
    ring(k,"floor","D",((272,134),(256,170),(223,182)),None,0,4)
    ring(k,"wall","W",((310,150),(293,193),(250,210)),HOLE100,0,240,[.894,1])
    ring(k,"rim-shadow","K",((315,150),(297,197),(250,215)),HOLE100,220,240)
    ring(k,"rim","W",RIM100,HOLE100,240,270)
    sheet(k,"wall","W",-.3,el=[(-437,0),(117,0),(150,240),(-470,240)],fr=[(-121,0),(254,0),(276.5,240),(-143.5,240)])
    sheet(k,"rim-shadow","K",-.29,el=[(-475,220),(155,220),(155,240),(-475,240)],fr=[(-148.5,220),(281.5,220),(281.5,240),(-148.5,240)],role="texture")
    sheet(k,"rim","W",-.28,el=[(-478,240),(158,240),(158,270),(-478,270)],fr=[(-151.5,240),(284.5,240),(284.5,270),(-151.5,270)])
    sheet(k,"rim-line","K",-.285,pl=RIM100)
    sheet(k,"rim","W",-.28,pl=RIM100,role="texture")
    sheet(k,"well","K",-.27,pl=HOLE100,role="texture")
    sheet(k,"floor","D",-.26,pl=((292,150),(278,183),(250,192)),role="texture")
    plane(k,"shade-front","L","y",((122,10,66.5,4,130),(150,220,66.5,4,145)),fr=-.295)
    plane(k,"shade-back","L","y",((-160,10,256,220,4),(-160,220,276,243,4)))
    for n,(a,b) in enumerate(((-350,-364),(-222,-228),(-98,-96),(28,36))):
        slot(k,f"slot-{n+1}",(a,60,-126.5),(b,170,-137),11,el=-.294)
        slot(k,f"slot-back-{n+1}",(a,60,259.5),(b,170,270),11)
    for n,(a,b) in enumerate(((-22,-26),(66.5,66.5),(155,159))):
        slot(k,f"slot-front-{n+1}",(125.5,50,a),(136,130,b),11,fr=-.294)
    plane(k,"grip-front","K","z",((143,184,14,10,17),(143,184,119,10,17)),fr=-.293)
def linen100(k):
    for id in ("tea-towel-1","tea-towel-2","tea-towel-3"): cloth(k,id,"W",8,5,"detail")
    for id in ("guest-towel-1","guest-towel-2"): cloth(k,id,"L",9,7,"detail")
    cloth(k,"pillowcase","W",10,6,"detail")
    for n,x in enumerate((-212,212)): mark(k,"tea-towel-1",f"stripe-{n+1}","K",8,x,-175,175,12,12,8)
    mark(k,"tea-towel-2","stripe","K",8,198,-175,175,20,20,8)
    mark(k,"tea-towel-3","stripe","K",8,0,112,136,250,250,8)
    mark(k,"tea-towel-3","fold","K",8,-140,-170,50,14,2,8.4,-182)
    for id in ("guest-towel-1","guest-towel-2"): mark(k,id,"border","K",9,0,72,96,150,150,10)
    mark(k,"pillowcase","hem","D",10,162,-150,150,36,36,9)
def basket200(k):
    outer,hole=((318,184),(284,218)),((290,164),(264,190))
    ring(k,"floor","W",((268,160),(238,182)),None,0,3)
    ring(k,"shadow","K",((225,75),(175,115)),None,3,9)
    ring(k,"wall","W",outer,hole,0,230,[.872,1])
    ring(k,"rim","K",outer,hole,230,270)
    sheet(k,"wall","W",-.3,el=[(-437,0),(117,0),(158,230),(-478,230)],fr=[(-123.5,0),(256.5,0),(284.5,230),(-151.5,230)],pl=None)
    sheet(k,"rim","K",-.28,el=[(-478,230),(158,230),(158,270),(-478,270)],fr=[(-151.5,230),(284.5,230),(284.5,270),(-151.5,270)],pl=outer,role="texture")
    sheet(k,"well","W",-.27,pl=hole,role="texture")
    sheet(k,"shadow","K",-.26,pl=((225,75),(175,115)),role="texture")
def linen200(k):
    for id in ("tea-towel-1","tea-towel-2","tea-towel-3"): cloth(k,id,"W",8,6,"detail")
    for id in ("guest-towel-1","guest-towel-2"): cloth(k,id,"L",9,8,"detail")
    cloth(k,"pillowcase","W",10,7,"detail")
    mark(k,"pillowcase","hem","K",10,150,-150,150,25,25,13)
    mark(k,"tea-towel-2","stripe","K",8,190,-175,175,22,22,12)
    mark(k,"tea-towel-3","fold","K",8,-120,-168,70,24,4,12,-190)
def sign(k):
    outer,hole=((318,184),(284,218)),((282,160),(262,180))
    ring(k,"floor","W",((268,160),(238,182)),None,0,6)
    ring(k,"shadow","K",((180,60),(140,85)),None,6,15)
    ring(k,"wall","W",outer,hole,0,270,[.872,1])
    sheet(k,"wall","W",-.3,el=[(-437,0),(117,0),(158,270),(-478,270)],fr=[(-123.5,0),(256.5,0),(284.5,270),(-151.5,270)],pl=outer)
    sheet(k,"shadow","K",-.26,pl=((180,60),(140,85)),role="texture")
    for id in ("tea-towel-1","tea-towel-2","tea-towel-3"): cloth(k,id,"W",8,8,"texture")
    for id in ("guest-towel-1","guest-towel-2"): cloth(k,id,"K",9,9,"texture")
    cloth(k,"pillowcase","W",10,8,"texture")
    pair(bar,k,"leg-a-side","leg-a","K",0,(0,0,243),(1109,0,243),16,.01,.01)
    bar(k,"leg-a-floor","leg-a","K",0,(1109,0,-243),(1109,0,243),16,.01,.01)
    pair(bar,k,"leg-b-side","leg-b","K",0,(-550,0,221),(545,16,221),16,0,0)
    bar(k,"leg-b-floor","leg-b","K",0,(-550,0,-221),(-550,0,221),16,0,0)
    plate(k,"rack","airer",-520,520,0,10,281,.02,.03,"body","detail")
    slab(k,"rack-bar","airer","K",1,-520,520,0,0,16,30,.021,None,role="texture")
    for name,q in (("a",10),("b",-10)):
        plate(k,"wing-"+name,"wing-"+name,-16,378,q,9,265,.03,.04,"detail","texture")
        slab(k,f"wing-{name}-bar","wing-"+name,"K",1,-16,378,q,0,16,30,.031,None,role="texture")
def figure(k,s):
    if s=="500":
        sign(k)
        return
    {"50":basket50,"100":basket100,"200":basket200}[s](k)
    {"50":linen50,"100":linen100,"200":linen200}[s](k)
    {"50":airer50,"100":airer100,"200":airer200}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
