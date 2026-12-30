"""🛁️ A cast-iron slipper bath lies upside down on two toned bearers: white shell with a black far flank, the fat roll parted by a black groove, black lug bosses and the brass waste tail on the upturned bottom, rust lozenges with runs and a chip on the roll; its four black ball-and-claw feet lie in a white slatted crate on the bearer ends."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-cast-iron-bathtub"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["cast-iron-enamelled","cast-iron-painted","cast-iron-rusted","brass-tarnished","softwood"]
NOTES=text("A cast-iron slipper bath lies upside down on two toned bearers: white shell with a black far flank, the fat roll parted by a black groove, black lug bosses and the brass waste tail on the upturned bottom, rust lozenges with runs and a chip on the roll; its four black ball-and-claw feet lie in a white slatted crate on the bearer ends.","Eine gusseiserne Badewanne mit hohem Kopfende liegt kopfüber auf zwei getönten Kanthölzern: weiße Schale mit schwarzer abgewandter Flanke, der dicke Wulst durch eine schwarze Kehle abgesetzt, schwarze Fußnocken und der Messingablauf auf dem nach oben gekehrten Boden, Rostrauten mit Läufern und ein Abplatzer am Wulst; ihre vier schwarzen Kugel-und-Klauen-Füße liegen in einer weißen Lattenkiste auf den Kantholzenden.")
DECISIONS=bilingual_decisions([["White shell with the slipper slope and the steep tap end, the flank away from the light black, a black groove over the white roll, the toned bowl inside the mouth; black lug bosses, waste tail and overflow; rust as toned and dark lozenges with tapered runs, flakes and the chip on the roll as black lozenges; each foot a black leg with a knee, a white ball and three black claws; crate of white slats on toned posts and white floor boards; toned bearers with checks.","Weiße Schale mit dem hohen Kopfende und dem steilen Armaturenende, die lichtabgewandte Flanke schwarz, eine schwarze Kehle über dem weißen Wulst, die getönte Mulde in der Öffnung; schwarze Fußnocken, Ablauf und Überlauf; Rost als getönte und dunkle Rauten mit spitzen Läufern, Abplatzer der Farbe und am Wulst als schwarze Rauten; jeder Fuß ein schwarzes Bein mit Knie, weißer Kugel und drei schwarzen Klauen; Kiste aus weißen Latten an getönten Pfosten und weißen Bodenbrettern; getönte Kanthölzer mit Rissen."],["Shell, black flank, groove and roll, toned bowl, lug bosses, waste and overflow, two rust lozenges and the chip; each foot a black leg with a white ball; crate of white slats on black posts with one floor; toned bearers.","Schale, schwarze Flanke, Kehle und Wulst, getönte Mulde, Fußnocken, Ablauf und Überlauf, zwei Rostrauten und der Abplatzer; jeder Fuß ein schwarzes Bein mit weißer Kugel; Kiste aus weißen Latten an schwarzen Pfosten mit einem Boden; getönte Kanthölzer."],["White shell with a black flank and a broad black groove over the roll, the largest rust lozenge as the one tone, black bosses and waste; the crate as a white block with a black opening, the feet as black lumps, white bearers.","Weiße Schale mit schwarzer Flanke und breiter schwarzer Kehle über dem Wulst, die größte Rostraute als einziger Ton, schwarze Nocken und Ablauf; die Kiste als weißer Block mit schwarzer Öffnung, die Füße als schwarze Klumpen, weiße Kanthölzer."],["A sign: white shell with a black flank and the waste as a black spike, the bowl as the one tone, a white crate block with a black opening on black bearers.","Ein Zeichen: weiße Schale mit schwarzer Flanke und dem Ablauf als schwarzer Spitze, die Mulde als einziger Ton, ein weißer Kistenblock mit schwarzer Öffnung auf schwarzen Kanthölzern."]],["True 1.70 m by 0.75 m roll on 100 mm bearers of 2.35 m, the upturned bottom at 0.57 m and the waste tail at 0.615 m; the head end slopes over 350 mm, the tap end over 200 mm; crate 0.38 by 0.68 m, 0.25 m high.","Wahrer Wulst 1,70 auf 0,75 m auf 100-mm-Kanthölzern von 2,35 m, der nach oben gekehrte Boden auf 0,57 m und der Ablauf auf 0,615 m; das Kopfende fällt über 350 mm ab, das Armaturenende über 200 mm; Kiste 0,38 auf 0,68 m, 0,25 m hoch."],["The hollow of the shell (the bowl is a toned plate in the mouth), limescale line, bolt holes, the raised bottom panel, rust on the black flank; the claws from 1:100, the lozenges and the chip at 1:500.","Die Höhlung der Schale (die Mulde ist eine getönte Platte in der Öffnung), Kalkrand, Schraublöcher, das erhabene Bodenfeld, Rost auf der schwarzen Flanke; die Klauen ab 1:100, die Rauten und der Abplatzer bei 1:500."])
VOLUME_DECISIONS=DECISIONS
SHELL=((0,140,822,349),(-15,300,790,335),(-45,450,735,305),(-70,538,650,270),(-75,565,590,225),(-75,570,545,205))
OVAL=2.6
PROUD={"50":6,"100":8,"200":15,"500":30}
def part(k,id,bone,ink,axis,slot,rows,exp=12,role="body",views="efp",order=None,d3=True):
    """🥖️ One loft typed in rest-pose millimetres `(x, y, z, half, half)`, painted in the side elevation as it is seen from the right; `order` replaces the paint order of a part that lies on another one."""
    rows=[(x/1000,y/1000+k.lift[1],z/1000,r/1000,t/1000) for x,y,z,r,t in rows]
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    order=order or (reach(2,-1),reach(0,1),reach(1,1))
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=tuple(v if view in views else None for v,view in zip(order,"efp")),material=M[slot],role=role,d3=d3)
def bar(k,id,bone,ink,slot,x0,x1,y0,y1,z0,z1):
    """📏️ A razor-edged timber between six planes in millimetres, lofted along its longest side so that its faces stay sharp."""
    dx,dy,dz=x1-x0,y1-y0,z1-z0
    xc,yc,zc=(x0+x1)/2,(y0+y1)/2,(z0+z1)/2
    if dz>dx and dz>dy:
        part(k,id,bone,ink,"z",slot,[(xc,yc,z0,dx/2,dy/2),(xc,yc,z1,dx/2,dy/2)])
    elif dy>=dx:
        part(k,id,bone,ink,"y",slot,[(xc,y0,zc,dx/2,dz/2),(xc,y1,zc,dx/2,dz/2)])
    else:
        part(k,id,bone,ink,"x",slot,[(x0,yc,zc,dy/2,dz/2),(x1,yc,zc,dy/2,dz/2)])
def flank(x,y):
    """🧭️ How far the right flank of the shell stands out at a point of its side, read from the typed sections."""
    for (c0,y0,a0,b0),(c1,y1,a1,b1) in zip(SHELL,SHELL[1:]):
        if y0<=y<=y1:
            f=(y-y0)/(y1-y0)
            c,a,b=c0+f*(c1-c0),a0+f*(a1-a0),b0+f*(b1-b0)
            return b*(1-abs((x-c)/a)**OVAL)**(1/OVAL)
    raise SystemExit(f"no shell at height {y}")
FACE=(0.36,None,None)
def lozenge(k,id,ink,slot,x,y0,y1,w):
    """🔶️ A sharp patch on the right flank: a thin plate from tip to tip, widest in the middle, 2 mm proud."""
    ym=(y0+y1)/2
    part(k,id,"tub",ink,"y",slot,[(x,y0,-flank(x,y0)-2,3,4),(x,ym,-flank(x,ym)-2,w/2,4),(x,y1,-flank(x,y1)-2,3,4)],role="texture",order=FACE)
def run(k,id,x,y0,y1,r):
    """💧️ A rust run down the right flank as a tapered stroke."""
    a,b=(x/1000,y0/1000+k.lift[1],(-flank(x,y0)-3)/1000),((x+6)/1000,y1/1000+k.lift[1],(-flank(x+6,y1)-3)/1000)
    k.cone(id,"tub","black",a,b,r/1000,0.0,z=(0.361,None,None),material=M[2],role="texture")
def shell(k,s):
    d=PROUD[s]
    if s=="500":
        part(k,"tub","tub","W","y",0,[(0,100,0,838,362),(0,125,0,850,375)]+[(c,y,0,a,b) for c,y,a,b in SHELL],exp=OVAL)
    else:
        part(k,"rim","tub","W","y",0,[(0,100,0,838,362),(0,125,0,850,375),(0,150,0,838,362)],exp=OVAL)
        part(k,"groove","tub","K","y",0,[(0,148,0,828,354),(0,190 if s=="200" else 162 if s=="50" else 170,0,826,352)],exp=OVAL)
        part(k,"wall","tub","W","y",0,[(c,y,0,a,b) for c,y,a,b in SHELL],exp=OVAL)
    near=(0.349,0.85 if s=="500" else 0.822,0.57)
    part(k,"wall-shade","tub","K","y",1,[(c,y,d,a,b) for c,y,a,b in SHELL[:5]],exp=OVAL,order=(near[0]-0.01,near[1]-0.0005,near[2]-0.0005))
    part(k,"wall-shade-half","tub","K","y",1,[(c,y,b/2+d/2+2,a*0.933,b/2+d/2+2) for c,y,a,b in SHELL[:5]],exp=2.3,order=(0.0,near[1]+0.0005,near[2]+0.0003),role="texture")
    part(k,"bottom","tub","W","y",0,[(-75,566,0,581,221),(-75,571,0,545,205)],exp=OVAL,order=(near[0]+0.0006,near[1]+0.0006,0.571),role="texture")
    t={"50":3,"100":6,"200":12,"500":20}[s]
    part(k,"bowl","tub","L","y",0,[(0,100,0,760,250),(0,100.5+t,0,760,250)],exp=OVAL)
    if s=="500":
        k.cone("waste","tub","black",(-0.35,0.57+k.lift[1],0),(-0.35,0.615+k.lift[1],0),0.04,0.0,z=(0.04,-0.31,0.616),material=M[3],role="body")
        return
    part(k,"waste","tub","K","y",3,[(-350,570,0,35,35),(-350,584,0,35,35),(-350,586,0,24,24),(-350,615,0,24,24)] if s=="50" else [(-350,570,0,30,30),(-350,615,0,30,30)],exp=2)
    for id,x,z in (("lug-tap-l",-480,200),("lug-tap-r",-480,-200),("lug-head-l",410,200),("lug-head-r",410,-200)):
        part(k,id,"tub","K","y",0,[(x,570,z,45,50),(x,590,z,38,42)])
    if s=="200":
        lozenge(k,"rust-bloom-1","L",2,-250,210,480,260)
        return
    part(k,"overflow","tub","K","x",3,[(-846,210,0,28,28),(-800,210,0,28,28)],exp=2)
    part(k,"rim-chip","tub","K","x",2,[(190,123,-374,3,3),(230,123,-377,13,4),(270,123,-374,3,3)],role="texture",order=(0.382,None,None))
    lozenge(k,"rust-bloom-1","L",2,-250,240,470,190 if s=="50" else 210)
    lozenge(k,"rust-bloom-2","D",2,330,190,340,120 if s=="50" else 140)
    if s=="50":
        lozenge(k,"paint-flake-1","K",1,60,380,450,60)
        lozenge(k,"paint-flake-2","K",1,-520,300,360,50)
        lozenge(k,"rust-bloom-3","L",2,560,330,430,90)
        run(k,"rust-run-1",-250,250,165,6)
        run(k,"rust-run-2",-215,290,200,5)
        run(k,"rust-run-3",330,200,165,5)
def foot(k,s,id,x0,way,zc):
    """🦶️ One loose foot lying in the crate: `x0` is its lug seat, `way` the direction of its pad."""
    at=lambda t:x0+way*t
    if s in ("200","500"):
        part(k,id,id,"K","x",1,[(at(0),166,zc,42,46),(at(60),164,zc,26,28),(at(105),164,zc,34,34),(at(135),164,zc,20,20)],exp=2.5)
        return
    part(k,id,id,"K","x",1,[(at(0),166,zc,40,48),(at(26),166,zc,48,45),(at(71),162,zc,22,24),(at(95),162,zc,26,28)],exp=2.5)
    r=26 if s=="50" else 30
    k.ball(id+"-ball",id,"white",(at(108)/1000,0.162+k.lift[1],zc/1000),(r/1000,r/1000,(r+2)/1000),material=M[1])
    part(k,id+"-ball",id,"W","x",1,[(at(108+f*r),162,zc,w*r,w*(r+2)) for f,w in ((-0.97,0.243),(-0.8,0.6),(-0.45,0.893),(0,1),(0.45,0.893),(0.8,0.6),(0.97,0.243))],exp=2,d3=False)
    if s=="50":
        for tag,dy,dz in (("top",28,0),("left",2,30),("right",2,-30)):
            a,b=(at(70)/1000,(162+dy)/1000+k.lift[1],(zc+dz)/1000),(at(134)/1000,(162+dy*0.86)/1000+k.lift[1],(zc+dz*0.93)/1000)
            k.cone(f"{id}-claw-{tag}",id,"black",a,b,0.009,0.0,z=(max(0.009-a[2],-b[2])+0.001,max(a[0]+0.009,b[0])+0.001,max(a[1]+0.009,b[1])+0.001),material=M[1],role="body")
def crate(k,s):
    if s in ("200","500"):
        bar(k,"crate","crate","W",4,950,1330,100,350,-340,340)
        bar(k,"crate-opening","crate","K",4,975,1305,348 if s=="200" else 340,358 if s=="200" else 370,-315,315)
        return
    if s=="50":
        for i,z in enumerate((-264,-132,0,132,264)):
            bar(k,f"crate-board-{i+1}","crate","W",4,968,1312,100,118,z-58,z+58)
    else:
        bar(k,"crate-board-1","crate","W",4,968,1312,100,118,-322,322)
    for i,(x,z) in enumerate(((968,-322),(968,287),(1277,-322),(1277,287))):
        bar(k,f"crate-post-{i+1}","crate","L" if s=="50" else "K",4,x,x+35,118,350,z,z+35)
    for i,y in enumerate((100,190,280)):
        bar(k,f"crate-slat-back-{i+1}","crate","W",4,950,968,y,y+70,-340,340)
        bar(k,f"crate-slat-front-{i+1}","crate","W",4,1312,1330,y,y+70,-340,340)
        bar(k,f"crate-slat-right-{i+1}","crate","W",4,968,1312,y,y+70,-340,-322)
        bar(k,f"crate-slat-left-{i+1}","crate","W",4,968,1312,y,y+70,322,340)
def figure(k,s):
    ink={"50":"L","100":"L","200":"W","500":"K"}[s]
    bar(k,"bearer-l","bearer-l",ink,4,-950,1400,0,100,260,360)
    bar(k,"bearer-r","bearer-r",ink,4,-950,1400,0,100,-360,-260)
    shell(k,s)
    crate(k,s)
    for id,x0,way,zc in (("foot-tap-l",1004,1,200),("foot-tap-r",1004,1,-200),("foot-head-l",1276,-1,200),("foot-head-r",1276,-1,-200)):
        foot(k,s,id,x0,way,zc)
    if s=="50":
        for i,(a,b) in enumerate((((-700,62,-361),(-380,56,-361)),((300,38,-361),(720,46,-361)))):
            a,b=[(p[0]/1000,p[1]/1000+k.lift[1],p[2]/1000) for p in (a,b)]
            k.cone(f"bearer-check-{i+1}","bearer-r","black",a,b,0.005,0.0,z=(0.367,None,None),material=M[4],role="texture")
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
