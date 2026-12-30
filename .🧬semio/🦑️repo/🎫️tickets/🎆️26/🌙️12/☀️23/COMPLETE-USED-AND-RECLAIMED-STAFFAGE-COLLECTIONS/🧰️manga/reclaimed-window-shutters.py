"""🪟️ A pair of louvred pine shutters lies stacked on two bearers: white frames, black louvre fields ruled with toned slats, black strap hinges with rolled eyes at opposite edges, black spacers and two loose dogs in the gap, one slat missing, one replaced, one horn broken off."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-window-shutters"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["pine-painted","pine-bare","wrought-iron","softwood"]
NOTES=text("A pair of louvred pine shutters lies stacked on two bearers: white frames, black louvre fields ruled with toned slats, black strap hinges with rolled eyes at opposite edges, black spacers and two loose dogs in the gap, one slat missing, one replaced, one horn broken off.","Ein Paar Jalousieläden aus Kiefer liegt gestapelt auf zwei Kanthölzern: weiße Rahmen, schwarze Lamellenfelder mit getönten Lamellen, schwarze Langbänder mit gerollten Augen an gegenüberliegenden Kanten, schwarze Stapelleisten und zwei lose Ladenhalter in der Fuge, eine Lamelle fehlt, eine ist ersetzt, ein Horn ist abgebrochen.")
DECISIONS=bilingual_decisions([["White stiles and rails with the deeper bottom rail, each louvre field a black plane ruled with eight broad dark-toned slats, two for five, the missing slat as a wide black gap, the replaced slat as the only white band among them, the broken horn cut out of the meeting stile, tapering black strap hinges with rolled eyes and white bolt heads, storm hooks, pair marks, toned flaked paint, S-shaped dogs with a white pivot hole, black spacers, toned bearers with a black shadow face.","Weiße Friese mit dem höheren unteren Querfries, jedes Lamellenfeld eine schwarze Fläche mit acht breiten dunkel getönten Lamellen, zwei für fünf, die fehlende Lamelle als breite schwarze Lücke, die ersetzte Lamelle als einziges weißes Band darin, das abgebrochene Horn aus dem Schlagfries geschnitten, spitz zulaufende schwarze Langbänder mit gerollten Augen und weißen Schraubenköpfen, Sturmhaken, Paarzeichen, getönte Farbabplatzer, S-förmige Ladenhalter mit weißem Drehloch, schwarze Stapelleisten, getönte Lager mit schwarzer Schattenfläche."],["Frames as at the finer scale, five dark-toned slats per field, the missing slat as a black gap, the replaced one as the only white band, the horn, plain tapering straps with eyes, dogs as bars, one flake per leaf.","Rahmen wie im feineren Maßstab, fünf dunkel getönte Lamellen je Feld, die fehlende Lamelle als schwarze Lücke, die ersetzte als einziges weißes Band, das Horn, glatte spitze Bänder mit Augen, Ladenhalter als Stäbe, ein Farbabplatzer je Flügel."],["White frames, each louvre field four broad white slats parted by black gaps, the missing slat as a wide black gap, a black edge face, straps, dogs, spacers and bearers as black strokes.","Weiße Rahmen, jedes Lamellenfeld vier breite weiße Lamellen mit schwarzen Fugen, die fehlende Lamelle als breite schwarze Lücke, eine schwarze Kantenfläche, Bänder, Ladenhalter, Stapelleisten und Lager als schwarze Striche."],["A white leaf on a toned leaf, two black fields each, on two black bearers.","Ein weißer Flügel auf einem getönten, je zwei schwarze Felder, auf zwei schwarzen Lagern."]],["True leaf length, width and stack height; at 1:200 the frame is 20 mm broader, at 1:500 each leaf is 48 mm thick and the fields are narrowed to keep a white frame.","Wahre Flügellänge, Breite und Stapelhöhe; im Maßstab 1:200 ist der Rahmen 20 mm breiter, im Maßstab 1:500 ist jeder Flügel 48 mm dick und die Felder sind verschmälert, damit ein weißer Rahmen bleibt."],["The slope of the slats, tenon marks, eye bores, wood grain.","Die Neigung der Lamellen, Zapfenzeichen, Augenbohrungen, Holzmaserung."])
VOLUME_DECISIONS=DECISIONS
def part(k,id,bone,ink,axis,slot,rows,exp=12,role="body",views="efp"):
    """🥖️ One loft typed in rest-pose millimetres `(x, y, z, half, half)`, painted in the side elevation as it is seen from the right."""
    rows=[(x/1000,y/1000+k.lift[1],z/1000,r/1000,t/1000) for x,y,z,r,t in rows]
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    order=(reach(2,-1),reach(0,1),reach(1,1))
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=tuple(v if view in views else None for v,view in zip(order,"efp")),material=M[slot],role=role)
def bar(k,id,bone,ink,slot,x0,x1,y0,y1,z0,z1,views="efp",role="body"):
    """📏️ A razor-edged member between six planes in millimetres, lofted along its longest side so that its faces stay sharp."""
    dx,dy,dz=x1-x0,y1-y0,z1-z0
    xc,yc,zc=(x0+x1)/2,(y0+y1)/2,(z0+z1)/2
    if dz>dx and dz>dy:
        part(k,id,bone,ink,"z",slot,[(xc,yc,z0,dx/2,dy/2),(xc,yc,z1,dx/2,dy/2)],views=views,role=role)
    elif dy>=dx:
        part(k,id,bone,ink,"y",slot,[(xc,y0,zc,dx/2,dz/2),(xc,y1,zc,dx/2,dz/2)],views=views,role=role)
    else:
        part(k,id,bone,ink,"x",slot,[(x0,yc,zc,dy/2,dz/2),(x1,yc,zc,dy/2,dz/2)],views=views,role=role)
def frame(k,s,side,y,h):
    bone="leaf-"+side
    top=y+36
    inner=185 if s=="200" else 205
    hinge=(inner,275) if h>0 else (-275,-inner)
    meet=(-275,-inner) if h>0 else (inner,275)
    lower,middle,upper=((0,130),(705,825),(1395,1500)) if s=="200" else ((0,110),(725,805),(1420,1500))
    bar(k,"stile-hinge-"+side,bone,"W",0,0,1500,y,top,*hinge)
    if side=="left" and s=="50":
        bar(k,"stile-meeting-"+side,bone,"W",0,40,1500,y,top,205,275)
        bar(k,"horn-broken-"+side,bone,"W",0,0,40,y,top,205,250)
    elif side=="left" and s=="100":
        bar(k,"stile-meeting-"+side,bone,"W",0,50,1500,y,top,205,275)
        bar(k,"horn-broken-"+side,bone,"W",0,0,50,y,top,205,245)
    else:
        bar(k,"stile-meeting-"+side,bone,"W",0,0,1500,y,top,*meet)
    bar(k,"rail-bottom-"+side,bone,"W",0,*lower,y,top,-inner,inner)
    bar(k,"rail-middle-"+side,bone,"W",0,*middle,y,top,-inner,inner)
    bar(k,"rail-top-"+side,bone,"W",0,*upper,y,top,-inner,inner)
    horn={"50":40,"100":50}.get(s,0) if side=="left" else 0
    proud={"50":3,"100":5,"200":8}[s]
    bar(k,"edge-shadow-"+side,bone,"K",0,horn,1500,y,top,275,275+proud)
def louvres(k,s,side,y):
    bone="louvres-"+side
    top=y+36
    if s=="200":
        bar(k,"field-lower-"+side,bone,"K",0,130,705,y+11,top-11,-185,185)
        bar(k,"field-upper-"+side,bone,"K",0,825,1395,y+11,top-11,-185,185)
        for field,starts in (("lower",(173,306,439,572)),("upper",(867,999,1131,1263))):
            for i,x in enumerate(starts):
                if (side,field,i)!=("right","lower",2):
                    bar(k,f"slat-{field}-{i+1}-{side}",bone,"W",0,x,x+90,y+3,top-3,-183,183,role="texture")
        return
    deep=16 if s=="50" else 8
    bar(k,"field-lower-"+side,bone,"K",0,110,725,y+deep,top-deep,-205,205)
    bar(k,"field-upper-"+side,bone,"K",0,805,1420,y+deep,top-deep,-205,205)
    if s=="50":
        for field,start in (("lower",125),("upper",820)):
            for i in range(8):
                x=start+75*i
                if (side,field,i)==("right","lower",5):
                    continue
                fresh=(side,field,i)==("left","upper",2)
                bar(k,f"slat-{field}-{i+1}-{side}",bone,"W" if fresh else "D",1 if fresh else 0,x,x+60,y+3,top-2,-203,203,role="texture")
    else:
        for field,start in (("lower",138),("upper",833)):
            for i in range(5):
                x=start+120*i
                if (side,field,i)==("right","lower",3):
                    continue
                fresh=(side,field,i)==("left","upper",1)
                bar(k,f"slat-{field}-{i+1}-{side}",bone,"W" if fresh else "D",1 if fresh else 0,x,x+80,y+5,top-3,-203,203,role="texture")
def fittings(k,s,side,y,h):
    bone="hinge-"+side
    top=y+36
    for n,u in (("bottom",55),("top",1460)):
        if s=="200":
            bar(k,f"strap-{n}-{side}",bone,"K",2,u-20,u+20,top,top+6,*((-56,300) if h>0 else (-300,56)))
            continue
        part(k,f"eye-{n}-{side}",bone,"K","x",2,[(u-20,y+31,h*289,11,11),(u+20,y+31,h*289,11,11)],exp=2)
        part(k,f"strap-{n}-{side}",bone,"K","z",2,[(u,top+3,h*289,20,3),(u,top+3,-h*56,5 if s=="50" else 10,3)])
        if s=="50":
            for i,z in enumerate((235,180,125)):
                bar(k,f"bolt-{n}-{i+1}-{side}",bone,"W",2,u-6,u+6,top+6,top+8,h*z-6,h*z+6,role="texture")
    if s=="50":
        bar(k,"storm-hook-"+side,bone,"K",2,49,61,y-10,y,-100,83)
def traces(k,s,side,y,h):
    bone="leaf-"+side
    top=y+36
    if s=="50":
        flakes=((300,390,-262,-222),(1130,1190,218,262),(740,790,-90,20)) if side=="right" else ((520,600,222,262),(15,95,-150,-60),(1180,1250,-265,-225))
        for i,(x0,x1,z0,z1) in enumerate(flakes):
            bar(k,f"flake-{i+1}-{side}",bone,"L",1,x0,x1,top,top+1.5,z0,z1,role="texture")
        for i,z in enumerate((105,150,195)):
            bar(k,f"pair-mark-{i+1}-{side}",bone,"K",0,1440,1482,top,top+1.5,-h*z-3,-h*z+3,role="texture")
    else:
        x0,x1,z0,z1=(300,400,-265,-215) if side=="right" else (510,610,215,265)
        bar(k,"flake-1-"+side,bone,"L",1,x0,x1,top,top+3,z0,z1,role="texture")
def dog(k,s,side,x):
    bone="dog-"+side
    if s=="50":
        bar(k,"dog-boss-"+side,bone,"K",2,x-18,x+18,96,106,-258,-222)
        bar(k,"dog-arm-ahead-"+side,bone,"K",2,x+18,x+75,96,106,-236,-222)
        bar(k,"dog-arm-back-"+side,bone,"K",2,x-75,x-18,96,106,-258,-244)
        bar(k,"dog-hole-"+side,bone,"W",2,x-6,x+6,105,107.5,-246,-234,role="texture")
    elif s=="100":
        bar(k,"dog-"+side,bone,"K",2,x-75,x+75,96,111,-258,-222)
    else:
        bar(k,"dog-"+side,bone,"K",2,x-75,x+75,96,108,-258,-222)
def sign(k):
    bar(k,"bearer-a","stack","K",3,250,310,0,60,-350,350)
    bar(k,"bearer-b","stack","K",3,1190,1250,0,60,-350,350)
    bar(k,"leaf-left","leaf-left","L",0,0,1500,60,108,-275,275)
    bar(k,"leaf-right","leaf-right","W",0,0,1500,108,156,-275,275)
    bar(k,"field-lower-left","leaf-left","K",0,150,690,58,110,-125,125)
    bar(k,"field-upper-left","leaf-left","K",0,810,1350,58,110,-125,125)
    bar(k,"field-lower-right","leaf-right","K",0,150,690,106,158,-125,125)
    bar(k,"field-upper-right","leaf-right","K",0,810,1350,106,158,-125,125)
def figure(k,s):
    if s=="500":
        sign(k)
        return
    fine=s in ("50","100")
    for tag,x in (("a",250),("b",1190)):
        bar(k,"bearer-"+tag,"stack","L" if fine else "K",3,x,x+60,0,60,-350,350)
        if fine:
            bar(k,"bearer-shadow-"+tag,"stack","K",3,x+60,x+(63 if s=="50" else 65),0,60,-350,350)
        bar(k,"spacer-"+tag,"spacers","K",3,x+6,x+54,96,120,-300,300)
    for side,y,h in (("left",60,-1),("right",120,1)):
        frame(k,s,side,y,h)
        louvres(k,s,side,y)
        fittings(k,s,side,y,h)
        if fine:
            traces(k,s,side,y,h)
    dog(k,s,"left",550)
    dog(k,s,"right",950)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
