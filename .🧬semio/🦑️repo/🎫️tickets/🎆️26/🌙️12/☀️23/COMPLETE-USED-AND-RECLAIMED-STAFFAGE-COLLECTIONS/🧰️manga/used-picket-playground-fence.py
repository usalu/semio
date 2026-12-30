"""🚸️ A comb of white round-headed pickets runs before toned rails between shadowed gable posts, one replaced picket toned, the gate on two long black strap hinges."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-picket-playground-fence"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["pine-weathered","pine-fresh","zinc-weathered","concrete-weathered"]
NOTES=text("A comb of white round-headed pickets runs before toned rails between shadowed gable posts, one replaced picket toned, the gate on two long black strap hinges.","Ein Kamm weißer Rundkopflatten läuft vor getönten Riegeln zwischen beschatteten Giebelpfosten, eine ersetzte Latte getönt, das Tor an zwei langen schwarzen Bändern.")
DECISIONS=bilingual_decisions([["Every picket white with a round head before toned rails, posts with a black shadow slab, black anchors, strap hinges, latch and keeper; the replaced picket toned, one chipped, one askew, algae feet, rust runs, drying checks, kick scuffs, sticker.","Jede Latte weiß mit Rundkopf vor getönten Riegeln, Pfosten mit schwarzer Schattenscheibe, schwarze Anker, Langbänder, Falle und Schließblech; die ersetzte Latte getönt, eine abgesplittert, eine schief, Algenfüße, Rostläufer, Trockenrisse, Trittspuren, Aufkleber."],["Every picket with a chamfered head, toned rails, black brace and hinges, the replaced picket toned, the chipped one cut.","Jede Latte mit gefastem Kopf, getönte Riegel, schwarze Strebe und Bänder, die ersetzte Latte getönt, die abgesplitterte gekappt."],["Twelve white pales per field and five on the gate before black rails, the replaced pale black, the chipped one short.","Zwölf weiße Latten je Feld und fünf am Tor vor schwarzen Riegeln, die ersetzte Latte schwarz, die abgesplitterte kurz."],["A sign: three white pales per field and two gate stiles on one black rail band between black posts.","Ein Zeichen: drei weiße Latten je Feld und zwei Torstiele auf einem schwarzen Riegelband zwischen schwarzen Pfosten."]],["True 2.5 m fields, posts at 2.59 m, pickets 1.00 m and posts 1.05 m high, footings 0.80 m deep; from 1:200 the rows are typified to wider pales.","Wahre Felder von 2,5 m, Pfosten im Abstand 2,59 m, Latten 1,00 m und Pfosten 1,05 m hoch, Fundamente 0,80 m tief; ab 1:200 sind die Reihen zu breiteren Latten typisiert."],["Screws, field connectors, the web of the H-anchor, the latch lever.","Schrauben, Feldverbinder, der Steg des H-Ankers, der Fallenhebel."])
VOLUME_DECISIONS=DECISIONS
POSTS=((1,-3135),(2,-545),(3,545),(4,3135))
FIELD_A=(-3021.5,-2882.5,-2743.5,-2604.5,-2465.5,-2326.5,-2187.5,-2048.5,-1909.5,-1770.5,-1631.5,-1492.5,-1353.5,-1214.5,-1075.5,-936.5,-797.5,-658.5)
FIELD_B=(658.5,797.5,936.5,1075.5,1214.5,1353.5,1492.5,1631.5,1770.5,1909.5,2048.5,2187.5,2326.5,2465.5,2604.5,2743.5,2882.5,3021.5)
GATE=(-417,-278,-139,0,139,278,417)
PALES_A=(-2995,-2785,-2575,-2365,-2155,-1945,-1735,-1525,-1315,-1105,-895,-685)
PALES_B=(685,895,1105,1315,1525,1735,1945,2155,2365,2575,2785,2995)
PALES_GATE=(-420,-210,0,210,420)
SIGN_A=(-2545,-1870,-1195)
SIGN_B=(1195,1870,2545)
SIGN_GATE=(-385,385)
PLATES="""
50/100 rail-a-lower field-a L x/12 0 -3090,300,5,35,20 -590,300,5,35,20
50/100 rail-a-upper field-a L x/12 0 -3090,800,5,35,20 -590,800,5,35,20
50/100 rail-b-lower field-b L x/12 0 590,300,5,35,20 3090,300,5,35,20
50/100 rail-b-upper field-b L x/12 0 590,800,5,35,20 3090,800,5,35,20
50/100 gate-rail-lower gate L x/12 0 -485,300,5,35,20 485,300,5,35,20
50/100 gate-rail-upper gate L x/12 0 -485,800,5,35,20 485,800,5,35,20
50/100 rail-a-lower-shade field-a K x/12 0 -3090,275,5,10,21 -590,275,5,10,21
50/100 rail-a-upper-shade field-a K x/12 0 -3090,775,5,10,21 -590,775,5,10,21
50/100 rail-b-lower-shade field-b K x/12 0 590,275,5,10,21 3090,275,5,10,21
50/100 rail-b-upper-shade field-b K x/12 0 590,775,5,10,21 3090,775,5,10,21
50/100 gate-rail-lower-shade gate K x/12 0 -485,275,5,10,21 485,275,5,10,21
50/100 gate-rail-upper-shade gate K x/12 0 -485,775,5,10,21 485,775,5,10,21
50 gate-brace gate L y/12 0 -412,335,5,72,20 412,765,5,72,20
50 strap-lower gate K x/12 2 -485,300,-38,20,3 -215,300,-38,20,3 -180,300,-38,5,3
50 strap-upper gate K x/12 2 -485,800,-38,20,3 -215,800,-38,20,3 -180,800,-38,5,3
50 barrel-lower post-2 K y/2 2 -489,240,-47,12,12 -489,360,-47,12,12
50 barrel-upper post-2 K y/2 2 -489,740,-47,12,12 -489,860,-47,12,12
50 pintle-lower post-2 K y/12 2 -530,240,-48,30,3 -530,360,-48,30,3
50 pintle-upper post-2 K y/12 2 -530,740,-48,30,3 -530,860,-48,30,3
50 latch gate K y/12 2 436,760,-46,52,10 436,820,-46,52,10
50 keeper post-3 K y/12 2 524,765,-49,36,4 524,815,-49,36,4
50 sticker post-3 K y/12 0 548,548,-46,24,2 544,612,-46,17,2
100 gate-brace gate K y/12 0 -412,335,5,72,20 412,765,5,72,20
100 hinge-lower gate K x/12 2 -501,300,-41,24,6 -215,300,-41,20,6
100 hinge-upper gate K x/12 2 -501,800,-41,24,6 -215,800,-41,20,6
100 latch gate K y/12 2 440,755,-46,50,10 440,825,-46,50,10
200 rail-a-lower field-a K x/12 0 -3090,300,10,35,20 -590,300,10,35,20
200 rail-a-upper field-a K x/12 0 -3090,800,10,35,20 -590,800,10,35,20
200 rail-b-lower field-b K x/12 0 590,300,10,35,20 3090,300,10,35,20
200 rail-b-upper field-b K x/12 0 590,800,10,35,20 3090,800,10,35,20
200 gate-rail-lower gate K x/12 0 -485,300,10,35,20 485,300,10,35,20
200 gate-rail-upper gate K x/12 0 -485,800,10,35,20 485,800,10,35,20
200 gate-brace gate K y/12 0 -412,335,10,72,20 412,765,10,72,20
200 hinge-lower gate K x/12 2 -505,300,-55,30,15 -280,300,-55,30,15
200 hinge-upper gate K x/12 2 -505,800,-55,30,15 -280,800,-55,30,15
200 latch gate K y/12 2 440,750,-55,50,15 440,830,-55,50,15
500 band-a field-a K x/12 0 -3085,550,10,285,25 -595,550,10,285,25
500 band-b field-b K x/12 0 595,550,10,285,25 3085,550,10,285,25
500 band-gate gate K x/12 0 -485,550,10,285,25 485,550,10,285,25
"""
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
def row(k,s,name,bone,centres):
    """🪵️ One picket row: every picket is its own part with the head of its scale."""
    for i,x in enumerate(centres,1):
        id,ink,slot=f"{name}-{i:02d}","W",0
        if name=="picket-a" and i==11:
            ink,slot=("L",1)
        if s=="50":
            if name=="picket-b" and i==7:
                profile(k,id,bone,ink,"y",M[slot],f"{x},50,-25,40,10 {x},925,-25,40,10 {x-12},948,-25,26,10 {x-30},966,-25,8,10",exp=12)
            elif name=="picket-b" and i==14:
                profile(k,id,bone,ink,"y",M[slot],f"{x},50,-25,40,10 {x+25},960,-25,40,10 {x+26},976,-25,37,10 {x+26},989,-25,28,10 {x+26},997,-25,16,10 {x+26},1000,-25,5,10",exp=12)
            else:
                profile(k,id,bone,ink,"y",M[slot],f"{x},50,-25,40,10 {x},960,-25,40,10 {x},976,-25,37,10 {x},989,-25,28,10 {x},997,-25,16,10 {x},1000,-25,5,10",exp=12)
        else:
            if name=="picket-b" and i==7:
                profile(k,id,bone,ink,"y",M[slot],f"{x},50,-25,40,10 {x},920,-25,40,10 {x-20},960,-25,12,10",exp=12)
            else:
                profile(k,id,bone,ink,"y",M[slot],f"{x},50,-25,40,10 {x},962,-25,40,10 {x},990,-25,26,10 {x},1000,-25,8,10",exp=12)
def figure(k,s):
    for n,x in POSTS:
        profile(k,f"footing-{n}",f"footing-{n}","W","y",M[3],f"{x},-800,0,150,150 {x},0,0,150,150",exp=12)
        if s in ("50","100"):
            profile(k,f"anchor-{n}",f"footing-{n}","K","y",M[2],f"{x},-360,0,30,51 {x},240,0,30,51",exp=12)
            profile(k,f"post-{n}",f"post-{n}","W","y",M[0],f"{x},50,0,45,45 {x},1026,0,45,45 {x},1050,0,3,45",exp=12)
            profile(k,f"post-shade-{n}",f"post-{n}","K","y",M[0],f"{x+34},52,0,13,46 {x+34},1024,0,13,46",exp=12)
        if s=="200":
            profile(k,f"post-{n}",f"post-{n}","W","y",M[0],f"{x},0,0,45,45 {x},1050,0,45,45",exp=12)
        if s=="500":
            profile(k,f"post-{n}",f"post-{n}","K","y",M[0],f"{x},0,0,45,45 {x},1050,0,45,45",exp=12)
    plates(k,s,M,PLATES)
    if s in ("50","100"):
        row(k,s,"picket-a","pickets-a",FIELD_A)
        row(k,s,"picket-b","pickets-b",FIELD_B)
        row(k,s,"gate-picket","gate-pickets",GATE)
    if s=="200":
        for name,bone,centres in (("pale-a","pickets-a",PALES_A),("pale-b","pickets-b",PALES_B),("gate-pale","gate-pickets",PALES_GATE)):
            for i,x in enumerate(centres,1):
                fresh,chipped=name=="pale-a" and i==8,name=="pale-b" and i==5
                profile(k,f"{name}-{i:02d}",bone,"K" if fresh else "W","y",M[1 if fresh else 0],f"{x},50,-25,50,15 {x},{940 if chipped else 1000},-25,50,15",exp=12)
    if s=="500":
        for name,bone,centres,half in (("pale-a","pickets-a",SIGN_A,130),("pale-b","pickets-b",SIGN_B,130),("gate-pale","gate-pickets",SIGN_GATE,100)):
            for i,x in enumerate(centres,1):
                profile(k,f"{name}-{i}",bone,"W","y",M[0],f"{x},50,-40,{half},25 {x},1000,-40,{half},25",exp=12)
    if s=="50":
        for i,(bone,x,h) in enumerate((("pickets-a",-2743.5,95),("pickets-a",-2604.5,70),("pickets-a",-2048.5,110),("pickets-b",797.5,80),("pickets-b",1909.5,105),("pickets-b",2048.5,75)),1):
            profile(k,f"algae-{i}",bone,"L","y",M[0],f"{x},50,-25,41,11 {x},{50+h},-25,41,11",exp=12)
        stroke(k,"rust-hinge","post-2","K",M[2],"-548,238,-46,4 -544,150,-46,0")
        stroke(k,"rust-keeper","post-3","K",M[2],"538,763,-46,4 542,690,-46,0")
        stroke(k,"check-post-1","post-1","K",M[0],"-3142,840,-46,4 -3134,580,-46,0")
        stroke(k,"check-post-4","post-4","K",M[0],"3126,700,-46,4 3136,430,-46,0")
        stroke(k,"scuff-a","gate-pickets","K",M[0],"-28,80,-36,4 10,135,-36,0")
        stroke(k,"scuff-b","gate-pickets","K",M[0],"-5,70,-36,4 32,123,-36,0")
        stroke(k,"scuff-c","gate-pickets","K",M[0],"112,90,-36,4 150,145,-36,0")
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
