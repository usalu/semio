"""👔️ A folded ironing board leans nose up against the wall: the long white cover tapering to its nose over a toned mesh tray, the dark print of a soleplate in a yellowed halo, black scissor tubes with the feet standing out behind the nose and under the wire iron rest, three white caps and one black one."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-ironing-board"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["steel-painted","steel-galvanised","cotton-cover","cotton-scorched","pp-white","rubber-black"]
NOTES=text("A folded ironing board leans nose up against the wall: the long white cover tapering to its nose over a toned mesh tray, the dark print of a soleplate in a yellowed halo, black scissor tubes with the feet standing out behind the nose and under the wire iron rest, three white caps and one black one.","Ein zusammengeklapptes Bügelbrett lehnt mit der Spitze nach oben an der Wand: der lange weiße Bezug läuft über der getönten Streckmetallmulde zur Spitze aus, der dunkle Abdruck einer Bügelsohle in vergilbtem Hof, schwarze Scherenrohre mit den Füßen hinter der Spitze und unter der Drahtablage, drei weiße Kappen und eine schwarze.")
DECISIONS=bilingual_decisions([["White cover of twelve typed sections over the toned tray, the scorch as a dark soleplate turned 12 degrees in a light halo, two crease strokes; white rest plate with two black rods, black rail, clips, lever and grip; every tube black at its true 22 mm, cross tubes and feet with three white caps and the one black rubber cap.","Weißer Bezug aus zwölf getippten Schnitten über der getönten Mulde, der Brandfleck als dunkle, um 12 Grad gedrehte Bügelsohle im hellen Hof, zwei Faltenstriche; weiße Ablageplatte mit zwei schwarzen Stäben, schwarze Rastschiene, Laschen, Hebel und Griff; jedes Rohr schwarz in wahren 22 mm, Querrohre und Füße mit drei weißen Kappen und der einen schwarzen Gummikappe."],["White cover over the toned tray with the dark scorch, white rest plate, four black tubes, two cross tubes and two feet whose caps are merged.","Weißer Bezug über der getönten Mulde mit dunklem Brandfleck, weiße Ablageplatte, vier schwarze Rohre, zwei Querrohre und zwei Füße mit eingeschmolzenen Kappen."],["White cover over the toned tray, the scorch a black spot, white rest, four black tubes and two feet.","Weißer Bezug über der getönten Mulde, der Brandfleck ein schwarzer Punkt, weiße Ablage, vier schwarze Rohre und zwei Füße."],["A sign: one white tapered board with a black spot and a white tongue, four black strokes and two black feet across.","Ein Zeichen: ein weißes spitz zulaufendes Brett mit schwarzem Punkt und weißer Zunge, vier schwarze Striche und zwei schwarze Füße quer."]],["True 1204 by 388 mm cover and a 270 mm rest on tubes of 22 mm, leaning 10 degrees, 1.50 m high; the board is three times as long as wide, the nose takes the upper half.","Wahrer Bezug 1204 mal 388 mm und 270 mm Ablage auf Rohren von 22 mm, 10 Grad geneigt, 1,50 m hoch; das Brett ist dreimal so lang wie breit, die Spitze nimmt die obere Hälfte ein."],["Mesh pattern, cover drawstring, rail notches, rivets, rest rim; from 1:100 on rods, rail, clips, lever, caps, halo and creases, from 1:200 on cross tubes.","Streckmetallmuster, Bezugskordel, Rastkerben, Niete, Ablagerand; ab 1:100 Stäbe, Rastschiene, Laschen, Hebel, Kappen, Hof und Falten, ab 1:200 Querrohre."])
VOLUME_DECISIONS=DECISIONS
COVER={"50":((-4,2),(6,30),(24,58),(60,83),(120,109),(200,135),(300,160),(400,178),(520,191),(660,194),(1180,194),(1204,170)),"100":((-4,2),(14,45),(60,83),(180,129),(340,168),(520,191),(660,194),(1204,194)),"200":((-4,20),(100,100),(340,168),(600,194),(1204,194)),"500":((-4,40),(480,195),(1205,195))}
TRAY={"50":((0,1),(6,26),(24,54),(60,78),(120,105),(200,131),(300,156),(400,174),(520,187),(660,190),(1178,190),(1200,168)),"100":((0,2),(14,42),(60,78),(180,124),(340,163),(520,187),(660,190),(1200,190)),"200":((0,18),(100,96),(340,164),(600,190),(1200,190))}
SCORCH={"50":((417,2,13),(445,27,22),(490,47,33),(557,59,43),(602,56,50),(618,38,45),(629,4,27)),"100":((417,3,13),(470,40,28),(590,58,48),(629,6,30)),"200":((417,4,13),(580,58,46),(629,8,30)),"500":((417,4,13),(580,58,46),(629,8,30))}
HALO=((392,3,8),(440,46,20),(500,70,32),(570,82,42),(625,76,50),(655,28,36))
REST={"50":((1200,100),(1450,100),(1464,94),(1470,80)),"100":((1200,100),(1455,100),(1470,86)),"200":((1200,100),(1470,100)),"500":((1200,100),(1470,100))}
def depth(k,points,r=0.0):
    """📏️ The paint order of rest-pose points of the leaning pack: nearest to the right in the elevation; in front and plan along the normal of the board, so that the cover lies over the tray and the tray over the tubes, in every pose."""
    n=k.frames["board"]["v"]
    across=max(p[0]*n[0]+(p[1]-k.lift[1])*n[1] for p in points)+r
    return (max(-p[2] for p in points)+r,across,across)
def plank(k,id,ink,slot,v,hv,outline,role="body"):
    """🧺️ A flat part of the board typed in its own frame in millimetres: `v` and `hv` are its level and half thickness above the tray plane, the outline lists `(u, half width[, centre])` from the nose."""
    rows=[(u/1000,v/1000,(c[0] if c else 0)/1000,hv/1000,hw/1000) for u,hw,*c in outline]
    corners=[k.W("board",(u,a+b*c,w+d*e)) for u,a,w,c,e in rows for b in (-1,1) for d in (-1,1)]
    k.limb(id,"board",SWATCH[ink],rows,e=12,z=depth(k,corners),material=M[slot],role=role)
def tube(k,id,bone,ink,slot,a,b,r,t=None,role="body"):
    """🥢️ A round member between two points of the frame of its bone in millimetres, at its true radius."""
    t=r if t is None else t
    a,b=[tuple(v/1000 for v in p) for p in (a,b)]
    k.cone(id,bone,SWATCH[ink],a,b,r/1000,t/1000,z=depth(k,[k.W(bone,a),k.W(bone,b)],max(r,t)/1000),role=role,local=True,material=M[slot])
def across(k,id,bone,ink,slot,x,y,z0,z1,r):
    """➖️ A round cross member with flat ends between two z in rest-pose millimetres."""
    rows=[(x/1000,y/1000+k.lift[1],z/1000,r/1000,r/1000) for z in (z0,z1)]
    k.loft(id,bone,SWATCH[ink],"z",rows,e=2,z=depth(k,rows,r/1000),material=M[slot])
def board(k,s):
    if s=="500":
        plank(k,"cover","W",2,15,20,COVER[s])
        plank(k,"scorch","K",3,45,10,SCORCH[s],role="texture")
        plank(k,"rest","W",1,10,11,REST[s])
        return
    plank(k,"tray","L",1,5,5,TRAY[s])
    plank(k,"cover","W",2,20,10,COVER[s])
    plank(k,"rest","W",1,14,6,REST[s])
    if s=="50":
        plank(k,"scorch-halo","L",2,30.25,.25,HALO,role="texture")
        plank(k,"scorch","D",3,31,.5,SCORCH[s],role="texture")
        tube(k,"crease-1","board","K",2,(905,31,-165),(1015,31,-70),4,0,role="texture")
        tube(k,"crease-2","board","K",2,(940,31,-178),(1010,31,-118),4,0,role="texture")
        tube(k,"rest-rod-l","board","K",1,(1209,24,70),(1436,24,70),4)
        tube(k,"rest-rod-r","board","K",1,(1209,24,-70),(1436,24,-70),4)
        plank(k,"rail","K",1,-12,12,((820,8),(1190,8)))
        plank(k,"clip-l","K",1,-15,16,((345,8,100),(375,8,100)))
        plank(k,"clip-r","K",1,-15,16,((345,8,-100),(375,8,-100)))
        tube(k,"lever","board","K",1,(775,-3,-176),(775,-3,-8),4)
        tube(k,"lever-grip","board","K",5,(782,-7,-185),(838,-7,-185),7)
    elif s=="100":
        plank(k,"scorch","D",3,32,2,SCORCH[s],role="texture")
    else:
        plank(k,"scorch","K",3,35,5,SCORCH[s],role="texture")
def legs(k,s):
    tube(k,"inner-tube-l","leg-inner","K",0,(11,0,140),(1129,0,140),11)
    tube(k,"inner-tube-r","leg-inner","K",0,(11,0,-140),(1129,0,-140),11)
    tube(k,"outer-tube-l","leg-outer","K",0,(-389,0,165),(729,0,165),11)
    tube(k,"outer-tube-r","leg-outer","K",0,(-389,0,-165),(729,0,-165),11)
    if s in ("50","100"):
        across(k,"inner-top","leg-inner","K",0,-197.96,1135.68,-151,151,11)
        across(k,"outer-top","leg-outer","K",0,-59.04,347.84,-176,176,11)
    if s=="50":
        across(k,"inner-foot","leg-inner","K",0,0,13,-198,196,11)
        across(k,"outer-foot","leg-outer","K",0,-257,1470.52,-198,198,11)
        across(k,"inner-cap-r","leg-inner","W",4,0,13,-230,-198,13)
        across(k,"inner-cap-l","leg-inner","K",5,0,13,196,236,13)
        across(k,"outer-cap-r","leg-outer","W",4,-257,1470.52,-230,-198,13)
        across(k,"outer-cap-l","leg-outer","W",4,-257,1470.52,198,230,13)
    else:
        across(k,"inner-foot","leg-inner","K",0,0,13,-230,236 if s=="100" else 230,13)
        across(k,"outer-foot","leg-outer","K",0,-257,1470.52,-230,230,13)
def figure(k,s):
    legs(k,s)
    board(k,s)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
