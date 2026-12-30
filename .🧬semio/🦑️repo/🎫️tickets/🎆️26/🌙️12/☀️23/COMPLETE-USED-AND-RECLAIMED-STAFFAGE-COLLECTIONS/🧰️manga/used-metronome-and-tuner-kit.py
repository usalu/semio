"""🎹️ A small white pyramid metronome with a hard black shadow edge on a black plinth stands on the white lid of an upright piano with black lacquer fields, a black tuning fork beside it, and next to the piano a black tripod holds up two white desk sheets."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-metronome-and-tuner-kit"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["piano-lacquer","lacquer-worn","walnut-case","brass-works","plated-steel","steel-rubbed"]
NOTES=text("A small white pyramid metronome with a hard black shadow edge on a black plinth stands on the white lid of an upright piano with black lacquer fields, a black tuning fork beside it; next to the piano a black tripod holds up two white desk sheets.","Ein kleines weißes Pyramidenmetronom mit harter schwarzer Schattenkante steht auf schwarzem Sockel auf dem weißen Deckel eines Klaviers mit schwarzen Lackfeldern, daneben eine schwarze Stimmgabel; neben dem Klavier hält ein schwarzes Dreibein zwei weiße Pultbleche hoch.")
DECISIONS=bilingual_decisions([
["The pyramid is hollow: white, light-toned and rear wall behind a white cover with a black shadow wedge, inside a light-toned brass scale with the black rod and the black weight; black cap, key and plinth. The piano is a white frame with two black lacquer fields and their diagonal glints, black key slip and toe rail, white pedals, a toned right side with one black shadow triangle. The stand is black, its two slotted sheets white. Traces of use: the toned worn patch round the plinth, the white worn key slip, the plinth corner chipped off, the white rubbed end of the rod, the white worn ledges.",
 "Die Pyramide ist hohl: weiße, hell getönte und hintere Wand hinter einem weißen Deckel mit schwarzem Schattenkeil, innen eine hell getönte Messingskala mit dem schwarzen Stab und dem schwarzen Gewicht; Kappe, Schlüssel und Sockel schwarz. Das Klavier ist ein weißer Rahmen mit zwei schwarzen Lackfeldern und ihren schrägen Glanzlichtern, schwarzer Schlüsselleiste und Sockelleiste, weißen Pedalen, einer getönten rechten Seite mit einem schwarzen Schattendreieck. Das Pult ist schwarz, seine zwei geschlitzten Bleche weiß. Gebrauchsspuren: der getönte Abrieb um den Sockel, die weiß abgegriffene Schlüsselleiste, die abgeplatzte Sockelecke, das weiß geriebene Stabende, die weiß geriebenen Pultleisten."],
["The same build in fewer pieces: the pyramid stays hollow behind its cover with a light-toned back, one rod and one block as weight; cap one black piece; the fork as three black strokes; the piano with one glint per field, two black pedals and the worn key slip; the stand with hub, collar, spine and two white sheets on black ledges.",
 "Derselbe Bau in weniger Stücken: die Pyramide bleibt hinter ihrem Deckel hohl mit hell getönter Rückseite, einem Stab und einem Block als Gewicht; die Kappe ein schwarzes Stück; die Gabel als drei schwarze Striche; das Klavier mit einem Glanzlicht je Feld, zwei schwarzen Pedalen und der abgegriffenen Schlüsselleiste; das Pult mit Nabe, Klemmring, Rücken und zwei weißen Blechen auf schwarzen Leisten."],
["Two black lacquer fields, the upper with one glint, between white sides under a white lid, a white rail between them, a white keyboard ledge with a black edge on two black legs; light tone only on the right side and the back. The metronome is a white pyramid with one black flank between black plinth and black cap; the stand is one black stroke figure with two white sheets.",
 "Zwei schwarze Lackfelder, das obere mit einem Glanzlicht, zwischen weißen Seiten unter weißem Deckel, dazwischen ein weißer Fries, ein weißer Tastaturvorsprung mit schwarzer Kante auf zwei schwarzen Beinen; heller Ton nur auf der rechten Seite und der Rückwand. Das Metronom ist eine weiße Pyramide mit einer schwarzen Flanke zwischen schwarzem Sockel und schwarzer Kappe; das Pult ist eine schwarze Strichfigur mit zwei weißen Blechen."],
["A sign: the white piano profile with two black fields, a black key edge and two black legs, on top the black pyramid as a pointed hat, beside it the black tripod under one white desk.",
 "Ein Zeichen: das weiße Klavierprofil mit zwei schwarzen Feldern, schwarzer Tastaturkante und zwei schwarzen Beinen, obenauf die schwarze Pyramide als spitzer Hut, daneben das schwarze Dreibein unter einem weißen Pult."]],
["True outer sizes: piano 1450 by 1210 mm, metronome 115 by 115 by 215 mm, desk 498 by 250 mm at 800 mm, tubes of 19, 13 and 10 mm. Drawn heavier than life: pyramid walls 8 and 10 mm, rod 5 and 8 mm, weight 18 and 16 mm wide, fork 32 and 44 mm wide, desk sheets 6 to 20 mm thick.",
 "Wahre Außenmaße: Klavier 1450 mal 1210 mm, Metronom 115 mal 115 mal 215 mm, Pult 498 mal 250 mm in 800 mm Höhe, Rohre mit 19, 13 und 10 mm. Kräftiger als in Wirklichkeit: Pyramidenwände 8 und 10 mm, Stab 5 und 8 mm, Gewicht 18 und 16 mm breit, Gabel 32 und 44 mm breit, Pultbleche 6 bis 20 mm dick."],
["Bottom board of the piano, scale markings, foot caps and wing nut of the stand; from 1:100 winding key, slots, plinth chip and rubbed metal; from 1:200 cover, pendulum, fork, pedals and worn patches.",
 "Bodenbrett des Klaviers, Skalenstriche, Fußkappen und Flügelmutter des Pults; ab 1:100 Schlüssel, Schlitze, Sockelabplatzer und geriebenes Metall; ab 1:200 Deckel, Pendel, Gabel, Pedale und Abrieb."])
VOLUME_DECISIONS=DECISIONS
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def prism(k,id,bone,ink,slot,axis,outline,span,role="body"):
    """🔪️ One extrusion in millimetres: outline `(y, z)` pushed along x, `(x, z)` along y or `(x, y)` along z, with its own outline in the view along the axis and its rectangle in the other two."""
    pts=[(a/1000,b/1000) for a,b in outline]
    lo,hi=span[0]/1000,span[1]/1000
    a,b=[p[0] for p in pts],[p[1] for p in pts]
    box=lambda p,q:P([(p[0],q[0]),(p[1],q[0]),(p[1],q[1]),(p[0],q[1])])
    sa,sb,s=(min(a),max(a)),(min(b),max(b)),(lo,hi)
    x,y,z={"x":(s,sa,sb),"y":(sa,s,sb),"z":(sa,sb,s)}[axis]
    if k.m:
        plane,flat={"x":("front",pts),"y":("top",[(q,p) for p,q in pts]),"z":("side",pts)}[axis]
        k.m.ext(id,bone,SWATCH[ink],plane,clockwise(flat),lo,hi,material=M[slot],role=role)
    k.el(id,bone,P(pts) if axis=="z" else box(x,y),SWATCH[ink],role=role,z=-z[0])
    k.fr(id,bone,P([(q,p) for p,q in pts]) if axis=="x" else box(z,y),SWATCH[ink],role=role,z=x[1])
    k.pl(id,bone,P(pts) if axis=="y" else box(x,z),SWATCH[ink],role=role,z=y[1])
def slab(k,id,bone,ink,slot,x,y,z,role="body"):
    """🧱️ One sharp box from its three spans in millimetres."""
    prism(k,id,bone,ink,slot,"x",[(y[0],z[0]),(y[1],z[0]),(y[1],z[1]),(y[0],z[1])],x,role)
def cut(k,id,bone,ink,slot,axis,sections,exp=12,role="body",over=0):
    """🥖️ One loft of sections `x,y,z,r,t` in world millimetres; `over` lifts a mark in the paint order above the part it lies on."""
    rows=[tuple(float(v)/1000 for v in section.split(",")) for section in sections.split()]
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)+over/1000
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=M[slot],role=role)
def rod(k,id,bone,ink,slot,ends,role="body",local=False,over=0):
    """🖌️ A round rod or tapered stroke between two ends `x,y,z,radius`, in the world or `u,v,w,radius` in the frame of its bone."""
    a,b=[tuple(float(v)/1000 for v in end.split(",")) for end in ends.split()]
    p,q=(k.W(bone,a[:3]),k.W(bone,b[:3])) if local else (a[:3],b[:3])
    r,t=a[3],b[3]
    k.cone(id,bone,SWATCH[ink],a[:3],b[:3],r,t,z=(max(r-p[2],t-q[2])+over/1000,max(p[0]+r,q[0]+t)+over/1000,max(p[1]+r,q[1]+t)+over/1000),material=M[slot],role=role,local=local)
def limb(k,id,bone,ink,slot,sections,role="body",e=12,over=0):
    """🎼️ A part of the leaning desk or the pendulum in the frame of its bone: sections `u,v,w,half v,half w` in millimetres along u."""
    rows=[tuple(float(v)/1000 for v in section.split(",")) for section in sections.split()]
    c=[k.W(bone,(u,v+a*hv,w+b*hw)) for u,v,w,hv,hw in rows for a in (-1,1) for b in (-1,1)]
    k.limb(id,bone,SWATCH[ink],rows,e=e,z=(max(-p[2] for p in c)+over/1000,max(p[0] for p in c)+over/1000,max(p[1] for p in c)+over/1000),material=M[slot],role=role)
def fine(k):
    """🔍️ 1:50."""
    side=[(0,290),(1185,290),(1185,-70),(760,-70),(760,-260),(740,-280),(600,-280),(600,-70),(0,-70)]
    prism(k,"side-left","piano","W",0,"x",side,(-725,-695))
    prism(k,"side-right","piano","L",0,"x",side,(695,725))
    prism(k,"side-shadow","piano","K",0,"x",[(0,178),(0,290),(812,290)],(725,727),"texture")
    slab(k,"side-lid-shadow","piano","K",0,(725,727),(1163,1185),(-70,290),"texture")
    rod(k,"cheek-line","piano","K",0,"726,752,-70,5 726,608,-70,0","texture")
    slab(k,"lid","piano","W",0,(-735,735),(1185,1210),(-85,300))
    slab(k,"upper-panel","piano","W",0,(-695,695),(760,1185),(-70,-50))
    slab(k,"lid-shadow","piano","K",0,(-695,695),(1163,1185),(-72,-70),"texture")
    slab(k,"upper-field","piano","K",0,(-620,620),(820,1128),(-73,-70),"texture")
    prism(k,"upper-glint","piano","W",0,"z",[(-520,836),(-440,836),(-300,1112),(-380,1112)],(-75,-73),"texture")
    prism(k,"upper-glint-thin","piano","W",0,"z",[(-408,836),(-384,836),(-244,1112),(-268,1112)],(-75,-73),"texture")
    prism(k,"fallboard","piano","W",0,"x",[(635,-70),(635,-265),(655,-275),(760,-100),(760,-70)],(-695,695))
    rod(k,"fall-fold","piano","K",0,"-690,760,-100,5 240,760,-100,0","texture")
    slab(k,"keybed","piano","K",0,(-695,695),(600,635),(-280,-70))
    prism(k,"keybed-wear","piano","W",1,"z",[(-436,612),(-392,629),(120,627),(396,630),(418,615),(60,606)],(-282,-280),"texture")
    slab(k,"lower-panel","piano","W",0,(-695,695),(120,600),(-70,-50))
    slab(k,"lower-field","piano","K",0,(-620,620),(180,540),(-73,-70),"texture")
    prism(k,"lower-glint","piano","W",0,"z",[(300,196),(356,196),(522,524),(466,524)],(-75,-73),"texture")
    slab(k,"toe-rail","piano","K",0,(-695,695),(0,120),(-85,-50))
    slab(k,"pedal-1","piano","W",3,(-90,-50),(46,64),(-170,-85))
    slab(k,"pedal-2","piano","W",3,(50,90),(46,64),(-170,-85))
    slab(k,"back","piano","L",0,(-695,695),(0,1185),(270,288))
    slab(k,"back-lid-shadow","piano","K",0,(-695,695),(1160,1185),(288,290),"texture")
    leg=[(0,-264),(0,-230),(598,-230),(598,-246)]
    slab(k,"leg-front-1","piano","W",0,(-725,-675),(0,600),(-280,-230))
    slab(k,"leg-front-2","piano","W",0,(675,725),(0,600),(-280,-230))
    prism(k,"leg-shadow-1","piano","K",0,"x",leg,(-675,-673),"texture")
    prism(k,"leg-shadow-2","piano","K",0,"x",leg,(725,727),"texture")
    prism(k,"top-wear","piano","L",1,"y",[(-396,28),(-222,12),(-200,194),(-390,206)],(1210,1211.5),"texture")
    rod(k,"lid-seam-left","piano","K",0,"-728,1210,98,5 -412,1210,98,0","texture")
    rod(k,"lid-seam-right","piano","K",0,"728,1210,98,5 -90,1210,98,0","texture")
    prism(k,"plinth","metronome","K",2,"y",[(-357.5,47.5),(-262.5,47.5),(-242.5,67.5),(-242.5,162.5),(-357.5,162.5)],(1210,1225))
    prism(k,"plinth-chip","metronome","W",2,"y",[(-262,46),(-241,67),(-249,76),(-271,54)],(1212,1226.5),"texture")
    cut(k,"shell-left","metronome","W",2,"y","-348,1225,107,4,50 -320.5,1390,107,4,22.5")
    cut(k,"shell-right","metronome","L",2,"y","-252,1225,107,4,50 -279.5,1390,107,4,22.5")
    cut(k,"shell-shadow","metronome","K",2,"y","-247.5,1226,145,1.5,12 -275,1389,120,1.5,9",role="texture",over=1)
    cut(k,"shell-back","metronome","L",2,"y","-300,1225,153,44,4 -300,1390,125.5,16.5,4")
    cut(k,"scale-plate","metronome","L",3,"y","-300,1226,99,43,3 -300,1389,99,16,3")
    cut(k,"pivot-boss","metronome","K",3,"z","-300,1258,96,8,8 -300,1258,88,8,8",exp=2,role="texture")
    cut(k,"crown","metronome","K",2,"y","-300,1390,105,24.5,24.5 -300,1405,105,22,22")
    cut(k,"cap","metronome","K",2,"y","-300,1405,105,26,26 -300,1425,105,11,11")
    rod(k,"key-shaft","metronome","K",3,"-254,1270,96,4 -236,1270,96,4")
    cut(k,"key-wing","metronome","K",3,"x","-240,1270,96,13,13 -231,1270,96,13,13",exp=2)
    cut(k,"cover-board","cover","W",2,"y","-300,1225,55,51,2.5 -300,1390,82.5,24,2.5")
    cut(k,"cover-shadow","cover","K",2,"y","-263.5,1226,51.9,14,1 -280.5,1389,79.1,4,1",role="texture",over=2)
    cut(k,"cover-notch","cover","K",2,"z","-303,1370,78,7,7 -303,1370,75.4,7,7",exp=2,role="texture",over=30)
    rod(k,"pendulum-rod","pendulum","K",4,"3,0,0,2.5 100,0,0,2.5","detail",local=True)
    rod(k,"rod-wear","pendulum","W",5,"79,0,-1,4.5 97,0,-1,4.5","texture",local=True,over=2)
    limb(k,"pendulum-weight","weight","K",3,"-10,0,-3,9,4 10,0,-3,5,4")
    rod(k,"fork-stem","fork","K",4,"5,2,0,5 50,2,0,5",local=True)
    rod(k,"fork-bridge","fork","K",4,"52,2,-11,5 52,2,11,5",local=True)
    rod(k,"fork-tine-1","fork","K",4,"54,2,-11,5 118,2,-11,5",local=True)
    rod(k,"fork-tine-2","fork","K",4,"54,2,11,5 118,2,11,5",local=True)
    rod(k,"lower-tube","stand","K",4,"1100,98,0,9.5 1100,610,0,9.5")
    cut(k,"leg-hub","stand","K",4,"y","1100,86,0,22,22 1100,124,0,22,22",exp=2)
    cut(k,"clamp-collar","stand","K",4,"y","1100,600,0,16,16 1100,636,0,16,16",exp=2)
    rod(k,"clamp-screw","stand","K",4,"1112,617,0,5 1138,617,0,9")
    for n in "123":
        rod(k,"leg-tube-"+n,"leg-"+n,"K",4,"0,0,0,5 266,0,0,5",local=True)
    rod(k,"upper-tube","upper","K",4,"1100,247,0,6.5 1100,794,0,6.5")
    limb(k,"desk-head","desk","K",4,"-15,-4,-6,17,18 15,-4,-6,17,18")
    limb(k,"desk-spine","desk","K",4,"-14,131,-20,119,6 14,131,-20,119,6")
    for side,s in (("r",-1),("l",1)):
        bone="leaf-"+side
        limb(k,"sheet-"+side,bone,"W",4,f"0,{s*117.5},0,117.5,3 250,{s*117.5},0,117.5,3")
        for n,v in enumerate((72,152)):
            limb(k,f"slot-{side}-{n+1}",bone,"K",4,f"62,{s*v},0,6,4.5 200,{s*v},0,6,4.5",role="texture",over=60)
        limb(k,"ledge-"+side,bone,"K",4,f"0,{s*117.5},-19,117.5,16 9,{s*117.5},-19,117.5,16")
    limb(k,"ledge-wear-r","leaf-r","W",5,"9,-122,-20,84,8 11,-112,-20,70,7",role="texture",over=1)
    limb(k,"ledge-wear-l","leaf-l","W",5,"9,142,-20,62,8 11,136,-20,54,7",role="texture",over=1)
def middle(k):
    """🔎️ 1:100."""
    side=[(0,290),(1185,290),(1185,-70),(760,-70),(760,-280),(600,-280),(600,-70),(0,-70)]
    prism(k,"side-left","piano","W",0,"x",side,(-725,-665))
    prism(k,"side-right","piano","L",0,"x",side,(665,725))
    prism(k,"side-shadow","piano","K",0,"x",[(0,170),(0,290),(860,290)],(725,730),"texture")
    slab(k,"lid","piano","W",0,(-735,735),(1180,1210),(-85,300))
    slab(k,"upper-panel","piano","W",0,(-665,665),(760,1180),(-70,-40))
    slab(k,"upper-field","piano","K",0,(-595,595),(830,1116),(-75,-70),"texture")
    prism(k,"upper-glint","piano","W",0,"z",[(-480,850),(-380,850),(-250,1096),(-350,1096)],(-79,-75),"texture")
    prism(k,"keyboard-block","piano","W",0,"x",[(600,-70),(600,-276),(660,-276),(760,-100),(760,-70)],(-665,665))
    slab(k,"key-slip","piano","K",0,(-665,665),(600,652),(-280,-276),"texture")
    prism(k,"key-slip-wear","piano","W",1,"z",[(-440,616),(-390,640),(400,640),(424,618)],(-284,-280),"texture")
    slab(k,"lower-panel","piano","W",0,(-665,665),(0,600),(-70,-40))
    slab(k,"lower-field","piano","K",0,(-595,595),(150,530),(-75,-70),"texture")
    prism(k,"lower-glint","piano","W",0,"z",[(270,172),(350,172),(520,508),(440,508)],(-79,-75),"texture")
    slab(k,"pedal-1","piano","K",3,(-95,-50),(42,66),(-170,-70))
    slab(k,"pedal-2","piano","K",3,(50,95),(42,66),(-170,-70))
    slab(k,"back","piano","L",0,(-665,665),(0,1180),(262,288))
    slab(k,"leg-front-1","piano","W",0,(-725,-667),(0,600),(-280,-222))
    slab(k,"leg-front-2","piano","W",0,(667,725),(0,600),(-280,-222))
    prism(k,"leg-shadow-1","piano","K",0,"x",[(0,-256),(0,-222),(598,-222),(598,-246)],(-667,-662),"texture")
    prism(k,"leg-shadow-2","piano","K",0,"x",[(0,-256),(0,-222),(598,-222),(598,-246)],(725,730),"texture")
    prism(k,"top-wear","piano","L",1,"y",[(-418,8),(-206,-8),(-180,212),(-410,226)],(1210,1214),"texture")
    slab(k,"plinth","metronome","K",2,(-357.5,-242.5),(1210,1232),(47.5,162.5))
    cut(k,"shell-left","metronome","W",2,"y","-346,1232,107,5,48 -320.5,1386,107,5,23")
    cut(k,"shell-right","metronome","L",2,"y","-254,1232,107,5,48 -279.5,1386,107,5,23")
    cut(k,"shell-shadow","metronome","K",2,"y","-247,1233,136,2.5,19 -273.5,1385,119,2.5,11",role="texture",over=1)
    cut(k,"shell-back","metronome","L",2,"y","-300,1232,149,41,6 -300,1386,124,15.5,6")
    cut(k,"cap","metronome","K",2,"y","-300,1386,105,28,28 -300,1425,105,12,12")
    cut(k,"cover-board","cover","W",2,"y","-300,1232,56,51,3 -300,1386,81,25.5,3")
    cut(k,"cover-shadow","cover","K",2,"y","-263,1233,51.5,15,2 -281,1385,76.5,6,2",role="texture",over=2)
    rod(k,"pendulum-rod","pendulum","K",4,"4,0,0,4 98,0,0,4","detail",local=True)
    limb(k,"pendulum-weight","weight","K",3,"-12,0,-3,8,6 12,0,-3,8,6")
    rod(k,"fork-stem","fork","K",4,"6,4,0,7 50,4,0,7","detail",local=True)
    rod(k,"fork-tine-1","fork","K",4,"50,4,-15,7 116,4,-15,7","detail",local=True)
    rod(k,"fork-tine-2","fork","K",4,"50,4,15,7 116,4,15,7","detail",local=True)
    rod(k,"fork-bridge","fork","K",4,"50,4,-15,7 50,4,15,7","detail",local=True)
    rod(k,"lower-tube","stand","K",4,"1100,98,0,9.5 1100,610,0,9.5","detail")
    cut(k,"leg-hub","stand","K",4,"y","1100,86,0,23,23 1100,126,0,23,23",exp=2,role="detail")
    cut(k,"clamp-collar","stand","K",4,"y","1100,598,0,18,18 1100,638,0,18,18",exp=2,role="detail")
    for n in "123":
        rod(k,"leg-tube-"+n,"leg-"+n,"K",4,"0,0,0,5 266,0,0,5","detail",local=True)
    rod(k,"upper-tube","upper","K",4,"1100,247,0,6.5 1100,794,0,6.5","detail")
    limb(k,"desk-spine","desk","K",4,"-16,115,-18,135,9 16,115,-18,135,9",role="detail")
    for side,s in (("r",-1),("l",1)):
        limb(k,"sheet-"+side,"leaf-"+side,"W",4,f"0,{s*117.5},0,117.5,5 250,{s*117.5},0,117.5,5")
        limb(k,"ledge-"+side,"leaf-"+side,"K",4,f"0,{s*117.5},-20,117.5,15 16,{s*117.5},-20,117.5,15",role="detail")
def coarse(k):
    """🏙️ 1:200."""
    side=[(0,290),(1165,290),(1165,-70),(770,-70),(750,-280),(600,-280),(600,-70),(0,-70)]
    prism(k,"side-left","piano","W",0,"x",side,(-725,-630))
    prism(k,"side-right","piano","L",0,"x",side,(630,725))
    prism(k,"side-shadow","piano","K",0,"x",[(0,140),(0,290),(900,290)],(725,733),"texture")
    slab(k,"lid","piano","W",0,(-725,725),(1165,1210),(-80,290))
    slab(k,"front","piano","W",0,(-630,630),(0,1165),(-64,-30))
    slab(k,"upper-field","piano","K",0,(-630,630),(770,1165),(-70,-64),"texture")
    slab(k,"lower-field","piano","K",0,(-630,630),(0,500),(-70,-64),"texture")
    prism(k,"upper-glint","piano","W",0,"z",[(-480,810),(-330,810),(-180,1125),(-330,1125)],(-80,-70),"texture")
    prism(k,"keyboard-block","piano","W",0,"x",[(600,-70),(600,-272),(670,-272),(770,-100),(770,-70)],(-630,630))
    slab(k,"key-slip","piano","K",0,(-630,630),(600,660),(-280,-272),"texture")
    slab(k,"leg-front-1","piano","K",0,(-725,-675),(0,600),(-280,-230),"detail")
    slab(k,"leg-front-2","piano","K",0,(675,725),(0,600),(-280,-230),"detail")
    slab(k,"back","piano","L",0,(-630,630),(0,1165),(250,290))
    slab(k,"plinth","metronome","K",2,(-357.5,-242.5),(1210,1244),(47.5,162.5),"detail")
    cut(k,"pyramid","metronome","W",2,"y","-300,1244,105,53,53 -300,1384,105,28,28")
    cut(k,"pyramid-shadow","metronome","K",2,"y","-250,1246,127,6,33 -275,1382,115,6,20",role="texture",over=1)
    cut(k,"cap","metronome","K",2,"y","-300,1384,105,30,30 -300,1425,105,14,14",role="detail")
    rod(k,"lower-tube","stand","K",4,"1100,98,0,9.5 1100,610,0,9.5","detail")
    for n in "123":
        rod(k,"leg-tube-"+n,"leg-"+n,"K",4,"-20,0,0,5 266,0,0,5","detail",local=True)
    rod(k,"upper-tube","upper","K",4,"1100,247,0,6.5 1100,794,0,6.5","detail")
    limb(k,"desk-spine","desk","K",4,"-20,115,-17,135,13 20,115,-17,135,13",role="detail")
    for side,s in (("r",-1),("l",1)):
        limb(k,"sheet-"+side,"leaf-"+side,"W",4,f"0,{s*117.5},0,117.5,8 250,{s*117.5},0,117.5,8")
        limb(k,"ledge-"+side,"leaf-"+side,"K",4,f"0,{s*117.5},-20,117.5,15 30,{s*117.5},-20,117.5,15",role="detail")
def sign(k):
    """🪧️ 1:500."""
    slab(k,"case","piano","W",0,(-725,725),(0,1210),(-70,290))
    prism(k,"keyboard-block","piano","W",0,"x",[(600,-70),(600,-268),(680,-268),(780,-70)],(-725,725))
    slab(k,"upper-field","piano","K",0,(-560,560),(860,1100),(-90,-70),"texture")
    slab(k,"lower-field","piano","K",0,(-560,560),(0,490),(-90,-70),"texture")
    slab(k,"key-edge","piano","K",0,(-725,725),(600,680),(-280,-268),"texture")
    slab(k,"leg-front-1","piano","K",0,(-725,-650),(0,600),(-280,-205),"detail")
    slab(k,"leg-front-2","piano","K",0,(650,725),(0,600),(-280,-205),"detail")
    slab(k,"back","piano","L",0,(-690,690),(30,1180),(290,296),"texture")
    cut(k,"pyramid","metronome","K",2,"y","-300,1210,105,57.5,57.5 -300,1425,105,20,20",role="detail")
    rod(k,"lower-tube","stand","K",4,"1100,98,0,9.5 1100,610,0,9.5","detail")
    for n in "123":
        rod(k,"leg-tube-"+n,"leg-"+n,"K",4,"-20,0,0,5 266,0,0,5","detail",local=True)
    rod(k,"upper-tube","upper","K",4,"1100,247,0,6.5 1100,794,0,6.5","detail")
    limb(k,"desk-ledge","desk","K",4,"-249,17,-26,17,14 249,17,-26,17,14",role="detail")
    limb(k,"sheet-r","leaf-r","W",4,"0,-110.5,0,124.5,10 250,-110.5,0,124.5,10")
    limb(k,"sheet-l","leaf-l","W",4,"0,110.5,0,124.5,10 250,110.5,0,124.5,10")
def figure(k,s):
    {"50":fine,"100":middle,"200":coarse,"500":sign}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
