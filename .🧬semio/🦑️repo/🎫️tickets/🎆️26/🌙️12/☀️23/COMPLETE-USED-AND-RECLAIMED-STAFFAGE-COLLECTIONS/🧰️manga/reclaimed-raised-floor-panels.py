"""🧇️ Twenty raised-floor panels lie strapped in a slightly ragged stack on a pallet, each a white steel tray under the black line of its carpet tile, beside a low crate with twelve pedestal heads standing white above its dark inside."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-raised-floor-panels"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["tray-steel","carpet-worn","pallet-timber","pedestal-steel","pet-strap"]
NOTES=text("Twenty raised-floor panels lie strapped in a slightly ragged stack on a pallet, each a white steel tray under the black line of its carpet tile, beside a low crate with twelve pedestal heads standing white above its dark inside.","Zwanzig Doppelbodenplatten liegen umreift in einem leicht unruhigen Stapel auf einer Palette, jede eine weiße Stahlwanne unter der schwarzen Linie ihrer Teppichfliese, neben einer niedrigen Kiste mit zwölf Stützenköpfen, die weiß über dem dunklen Inneren stehen.")
DECISIONS=bilingual_decisions([["Every panel a white tray under a black tile line, shifted a few millimetres; the six loose top panels alternate black and dark tiles, the top one dark with a light worn patch and the cable hole as a black disc in a white rim; two black straps; white crate boards round a black floor, toned cleats, pedestals as black base, tube and rod under white heads, three rusty heads toned; pallet with toned boards and bearers, white blocks and deck, black void.","Jede Platte eine weiße Wanne unter schwarzer Fliesenlinie, um Millimeter versetzt; die sechs losen oberen Platten wechseln schwarze und dunkle Fliesen, die oberste dunkel mit hellem Laufspurfleck und der Kabelöffnung als schwarzer Scheibe im weißen Rand; zwei schwarze Umreifungen; weiße Kistenbretter um einen schwarzen Boden, getönte Leisten, Stützen als schwarzer Fuß, Rohr und Stab unter weißen Köpfen, drei rostige Köpfe getönt; Palette mit getönten Brettern und Lagern, weißen Klötzen und Deck, schwarzem Hohlraum."],["The stock as seven double plates, white with a black line, the six loose panels as thin white trays with black tiles, the top one dark with its hole; straps, crate with black floor and white heads on black stems, pallet with blocks and black void.","Der Vorrat als sieben Doppelplatten, weiß mit schwarzer Linie, die sechs losen Platten als dünne weiße Wannen mit schwarzen Fliesen, die oberste dunkel mit Loch; Umreifungen, Kiste mit schwarzem Boden und weißen Köpfen auf schwarzen Stielen, Palette mit Klötzen und schwarzem Hohlraum."],["Four white plates with black lines, six loose panels alternating white and black under the toned top tile, two black strap bands of 40 mm, white crate with twelve black heads on stems, white deck on a black base.","Vier weiße Platten mit schwarzen Linien, sechs lose Platten abwechselnd weiß und schwarz unter der getönten obersten Fliese, zwei schwarze Umreifungsbänder von 40 mm, weiße Kiste mit zwölf schwarzen Köpfen auf Stielen, weißes Deck auf schwarzem Sockel."],["A sign: white stack with a black top third of six tiles under one toned tile, white crate with twelve black pegs, white pallet.","Ein Zeichen: weißer Stapel mit schwarzem oberen Drittel aus sechs Fliesen unter einer getönten Fliese, weiße Kiste mit zwölf schwarzen Stiften, weiße Palette."]],["True 600 mm panels in a 880 mm stack on 40 mm battens over a 1200 by 800 by 144 mm pallet, the 400 by 600 mm crate 180 mm high; the stack is as high as it is wide plus a half.","Wahre 600-mm-Platten in einem 880 mm hohen Stapel auf 40-mm-Lagern über einer Palette 1200 mal 800 mal 144 mm, die Kiste 400 mal 600 mm und 180 mm hoch; der Stapel ist anderthalbmal so hoch wie breit."],["Chipboard core, tray folds, gaskets, pedestal nuts and threads, strap buckles, pallet nails; from 1:100 on single stock panels.","Spanplattenkern, Wannenkantungen, Dichtungen, Stützenmuttern und Gewinde, Umreifungsschlösser, Palettennägel; ab 1:100 einzelne Vorratsplatten."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50/100 bottom-board-right pallet L x/12 2 0,11,-350,11,50 1200,11,-350,11,50
50/100 bottom-board-centre pallet L x/12 2 0,11,0,11,72.5 1200,11,0,11,72.5
50/100 bottom-board-left pallet L x/12 2 0,11,350,11,50 1200,11,350,11,50
50/100 block-rear-right pallet W y/12 2 72.5,22,-350,72.5,50 72.5,100,-350,72.5,50
50/100 block-rear-centre pallet W y/12 2 72.5,22,0,72.5,72.5 72.5,100,0,72.5,72.5
50/100 block-rear-left pallet W y/12 2 72.5,22,350,72.5,50 72.5,100,350,72.5,50
50/100 block-middle-right pallet W y/12 2 600,22,-350,72.5,50 600,100,-350,72.5,50
50/100 block-middle-centre pallet W y/12 2 600,22,0,72.5,72.5 600,100,0,72.5,72.5
50/100 block-middle-left pallet W y/12 2 600,22,350,72.5,50 600,100,350,72.5,50
50/100 block-front-right pallet W y/12 2 1127.5,22,-350,72.5,50 1127.5,100,-350,72.5,50
50/100 block-front-centre pallet W y/12 2 1127.5,22,0,72.5,72.5 1127.5,100,0,72.5,72.5
50/100 block-front-left pallet W y/12 2 1127.5,22,350,72.5,50 1127.5,100,350,72.5,50
50/100 void pallet K y/12 2 600,23,0,592,392 600,99,0,592,392
50 cross-board-rear pallet L z/12 2 72.5,111,-400,72.5,11 72.5,111,400,72.5,11
50 cross-board-middle pallet L z/12 2 600,111,-400,72.5,11 600,111,400,72.5,11
50 cross-board-front pallet L z/12 2 1127.5,111,-400,72.5,11 1127.5,111,400,72.5,11
50 deck-board-1 pallet W x/12 2 0,133,-327.5,11,72.5 1200,133,-327.5,11,72.5
50 deck-board-2 pallet W x/12 2 0,133,-164,11,50 1200,133,-164,11,50
50 deck-board-3 pallet W x/12 2 0,133,0,11,72.5 1200,133,0,11,72.5
50 deck-board-4 pallet W x/12 2 0,133,164,11,50 1200,133,164,11,50
50 deck-board-5 pallet W x/12 2 0,133,327.5,11,72.5 1200,133,327.5,11,72.5
100 deck pallet W x/12 2 0,122,0,22,400 1200,122,0,22,400
200 base pallet K x/12 2 8,50,0,50,392 1192,50,0,50,392
200 deck pallet W x/12 2 0,122,0,22,400 1200,122,0,22,400
500 pallet pallet W x/12 2 0,72,0,72,400 1200,72,0,72,400
50 batten-rear pallet L z/12 2 80,164,-300,30,20 80,164,300,30,20
50 batten-middle pallet L z/12 2 350,164,-300,30,20 350,164,300,30,20
50 batten-front pallet L z/12 2 620,164,-300,30,20 620,164,300,30,20
100/200 batten-rear pallet K z/12 2 80,164,-300,30,20 80,164,300,30,20
100/200 batten-middle pallet K z/12 2 350,164,-300,30,20 350,164,300,30,20
100/200 batten-front pallet K z/12 2 620,164,-300,30,20 620,164,300,30,20
50/100 crate-bottom crate K x/12 2 750,153,0,9,300 1150,153,0,9,300
50/100 crate-wall-rear crate W z/12 2 759,243,-300,9,81 759,243,300,9,81
50/100 crate-wall-front crate W z/12 2 1141,243,-300,9,81 1141,243,300,9,81
50/100 crate-end-right crate W x/12 2 768,243,-291,81,9 1132,243,-291,81,9
50/100 crate-end-left crate W x/12 2 768,243,291,81,9 1132,243,291,81,9
50 crate-cleat-right crate L x/12 2 850,280,-309,20,9 1050,280,-309,20,9
50 crate-cleat-left crate L x/12 2 850,280,309,20,9 1050,280,309,20,9
100 crate-cleat-right crate K x/12 2 850,280,-309,20,9 1050,280,-309,20,9
100 crate-cleat-left crate K x/12 2 850,280,309,20,9 1050,280,309,20,9
200/500 crate crate W x/12 2 750,234,0,90,300 1150,234,0,90,300
50/100 strap-rear-under pallet K z/12 4 215,182.5,-303,8,1.5 215,182.5,303,8,1.5
50/100 strap-rear-lower-right pallet K y/12 4 215,184,-301.5,8,1.5 215,624,-301.5,8,1.5
50/100 strap-rear-lower-left pallet K y/12 4 215,184,301.5,8,1.5 215,624,301.5,8,1.5
50/100 strap-rear-upper-right strap-rear-top K y/12 4 215,624,-301.5,8,1.5 215,1064,-301.5,8,1.5
50/100 strap-rear-upper-left strap-rear-top K y/12 4 215,624,301.5,8,1.5 215,1064,301.5,8,1.5
50/100 strap-rear-over strap-rear-top K z/12 4 215,1065.5,-303,8,1.5 215,1065.5,303,8,1.5
50/100 strap-front-under pallet K z/12 4 485,182.5,-303,8,1.5 485,182.5,303,8,1.5
50/100 strap-front-lower-right pallet K y/12 4 485,184,-301.5,8,1.5 485,624,-301.5,8,1.5
50/100 strap-front-lower-left pallet K y/12 4 485,184,301.5,8,1.5 485,624,301.5,8,1.5
50/100 strap-front-upper-right strap-front-top K y/12 4 485,624,-301.5,8,1.5 485,1064,-301.5,8,1.5
50/100 strap-front-upper-left strap-front-top K y/12 4 485,624,301.5,8,1.5 485,1064,301.5,8,1.5
50/100 strap-front-over strap-front-top K z/12 4 485,1065.5,-303,8,1.5 485,1065.5,303,8,1.5
200 strap-rear-lower-right pallet K y/12 4 215,184,-303,20,3 215,624,-303,20,3
200 strap-rear-lower-left pallet K y/12 4 215,184,303,20,3 215,624,303,20,3
200 strap-rear-upper-right strap-rear-top K y/12 4 215,624,-303,20,3 215,1064,-303,20,3
200 strap-rear-upper-left strap-rear-top K y/12 4 215,624,303,20,3 215,1064,303,20,3
200 strap-rear-over strap-rear-top K z/12 4 215,1067,-306,20,3 215,1067,306,20,3
200 strap-front-lower-right pallet K y/12 4 485,184,-303,20,3 485,624,-303,20,3
200 strap-front-lower-left pallet K y/12 4 485,184,303,20,3 485,624,303,20,3
200 strap-front-upper-right strap-front-top K y/12 4 485,624,-303,20,3 485,1064,-303,20,3
200 strap-front-upper-left strap-front-top K y/12 4 485,624,303,20,3 485,1064,303,20,3
200 strap-front-over strap-front-top K z/12 4 485,1067,-306,20,3 485,1067,306,20,3
50/100 hole-rim-6 panel-6 W y/2 0 470,1064,120,48,48 470,1065,120,48,48
50/100 hole-6 panel-6 K y/2 0 470,1064,120,40,40 470,1066,120,40,40
50 hole-rim-3 panel-3 W y/2 0 204,932,-100,48,48 204,933,-100,48,48
50 hole-3 panel-3 K y/2 0 204,932,-100,40,40 204,934,-100,40,40
50 worn-patch-6 panel-6 L y/3 1 300,1064,-90,170,120 300,1065,-90,170,120
50 worn-patch-4 panel-4 L y/3 1 330,976,60,150,130 330,977,60,150,130
50 worn-patch-2 panel-2 L y/3 1 290,888,-40,160,110 290,889,-40,160,110
50 cut-corner-5 panel-5 W x/12 0 563,1020.5,299,0.5,1 653,1020.5,264,0.5,36
50 cut-corner-2 panel-2 W x/12 0 590,888.5,299,0.5,1 650,888.5,250,0.5,50
"""
STOCK={"50":(44,38,(50,53,48,54,50,46,52,55,49,50,53,47,51,45)),"100":(88,68,(50,54,46,55,50,47,45)),"200":(154,114,(50,54,46,52))}
LOOSE=(52,50,54,48,53,50)
SPOTS=((825,-210),(825,-70),(825,70),(825,210),(950,-210),(950,-70),(950,70),(950,210),(1075,-210),(1075,-70),(1075,70),(1075,210))
RUSTY=(3,6,10)
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body"):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=material,role=role)
def slab(k,id,bone,ink,slot,start,bottom,thick):
    """🧱️ One 600 mm square layer lofted along its length, so the plan keeps sharp corners: start ahead, underside and thickness in millimetres."""
    profile(k,id,bone,ink,"x",M[slot],f"{start},{bottom+thick/2},0,{thick/2},300 {start+600},{bottom+thick/2},0,{thick/2},300",exp=12)
def stack(k,s):
    if s=="500":
        slab(k,"stock-block","stack","W",0,50,144,656)
        for i in range(6):
            slab(k,f"panel-{i+1}-plate",f"panel-{i+1}","L" if i==5 else "K",1,50,800+44*i,44)
        return
    pitch,tray,starts=STOCK[s]
    for i,start in enumerate(starts):
        slab(k,f"stock-{i+1:02d}-tray","stack","W",0,start,184+pitch*i,tray)
        slab(k,f"stock-{i+1:02d}-carpet","stack","K",1,start,184+pitch*i+tray,pitch-tray)
    for i,start in enumerate(LOOSE):
        if s=="200":
            slab(k,f"panel-{i+1}-plate",f"panel-{i+1}","L" if i==5 else "K" if i%2 else "W",1 if i%2 else 0,start,800+44*i,44)
            continue
        tray=38 if s=="50" else 29
        slab(k,f"panel-{i+1}-tray",f"panel-{i+1}","W",0,start,800+44*i,tray)
        slab(k,f"panel-{i+1}-carpet",f"panel-{i+1}","D" if i%2 else "K",1,start,800+44*i+tray,44-tray)
def pedestals(k,s):
    for i,(x,z) in enumerate(SPOTS):
        n,bone=i+1,f"pedestal-{i+1:02d}"
        if s=="500":
            profile(k,f"pedestal-{n:02d}-body",bone,"K","y",M[3],f"{x},162,{z},45,45 {x},362,{z},45,45",exp=12)
            continue
        if s=="50":
            profile(k,f"pedestal-{n:02d}-base",bone,"K","y",M[3],f"{x},162,{z},50,50 {x},166,{z},50,50",exp=2)
            profile(k,f"pedestal-{n:02d}-tube",bone,"K","y",M[3],f"{x},166,{z},13,13 {x},272,{z},13,13",exp=2)
            profile(k,f"pedestal-{n:02d}-rod",bone,"K","y",M[3],f"{x},272,{z},8,8 {x},354,{z},8,8",exp=2)
        else:
            profile(k,f"pedestal-{n:02d}-stem",bone,"K","y",M[3],f"{x},162,{z},13,13 {x},354,{z},13,13",exp=2)
        head="K" if s=="200" else "L" if s=="50" and n in RUSTY else "W"
        profile(k,f"pedestal-{n:02d}-head",bone,head,"y",M[3],f"{x},354,{z},45,45 {x},362,{z},45,45",exp=12)
def figure(k,s):
    plates(k,s,M,PLATES)
    stack(k,s)
    pedestals(k,s)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
