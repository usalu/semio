"""❄️ A four-way ceiling cassette lies upside down on foam on a Euro pallet: white octagonal casing with a dark far flank, white pan with four black slots and the black mouth of its fan, beside it the yellowed square grille panel on two strips."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-ceiling-cassette-fan-coil"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["softwood","pe-foam","galvanised-steel","eps","abs-black","elastomer-foam","copper","pvc","painted-steel","abs-yellowed","aluminium-label"]
WOOD,FOAM,STEEL,PAN,BLACK,SLEEVE,COPPER,PIPE,PAINT,PANEL,LABEL=range(11)
NOTES=text("A four-way ceiling cassette lies upside down on foam on a Euro pallet: white octagonal casing with a dark far flank, white pan with four black slots and the black mouth of its fan, beside it the yellowed square grille panel on two strips.","Eine Vier-Wege-Deckenkassette liegt kopfüber auf Schaumstoff auf einer Europalette: weißes achteckiges Gehäuse mit dunkler abgewandter Flanke, weiße Wanne mit vier schwarzen Schlitzen und dem schwarzen Mund ihres Ventilators, daneben die vergilbte quadratische Gitterblende auf zwei Streifen.")
DECISIONS=bilingual_decisions([
["Hollow white casing with toned front face and dark far wall, black corner facet and black dust line under the white pan; four real slots with black depth; black mouth, white rim and seven white blades on the fan; black lugs with white slots, black sleeves with flat white copper ends, dark control box with cast shadow and type plate; four black hanger rods; light-toned panel with dark yellowing stains, black grille with ten white slats and four white louvres.","Hohles weißes Gehäuse mit getönter Vorderseite und dunkler abgewandter Wand, schwarzer Eckfase und schwarzer Staublinie unter der weißen Wanne; vier echte Schlitze mit schwarzer Tiefe; schwarzer Mund, weißer Rand und sieben weiße Schaufeln am Ventilator; schwarze Laschen mit weißen Langlöchern, schwarze Dämmhülsen mit flachen weißen Kupferenden, dunkler Schaltkasten mit Schlagschatten und Typenschild; vier schwarze Gewindestangen; hell getönte Blende mit dunklen Vergilbungsflecken, schwarzes Gitter mit zehn weißen Stegen und vier weißen Lamellen."],
["Casing with dark far wall, black facet and seam, four open slots, black mouth with five white blades; black lugs, stubs and rods, dark control box with cast shadow; toned panel with one stain, black grille with five white slats, four louvres; pallet with whole blocks and one deck plate with two black gaps.","Gehäuse mit dunkler abgewandter Wand, schwarzer Fase und Fuge, vier offene Schlitze, schwarzer Mund mit fünf weißen Schaufeln; schwarze Laschen, Stutzen und Stangen, dunkler Schaltkasten mit Schlagschatten; getönte Blende mit einem Fleck, schwarzes Gitter mit fünf weißen Stegen, vier Lamellen; Palette mit ganzen Klötzen und einer Deckplatte mit zwei schwarzen Fugen."],
["White octagon with black far side and four black slot bars round the black mouth, one white three-armed wheel; black lugs, stub block, control box and rods; the panel as the one tone with a black grille of three white bars; white deck on nine black feet with a black foam joint.","Weißes Achteck mit schwarzer abgewandter Seite und vier schwarzen Schlitzbalken um den schwarzen Mund, ein weißes dreiarmiges Rad; schwarze Laschen, Stutzenblock, Schaltkasten und Stangen; die Blende als einziger Ton mit schwarzem Gitter aus drei weißen Balken; weißes Deck auf neun schwarzen Füßen mit schwarzer Schaumfuge."],
["White block with cut corners and a black round mouth on a black pallet, black stub and control box; beside it the white square with its black grille and one white slat.","Weißer Block mit gekappten Ecken und schwarzem rundem Mund auf schwarzer Palette, schwarzer Stutzen und Schaltkasten; daneben das weiße Quadrat mit seinem schwarzen Gitter und einem weißen Steg."]],
["True casing, panel, pallet and overall height; the panel stays wider than the casing. Grille slats 36, 64, 90 and 210 mm wide from 1:50 to 1:500; corner cuts 100 mm at 1:500.","Wahres Gehäuse, wahre Blende, Palette und Gesamthöhe; die Blende bleibt breiter als das Gehäuse. Gitterstege 36, 64, 90 und 210 mm breit von 1:50 bis 1:500; Eckschnitte 100 mm in 1:500."],
["Coil, lining and condensate pump, nail rows and four of fourteen grille slats; from 1:100 nuts, type plate lines and lime stains, from 1:200 louvres, drain stub and all stains, at 1:500 rods, lugs, slots and fan wheel.","Register, Auskleidung und Kondensatpumpe, Nagelreihen und vier von vierzehn Gitterstegen; ab 1:100 Muttern, Zeilen des Typenschilds und Kalkflecken, ab 1:200 Lamellen, Ablaufstutzen und alle Flecken, in 1:500 Stangen, Laschen, Schlitze und Ventilatorrad."])
VOLUME_DECISIONS=DECISIONS
def wound(ring):
    """🔄️ A closed ring in counter-clockwise order."""
    return ring if sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(ring,ring[1:]+ring[:1]))>0 else ring[::-1]
def push(k,id,bone,ink,slot,axis,span,rings,role="body",views="efp",plain=False,ahead=None):
    """🍪️ One outline with holes pushed along a world axis, typed in millimetres of the rest pose: `x` rings are (y, z), `y` rings (x, z), `z` rings (x, y). The drawing carries its placement in the bone, so the paint order follows a cassette that is turned over; a lateral placement counts from the middle plane of the asset. Holes show in plan only; a `plain` part keeps its cut corners out of elevation and front; `ahead` types the paint depth of the front view for a mark on a plate that swings open."""
    low,high=span[0]/1000,span[1]/1000
    rings=[[(a/1000,b/1000) for a,b in ring] for ring in rings]
    if k.m:
        flip=(lambda r:[(b,a) for a,b in r]) if axis=="y" else (lambda r:r)
        outer,*holes=[wound(flip(r)) for r in rings]
        k.m.ext(id,bone,SWATCH[ink],{"x":"front","y":"top","z":"side"}[axis],outer,low,high,material=M[slot],role=role,**({"holes":[h[::-1] for h in holes]} if holes else {}))
        return
    at={"x":lambda a,b,c:(c,a,b),"y":lambda a,b,c:(a,c,b),"z":lambda a,b,c:(a,b,c)}[axis]
    along={"x":0,"y":1,"z":2}[axis]
    sweep=max(range(3),key=lambda i:abs(k.frames[bone]["uvw"[i]][along]))
    shift=k.frames[bone]["o"][2] if sweep==2 else 0
    ends=sorted(round(k.local(bone,at(*rings[0][0],c))[sweep]+shift,5) for c in (low,high))
    flat=lambda ring:wound([tuple(v for i,v in enumerate(k.local(bone,at(a,b,low))) if i!=sweep) for a,b in ring])
    outer,*holes=[flat(ring) for ring in rings]
    us,ws=zip(*rings[0])
    closed=lambda ring:{"kind":"poly","closed":True,"points":[list(p) for p in ring]}
    side=closed(flat([(min(us),min(ws)),(max(us),min(ws)),(max(us),max(ws)),(min(us),max(ws))]) if plain else outer)
    above={"kind":"path","d":" ".join("M "+" L ".join(f"{a} {b}" for a,b in ring)+" Z" for ring in (outer,*(h[::-1] for h in holes)))} if holes else closed(outer)
    corners=[at(a,b,c) for a,b in rings[0] for c in (low,high)]
    for view,letter,z in (("elevation","e",max(-p[2] for p in corners)),("front","f",max(p[0] for p in corners) if ahead is None else ahead/1000),("plan","p",max(p[1] for p in corners))):
        if letter in views:
            k.a.views[view].append({**(above if letter=="p" else side),"id":id,"bone":bone,"role":role,"z":round(z,5),"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],"solid":{"kind":"extruded","sweep":"uvw"[sweep],"z0":ends[0],"z1":ends[1]}})
def rect(a0,a1,b0,b1):
    return [(a0,b0),(a1,b0),(a1,b1),(a0,b1)]
def slab(k,id,bone,ink,slot,x,y,z,role="body",views="efp",ahead=None):
    """🧱️ One sharp block from its three spans."""
    push(k,id,bone,ink,slot,"y",y,[rect(*x,*z)],role,views,ahead=ahead)
def bar(k,id,bone,ink,slot,sections,exp=2,role="detail",near=None):
    """🔩️ A round or flat bar along x, sections `(x, y, z, half height, half width)`; `near` types the paint depth of the elevation for a bar that leaves its rest place."""
    rows=[tuple(v/1000 for v in s) for s in sections]
    k.loft(id,bone,SWATCH[ink],"x",rows,e=exp,z=(max(r[4]-r[2] for r in rows) if near is None else near/1000,max(r[0] for r in rows),max(r[1]+r[3] for r in rows)),material=M[slot],role=role)
def octagon(half,flat):
    return [(half,-flat),(half,flat),(flat,half),(-flat,half),(-half,flat),(-half,-flat),(-flat,-half),(flat,-half)]
def disc(radius,count):
    return [(radius*math.cos(math.tau*i/count),radius*math.sin(math.tau*i/count)) for i in range(count)]
def polar(turn,*points):
    return [(r*math.cos(math.radians(a+turn)),r*math.sin(math.radians(a+turn))) for r,a in points]
CORNERS=(("front-left",330,1),("front-right",330,-1),("rear-left",-330,1),("rear-right",-330,-1))
PAN_SLOTS=[rect(335,395,-280,280),rect(-280,280,335,395),rect(-395,-335,-280,280),rect(-280,280,-395,-335)]
PANEL_SLOTS=[rect(1565,1635,-280,280),rect(945,1505,340,410),rect(815,885,-280,280),rect(945,1505,-410,-340)]
PANEL_OUTLINE=[(1700,-435),(1700,435),(1688,463),(1660,475),(790,475),(762,463),(750,435),(750,-435),(762,-463),(790,-475),(1660,-475),(1688,-463)]
def pallet(k,s):
    for n,z in enumerate(((-400,-300),(-72.5,72.5),(300,400))):
        if s!="200":
            slab(k,f"skid-{n+1}","pallet","L",WOOD,(-600,600),(0,22),z)
        for j,x in enumerate(((-600,-455),(-72.5,72.5),(455,600))):
            slab(k,f"block-{j+1}-{n+1}","pallet","K" if s=="200" else "W",WOOD,x,(0 if s=="200" else 22,100),z)
    if s=="50":
        for j,x in enumerate(((-600,-455),(-72.5,72.5),(455,600))):
            slab(k,f"stringer-{j+1}","pallet","L",WOOD,x,(100,122),(-400,400))
        for n,z in enumerate(((-400,-255),(-214,-114),(-72.5,72.5),(114,214),(255,400))):
            slab(k,f"deck-board-{n+1}","pallet","W",WOOD,(-600,600),(122,144),z)
    else:
        slab(k,"deck","pallet","W",WOOD,(-600,600),(100,144),(-400,400))
    if s=="100":
        for n,z in enumerate((-235,235)):
            slab(k,f"deck-gap-{n+1}","pallet","K",WOOD,(-601,601),(112,146),(z-14,z+14),role="texture")
    slab(k,"foam-sheet","pallet","K" if s=="200" else "W",FOAM,(-440,440),(144,174),(-400,400))
def lugs(k,s):
    for name,x,side in CORNERS:
        span=(x-30,x+30)
        if s=="50":
            push(k,"lug-"+name,"unit","K",STEEL,"x",span,[[(219,side*420),(219,side*460),(224,side*460),(224,side*426),(274,side*426),(274,side*420)]])
            slab(k,"lug-slot-"+name,"unit","W",STEEL,(x-15,x+15),(218,225),tuple(sorted((side*436,side*448))),role="texture",views="p")
        else:
            y={"100":(214,229),"200":(204,234)}[s]
            slab(k,"lug-"+name,"unit","K",STEEL,span,y,tuple(sorted((side*420,side*460))))
def rods(k,radius,nuts=False,role="detail"):
    """🪝️ The four hanger rods, lying on the pan; the two right ones are painted before the casing, because they hang in the lugs of its near side."""
    for name,x,z in (("front-left",330,250),("rear-left",-330,320),("front-right",330,-250),("rear-right",-330,-320)):
        way,y,near=(-1 if x>0 else 1),464+radius,(461 if z<0 else None)
        bar(k,"rod-"+name,"rod-"+name,"K",STEEL,[(x,y,z,radius,radius),(x+400*way,y,z,radius,radius)],role=role,near=near)
        if nuts:
            bar(k,"nut-"+name,"rod-"+name,"K",STEEL,[(x+20*way,469,z,8.5,8.5),(x+32*way,469,z,8.5,8.5)],near=near)
def shade(k,far,face,facet,right,seam,proud):
    """🌗️ The planes away from the light: far wall, front face and the two front corner facets, and the dust line under the pan."""
    p,low,high=proud,196,404-seam
    if far:
        slab(k,"far-wall","unit",far,STEEL,(-350,350),(low,high),(420,420+p),role="texture",views="fp")
    if face:
        slab(k,"front-face","unit",face,STEEL,(420,420+p),(low,high),(-350,350),role="texture")
    q=p*0.7
    push(k,"facet-left","unit",facet,STEEL,"y",(low,high),[[(420,350),(350,420),(350+q,420+q),(420+q,350+q)]],role="texture")
    if right:
        push(k,"facet-right","unit",right,STEEL,"y",(low,high),[[(420,-350),(350,-420),(350+q,-420-q),(420+q,-350-q)]],role="texture")
    if seam:
        push(k,"dust-line","unit","K",STEEL,"y",(404-seam,404),[octagon(420+p,350+p*0.4),octagon(400,340)],role="texture")
def louvres(k,ink,thick,stroke_at=None):
    """🪟️ The four outlet slats, each across its own slot."""
    for name,axis,c in (("front","z",1600),("rear","z",850),("left","x",375),("right","x",-375)):
        if thick:
            ring=rect(-30,30,92-thick,92+thick)
        else:
            ring=[(-30,92),(-15,96),(0,97.5),(15,96),(30,92),(15,90),(0,89.5),(-15,90)]
        turned=[(y,c+a) for a,y in ring] if axis=="x" else [(c+a,y) for a,y in ring]
        span=(-279,279) if axis=="z" else (946,1504)
        push(k,"louvre-"+name,"louvre-"+name,ink,PANEL,axis,span,[turned],role="detail")
        if stroke_at:
            u,w=stroke_at
            y=(97,99)
            if axis=="z":
                slab(k,f"louvre-{name}-shade","louvre-"+name,"K",PANEL,(c+u,c+w),y,(-262,262),role="texture",views="p")
            else:
                slab(k,f"louvre-{name}-shade","louvre-"+name,"K",PANEL,(963,1487),y,(c-w,c-u),role="texture",views="p")
def casing(k):
    push(k,"casing-floor","unit","W",STEEL,"y",(174,194),[octagon(420,350)])
    push(k,"casing-wall","unit","W",STEEL,"y",(194,404),[octagon(420,350),octagon(400,340)])
def figure(k,s):
    if s=="50":
        pallet(k,s)
        casing(k)
        shade(k,"D","L","K","D",12,3)
        push(k,"pan","unit","W",PAN,"y",(404,464),[octagon(420,350),disc(235,40),*PAN_SLOTS])
        push(k,"slot-depth","unit","K",STEEL,"y",(432,440),[octagon(399,339),disc(234,40)],role="texture",views="p")
        push(k,"bellmouth","unit","K",BLACK,"y",(404,456),[disc(234,40),disc(198,40)],role="detail",views="p")
        push(k,"fan-plate","fan","K",BLACK,"y",(300,308),[disc(208,36)],role="detail",views="p")
        for n in range(7):
            push(k,f"fan-blade-{n+1}","fan","W",BLACK,"y",(308,394),[polar(360*n/7,(84,8),(122,-2),(154,-18),(172,-36),(172,-46),(140,-34),(108,-20),(84,-12))],role="texture",views="p")
        push(k,"fan-rim","fan","W",BLACK,"y",(396,402),[disc(196,36),disc(174,36)],role="detail",views="p")
        push(k,"fan-hub","fan","D",BLACK,"y",(308,360),[disc(66,24)],role="detail",views="p")
        push(k,"fan-hub-glint","fan","W",BLACK,"y",(360,362),[[(-44,6),(-24,34),(2,46),(-18,24),(-30,-2)]],role="texture",views="p")
        for n,ring in enumerate(([(-318,-262),(-262,-318),(-196,-306),(-214,-262),(-268,-242),(-300,-210)],[(244,222),(300,172),(316,226),(290,306),(236,318),(222,268)],[(-250,176),(-206,214),(-196,262),(-252,300),(-306,252),(-300,192)])):
            push(k,f"lime-stain-{n+1}","unit","L",PAN,"y",(464,465.5),[ring],role="texture",views="p")
        for n,(x,w,tip) in enumerate(((-292,16,416),(-146,11,428),(118,18,410),(306,12,424))):
            push(k,f"lime-run-{n+1}","unit","D",PAN,"z",(-422,-420),[[(x-w,462),(x+w,462),(x+w*0.3,436),(x+2,tip),(x-w*0.4,440)]],role="texture",views="e")
        lugs(k,s)
        slab(k,"control-shadow","unit","K",STEEL,(-188,78),(200,342),(-423,-420),role="texture",views="e")
        slab(k,"control-box","unit","D",PAINT,(-200,60),(214,354),(-475,-420))
        slab(k,"type-plate","unit","W",LABEL,(-186,-86),(236,300),(-477,-475),role="texture",views="e")
        for n,(y,x) in enumerate(((284,-104),(268,-122),(252,-112))):
            slab(k,f"type-line-{n+1}","unit","K",LABEL,(-176,x),(y-3.5,y+3.5),(-478.5,-477),role="texture",views="e")
        slab(k,"cable-gland","unit","K",PAINT,(60,82),(226,248),(-462,-440),role="detail")
        for n,(x,y,l) in enumerate(((150,300,70),(176,292,88),(206,304,52))):
            push(k,f"casing-scuff-{n+1}","unit","K",STEEL,"z",(-422,-420),[[(x,y),(x+l*0.574+4,y+l*0.819),(x+9,y-3)]],role="texture",views="e")
        for name,y in (("supply",262),("return",332)):
            bar(k,"sleeve-"+name,"unit","K",SLEEVE,[(420,y,-220,21,21),(450,y,-220,21,21)])
            bar(k,"stub-"+name,"unit","W",COPPER,[(450,y,-220,11,11),(464,y,-220,11,11)])
            bar(k,"crimp-"+name,"unit","W",COPPER,[(464,y,-220,10,11),(490,y,-220,2.5,16.5)],exp=4)
        bar(k,"drain-stub","unit","W",PIPE,[(420,229,220,16,16),(470,229,220,16,16)])
        bar(k,"drain-bore","unit","K",PIPE,[(470,229,220,10,10),(471,229,220,10,10)],role="texture")
        rods(k,5,nuts=True)
        push(k,"panel-frame","panel","L",PANEL,"y",(55,100),[PANEL_OUTLINE,rect(935,1515,-290,290),*PANEL_SLOTS])
        slab(k,"panel-edge","panel","K",PANEL,(1700,1702),(55,86),(-435,435),role="texture",views="f")
        for n,ring in enumerate(([(752,-430),(752,-250),(786,-262),(796,-318),(782,-356),(800,-404)],[(1380,473),(1650,473),(1642,436),(1580,424),(1530,440),(1452,430)],[(1698,-60),(1698,-300),(1662,-286),(1652,-222),(1668,-176),(1658,-104)])):
            push(k,f"yellowing-{n+1}","panel","D",PANEL,"y",(100,101.5),[ring],role="texture",views="p")
        slab(k,"receiver-window","panel","K",PANEL,(1602,1668),(100,102),(-448,-410),role="texture",views="p")
        push(k,"receiver-glint","panel","W",PANEL,"y",(102,103),[[(1622,-446),(1634,-446),(1652,-412),(1640,-412)]],role="texture",views="p")
        slab(k,"grille-plate","grille","K",PANEL,(935,1515),(63,88),(-290,290))
        for n in range(10):
            slab(k,f"grille-slat-{n+1}","grille","W",PANEL,(955+56*n,991+56*n),(88,93),(-278,278),role="texture",views="fp",ahead=1516)
        slab(k,"grille-latch","grille","D",PANEL,(1484,1514),(93,100),(-40,40),role="detail",views="fp",ahead=1517)
        louvres(k,"W",0,(12,24))
        for n,x in enumerate(((925,975),(1475,1525))):
            slab(k,f"foam-strip-{n+1}","strips","W",FOAM,x,(0,55),(-475,475))
    if s=="100":
        pallet(k,s)
        casing(k)
        shade(k,"D","L","K","D",22,5)
        push(k,"pan","unit","W",PAN,"y",(404,464),[octagon(420,350),disc(232,28),*PAN_SLOTS])
        push(k,"slot-depth","unit","K",STEEL,"y",(424,436),[octagon(399,339),disc(230,28)],role="texture",views="p")
        push(k,"bellmouth","unit","K",BLACK,"y",(404,456),[disc(231,28),disc(202,28)],role="detail",views="p")
        push(k,"fan-plate","fan","K",BLACK,"y",(300,315),[disc(228,28)],role="detail",views="p")
        for n in range(5):
            push(k,f"fan-blade-{n+1}","fan","W",BLACK,"y",(315,398),[polar(72*n,(92,12),(140,2),(184,-20),(190,-40),(142,-30),(92,-18))],role="texture",views="p")
        push(k,"fan-hub","fan","D",BLACK,"y",(315,366),[disc(72,20)],role="detail",views="p")
        push(k,"lime-stain","unit","L",PAN,"y",(464,467),[[(236,210),(308,160),(318,232),(296,314),(226,320),(204,262)]],role="texture",views="p")
        lugs(k,s)
        slab(k,"control-shadow","unit","K",STEEL,(-178,84),(198,336),(-425,-420),role="texture",views="e")
        slab(k,"control-box","unit","D",PAINT,(-200,60),(214,354),(-475,-420))
        slab(k,"type-plate","unit","W",LABEL,(-182,-86),(236,300),(-478,-475),role="texture",views="e")
        push(k,"casing-scuff","unit","K",STEEL,"z",(-425,-420),[[(156,262),(236,350),(182,254)]],role="texture",views="e")
        for name,y in (("supply",262),("return",332)):
            bar(k,"stub-"+name,"unit","K",COPPER,[(420,y,-220,18,18),(490,y,-220,8,18)],exp=4)
        bar(k,"drain-stub","unit","K",PIPE,[(420,229,220,16,16),(470,229,220,16,16)])
        rods(k,7.5)
        push(k,"panel-frame","panel","L",PANEL,"y",(55,100),[PANEL_OUTLINE,rect(935,1515,-290,290),*PANEL_SLOTS])
        slab(k,"panel-edge","panel","K",PANEL,(1700,1703),(55,80),(-435,435),role="texture",views="f")
        push(k,"yellowing","panel","D",PANEL,"y",(100,103),[[(1360,473),(1650,473),(1640,424),(1560,418),(1500,430),(1430,420)]],role="texture",views="p")
        slab(k,"receiver-window","panel","K",PANEL,(1596,1668),(100,103),(-450,-414),role="texture",views="p")
        slab(k,"grille-plate","grille","K",PANEL,(935,1515),(63,84),(-290,290))
        for n in range(5):
            slab(k,f"grille-slat-{n+1}","grille","W",PANEL,(969+112*n,1033+112*n),(84,90),(-272,272),role="texture",views="fp",ahead=1516)
        louvres(k,"W",7.5)
        for n,x in enumerate(((925,975),(1475,1525))):
            slab(k,f"foam-strip-{n+1}","strips","W",FOAM,x,(0,55),(-475,475))
    if s=="200":
        pallet(k,s)
        push(k,"casing-floor","unit","W",STEEL,"y",(174,184),[octagon(420,350)],plain=True)
        push(k,"casing-wall","unit","W",STEEL,"y",(184,464),[octagon(420,350),disc(215,20)],plain=True)
        shade(k,"K",None,"K",None,0,8)
        for name,ring in (("front",rect(355,395,-280,280)),("left",rect(-280,280,355,395)),("rear",rect(-395,-355,-280,280)),("right",rect(-280,280,-395,-355))):
            push(k,"slot-"+name,"unit","K",PAN,"y",(464,470),[ring],role="texture",views="p")
        push(k,"fan-plate","fan","K",BLACK,"y",(184,436),[disc(212,20)],role="detail",views="p")
        push(k,"fan-wheel","fan","W",BLACK,"y",(436,448),[[p for n in range(3) for p in polar(120*n,(46,-60),(168,-20),(176,10),(62,40))]],role="texture",views="p")
        lugs(k,s)
        slab(k,"control-box","unit","K",PAINT,(-200,60),(214,354),(-475,-420))
        slab(k,"stub-pair","unit","K",COPPER,(420,490),(247,347),(-240,-200))
        rods(k,14,role="texture")
        push(k,"panel-frame","panel","L",PANEL,"y",(55,100),[[(1700,-435),(1700,435),(1660,475),(790,475),(750,435),(750,-435),(790,-475),(1660,-475)],rect(935,1515,-290,290)],plain=True)
        for name,ring in zip(("front","left","rear","right"),PANEL_SLOTS):
            push(k,"panel-slot-"+name,"panel","K",PANEL,"y",(100,107),[ring],role="texture",views="p")
        slab(k,"grille-plate","grille","K",PANEL,(935,1515),(66,96),(-290,290))
        for n in range(3):
            slab(k,f"grille-slat-{n+1}","grille","W",PANEL,(1005+175*n,1095+175*n),(96,104),(-245,245),role="texture",views="fp",ahead=1516)
        for n,x in enumerate(((925,975),(1475,1525))):
            slab(k,f"foam-strip-{n+1}","strips","K",FOAM,x,(0,55),(-475,475))
    if s=="500":
        slab(k,"pallet-block","pallet","K",WOOD,(-600,600),(0,174),(-420,420))
        push(k,"casing-floor","unit","W",STEEL,"y",(174,184),[octagon(420,320)],plain=True)
        push(k,"mouth","unit","K",BLACK,"y",(184,446),[disc(214,16)],role="texture",views="p")
        push(k,"casing-wall","unit","W",STEEL,"y",(184,464),[octagon(420,320),disc(215,16)],plain=True)
        slab(k,"control-box","unit","K",PAINT,(-200,60),(204,354),(-475,-400))
        slab(k,"stub-block","unit","K",COPPER,(400,495),(250,350),(-260,-180))
        push(k,"panel-frame","panel","W",PANEL,"y",(0,100),[rect(750,1700,-475,475),rect(935,1515,-290,290)])
        slab(k,"grille-plate","grille","K",PANEL,(935,1515),(25,85),(-290,290))
        slab(k,"grille-slat","grille","W",PANEL,(1120,1330),(85,100),(-220,220),role="texture",views="fp",ahead=1516)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
