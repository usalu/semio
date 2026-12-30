"""🎛️ A dismantled splitter silencer lies on two bearers: a white sheet-steel duct whose open end shows a row of white baffle noses between black slits of air, with tape remnants on the flange, a painted flow arrow and dust on the side, and torn fleece on the splitter that pulls out."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-splitter-silencer"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["galvanised-steel","perforated-steel","glass-fleece","mineral-wool","softwood","sealing-tape","aluminium"]
NOTES=text("A dismantled splitter silencer lies on two bearers: a white sheet-steel duct whose open end shows a row of white baffle noses between black slits of air, with tape remnants on the flange, a painted flow arrow and dust on the side, and torn fleece on the splitter that pulls out.","Ein ausgebauter Kulissenschalldämpfer liegt auf zwei Lagerhölzern: ein weißer Blechkanal, dessen offenes Ende eine Reihe weißer Kulissennasen zwischen schwarzen Luftspalten zeigt, mit Dichtbandresten am Flansch, aufgemaltem Strömungspfeil und Staub an der Seite und gerissenem Vlies an der ausziehbaren Kulisse.")
DECISIONS=bilingual_decisions([["Four white 200 mm noses with a toned chamfer stand 20 mm proud of the black inside in a white 30 mm flange frame with black corner pieces; black tape remnants, one hanging over a nose; white side with black arrow, toned type plate and dust wedges, the far side toned; toned perforated packs, the pulled one with a black tear, white wool and two fibres; black lugs, toned bearers.","Vier weiße 200-mm-Nasen mit getönter Fase stehen 20 mm vor dem schwarzen Inneren in einem weißen 30-mm-Flanschrahmen mit schwarzen Ecken; schwarze Dichtbandreste, einer hängt über eine Nase; weiße Seite mit schwarzem Pfeil, getöntem Typenschild und Staubkeilen, die abgewandte Seite getönt; getönte Lochblechpakete, das ausgezogene mit schwarzem Riss, weißer Wolle und zwei Fasern; schwarze Ösen, getönte Lager."],["Four white noses between black slits in a black flange frame that carries two white tape remnants; arrow, black type plate, one toned dust band low on the side, toned far side and packs, tear as black and white lozenge.","Vier weiße Nasen zwischen schwarzen Spalten in einem schwarzen Flanschrahmen mit zwei weißen Dichtbandresten; Pfeil, schwarzes Typenschild, ein getöntes Staubband unten an der Seite, getönte abgewandte Seite und Pakete, Riss als schwarz-weiße Raute."],["Three white 250 mm baffles run through a black block and stand proud at both ends; white top, side and bottom sheets form the rim, the far side is the one tone; one large arrow, black lugs and bearers, the tear a black wedge.","Drei weiße 250-mm-Kulissen laufen durch einen schwarzen Block und stehen an beiden Enden vor; weiße Deck-, Seiten- und Bodenbleche bilden den Rand, die abgewandte Seite trägt den einen Ton; ein großer Pfeil, schwarze Ösen und Lager, der Riss ein schwarzer Keil."],["A sign: a white box between two black end bands, from which two white 360 mm baffles stand proud, on two black bearers.","Ein Zeichen: ein weißer Kasten zwischen zwei schwarzen Endbändern, aus denen zwei weiße 360-mm-Kulissen vorstehen, auf zwei schwarzen Lagern."]],["True 1250 mm length, 1000 by 800 mm duct, 30 mm flange and 100 mm bearers; the baffles become fewer and wider with the scale (four of 200, three of 250, two of 360 mm) so the rhythm of nose and slit survives.","Wahre Länge 1250 mm, Kanal 1000 mal 800 mm, 30-mm-Flansch und 100-mm-Lager; die Kulissen werden mit dem Maßstab weniger und breiter (vier zu 200, drei zu 250, zwei zu 360 mm), damit der Rhythmus aus Nase und Spalt bleibt."],["Perforation dots, rivets, flange holes, lock seam, type plate lines, bearer grain; from 1:200 on flange, type plate, tape and dust; at 1:500 lugs and arrow.","Lochung, Niete, Flanschlöcher, Falz, Typenschildzeilen, Holzmaserung; ab 1:200 Flansch, Typenschild, Dichtband und Staub; bei 1:500 Ösen und Pfeil."])
VOLUME_DECISIONS=DECISIONS
CENTRES=(-375,-125,125,375)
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
def slab(k,id,bone,ink,slot,x,y,z,along=None,role="body"):
    """🧱️ One sharp box from its three spans in millimetres, with its rectangle in every view."""
    (x0,x1),(y0,y1),(z0,z1)=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    y0,y1=y0+k.lift[1],y1+k.lift[1]
    k.box(id,bone,SWATCH[ink],((x0+x1)/2,(y0+y1)/2,(z0+z1)/2),(x1-x0,y1-y0,z1-z0),material=M[slot],role=role)
    k.el(id,bone,P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)]),SWATCH[ink],role=role,z=-z0)
    k.fr(id,bone,P([(z0,y0),(z1,y0),(z1,y1),(z0,y1)]),SWATCH[ink],role=role,z=x1)
    k.pl(id,bone,P([(x0,z0),(x1,z0),(x1,z1),(x0,z1)]),SWATCH[ink],role=role,z=y1)
def mark(k,id,bone,ink,slot,axis,sections):
    """✒️ One flat mark without key line."""
    profile(k,id,bone,ink,axis,M[slot],sections,exp=12,role="texture")
def bearers(k,ink):
    slab(k,"bearer-rear","bearers",ink,4,(250,350),(0,100),(-600,600),"z")
    slab(k,"bearer-front","bearers",ink,4,(900,1000),(0,100),(-600,600),"z")
def lugs(k,base):
    for name,x in (("rear",200),("front",1050)):
        for side,z in (("right",-400),("left",400)):
            profile(k,f"lug-{name}-{side}","casing","K","y",M[0],f"{x},{base},{z},30,4 {x},950,{z},12,4",exp=12)
def arrow(k,z,shaft,head,half,barb):
    mark(k,"flow-arrow-shaft","casing","K",0,"x",f"{shaft[0]},500,{z},{half},1 {shaft[1]},500,{z},{half},1")
    mark(k,"flow-arrow-head","casing","K",0,"x",f"{head[0]},500,{z},{barb},1 {head[1]},500,{z},1,1")
def fine(k,s):
    flange="W" if s=="50" else "K"
    bearers(k,"L")
    slab(k,"air","casing","K",0,(20,1230),(112,888),(-488,488),"x")
    slab(k,"shell-bottom","casing","W",0,(0,1250),(100,112),(-500,500),"x")
    slab(k,"shell-top","casing","W",0,(0,1250),(888,900),(-500,500),"x")
    slab(k,"shell-right","casing","W",0,(0,1250),(112,888),(-500,-488),"x")
    slab(k,"shell-left","casing","L",0,(0,1250),(112,888),(488,500),"x")
    for name,x in (("rear",(0,12)),("front",(1238,1250))):
        slab(k,f"flange-{name}-bottom","casing",flange,0,x,(70,100),(-530,530),"z")
        slab(k,f"flange-{name}-top","casing",flange,0,x,(900,930),(-530,530),"z")
        slab(k,f"flange-{name}-right","casing",flange,0,x,(100,900),(-530,-500),"y")
        slab(k,f"flange-{name}-left","casing",flange,0,x,(100,900),(500,530),"y")
        if s=="50":
            face=-1 if name=="rear" else 1251
            for side,sign in (("right",-1),("left",1)):
                mark(k,f"corner-{name}-bottom-{side}","casing","K",0,"y",f"{face},70,{sign*500},1,30 {face},130,{sign*529},1,1")
                mark(k,f"corner-{name}-top-{side}","casing","K",0,"y",f"{face},870,{sign*529},1,1 {face},930,{sign*500},1,30")
    lugs(k,900)
    arrow(k,-501,(450,790),(770,860),14,60)
    if s=="50":
        slab(k,"type-plate","casing","L",6,(200,300),(600,660),(-502,-500),"x")
        mark(k,"dust-side-rear","casing","L",0,"x","50,152,-501,30,1 380,152,-501,4,1")
        mark(k,"dust-side-middle","casing","L",0,"x","480,140,-501,4,1 930,140,-501,26,1")
        mark(k,"dust-side-front","casing","L",0,"x","960,156,-501,28,1 1190,156,-501,4,1")
        mark(k,"dust-top-rear","casing","L",0,"z","435,901,-300,28,1 435,901,60,4,1")
        mark(k,"dust-top-front","casing","L",0,"z","845,901,-110,4,1 845,901,260,28,1")
        mark(k,"tape-top-right","casing","K",5,"z","1251,916,-420,1,7 1251,916,-100,1,7")
        mark(k,"tape-top-right-tail","casing","K",5,"y","1251,840,-106,1,2 1251,909,-106,1,6")
        mark(k,"tape-top-left","casing","K",5,"z","1251,913,180,1,7 1251,913,470,1,7")
        mark(k,"tape-bottom","casing","K",5,"z","1251,84,-300,1,7 1251,84,50,1,7")
    else:
        mark(k,"type-plate","casing","K",6,"x","200,630,-501,30,1 300,630,-501,30,1")
        mark(k,"dust-side","casing","L",0,"x","40,151,-501,39,1 1210,151,-501,39,1")
        mark(k,"tape-top-right","casing","W",5,"z","1251,915,-420,1,10 1251,915,-100,1,10")
        mark(k,"tape-bottom","casing","W",5,"z","1251,85,-300,1,10 1251,85,50,1,10")
    for i,c in enumerate(CENTRES):
        n,bone=i+1,f"splitter-{i+1}"
        slab(k,f"s{n}-pack",bone,"L",1,(22,1228),(114,886),(c-100,c+100),"x")
        slab(k,f"s{n}-nose-rear",bone,"W",0,(0,20),(114,886),(c-100,c+100),"y")
        slab(k,f"s{n}-nose-front",bone,"W",0,(1230,1250),(114,886),(c-100,c+100),"y")
        if s=="50":
            mark(k,f"s{n}-nose-shade",bone,"L",0,"y",f"1251,114,{c+82},1,18 1251,886,{c+82},1,18")
    mark(k,"s1-tear-rear","splitter-1","K",2,"x","850,536,-476,3,1 980,536,-476,175,1")
    mark(k,"s1-tear-front","splitter-1","K",2,"x","980,536,-476,175,1 1140,536,-476,3,1")
    mark(k,"s1-wool-rear","splitter-1","W",3,"x","890,536,-477,3,1 985,536,-477,130,1")
    mark(k,"s1-wool-front","splitter-1","W",3,"x","985,536,-477,130,1 1105,536,-477,3,1")
    if s=="50":
        stroke(k,"s1-fibre-low","splitter-1","K",M[3],"930,470,-478,5 1050,560,-478,0")
        stroke(k,"s1-fibre-high","splitter-1","K",M[3],"960,600,-478,5 1060,520,-478,0")
def coarse(k):
    bearers(k,"K")
    slab(k,"air","casing","K",0,(15,1235),(100,900),(-500,500),"x")
    slab(k,"shell-bottom","casing","W",0,(0,1250),(85,100),(-515,515),"x")
    slab(k,"shell-top","casing","W",0,(0,1250),(900,915),(-515,515),"x")
    slab(k,"shell-right","casing","W",0,(0,1250),(100,900),(-515,-500),"x")
    slab(k,"shell-left","casing","L",0,(0,1250),(100,900),(500,515),"x")
    lugs(k,915)
    arrow(k,-516,(380,760),(740,900),22,80)
    for n,c in ((1,-312.5),(2,0),(4,312.5)):
        slab(k,f"s{n}-baffle",f"splitter-{n}","W",1,(0,1250),(130,870),(c-125,c+125),"x")
    mark(k,"s1-tear-rear","splitter-1","K",2,"x","850,500,-438.5,3,1 980,500,-438.5,175,1")
    mark(k,"s1-tear-front","splitter-1","K",2,"x","980,500,-438.5,175,1 1140,500,-438.5,3,1")
def sign(k):
    bearers(k,"K")
    slab(k,"band-rear","casing","K",0,(20,110),(100,940),(-530,530),"x")
    slab(k,"box","casing","W",0,(110,1140),(100,940),(-530,530),"x")
    slab(k,"band-front","casing","K",0,(1140,1230),(100,940),(-530,530),"x")
    slab(k,"s1-baffle","splitter-1","W",1,(0,1250),(170,870),(-420,-60),"x")
    slab(k,"s4-baffle","splitter-4","W",1,(0,1250),(170,870),(60,420),"x")
def figure(k,s):
    if s in ("50","100"):
        fine(k,s)
    elif s=="200":
        coarse(k)
    else:
        sign(k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
