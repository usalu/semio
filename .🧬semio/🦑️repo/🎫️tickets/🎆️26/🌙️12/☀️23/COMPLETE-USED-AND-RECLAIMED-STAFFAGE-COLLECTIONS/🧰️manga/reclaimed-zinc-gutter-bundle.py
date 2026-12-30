"""🌙️ Four nested half-round zinc gutters lie as a zebra of open crescents on two bearers, one downpipe in the top trough and one beside it showing their black mouths, a lone gutter with a closed stop end in four black brackets in front."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-zinc-gutter-bundle"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["titanium-zinc-patinated","galvanised-steel","yard-softwood"]
NOTES=text("Four nested half-round zinc gutters lie as a zebra of open crescents on two bearers, one downpipe in the top trough and one beside it showing their black mouths, a lone gutter with a closed stop end in four black brackets in front.","Vier ineinandergelegte halbrunde Zinkrinnen liegen als Zebra offener Sicheln auf zwei Lagerhölzern, ein Fallrohr in der obersten Rinne und eines daneben zeigen ihre schwarzen Mündungen, davor eine einzelne Rinne mit geschlossenem Rinnenboden in vier schwarzen Rinnenhaltern.")
DECISIONS=bilingual_decisions([["The nest as black, white and black crescents under the white top gutter sawn 200 mm short, its bead a black line; white pipes with black mouths; the lone gutter with a patina-toned belly, white edges, black bead, white stop end with its solder seam, two dark solder bands and the old outlet as a black disc; four black brackets with nailing arms, two black tie wires, toned bearers.","Das Nest als schwarze, weiße und schwarze Sichel unter der weißen, 200 mm kürzer gesägten obersten Rinne, ihr Wulst eine schwarze Linie; weiße Rohre mit schwarzen Mündungen; die einzelne Rinne mit patinagetöntem Bauch, weißen Rändern, schwarzem Wulst, weißem Rinnenboden mit Lötnaht, zwei dunklen Lötbändern und dem alten Ablauf als schwarzer Scheibe; vier schwarze Rinnenhalter mit Nagelarm, zwei schwarze Bindedrähte, getönte Lagerhölzer."],["The nest as one broad white and one black crescent under the white top gutter; pipes with black mouths, toned belly, stop end, outlet, brackets with arms, tie wires over the top.","Das Nest als eine breite weiße und eine schwarze Sichel unter der weißen obersten Rinne; Rohre mit schwarzen Mündungen, getönter Bauch, Rinnenboden, Ablauf, Halter mit Arm, Bindedrähte über dem Bündel."],["The nest as one thick white trough round the pipe, black mouths, the lone gutter with a black belly and white edges, black brackets and bearers.","Das Nest als eine dicke weiße Mulde um das Rohr, schwarze Mündungen, die einzelne Rinne mit schwarzem Bauch und weißen Rändern, schwarze Halter und Lager."],["A sign: thick white trough with a black pipe in it and one beside it, a black open gutter in front, black bearers.","Ein Zeichen: dicke weiße Mulde mit einem schwarzen Rohr darin und einem daneben, davor eine schwarze offene Rinne, schwarze Lager."]],["True 3 m lengths of 154 mm troughs nested at 20.5 mm, 100 mm pipes of 2 m, 80 mm bearers of 600 mm; the sheet is drawn 10 to 26 mm thick so that the end view carries the curves.","Wahre 3-m-Längen der 154-mm-Rinnen im Abstand von 20,5 mm, 100-mm-Rohre von 2 m, 80-mm-Lager von 600 mm; das Blech ist 10 bis 26 mm dick gezeichnet, damit die Stirnansicht die Bögen trägt."],["Water folds, the beads of the nested gutters, bracket cranks and nail holes, wire twists; from 1:200 on tie wires, solder bands, outlet and the sawn end.","Wasserfalze, die Wulste der eingelegten Rinnen, Kröpfungen und Nagellöcher der Halter, Drahtverdrillungen; ab 1:200 Bindedrähte, Lötbänder, Ablauf und das gesägte Ende."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50/100 bearer-a bearer-a L z/12 2 300,40,-340,40,40 300,40,260,40,40
50/100 bearer-b bearer-b L z/12 2 2700,40,-340,40,40 2700,40,260,40,40
200/500 bearer-a bearer-a K z/12 2 300,40,-340,40,40 300,40,260,40,40
200/500 bearer-b bearer-b K z/12 2 2700,40,-340,40,40 2700,40,260,40,40
50 gutter-bead gutter K x/2 0 0,171,-280,8,8 3000,171,-280,8,8
100 gutter-bead gutter K x/2 0 0,171,-282,10,10 3000,171,-282,10,10
"""
HOOKS=(300,325,2675,2700)
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body"):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=material,role=role)
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def arc(cz,cy,r,a0,a1,n):
    """🌙️ Chord points (z, y) in millimetres on a circle from angle a0 to a1 in degrees."""
    return [(cz+r*math.cos(math.radians(a0+(a1-a0)*i/n)),cy+r*math.sin(math.radians(a0+(a1-a0)*i/n))) for i in range(n+1)]
def sweep(k,id,bone,ink,slot,ring,x0,x1,role="body",order=None,top=None):
    """🥢️ An end-view outline `(z, y)` in millimetres pushed along the length from x0 to x1: one extrusion in the body, the outline in the front view, a bar in elevation and plan."""
    lift=k.lift[1]
    pts=[(z/1000,y/1000+lift) for z,y in ring]
    x0,x1=x0/1000,x1/1000
    zs,ys=[p[0] for p in pts],[p[1] for p in pts]
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],"front",clockwise([(y,z) for z,y in pts]),x0,x1,material=M[slot],role=role)
    k.el(id,bone,P([(x0,min(ys)),(x1,min(ys)),(x1,max(ys)),(x0,max(ys))]),SWATCH[ink],role=role,z=-min(zs) if order is None else order)
    k.fr(id,bone,P(pts),SWATCH[ink],role=role,z=x1)
    k.pl(id,bone,P([(x0,min(zs)),(x1,min(zs)),(x1,max(zs)),(x0,max(zs))]),SWATCH[ink],role=role,z=max(ys) if top is None else top)
def tube(k,id,bone,ink,x0,x1,y,z,r,top=None,role="body"):
    """🧻️ A round bar along the length, millimetres; `top` lifts it over the trough it lies in when seen in plan."""
    rows=[(x0/1000,y/1000+k.lift[1],z/1000,r/1000,r/1000),(x1/1000,y/1000+k.lift[1],z/1000,r/1000,r/1000)]
    k.loft(id,bone,SWATCH[ink],"x",rows,e=2,z=((r-z)/1000,x1/1000,(y+r)/1000 if top is None else top),material=M[0],role=role)
def lune(cy,low,high,n):
    """🍌️ The visible crescent of a nested gutter of the stack: between two equal troughs `low` and `high` above the bottom one."""
    return arc(0,cy+low,77,180,360,n)+arc(0,cy+high,77,360,180,n)
def trough(cz,cy,inner,n):
    """🥣️ An open half-round gutter with its low bead edge and its high back edge."""
    return [(cz-77,cy+10)]+arc(cz,cy,77,180,360,n)+[(cz+77,cy+25),(cz+inner,cy+25)]+arc(cz,cy,inner,360,180,n)+[(cz-inner,cy+10)]
def pipes(k,s):
    mouths={"50":(28,3,28,"body"),"100":(24,6,24,"body"),"200":(28,12,22,"texture"),"500":(30,30,0,"texture")}[s]
    for name,y,z,top,ink,role,mouth in (("pipe-in-trough",192,0,0.2445,"W","texture" if s in ("200","500") else "body",mouths[0]),("pipe-beside",130,124.5,None,"K" if s=="500" else "W","texture" if s=="500" else "body",mouths[2])):
        tube(k,name,"bundle",ink,500,2500,y,z,50,top,role)
        if mouth:
            tube(k,name+"-mouth-front","bundle","K",2500,2500+mouths[1],y,z,mouth,top and top+0.0005,mouths[3])
        if mouth and s!="500":
            tube(k,name+"-mouth-rear","bundle","K",500-mouths[1],500,y,z,mouth,top and top+0.0005,mouths[3])
def stack(k,s):
    if s=="500":
        sweep(k,"stack","bundle","K",0,trough(0,157,47,4),0,3000,role="texture",order=0.078)
        sweep(k,"stack-gutter-top","bundle","K",0,trough(0,218.5,47,4),0,3000,role="texture")
        return
    if s=="200":
        sweep(k,"stack","bundle","W",0,lune(157,0,61.5,5),0,3000,order=0.078)
        sweep(k,"stack-gutter-top","bundle","K",0,trough(0,218.5,53,5),0,3000,role="texture")
        return
    bands=(("W",0,26),("K",26,40),("W",40,61.5)) if s=="50" else (("W",0,61.5),)
    for i,(ink,low,high) in enumerate(bands):
        sweep(k,f"stack-gutter-{i+1}","bundle",ink,0,lune(157,low,high,8 if s=="50" else 6),0,3000,order=0.078-0.0001*i)
    sweep(k,"stack-gutter-top","bundle","K",0,trough(0,218.5,69 if s=="50" else 63,8 if s=="50" else 6),0,2800)
def lone(k,s):
    if s in ("200","500"):
        sweep(k,"gutter","gutter","W",0,trough(-195,161,65,5 if s=="200" else 4),0,3000)
        return
    inner,n,plate,belly={"50":(67,6,2992,"L"),"100":(61,4,2988,"L")}[s]
    end=3000
    sweep(k,"gutter-belly","gutter",belly,0,arc(-195,161,77,210,330,n)+arc(-195,161,inner,330,210,n),0,end)
    sweep(k,"gutter-front-edge","gutter","W",0,[(-272,171)]+arc(-195,161,77,180,210,2)+arc(-195,161,inner,210,180,2)+[(-195-inner,171)],0,end)
    sweep(k,"gutter-back-edge","gutter","W",0,arc(-195,161,77,330,360,2)+[(-118,186),(-195+inner,186)]+arc(-195,161,inner,360,330,2),0,end)
    sweep(k,"stop-end","gutter","W",0,arc(-195,161,inner,180,360,n+2)+[(-195+inner,186),(-195-inner,171)],plate,2999)
    rows=[(2.6,0.086+k.lift[1],-0.195,0.048,0.048),(2.6,(163.5-inner)/1000+k.lift[1],-0.195,0.048,0.048)]
    k.loft("old-outlet","gutter","black","y",rows,e=2,z=(0.243,2.648,0.13),material=M[0],role="texture")
    if s=="50":
        sweep(k,"stop-end-solder","gutter","D",0,arc(-195,161,61,188,352,8)+arc(-195,161,53,352,188,8),2999,3000,role="texture")
        sweep(k,"solder-band-stop","gutter","D",0,trough(-195,161,67,6)[1:8]+arc(-195,161,79,360,180,6),2945,2975,role="texture",order=0.2745)
        sweep(k,"solder-band-joint","gutter","D",0,trough(-195,161,67,6)[1:8]+arc(-195,161,79,360,180,6),25,55,role="texture",order=0.2745)
def hooks(k,s):
    for i,x in enumerate(HOOKS):
        bone=f"hook-{i+1}"
        sweep(k,f"{bone}-band",bone,"K",1,arc(-195,161,81.2,180,360,{"50":8,"100":6,"200":4,"500":4}[s])+arc(-195,161,75,360,180,{"50":8,"100":6,"200":4,"500":4}[s]),x-12.5,x+12.5,role="texture" if s in ("200","500") else "body")
        if s in ("50","100"):
            profile(k,f"{bone}-arm",bone,"K","y",M[1],f"{x},161,-114,12.5,3.5 {x},241,-114,12.5,3.5",exp=12)
def wires(k,s):
    if s not in ("50","100"):
        return
    half,out={"50":(6,54),"100":(10,56)}[s]
    for name,x in (("wire-a",750),("wire-b",2250)):
        profile(k,name+"-left","bundle","K","y",M[1],f"{x},157,-79.5,{half},2.5 {x},244,-79.5,{half},2.5",exp=12,role="texture")
        sweep(k,name+"-over","bundle","K",1,arc(0,192,out,160,20,6)+arc(0,192,50,20,160,6),x-half,x+half,role="texture",top=0.246)
        if s=="50":
            sweep(k,name+"-beside","bundle","K",1,arc(124.5,130,out,100,-10,5)+arc(124.5,130,50,-10,100,5),x-half,x+half,role="texture")
def figure(k,s):
    plates(k,s,M,PLATES)
    wires(k,s)
    stack(k,s)
    pipes(k,s)
    lone(k,s)
    hooks(k,s)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
