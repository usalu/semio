"""🌬️ Two dismantled sections of an air handling unit rest on four timbers with a gap between them: white panels in a toned frame with black corner pieces on a black base frame, one door each with two black levers, dust-grey filter bags behind the short one, a black impeller before a white motor behind the long one, ragged black connector stubs at both ends and a black hand stacker waiting behind."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-air-handling-unit"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
CS,GS,GP,GH,AL,PA,FM,PS,MC,CF,SW,ST,RU,SF,CB="coated-steel","galvanised-steel","galvanised-plate","label-ghost","aluminium","polyamide","filter-media","painted-steel","motor-casing","connector-fabric","softwood","stacker-steel","rubber","sealing-foam","cable-sheath"
NOTES=text("Two dismantled sections of an air handling unit rest on four timbers with a gap between them: white panels in a toned frame with black corner pieces on a black base frame, one door each with two black levers, dust-grey filter bags behind the short one, a black impeller before a white motor behind the long one, ragged black connector stubs at both ends and a black hand stacker waiting behind.","Zwei demontierte Sektionen eines Lüftungsgeräts liegen mit einer Lücke auf vier Kanthölzern: weiße Paneele in getöntem Rahmen mit schwarzen Eckstücken auf schwarzem Grundrahmen, je eine Tür mit zwei schwarzen Hebeln, staubgraue Filtertaschen hinter der kurzen, ein schwarzes Laufrad vor weißem Motor hinter der langen, ausgefranste schwarze Stutzen an beiden Enden und dahinter ein schwarzer Handstapler.")
DECISIONS=bilingual_decisions([
["Hollow casings of separate members: toned frame, black corner pieces, white panels and doors, dark-toned far side and discharge end, black base frames on toned timbers; black levers and hinges, black gauge with glint, black isolator with cut cable, toned dent with two creases, toned label ghost with two holes, ragged black stubs on white flanges; dark-toned bags with black pocket mouths behind a black header cross; toned bulkhead with a hollow white cone, black and dark-toned impeller, white motor on a toned pedestal; black stacker with dark-toned rollers, pump and cylinder.","Hohle Gehäuse aus einzelnen Gliedern: getönter Rahmen, schwarze Eckstücke, weiße Paneele und Türen, dunkel getönte Rückseite und Ausblasseite, schwarze Grundrahmen auf getönten Kanthölzern; schwarze Hebel und Bänder, schwarzes Manometer mit Glanzlicht, schwarzer Schalter mit gekapptem Kabel, getönte Delle mit zwei Knicken, getönter Schildabdruck mit zwei Löchern, ausgefranste schwarze Stutzen auf weißen Flanschen; dunkel getönte Taschen mit schwarzen Öffnungen hinter schwarzem Rahmenkreuz; getönte Trennwand mit hohler weißer Düse, schwarz und dunkel getöntes Laufrad, weißer Motor auf getönter Konsole; schwarzer Stapler mit dunkel getönten Rollen, Pumpe und Zylinder."],
["The frame becomes black strokes at true width round white panels; levers, hinges, gauge, isolator, dent with one crease and label ghost stay; stubs and flanges merge into stepped black rings; pocket mouths in pairs.","Der Rahmen wird zu schwarzen Strichen in wahrer Breite um weiße Paneele; Hebel, Bänder, Manometer, Schalter, Delle mit einem Knick und Schildabdruck bleiben; Stutzen und Flansche verschmelzen zu gestuften schwarzen Ringen; Taschenöffnungen paarweise."],
["White walls between black rails and posts, toned far side, black base slab, white doors on their own bones, black connector rings with one step, white bags in two columns, black impeller drum before a white motor, black isolator; stacker of ten black parts.","Weiße Wände zwischen schwarzen Riegeln und Pfosten, getönte Rückseite, schwarzer Sockel, weiße Türen an eigenen Knochen, schwarze Stutzenringe mit einer Stufe, weiße Taschen in zwei Spalten, schwarze Laufradtrommel vor weißem Motor, schwarzer Schalter; Stapler aus zehn schwarzen Teilen."],
["Two white blocks of unequal length on black plinths and black timbers, toned door leaves, black connector blocks at both ends, the stacker as legs, chassis, mast plate and fork table.","Zwei weiße Blöcke ungleicher Länge auf schwarzen Sockeln und schwarzen Hölzern, getönte Türblätter, schwarze Stutzenblöcke an beiden Enden, der Stapler als Beine, Fahrgestell, Mastplatte und Gabeltisch."]],
["True lengths 0.9 and 1.5 m with the 0.3 m gap, 1.0 m cross-section, 50 mm frame, 100 mm base frame and timbers; door leaves 75 mm thick at 1:500.","Wahre Längen 0,9 und 1,5 m mit 0,3 m Lücke, 1,0 m Querschnitt, 50 mm Rahmen, 100 mm Grundrahmen und Kanthölzer; Türblätter bei 1:500 75 mm dick."],
["Panel core, C section of the base frame, impeller blades, motor feet and fins, castor yokes, roller cheeks, bolts and grooves.","Paneelkern, C-Profil des Grundrahmens, Laufradschaufeln, Motorfüße und Rippen, Rollengabeln, Rollenwangen, Schrauben und Nuten."])
VOLUME_DECISIONS=DECISIONS
SEC=(("f","filter-section",80,980),("n","fan-section",1280,2780))
def profile(k,id,bone,ink,axis,material,sections,exp=12,role="body"):
    """👁️ One loft from sections `x,y,z,r,t` in millimetres, painted in the side elevation as it is seen from the operating side: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=material,role=role)
def stroke(k,id,bone,ink,material,ends,role="texture"):
    """🖌️ A tapered pen stroke between two points `x,y,z,r` in millimetres."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def slab(k,id,bone,ink,material,x0,x1,y0,y1,z0,z1,role="body"):
    """🧱️ A razor-edged plate between six planes in millimetres: a box in the body, a rectangle in each view."""
    a,b,c,d,e,f=(v/1000 for v in (x0,x1,y0,y1,z0,z1))
    c,d=c+k.lift[1],d+k.lift[1]
    k.box(id,bone,SWATCH[ink],((a+b)/2,(c+d)/2,(e+f)/2),(b-a,d-c,f-e),material=material,role=role)
    k.el(id,bone,P([(a,c),(b,c),(b,d),(a,d)]),SWATCH[ink],role=role,z=-e)
    k.fr(id,bone,P([(e,c),(f,c),(f,d),(e,d)]),SWATCH[ink],role=role,z=b)
    k.pl(id,bone,P([(a,e),(b,e),(b,f),(a,f)]),SWATCH[ink],role=role,z=d)
def leaf(k,id,bone,ink,material,x0,x1,y0,y1,z0,z1,role="body"):
    """🚪️ An upright plate on a hinged bone: a loft, so that the drawing swings with the door."""
    profile(k,id,bone,ink,"y",material,f"{(x0+x1)/2},{y0},{(z0+z1)/2},{(x1-x0)/2},{(z1-z0)/2} {(x0+x1)/2},{y1},{(z0+z1)/2},{(x1-x0)/2},{(z1-z0)/2}",role=role)
def tube(k,id,bone,ink,material,axis,a,b,r,role="body"):
    """⭕️ A round bar or disc between two points in millimetres."""
    profile(k,id,bone,ink,axis,material,f"{a[0]},{a[1]},{a[2]},{r},{r} {b[0]},{b[1]},{b[2]},{r},{r}",exp=2,role=role)
def bulkhead(k,ink,x0,x1,hole,sides):
    """🕳️ The fan wall with its round hole: one extrusion with a hole in the body, a plate in each view (the impeller covers the hole in the front)."""
    ring=[(.7+hole*math.cos(i*2*math.pi/sides),hole*math.sin(i*2*math.pi/sides)) for i in range(sides)]
    k.ext("n-bulkhead","fan-section",SWATCH[ink],"front",[(.25,-.45),(1.15,-.45),(1.15,.45),(.25,.45)],x0,x1,holes=[ring],material=GP)
    k.el("n-bulkhead","fan-section",P([(x0,.25),(x1,.25),(x1,1.15),(x0,1.15)]),SWATCH[ink],z=.45)
    k.fr("n-bulkhead","fan-section",P([(-.45,.25),(.45,.25),(.45,1.15),(-.45,1.15)]),SWATCH[ink],z=x1)
    k.pl("n-bulkhead","fan-section",P([(x0,-.45),(x1,-.45),(x1,.45),(x0,.45)]),SWATCH[ink],z=1.15)
def cone(k):
    """📯️ The inlet cone as a hollow shell of revolution; its side figure in the elevation."""
    k.rev("n-inlet-cone","fan-section","white",(0,.7,0),(1,0,0),[(1.657,.25),(1.78,.166),(1.78,.156),(1.657,.24),(1.657,.25)],material=GS)
    k.el("n-inlet-cone","fan-section",P([(1.657,.45),(1.78,.534),(1.78,.866),(1.657,.95)]),"white",z=.25)
def fig50(k):
    for n,x in enumerate((230,830,1480,2580)):
        slab(k,f"bearer-{n}","bearers","L",SW,x-50,x+50,0,100,-600,600)
    for t,b,X0,X1 in SEC:
        n=0
        for x in (X0,X1-50):
            for y in (200,1150):
                for z in (-500,450):
                    slab(k,f"{t}-corner-{n}",b,"K",PA,x,x+50,y,y+50,z,z+50)
                    n+=1
        for name,y,z in (("near-bottom",200,-500),("near-top",1150,-500),("far-bottom",200,450),("far-top",1150,450)):
            slab(k,f"{t}-rail-{name}",b,"L",AL,X0+50,X1-50,y,y+50,z,z+50)
        for name,x,z in (("near-back",X0,-500),("near-ahead",X1-50,-500),("far-back",X0,450),("far-ahead",X1-50,450)):
            slab(k,f"{t}-post-{name}",b,"L",AL,x,x+50,250,1150,z,z+50)
        for name,x,y in (("back-bottom",X0,200),("back-top",X0,1150),("ahead-bottom",X1-50,200),("ahead-top",X1-50,1150)):
            slab(k,f"{t}-cross-{name}",b,"L",AL,x,x+50,y,y+50,-450,450)
        slab(k,f"{t}-roof",b,"W",CS,X0+50,X1-50,1150,1200,-450,450)
        slab(k,f"{t}-floor",b,"W",GS,X0+50,X1-50,200,250,-450,450)
        slab(k,f"{t}-far-side",b,"D",CS,X0+50,X1-50,250,1150,450,500)
        slab(k,f"{t}-base-near",b,"K",GS,X0,X1,100,200,-500,-450)
        slab(k,f"{t}-base-far",b,"K",GS,X0,X1,100,200,450,500)
        slab(k,f"{t}-base-back",b,"K",GS,X0,X0+50,100,200,-450,450)
        slab(k,f"{t}-base-ahead",b,"K",GS,X1-50,X1,100,200,-450,450)
    f,n,fd,nd="filter-section","fan-section","filter-door","fan-door"
    leaf(k,"fd-leaf",fd,"W",CS,135,675,255,1145,-500,-450)
    leaf(k,"fd-liner",fd,"L",GS,150,660,270,1130,-450,-449,role="texture")
    slab(k,"f-post-mid",f,"L",AL,680,730,250,1150,-500,-450)
    slab(k,"f-panel",f,"W",CS,730,930,250,1150,-500,-450)
    slab(k,"n-panel-dented",n,"W",CS,1330,1630,250,1150,-500,-450)
    slab(k,"n-post-mid-back",n,"L",AL,1630,1680,250,1150,-500,-450)
    leaf(k,"nd-leaf",nd,"W",CS,1685,2375,255,1145,-500,-450)
    leaf(k,"nd-liner",nd,"L",GS,1700,2360,270,1130,-450,-449,role="texture")
    slab(k,"n-post-mid-ahead",n,"L",AL,2380,2430,250,1150,-500,-450)
    slab(k,"n-panel-switch",n,"W",CS,2430,2730,250,1150,-500,-450)
    for name,y0,y1,z0,z1 in (("bottom",250,350,-450,450),("top",1050,1150,-450,450),("near",350,1050,-450,-350),("far",350,1050,350,450)):
        slab(k,f"f-intake-{name}",f,"W",CS,80,130,y0,y1,z0,z1)
    for name,y0,y1,z0,z1 in (("bottom",320,350,-380,380),("top",1050,1080,-380,380),("near",350,1050,-380,-350),("far",350,1050,350,380)):
        slab(k,f"f-flange-{name}",f,"W",GS,50,80,y0,y1,z0,z1)
    for name,x0,y0,y1,z0,z1 in (("near-0",10,350,560,-356,-350),("near-1",0,560,820,-356,-350),("near-2",22,820,1050,-356,-350),("far",14,350,1050,350,356),("top-0",12,1050,1056,-350,-100),("top-1",28,1050,1056,-100,150),("top-2",0,1050,1056,150,350),("bottom",8,344,350,-350,350)):
        slab(k,f"f-stub-{name}",f,"K",CF,x0,50,y0,y1,z0,z1)
    for name,y0,y1,z0,z1 in (("bottom",250,450,-450,450),("top",950,1150,-450,450),("near",450,950,-450,-350),("far",450,950,350,450)):
        slab(k,f"n-discharge-{name}",n,"D",CS,2730,2780,y0,y1,z0,z1)
    for name,y0,y1,z0,z1 in (("bottom",420,450,-380,380),("top",950,980,-380,380),("near",450,950,-380,-350),("far",450,950,350,380)):
        slab(k,f"n-flange-{name}",n,"W",GS,2780,2810,y0,y1,z0,z1)
    for name,x1,y0,y1,z0,z1 in (("near-0",2844,450,620,-356,-350),("near-1",2860,620,800,-356,-350),("near-2",2836,800,950,-356,-350),("far",2850,450,950,350,356),("top-0",2840,950,956,-350,-50),("top-1",2860,950,956,-50,200),("top-2",2830,950,956,200,350),("bottom",2848,444,450,-350,350)):
        slab(k,f"n-stub-{name}",n,"K",CF,2810,x1,y0,y1,z0,z1)
    slab(k,"f-header-mullion",f,"K",GS,198,226,250,1150,140,165)
    slab(k,"f-header-transom-near",f,"K",GS,198,226,842,867,-450,140)
    slab(k,"f-header-transom-far",f,"K",GS,198,226,842,867,165,450)
    for row,y0,y1 in (("lower",262,838),("upper",871,1140)):
        slab(k,f"f-bags-{row}-near",f,"D",FM,205,730,y0,y1,-440,136)
        slab(k,f"f-bags-{row}-far",f,"D",FM,205,730,y0,y1,169,440)
        for i,z in enumerate((-392,-296,-200,-104,-8,88,214,304,394)):
            slab(k,f"f-pocket-{row}-{i}",f,"K",FM,203,205,y0+18,y1-18,z-30,z+30,role="texture")
    stroke(k,"f-bag-seam-0",f,"K",FM,"250,700,-441,6 700,688,-441,0")
    stroke(k,"f-bag-seam-1",f,"K",FM,"700,430,-441,6 270,418,-441,0")
    stroke(k,"f-bag-seam-2",f,"K",FM,"250,1010,-441,5 640,1002,-441,0")
    slab(k,"f-gauge",f,"K",PA,790,870,810,920,-530,-500)
    stroke(k,"f-gauge-glint",f,"W",PA,"805,835,-531,6 855,900,-531,0")
    for name,y0,y1,z0,z1 in (("top",1152,1198,-300,-80),("near",420,700,-492,-458),("bottom",204,246,100,360)):
        slab(k,f"f-gasket-{name}",f,"K",SF,980,982,y0,y1,z0,z1,role="texture")
    for t,b,door,hx,x0 in (("f",f,fd,680,150),("n",n,nd,2380,1700)):
        for i,y in enumerate((370,1030)):
            tube(k,f"{t}d-hinge-{i}",door,"K",PA,"y",(hx-10,y,-512),(hx-10,y+60,-512),12)
            slab(k,f"{t}-hinge-post-{i}",b,"K",PA,hx+2,hx+30,y,y+60,-506,-500)
        for i,y in enumerate((500,850)):
            leaf(k,f"{t}d-rose-{i}",door,"K",PA,x0,x0+40,y-45,y+45,-520,-500)
            profile(k,f"{t}d-lever-{i}",door,"K","x",PA,f"{x0+10},{y},-530,11,11 {x0+140},{y},-530,11,11")
    bulkhead(k,"L",1.653,1.657,.25,24)
    cone(k)
    tube(k,"n-shroud",n,"K",PS,"x",(1750,700,0),(1775,700,0),250)
    tube(k,"n-blade-cage",n,"D",PS,"x",(1775,700,0),(1940,700,0),225)
    tube(k,"n-backplate",n,"K",PS,"x",(1940,700,0),(1954,700,0),250)
    tube(k,"n-hub",n,"K",PS,"x",(1954,700,0),(1980,700,0),50)
    stroke(k,"n-blade-0",n,"K",PS,"1785,610,-208,7 1930,640,-208,0")
    stroke(k,"n-blade-1",n,"K",PS,"1785,700,-226,7 1930,730,-226,0")
    stroke(k,"n-blade-2",n,"K",PS,"1785,790,-208,7 1930,820,-208,0")
    tube(k,"n-motor",n,"W",MC,"x",(1980,700,0),(2280,700,0),95)
    tube(k,"n-motor-cowl",n,"W",MC,"x",(2280,700,0),(2340,700,0),100)
    tube(k,"n-cowl-grille",n,"K",MC,"x",(2340,700,0),(2343,700,0),42,role="texture")
    stroke(k,"n-motor-fin-0",n,"K",MC,"2000,730,-91,5 2260,730,-91,0")
    stroke(k,"n-motor-fin-1",n,"K",MC,"2000,670,-91,5 2260,670,-91,0")
    slab(k,"n-terminal-box",n,"L",MC,2080,2190,785,855,-55,55)
    profile(k,"n-pedestal",n,"L","y",PS,"2140,310,0,200,120 2140,600,0,160,120")
    slab(k,"n-skid-near",n,"K",PS,1900,2380,250,310,-140,-100)
    slab(k,"n-skid-far",n,"K",PS,1900,2380,250,310,100,140)
    slab(k,"n-isolator",n,"K",PA,2610,2710,840,980,-597,-500)
    slab(k,"n-isolator-knob",n,"W",PA,2650,2670,880,940,-600,-597,role="texture")
    tube(k,"n-cable",n,"K",CB,"y",(2660,730,-550),(2660,840,-550),9)
    tube(k,"n-cable-cut",n,"W",CB,"y",(2660,727,-550),(2660,730,-550),9,role="texture")
    slab(k,"n-plate-ghost",n,"L",GH,2460,2580,820,900,-501,-500,role="texture")
    slab(k,"n-rivet-hole-0",n,"K",GH,2466,2476,855,865,-502,-501,role="texture")
    slab(k,"n-rivet-hole-1",n,"K",GH,2564,2574,855,865,-502,-501,role="texture")
    slab(k,"n-dent",n,"L",CS,1345,1615,585,655,-501,-500,role="texture")
    stroke(k,"n-dent-crease-low",n,"K",CS,"1340,583,-502,9 1620,590,-502,0")
    stroke(k,"n-dent-crease-high",n,"K",CS,"1620,657,-502,5 1400,652,-502,0")
    stroke(k,"n-dent-buckle",n,"K",CS,"1500,640,-502,5 1530,598,-502,0")
    stroke(k,"n-fork-scratch-0",n,"W",GS,"1760,118,-501,5 1880,126,-501,0")
    stroke(k,"n-fork-scratch-1",n,"W",GS,"2200,122,-501,5 2330,114,-501,0")
    s,sf="stacker","stacker-forks"
    for name,x in (("a",1650),("b",2410)):
        slab(k,f"s-leg-{name}",s,"K",ST,x-40,x+40,30,75,-360,780)
        tube(k,f"s-roller-{name}",s,"D",PA,"x",(x-30,35,-410),(x+30,35,-410),35)
    slab(k,"s-crossbeam",s,"K",ST,1690,2370,30,110,700,780)
    slab(k,"s-post-a",s,"K",ST,1750,1800,110,1150,700,780)
    slab(k,"s-post-b",s,"K",ST,2260,2310,110,1150,700,780)
    slab(k,"s-top-bar",s,"K",ST,1800,2260,1090,1150,710,770)
    tube(k,"s-cylinder",s,"D",ST,"y",(2030,110,740),(2030,600,740),34)
    slab(k,"s-pump",s,"D",ST,1950,2110,112,260,780,890)
    slab(k,"s-castor-plate",s,"K",ST,1730,2330,100,112,780,920)
    tube(k,"s-castor-a",s,"D",PA,"x",(1760,50,860),(1800,50,860),50)
    tube(k,"s-castor-b",s,"D",PA,"x",(2260,50,860),(2300,50,860),50)
    slab(k,"s-drawbar",s,"K",ST,2015,2045,260,1060,820,850)
    tube(k,"s-grip",s,"K",RU,"x",(1880,1075,835),(2180,1075,835),15)
    for name,x in (("a",1810),("b",2250)):
        slab(k,f"s-fork-{name}",sf,"K",ST,x-60,x+60,40,100,-520,650)
        slab(k,f"s-shank-{name}",sf,"K",ST,x-60,x+60,100,650,620,650)
    slab(k,"s-carriage-bar-0",sf,"K",ST,1750,2310,160,220,650,700)
    slab(k,"s-carriage-bar-1",sf,"K",ST,1750,2310,570,630,650,700)
    slab(k,"s-rod-head",sf,"K",ST,1990,2070,600,630,700,770)
    tube(k,"s-piston-rod",sf,"W",GS,"y",(2030,300,740),(2030,600,740),18)
def fig100(k):
    for n,x in enumerate((230,830,1480,2580)):
        slab(k,f"bearer-{n}","bearers","L",SW,x-50,x+50,0,100,-600,600)
    for t,b,X0,X1 in SEC:
        for name,y,z in (("near-bottom",200,-500),("near-top",1150,-500),("far-bottom",200,450),("far-top",1150,450)):
            slab(k,f"{t}-rail-{name}",b,"K",AL,X0,X1,y,y+50,z,z+50)
        for name,x,z in (("near-back",X0,-500),("near-ahead",X1-50,-500),("far-back",X0,450),("far-ahead",X1-50,450)):
            slab(k,f"{t}-post-{name}",b,"K",AL,x,x+50,250,1150,z,z+50)
        for name,x,y in (("back-bottom",X0,200),("back-top",X0,1150),("ahead-bottom",X1-50,200),("ahead-top",X1-50,1150)):
            slab(k,f"{t}-cross-{name}",b,"K",AL,x,x+50,y,y+50,-450,450)
        slab(k,f"{t}-roof",b,"W",CS,X0+50,X1-50,1150,1200,-450,450)
        slab(k,f"{t}-floor",b,"W",GS,X0+50,X1-50,200,250,-450,450)
        slab(k,f"{t}-far-side",b,"D",CS,X0+50,X1-50,250,1150,450,500)
        slab(k,f"{t}-base-near",b,"K",GS,X0,X1,100,200,-500,-450)
        slab(k,f"{t}-base-far",b,"K",GS,X0,X1,100,200,450,500)
        slab(k,f"{t}-base-back",b,"K",GS,X0,X0+50,100,200,-450,450)
        slab(k,f"{t}-base-ahead",b,"K",GS,X1-50,X1,100,200,-450,450)
    f,n,fd,nd="filter-section","fan-section","filter-door","fan-door"
    leaf(k,"fd-leaf",fd,"W",CS,130,680,250,1150,-500,-450)
    slab(k,"f-post-mid",f,"K",AL,680,730,250,1150,-500,-450)
    slab(k,"f-panel",f,"W",CS,730,930,250,1150,-500,-450)
    slab(k,"n-panel-dented",n,"W",CS,1330,1630,250,1150,-500,-450)
    slab(k,"n-post-mid-back",n,"K",AL,1630,1680,250,1150,-500,-450)
    leaf(k,"nd-leaf",nd,"W",CS,1680,2380,250,1150,-500,-450)
    slab(k,"n-post-mid-ahead",n,"K",AL,2380,2430,250,1150,-500,-450)
    slab(k,"n-panel-switch",n,"W",CS,2430,2730,250,1150,-500,-450)
    for name,y0,y1,z0,z1 in (("bottom",250,350,-450,450),("top",1050,1150,-450,450),("near",350,1050,-450,-350),("far",350,1050,350,450)):
        slab(k,f"f-intake-{name}",f,"W",CS,80,130,y0,y1,z0,z1)
    for name,x0,y0,y1,z0,z1 in (("near-low",0,330,700,-370,-350),("near-high",30,700,1070,-370,-350),("far",15,330,1070,350,370),("top",10,1050,1070,-350,350),("bottom",20,330,350,-350,350)):
        slab(k,f"f-stub-{name}",f,"K",CF,x0,80,y0,y1,z0,z1)
    for name,y0,y1,z0,z1 in (("bottom",250,450,-450,450),("top",950,1150,-450,450),("near",450,950,-450,-350),("far",450,950,350,450)):
        slab(k,f"n-discharge-{name}",n,"D",CS,2730,2780,y0,y1,z0,z1)
    for name,x1,y0,y1,z0,z1 in (("near-low",2860,430,720,-370,-350),("near-high",2830,720,970,-370,-350),("far",2845,430,970,350,370),("top",2850,950,970,-350,350),("bottom",2840,430,450,-350,350)):
        slab(k,f"n-stub-{name}",n,"K",CF,2780,x1,y0,y1,z0,z1)
    slab(k,"f-header-mullion",f,"K",GS,200,225,250,1150,140,165)
    slab(k,"f-header-transom-near",f,"K",GS,200,225,842,867,-450,140)
    slab(k,"f-header-transom-far",f,"K",GS,200,225,842,867,165,450)
    for row,y0,y1 in (("lower",265,835),("upper",875,1135)):
        slab(k,f"f-bags-{row}-near",f,"D",FM,210,730,y0,y1,-440,135)
        slab(k,f"f-bags-{row}-far",f,"D",FM,210,730,y0,y1,170,440)
        for i,(z0,z1) in enumerate(((-400,-240),(-110,70),(230,380))):
            slab(k,f"f-pocket-{row}-{i}",f,"K",FM,205,210,y0+25,y1-25,z0,z1,role="texture")
    stroke(k,"f-bag-seam",f,"K",FM,"260,560,-441,10 690,540,-441,0")
    slab(k,"f-gauge",f,"K",PA,790,870,810,920,-530,-500)
    stroke(k,"f-gauge-glint",f,"W",PA,"808,838,-531,10 852,896,-531,0")
    for t,door,hx,x0 in (("f",fd,680,150),("n",nd,2380,1700)):
        for i,y in enumerate((370,1020)):
            tube(k,f"{t}d-hinge-{i}",door,"K",PA,"y",(hx-12,y,-512),(hx-12,y+70,-512),12)
        for i,y in enumerate((500,850)):
            profile(k,f"{t}d-lever-{i}",door,"K","x",PA,f"{x0},{y},-525,20,25 {x0+140},{y},-525,20,25")
    bulkhead(k,"L",1.65,1.665,.25,16)
    k.rev("n-inlet-cone","fan-section","white",(0,.7,0),(1,0,0),[(1.665,.25),(1.76,.17),(1.76,.155),(1.665,.235),(1.665,.25)],material=GS)
    k.el("n-inlet-cone","fan-section",P([(1.665,.45),(1.76,.53),(1.76,.87),(1.665,.95)]),"white",z=.25)
    tube(k,"n-blade-cage",n,"D",PS,"x",(1760,700,0),(1940,700,0),225)
    tube(k,"n-backplate",n,"K",PS,"x",(1940,700,0),(1960,700,0),250)
    tube(k,"n-motor",n,"W",MC,"x",(1980,700,0),(2340,700,0),100)
    tube(k,"n-cowl-grille",n,"K",MC,"x",(2340,700,0),(2355,700,0),45,role="texture")
    profile(k,"n-pedestal",n,"L","y",PS,"2140,310,0,200,120 2140,600,0,160,120")
    slab(k,"n-skid-near",n,"K",PS,1900,2380,250,310,-140,-100)
    slab(k,"n-skid-far",n,"K",PS,1900,2380,250,310,100,140)
    slab(k,"n-isolator",n,"K",PA,2610,2710,840,980,-600,-500)
    tube(k,"n-cable",n,"K",CB,"y",(2660,730,-550),(2660,840,-550),10)
    slab(k,"n-plate-ghost",n,"L",GH,2460,2580,820,900,-503,-500,role="texture")
    slab(k,"n-dent",n,"L",CS,1345,1615,580,660,-503,-500,role="texture")
    stroke(k,"n-dent-crease-low",n,"K",CS,"1340,578,-504,10 1620,586,-504,0")
    s,sf="stacker","stacker-forks"
    for name,x in (("a",1650),("b",2410)):
        slab(k,f"s-leg-{name}",s,"K",ST,x-40,x+40,20,75,-375,780)
        tube(k,f"s-roller-{name}",s,"K",PA,"x",(x-30,35,-410),(x+30,35,-410),35)
    slab(k,"s-crossbeam",s,"K",ST,1690,2370,20,115,700,780)
    slab(k,"s-post-a",s,"K",ST,1750,1800,115,1150,700,780)
    slab(k,"s-post-b",s,"K",ST,2260,2310,115,1150,700,780)
    slab(k,"s-top-bar",s,"K",ST,1800,2260,1090,1150,700,780)
    tube(k,"s-cylinder",s,"K",ST,"y",(2030,115,740),(2030,570,740),34)
    slab(k,"s-chassis",s,"K",ST,1730,2330,100,160,780,920)
    tube(k,"s-castor-a",s,"K",PA,"x",(1750,50,860),(1800,50,860),50)
    tube(k,"s-castor-b",s,"K",PA,"x",(2260,50,860),(2310,50,860),50)
    slab(k,"s-drawbar",s,"K",ST,2015,2045,160,1060,820,850)
    slab(k,"s-grip",s,"K",RU,1880,2180,1060,1090,820,850)
    for name,x in (("a",1810),("b",2250)):
        slab(k,f"s-fork-{name}",sf,"K",ST,x-60,x+60,40,100,-520,650)
        slab(k,f"s-shank-{name}",sf,"K",ST,x-60,x+60,100,650,620,650)
    slab(k,"s-carriage-bar-0",sf,"K",ST,1750,2310,160,220,650,700)
    slab(k,"s-carriage-bar-1",sf,"K",ST,1750,2310,570,630,650,700)
def fig200(k):
    for n,x in enumerate((230,830,1480,2580)):
        slab(k,f"bearer-{n}","bearers","W",SW,x-50,x+50,0,100,-600,600)
    for t,b,X0,X1 in SEC:
        slab(k,f"{t}-base",b,"K",GS,X0,X1,100,200,-500,500)
        slab(k,f"{t}-rail-near-bottom",b,"K",AL,X0,X1,200,250,-500,-450)
        slab(k,f"{t}-rail-near-top",b,"K",AL,X0,X1,1150,1200,-500,-450)
        slab(k,f"{t}-roof",b,"W",CS,X0,X1,1150,1200,-450,450)
        slab(k,f"{t}-floor",b,"W",GS,X0,X1,200,250,-450,450)
        slab(k,f"{t}-far-side",b,"L",CS,X0,X1,200,1200,450,500)
    f,n,fd,nd="filter-section","fan-section","filter-door","fan-door"
    slab(k,"f-post-back",f,"K",AL,80,130,250,1150,-500,-450)
    leaf(k,"fd-leaf",fd,"W",CS,130,680,250,1150,-500,-450)
    slab(k,"f-post-mid",f,"K",AL,680,730,250,1150,-500,-450)
    slab(k,"f-panel",f,"W",CS,730,930,250,1150,-500,-450)
    slab(k,"f-post-ahead",f,"K",AL,930,980,250,1150,-500,-450)
    slab(k,"n-post-back",n,"K",AL,1280,1330,250,1150,-500,-450)
    slab(k,"n-panel-dented",n,"W",CS,1330,1630,250,1150,-500,-450)
    slab(k,"n-post-mid-back",n,"K",AL,1630,1680,250,1150,-500,-450)
    leaf(k,"nd-leaf",nd,"W",CS,1680,2380,250,1150,-500,-450)
    slab(k,"n-post-mid-ahead",n,"K",AL,2380,2430,250,1150,-500,-450)
    slab(k,"n-panel-switch",n,"W",CS,2430,2730,250,1150,-500,-450)
    slab(k,"n-post-ahead",n,"K",AL,2730,2780,250,1150,-500,-450)
    for name,y0,y1,z0,z1 in (("bottom",250,350,-450,450),("top",1050,1150,-450,450),("near",350,1050,-450,-350),("far",350,1050,350,450)):
        slab(k,f"f-intake-{name}",f,"W",CS,80,130,y0,y1,z0,z1)
    for name,x0,y0,y1,z0,z1 in (("bottom",0,310,350,-390,390),("top",0,1050,1090,-390,390),("near",40,350,1050,-390,-350),("far",0,350,1050,350,390)):
        slab(k,f"f-stub-{name}",f,"K",CF,x0,80,y0,y1,z0,z1)
    for name,y0,y1,z0,z1 in (("bottom",250,450,-450,450),("top",950,1150,-450,450),("near",450,950,-450,-350),("far",450,950,350,450)):
        slab(k,f"n-discharge-{name}",n,"W",CS,2730,2780,y0,y1,z0,z1)
    for name,x1,y0,y1,z0,z1 in (("bottom",2860,410,450,-390,390),("top",2820,950,990,-390,390),("near",2860,450,950,-390,-350),("far",2860,450,950,350,390)):
        slab(k,f"n-stub-{name}",n,"K",CF,2780,x1,y0,y1,z0,z1)
    slab(k,"f-bags-near",f,"W",FM,230,730,270,1130,-430,130)
    slab(k,"f-bags-far",f,"W",FM,230,730,270,1130,180,430)
    bulkhead(k,"W",1.64,1.67,.25,12)
    tube(k,"n-impeller",n,"K",PS,"x",(1750,700,0),(1950,700,0),250)
    tube(k,"n-motor",n,"W",MC,"x",(1980,700,0),(2340,700,0),100)
    slab(k,"n-pedestal",n,"W",PS,1960,2320,250,600,-120,120)
    slab(k,"n-isolator",n,"K",PA,2610,2710,840,980,-600,-500)
    s,sf="stacker","stacker-forks"
    slab(k,"s-leg-a",s,"K",ST,1610,1690,0,70,-440,700)
    slab(k,"s-leg-b",s,"K",ST,2370,2450,0,70,-440,700)
    slab(k,"s-chassis",s,"K",ST,1610,2450,0,120,700,900)
    slab(k,"s-post-a",s,"K",ST,1750,1810,120,1150,700,780)
    slab(k,"s-post-b",s,"K",ST,2250,2310,120,1150,700,780)
    slab(k,"s-top-bar",s,"K",ST,1810,2250,1090,1150,700,780)
    slab(k,"s-drawbar",s,"K",ST,2010,2050,120,1090,850,890)
    slab(k,"s-fork-a",sf,"K",ST,1750,1870,40,100,-520,650)
    slab(k,"s-fork-b",sf,"K",ST,2190,2310,40,100,-520,650)
    slab(k,"s-carriage",sf,"K",ST,1750,2310,100,650,620,700)
def fig500(k):
    for n,x in enumerate((230,830,1480,2580)):
        slab(k,f"bearer-{n}","bearers","K",SW,x-50,x+50,0,100,-600,600)
    for t,b,X0,X1 in SEC:
        slab(k,f"{t}-base",b,"K",GS,X0,X1,100,200,-500,500)
        slab(k,f"{t}-body",b,"W",CS,X0,X1,200,1200,-500,500)
    leaf(k,"fd-leaf","filter-door","L",CS,130,680,250,1150,-575,-500)
    leaf(k,"nd-leaf","fan-door","L",CS,1680,2380,250,1150,-575,-500)
    slab(k,"f-stub","filter-section","K",CF,0,80,350,1050,-350,350)
    slab(k,"n-stub","fan-section","K",CF,2780,2860,450,950,-350,350)
    slab(k,"s-leg-a","stacker","K",ST,1610,1710,0,100,-440,650)
    slab(k,"s-leg-b","stacker","K",ST,2350,2450,0,100,-440,650)
    slab(k,"s-chassis","stacker","K",ST,1610,2450,0,120,650,900)
    slab(k,"s-mast","stacker","K",ST,1750,2310,120,1150,700,800)
    slab(k,"s-forks","stacker-forks","K",ST,1750,2310,40,100,-520,700)
def figure(k,s):
    {"50":fig50,"100":fig100,"200":fig200,"500":fig500}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
