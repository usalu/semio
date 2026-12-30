"""⚒️ A wrought-iron balcony railing leans on a timber A-rest: black bars at true width, a frieze of twenty rings over nine balusters and twenty C-scrolls, white collars with rust-toned ones between, a worn white crown on the handrail, bright cut lug stubs with two lead lumps."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-balcony-railing"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["wrought-iron-painted","handrail-iron","wrought-iron-cut","softwood-rest","softwood-bearer"]
NOTES=text("A wrought-iron balcony railing leans on a timber A-rest: black bars at true width, a frieze of twenty rings over nine balusters and twenty C-scrolls, white collars with rust-toned ones between, a worn white crown on the handrail, bright cut lug stubs with two lead lumps.","Ein schmiedeeisernes Balkongeländer lehnt an einem hölzernen Anlehnbock: schwarze Stäbe in wahrer Breite, ein Fries aus zwanzig Ringen über neun Stäben und zwanzig C-Schnörkeln, weiße Bunde mit rostgetönten dazwischen, eine abgegriffene weiße Krone auf dem Handlauf, blanke abgetrennte Ankerstummel mit zwei Bleiklumpen.")
DECISIONS=bilingual_decisions([["All iron black at true section: stepped handrail on top rail, frieze rail, bottom rail, stiles and balusters as razor bars, every ring one twelve-sided loop, every C-scroll one bent rod with volutes of one and a quarter turns; collars on the balusters white, every second one rust-toned with a dark run below, black collars on the scroll backs; the worn crown of the handrail as a white band, six white paint flakes on the stiles, four white cut lug stubs and two white lead lumps; white near legs, toned far legs, back rails and bearers, one black and one white tie board, grain strokes on the bearers.","Alles Eisen schwarz in wahrem Querschnitt: gestufter Handlauf auf dem Obergurt, Friesgurt, Untergurt, Endstäbe und Stäbe als scharfe Stäbe, jeder Ring eine zwölfeckige Schlaufe, jeder C-Schnörkel ein gebogener Stab mit Voluten von eineinviertel Windungen; die Bunde an den Stäben weiß, jeder zweite rostgetönt mit dunklem Läufer darunter, schwarze Bunde an den Schnörkelrücken; die abgegriffene Krone des Handlaufs als weißes Band, sechs weiße Lackabplatzer an den Endstäben, vier weiße abgetrennte Ankerstummel und zwei weiße Bleiklumpen; weiße vordere Schenkel, getönte hintere Schenkel, Rückenlatten und Lager, ein schwarzes und ein weißes Zangenbrett, Maserstriche auf den Lagern."],["Frame, balusters, eight-sided rings and scrolls with volutes of three quarters of a turn, all black; the worn crown as the one white band; white near legs, toned far legs, back rails and bearers, black and white tie.","Rahmen, Stäbe, achteckige Ringe und Schnörkel mit Voluten von einer Dreiviertelwindung, alles schwarz; die abgegriffene Krone als das eine weiße Band; weiße vordere Schenkel, getönte hintere Schenkel, Rückenlatten und Lager, schwarze und weiße Zange."],["Black frame with one handrail bar, nine balusters, six-sided rings and plain C-scrolls; the rest as four black legs with white back rails on white bearers.","Schwarzer Rahmen mit einem Handlaufstab, neun Stäbe, sechseckige Ringe und schlichte C-Schnörkel; der Bock als vier schwarze Schenkel mit weißen Rückenlatten auf weißen Lagern."],["A sign: a black top band over four balusters between two stiles on the bottom rail, before two white A plates on black bearers.","Ein Zeichen: ein schwarzes Kopfband über vier Stäben zwischen zwei Endstäben auf dem Untergurt, vor zwei weißen A-Scheiben auf schwarzen Lagern."]],["True panel of 2.40 by 1.00 m, upright in the rest pose and leaning 12 degrees when stored; bars, rings of 115 mm and scrolls of 0.70 m at true section down to 1:200; at 1:500 the frieze and handrail are one band of 151 mm and four of the nine balusters remain.","Wahres Feld von 2,40 mal 1,00 m, in der Ruhepose lotrecht und gelagert um 12 Grad geneigt; Stäbe, Ringe von 115 mm und Schnörkel von 0,70 m in wahrem Querschnitt bis 1:200; bei 1:500 sind Fries und Handlauf ein Band von 151 mm, und vier der neun Stäbe bleiben."],["Rivet heads, the handrail moulding, the oblique cuts of the lugs, the flat section of the scrolls (a round rod of 8 mm), apex mitre and leg grain; collars from 1:100, tie boards from 1:200, rings, scrolls and back rails at 1:500.","Nietköpfe, das Handlaufprofil, die schrägen Schnitte der Anker, der flache Querschnitt der Schnörkel (ein Rundstab von 8 mm), Firstgehrung und Maserung der Schenkel; Bunde ab 1:100, Zangenbretter ab 1:200, Ringe, Schnörkel und Rückenlatten bei 1:500."])
VOLUME_DECISIONS=DECISIONS
BALUSTERS=(274.4,505.8,737.2,968.6,1200,1431.4,1662.8,1894.2,2125.6)
BAYS=(158.7,390.1,621.5,852.9,1084.3,1315.7,1547.1,1778.5,2009.9,2241.3)
RINGS=(107.5,222.5,337.5,452.5,567.5,682.5,797.5,912.5,1027.5,1142.5,1257.5,1372.5,1487.5,1602.5,1717.5,1832.5,1947.5,2062.5,2177.5,2292.5)
RING={"50":((52.5,0),(45.5,26.2),(26.2,45.5),(0,52.5),(-26.2,45.5),(-45.5,26.2),(-52.5,0),(-45.5,-26.2),(-26.2,-45.5),(0,-52.5),(26.2,-45.5),(45.5,-26.2),(52.5,0)),"100":((52.5,0),(37.1,37.1),(0,52.5),(-37.1,37.1),(-52.5,0),(-37.1,-37.1),(0,-52.5),(37.1,-37.1),(52.5,0)),"200":((52.5,0),(26.2,45.5),(-26.2,45.5),(-52.5,0),(-26.2,-45.5),(26.2,-45.5),(52.5,0))}
VOLUTE={"50":((4,300),(24,338),(62,350),(95,333),(105,300),(90,273),(62,266),(41,279),(36,300),(47,316),(62,318)),"100":((4,300),(24,338),(62,350),(95,333),(105,300),(90,273),(62,266)),"200":((4,300),(24,338),(62,350),(95,333),(105,300))}
FLAKES=((36,310),(44,570),(37,830),(2356,400),(2364,680),(2357,960))
def part(k,id,bone,ink,axis,slot,rows,exp=12,role="body"):
    """🥖️ One loft typed in rest-pose millimetres `(x, y, z, half, half)`, painted in the side elevation as it is seen from the right."""
    rows=[(x/1000,y/1000+k.lift[1],z/1000,r/1000,t/1000) for x,y,z,r,t in rows]
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=M[slot],role=role)
def bar(k,id,bone,ink,slot,x0,x1,y0,y1,z0,z1,role="body"):
    """📏️ A razor-edged member between six planes in millimetres, lofted along its longest side so that its faces stay sharp."""
    dx,dy,dz=x1-x0,y1-y0,z1-z0
    xc,yc,zc=(x0+x1)/2,(y0+y1)/2,(z0+z1)/2
    if dz>dx and dz>dy:
        part(k,id,bone,ink,"z",slot,[(xc,yc,z0,dx/2,dy/2),(xc,yc,z1,dx/2,dy/2)],role=role)
    elif dy>=dx:
        part(k,id,bone,ink,"y",slot,[(xc,y0,zc,dx/2,dz/2),(xc,y1,zc,dx/2,dz/2)],role=role)
    else:
        part(k,id,bone,ink,"x",slot,[(x0,yc,zc,dy/2,dz/2),(x1,yc,zc,dy/2,dz/2)],role=role)
def mark(k,id,bone,ink,slot,a,b,r,t=0.0,role="texture"):
    """🖌️ A stroke from `a` (radius r) to `b` (radius t, a tip by default) in rest-pose millimetres."""
    a,b=[(p[0]/1000,p[1]/1000+k.lift[1],p[2]/1000) for p in (a,b)]
    r,t=r/1000,t/1000
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2])+0.001,max(a[0]+r,b[0]+t)+0.001,max(a[1]+r,b[1]+t)+0.001),material=M[slot],role=role)
def rod(k,id,bone,ink,slot,stations,r):
    """➰️ A bent round rod typed in the plane of the panel in millimetres: along the panel and above its lower edge."""
    rows=[(u/1000,v/1000,0.0,r/1000,r/1000,2) for u,v in stations]
    world=[k.W(bone,row[:3]) for row in rows]
    order=(max(-p[2] for p in world)+r/1000,max(p[0] for p in world)+r/1000,max(p[1] for p in world)+r/1000)
    k.limb(id,bone,SWATCH[ink],rows,e=2,z=order,material=M[slot],turn=False)
def rest(k,s):
    fine=s in ("50","100")
    for tag,x in (("a",400),("b",2000)):
        if s=="500":
            part(k,"trestle-"+tag,"rest","W","y",3,[(x,100,0,40,220),(x,1135,0,40,2)])
        elif fine:
            part(k,"leg-near-"+tag,"rest","W","y",3,[(x,100,-189.3,40,30.7),(x,846.6,-30.7,40,30.7)])
            part(k,"leg-far-"+tag,"rest","L","y",3,[(x,100,189.3,40,30.7),(x,846.6,30.7,40,30.7)])
            part(k,"apex-"+tag,"rest","W","y",3,[(x,846.6,0,40,61.3),(x,1135,0,40,1)])
        else:
            part(k,"leg-near-"+tag,"rest","K","y",3,[(x,100,-189.3,40,30.7),(x,1135,-8,40,8)])
            part(k,"leg-far-"+tag,"rest","K","y",3,[(x,100,189.3,40,30.7),(x,1135,8,40,8)])
        bar(k,"bearer-"+tag,"bearer-"+tag,{"50":"L","100":"L","200":"W","500":"K"}[s],4,x-50,x+50,0,100,-450,450)
        if s=="50":
            mark(k,"bearer-grain-side-"+tag,"bearer-"+tag,"K",4,(x+50,62,-380),(x+50,55,150),4)
            mark(k,"bearer-grain-top-"+tag,"bearer-"+tag,"K",4,(x+12,100,420),(x+6,100,60),4)
    if fine:
        part(k,"tie-a","rest","W","y",3,[(348,450,0,12,145.6),(348,550,0,12,124.3)])
        part(k,"tie-b","rest","K","y",3,[(2052,450,0,12,145.6),(2052,550,0,12,124.3)])
    if s!="500":
        bar(k,"back-rail-lower","rest","L" if fine else "W",3,300,2100,100,200,212,236)
        bar(k,"back-rail-upper","rest","L" if fine else "W",3,300,2100,883,982,45,69)
def frame(k,s):
    if s=="500":
        bar(k,"top-band","frieze","K",1,30,2370,949,1100,-270,-220)
        bar(k,"bottom-rail","panel","K",0,0,2400,100,110,-265,-225)
    elif s=="50":
        bar(k,"bottom-rail","panel","K",0,30,2370,100,110,-265,-225)
        bar(k,"top-rail","frieze","K",0,30,2370,1072,1080,-265,-225)
        bar(k,"handrail","frieze","K",1,30,2370,1080,1091,-270,-220)
        bar(k,"handrail-crown","frieze","K",1,30,2370,1091,1100,-264,-226)
        for tag,x0,x1 in (("left",0,30),("right",2370,2400)):
            bar(k,"lug-bottom-"+tag,"panel","W",2,x0,x1,100,110,-265,-225)
            bar(k,"lug-top-"+tag,"panel","W",2,x0,x1,1072,1080,-265,-225)
        k.cone("lead-left","panel","white",(0.016,0.109+k.lift[1],-0.265),(0.016,0.109+k.lift[1],-0.225),0.008,0.008,z=(0.273,0.024,0.117),material=M[2],role="body")
        k.cone("lead-right","panel","white",(2.384,0.109+k.lift[1],-0.265),(2.384,0.109+k.lift[1],-0.225),0.008,0.008,z=(0.273,2.392,0.117),material=M[2],role="body")
    else:
        bar(k,"bottom-rail","panel","K",0,0,2400,100,110,-265,-225)
        if s=="100":
            bar(k,"top-rail","frieze","K",0,0,2400,1072,1080,-265,-225)
            bar(k,"handrail","frieze","K",1,30,2370,1080,1100,-270,-220)
        else:
            bar(k,"handrail","frieze","K",1,0,2400,1070,1100,-270,-220)
    if s=="50":
        bar(k,"handrail-wear","frieze","W",1,550,1850,1100,1102,-255,-235,role="texture")
    if s=="100":
        bar(k,"handrail-wear","frieze","W",1,550,1850,1100,1103,-255,-235,role="texture")
    if s!="500":
        bar(k,"frieze-rail","frieze","K",0,50,2350,949,957,-265,-225)
    top={"50":1072,"100":1072,"200":1070,"500":949}[s]
    bar(k,"stile-left","infill","K",0,30,50,110,top,-255,-235)
    bar(k,"stile-right","infill","K",0,2350,2370,110,top,-255,-235)
def infill(k,s):
    for n,x in enumerate(BALUSTERS):
        if s!="500" or n%2:
            bar(k,f"baluster-{n+1}","infill","K",0,x-7,x+7,110,949,-252,-238)
    if s=="500":
        return
    for n,x in enumerate(RINGS):
        rod(k,f"ring-{n+1:02d}","frieze","K",0,[(x+a,914.5+b) for a,b in RING[s]],5)
    upper=VOLUTE[s]
    line=[(a,-b) for a,b in upper[::-1]]+list(upper)
    for n,x in enumerate(BAYS):
        rod(k,f"scroll-r-{n+1:02d}","infill","K",0,[(x+a,429.5+b) for a,b in line],4)
        rod(k,f"scroll-l-{n+1:02d}","infill","K",0,[(x-a,429.5+b) for a,b in line],4)
    if s!="50":
        return
    for n,x in enumerate(BAYS):
        bar(k,f"collar-centre-{n+1:02d}","infill","K",0,x-13,x+13,519.5,539.5,-258,-232)
    for n,x in enumerate(BALUSTERS):
        bar(k,f"collar-upper-{n+1}","infill","L" if n%2 else "W",0,x-20,x+20,819.5,839.5,-258,-232)
        bar(k,f"collar-lower-{n+1}","infill","W" if n%2 else "L",0,x-20,x+20,219.5,239.5,-258,-232)
        y=819.5 if n%2 else 219.5
        mark(k,f"rust-run-{n+1}","infill","D",0,(x+2,y-6,-253),(x+1,y-58,-253),4)
    for n,(x,y) in enumerate(FLAKES):
        bar(k,f"paint-flake-{n+1}","infill","W",0,x-5,x+5,y,y+26,-257,-254,role="texture")
def figure(k,s):
    rest(k,s)
    frame(k,s)
    infill(k,s)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
