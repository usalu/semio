"""🍂️ A comb of three slatted larch bays: white slats over the dark fresh heap, the pale hot heap and the black mature compost, white posts with a black shadow edge in black sleeves, black rotten foot timber, fronts of three heights between black channel battens."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-compost-bins"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["larch-weathered","larch-rotten","larch-new","galv-rusted","green-waste","compost-hot","compost-mature"]
NOTES=text("A comb of three slatted larch bays: white slats over the dark fresh heap, the pale hot heap and the black mature compost, white posts with a black shadow edge in black sleeves, black rotten foot timber, fronts of three heights between black channel battens.","Ein Kamm aus drei Lattenkammern in Lärche: weiße Latten über dem dunklen frischen Haufen, der hellen Heißrotte und dem schwarzen Reifkompost, weiße Pfosten mit schwarzer Schattenkante in schwarzen Hülsen, schwarzes morsches Fußholz, Fronten in drei Höhen zwischen schwarzen Führungsleisten.")
DECISIONS=bilingual_decisions([["Every slat and board its own white piece with the heaps as dark tone, light tone and black in the air gaps; white posts with a black shadow edge in black sleeves, black channel battens; black rotten foot slats and bottom boards with a ragged fringe, the gap of the broken slat with two stumps, the fresh slat and the fresh board toned; screw heads, drying checks, chalk tallies, rust blooms, twigs, fork marks and spade cuts as strokes; the stack of three boards.","Jede Latte und jedes Brett ein eigenes weißes Stück, die Haufen als dunkler Ton, heller Ton und Schwarz in den Luftspalten; weiße Pfosten mit schwarzer Schattenkante in schwarzen Hülsen, schwarze Führungsleisten; schwarze morsche Fußlatten und Bodenbretter mit Fransen, die Lücke der ausgebrochenen Latte mit zwei Stümpfen, die frische Latte und das frische Brett getönt; Schraubenköpfe, Trockenrisse, Kreidestriche, Rostblüten, Zweige, Gabelspuren und Spatenstiche als Striche; der Stapel aus drei Brettern."],["Five slats per wall, the fronts as one white panel per bay with black joints, the removable boards each with its joint; posts with shadow edge and sleeve, one black batten strip per channel; broken slat with stumps, fresh slat and fresh board toned; one twig, one fork mark, one spade cut.","Fünf Latten je Wand, die Fronten als ein weißes Feld je Kammer mit schwarzen Fugen, die losen Bretter je mit ihrer Fuge; Pfosten mit Schattenkante und Hülse, ein schwarzer Leistenstreifen je Führung; ausgebrochene Latte mit Stümpfen, frische Latte und frisches Brett getönt; ein Zweig, eine Gabelspur, ein Spatenstich."],["Four slats per wall between black posts, black foot timber, the gap of the broken slat under the toned fresh slat; white front panels; the fresh heap as the local dark, the hot heap as the light tone, the mature compost black; the stack one black block.","Vier Latten je Wand zwischen schwarzen Pfosten, schwarzes Fußholz, die Lücke der ausgebrochenen Latte unter der getönten frischen Latte; weiße Frontfelder; der frische Haufen als lokales Dunkel, die Heißrotte als heller Ton, der Reifkompost schwarz; der Stapel ein schwarzer Block."],["A sign: white wall slabs and front panels of three heights between eight black posts, the fresh heap as the one tone bulging over the top, two black heaps, a black stack.","Ein Zeichen: weiße Wandscheiben und Frontfelder in drei Höhen zwischen acht schwarzen Pfosten, der frische Haufen als einziger Ton über den Rand gewölbt, zwei schwarze Haufen, ein schwarzer Stapel."]],["True 4.0 m row of three 1.29 m bays, 1.4 m deep, slats to 0.985 m under 1.1 m posts; the fresh heap crowns at post height, the fronts step from 0.96 m to 0.48 m.","Wahre 4,0 m lange Reihe aus drei 1,29-m-Kammern, 1,4 m tief, Latten bis 0,985 m unter 1,1 m hohen Pfosten; der frische Haufen gipfelt auf Pfostenhöhe, die Fronten stufen von 0,96 m auf 0,48 m."],["The slope of the post heads, the spikes of the sleeves, single leaves and crumbs, the steam (it stays an emitter of the asset); from 1:100 on the screw heads, from 1:200 on the battens and sleeves.","Die Schräge der Pfostenköpfe, die Dorne der Hülsen, einzelne Blätter und Krümel, der Dampf (er bleibt ein Emitter des Assets); ab 1:100 die Schraubenköpfe, ab 1:200 die Leisten und Hülsen."])
VOLUME_DECISIONS=DECISIONS
POSTS=(("r1",-645,-1935),("f1",645,-1935),("r2",-645,-645),("f2",645,-645),("r3",-645,645),("f3",645,645),("r4",-645,1935),("f4",645,1935))
BAYS=((1,-1290),(2,0),(3,1290))
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body",order=(None,None,None)):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top; `order` types the paint depth of a view (elevation, front, plan) in metres for a piece that sits on a round mass."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=tuple(reach(a,sign) if typed is None else typed for (a,sign),typed in zip(((2,-1),(0,1),(1,1)),order)),material=material,role=role)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture",plan=None):
    """🖌️ As the library stroke, with the same true depth for the side elevation; `plan` types the paint depth in the plan for a stroke on a slope below the crown of its mass."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),plan or max(a[1]+r,b[1]+t)),material=material,role=role)
def slat(k,id,bone,ink,slot,x0,x1,y,h,z,t,role="body"):
    """🪵️ A slat running ahead: from x0 to x1 at height y (half height h) in the plane z (half thickness t), millimetres."""
    profile(k,id,bone,ink,"x",M[slot],f"{x0},{y},{z},{h},{t} {x1},{y},{z},{h},{t}",exp=12,role=role)
def plank(k,id,bone,ink,slot,x,t,y,h,z0,z1,role="body"):
    """🪚️ A board running left: from z0 to z1 at height y (half height h) in the plane x (half thickness t), millimetres."""
    profile(k,id,bone,ink,"z",M[slot],f"{x},{y},{z0},{t},{h} {x},{y},{z1},{t},{h}",exp=12,role=role)
def stand(k,id,bone,ink,slot,x,z,y0,y1,r,t,role="body"):
    """📏️ An upright from y0 to y1 at x, z with half widths r ahead and t left, millimetres."""
    profile(k,id,bone,ink,"y",M[slot],f"{x},{y0},{z},{r},{t} {x},{y1},{z},{r},{t}",exp=12,role=role)
def dome(k,id,bone,ink,slot,x,z,y0,y1,r,t,cuts,role="body",order=(None,None,None)):
    """⛰️ A round mound over x, z from y0 to its crown y1 with base half widths r ahead and t left; `cuts` are the hand-chosen sections (share of the height, share of the base)."""
    profile(k,id,bone,ink,"y",M[slot]," ".join(f"{x},{y0+(y1-y0)*a:.0f},{z},{r*b:.0f},{t*b:.0f}" for a,b in cuts),exp=2,role=role,order=order)
def fine(k):
    for n,x,z in POSTS:
        stand(k,f"sleeve-{n}",f"post-{n}","K",3,x,z,0,150,48,48)
        profile(k,f"post-{n}",f"post-{n}","W","y",M[0],f"{x},150,{z},45,45 {x},1085,{z},45,45 {x},1100,{z},30,45",exp=12)
        stand(k,f"post-shade-{n}",f"post-{n}","K",0,x+38,z,152,1083,9,46)
    for n,x,z in POSTS[1::2]:
        for side,dz in (("r",-60),("l",60)):
            if (n,side) in (("f1","r"),("f4","l")):
                continue
            for face,dx in (("rear",-28),("front",28)):
                stand(k,f"batten-{n}-{side}-{face}",f"post-{n}","K",0,x+dx,z+dz,0,1000,15,15)
    rows=((1,92.5,52.5),(2,265,60),(3,430,60),(4,595,60),(5,760,60),(6,925,60))
    for wall,z,x1 in ((1,-1992,690),(2,-702,600),(3,702,600),(4,1992,690)):
        for i,y,h in rows:
            if wall==1 and i==4:
                continue
            ink,slot=("K",1) if i==1 else ("L",2) if wall==1 and i==5 else ("W",0)
            slat(k,f"wall-{wall}-slat-{i}",f"wall-{wall}",ink,slot,-690,x1,y,h,z,12)
    profile(k,"wall-1-stump-rear","wall-1","W","x",M[0],"-690,595,-1992,60,12 -575,595,-1992,60,12 -520,612,-1992,18,12",exp=12)
    profile(k,"wall-1-stump-front","wall-1","W","x",M[0],"540,580,-1992,14,12 585,595,-1992,60,12 690,595,-1992,60,12",exp=12)
    for i,y,h in rows:
        plank(k,f"rear-slat-{i}","wall-rear","K" if i==1 else "W",1 if i==1 else 0,-702,12,y,h,-2004,2004)
    for bay,z in BAYS:
        letters={1:"abcdef",2:"ab",3:"abc"}[bay]
        for j,c in enumerate(letters):
            ink,slot=("K",1) if j==0 else ("L",2) if (bay,c)==(1,"d") else ("W",0)
            plank(k,f"board-{bay}{c}",f"boards-{bay}",ink,slot,645,12,80+160*j,80,z-595,z+595)
            if j>1:
                plank(k,f"joint-{bay}{c}",f"boards-{bay}","K",0,645,13,160*j+5,5,z-590,z+590,role="texture")
    for j,c in enumerate("cdef",2):
        plank(k,f"board-2{c}",f"board-2{c}","W",0,645,12,80+160*j,80,-595,595)
        plank(k,f"joint-2{c}",f"board-2{c}","K",0,645,13,160*j+5,5,-590,590,role="texture")
    stand(k,"heap-1-base","heap-1","D",4,-26,-1345,0,800,652,623)
    dome(k,"heap-1-mound","heap-1","D",4,-26,-1345,780,1100,610,585,((0,1),(.4,.92),(.7,.71),(.9,.44),(1,.06)))
    dome(k,"heap-1-clippings","heap-1","W",4,-330,-1610,800,1030,250,230,((0,1),(.45,.9),(.8,.6),(1,.08)),order=(1.932,None,1.102))
    dome(k,"heap-1-leaves","heap-1","L",4,310,-1060,800,990,230,240,((0,1),(.45,.9),(.8,.6),(1,.08)),order=(None,0.586,1.103))
    stroke(k,"twig-1","heap-1","K",M[4],"-120,1060,-1420,7 -360,1098,-1300,0",plan=1.11)
    stroke(k,"twig-2","heap-1","K",M[4],"120,1040,-1230,7 420,1085,-1090,0",plan=1.11)
    stroke(k,"twig-3","heap-1","K",M[4],"-40,1070,-1560,6 150,1096,-1790,0",plan=1.11)
    stand(k,"heap-2-base","heap-2","L",5,-26,0,0,740,652,680)
    dome(k,"heap-2-mound","heap-2","L",5,-26,0,720,940,610,650,((0,1),(.4,.92),(.7,.71),(.9,.44),(1,.06)))
    dome(k,"heap-2-crown","heap-2","W",5,-260,-250,800,928,210,220,((0,1),(.5,.88),(.85,.5),(1,.08)),order=(0.652,None,0.942))
    for i,z in enumerate((-110,-30,50),1):
        stroke(k,f"fork-mark-{i}","heap-2","K",M[5],f"140,938,{z},8 340,908,{z+10},0",plan=0.95)
    profile(k,"heap-3-rest","heap-3","K","y",M[6],"-26,0,1346,652,622 -26,280,1346,652,622 -164,360,1346,514,622 -389,440,1346,289,622 -599,610,1346,79,622",exp=12)
    stroke(k,"spade-cut-1","heap-3","W",M[6],"-92,448,820,9 -96,448,1480,0",plan=0.62)
    stroke(k,"spade-cut-2","heap-3","W",M[6],"356,368,1880,9 352,368,1180,0",plan=0.62)
    slat(k,"stack-board-1","stack","K",1,790,950,12,12,1290,595)
    slat(k,"stack-board-2","stack","L",0,800,960,36,12,1320,595)
    slat(k,"stack-board-3","stack","W",0,775,935,60,12,1270,595)
    for i,(y,h) in enumerate(((92.5,52.5),(265,60),(430,60),(760,60),(925,60)),1):
        for end,x in (("r",-645),("f",645)):
            profile(k,f"screw-{i}-{end}","wall-1","W" if i==1 else "K","z",M[3],f"{x},{y},-2005,7,7 {x},{y},-2003,7,7",exp=2,role="texture")
    for i,(x,r) in enumerate(((-560,14),(-330,11),(-60,15),(210,10),(470,13)),1):
        stroke(k,f"fringe-wall-{i}","wall-1","K",M[1],f"{x},44,-1992,{r} {x+14},4,-1992,0")
    for i,(z,r) in enumerate(((-1650,13),(-1210,11),(-900,14),(-330,12),(240,13),(880,11),(1330,14),(1700,12)),1):
        stroke(k,f"fringe-front-{i}",f"boards-{1 if z<-645 else 2 if z<645 else 3}","W",M[1],f"658,{r},{z},{r} 658,78,{z+12},0")
    stroke(k,"check-post-f2","post-f2","K",M[0],"691,1050,-650,4 691,760,-640,0")
    stroke(k,"check-post-f3","post-f3","K",M[0],"691,930,652,4 691,620,642,0")
    stroke(k,"check-slat-2","wall-1","K",M[0],"-330,272,-2005,4 150,262,-2005,0")
    stroke(k,"check-slat-6","wall-1","K",M[0],"420,930,-2005,4 40,920,-2005,0")
    stroke(k,"chalk-1","boards-1","K",M[0],"658,775,-1330,6 658,668,-1300,0")
    for i,z in enumerate((-60,10),1):
        stroke(k,f"chalk-2-{i}","board-2e","K",M[0],f"658,775,{z},6 658,668,{z+30},0")
    for i,z in enumerate((1200,1270,1340),1):
        stroke(k,f"chalk-3-{i}","boards-3","K",M[0],f"658,455,{z},6 658,348,{z+30},0")
    stand(k,"rust-f2","post-f2","D",3,694,-645,150,235,2,30,role="texture")
    stand(k,"rust-f4","post-f4","D",3,694,1935,150,250,2,26,role="texture")
    profile(k,"rust-f1","post-f1","D","y",M[3],"645,1000,-1981,30,2 645,1083,-1981,30,2",exp=12,role="texture")
def medium(k):
    for n,x,z in POSTS:
        stand(k,f"sleeve-{n}",f"post-{n}","K",3,x,z,0,160,50,50)
        stand(k,f"post-{n}",f"post-{n}","W",0,x,z,160,1100,45,45)
        stand(k,f"post-shade-{n}",f"post-{n}","K",0,x+36,z,162,1098,11,46)
    for n,x,z in POSTS[1::2]:
        for side,dz in (("r",-60),("l",60)):
            if (n,side) not in (("f1","r"),("f4","l")):
                stand(k,f"batten-{n}-{side}",f"post-{n}","K",0,x,z+dz,0,1000,43,15)
    rows=((1,105,65),(2,310,65),(3,515,65),(4,720,65),(5,920,65))
    for wall,z,x1 in ((1,-1992,690),(2,-702,600),(3,702,600),(4,1992,690)):
        for i,y,h in rows:
            if wall==1 and i==3:
                continue
            ink,slot=("K",1) if i==1 else ("L",2) if wall==1 and i==4 else ("W",0)
            slat(k,f"wall-{wall}-slat-{i}",f"wall-{wall}",ink,slot,-690,x1,y,h,z,12)
    profile(k,"wall-1-stump-rear","wall-1","W","x",M[0],"-690,515,-1992,65,12 -560,515,-1992,65,12 -490,535,-1992,20,12",exp=12)
    profile(k,"wall-1-stump-front","wall-1","W","x",M[0],"520,500,-1992,20,12 580,515,-1992,65,12 690,515,-1992,65,12",exp=12)
    for i,y,h in rows:
        plank(k,f"rear-slat-{i}","wall-rear","K" if i==1 else "W",1 if i==1 else 0,-702,12,y,h,-2004,2004)
    for bay,z,top in ((1,-1290,960),(2,0,320),(3,1290,480)):
        plank(k,f"foot-board-{bay}",f"boards-{bay}","K",1,645,12,80,80,z-595,z+595)
        plank(k,f"panel-{bay}",f"boards-{bay}","W",0,645,12,(160+top)/2,(top-160)/2,z-595,z+595)
    plank(k,"board-1d","boards-1","L",2,646,13,560,80,-1885,-695)
    plank(k,"joint-1-low","boards-1","K",0,645,14,330,10,-1880,-700,role="texture")
    plank(k,"joint-1-high","boards-1","K",0,645,14,810,10,-1880,-700,role="texture")
    plank(k,"joint-3","boards-3","K",0,645,14,330,10,700,1880,role="texture")
    for j,c in enumerate("cdef",2):
        plank(k,f"board-2{c}",f"board-2{c}","W",0,645,12,80+160*j,80,-595,595)
        plank(k,f"joint-2{c}",f"board-2{c}","K",0,645,13,160*j+10,10,-585,585,role="texture")
    stand(k,"heap-1-base","heap-1","D",4,-26,-1345,0,800,652,623)
    dome(k,"heap-1-mound","heap-1","D",4,-26,-1345,780,1100,610,585,((0,1),(.5,.87),(.85,.5),(1,.08)))
    dome(k,"heap-1-clippings","heap-1","W",4,-320,-1600,800,1040,270,250,((0,1),(.5,.87),(.85,.5),(1,.1)),order=(1.932,None,1.102))
    stroke(k,"twig-1","heap-1","K",M[4],"80,1050,-1250,11 420,1090,-1060,0",plan=1.11)
    stand(k,"heap-2-base","heap-2","L",5,-26,0,0,740,652,680)
    dome(k,"heap-2-mound","heap-2","L",5,-26,0,720,940,610,650,((0,1),(.5,.87),(.85,.5),(1,.08)))
    dome(k,"heap-2-crown","heap-2","W",5,-250,-240,800,930,230,240,((0,1),(.5,.87),(.85,.5),(1,.1)),order=(0.652,None,0.942))
    stroke(k,"fork-mark","heap-2","K",M[5],"130,940,-40,11 360,906,-30,0",plan=0.96)
    profile(k,"heap-3-rest","heap-3","K","y",M[6],"-26,0,1346,652,622 -26,280,1346,652,622 -240,420,1346,438,622 -590,610,1346,88,622",exp=12)
    stroke(k,"spade-cut","heap-3","W",M[6],"-20,380,800,12 -26,380,1560,0",plan=0.62)
    slat(k,"stack-block","stack","K",1,780,940,24,24,1290,595)
    slat(k,"stack-board","stack","W",0,790,950,60,12,1305,595)
def coarse(k):
    for n,x,z in POSTS:
        stand(k,f"post-{n}",f"post-{n}","K",0,x,z,0,1100,45,45)
    rows=((1,115,75),(2,380,75),(3,645,75),(4,910,75))
    for wall,z,x1 in ((1,-1995,690),(2,-705,600),(3,705,600),(4,1995,690)):
        for i,y,h in rows:
            if wall==1 and i==3:
                continue
            ink,slot=("K",1) if i==1 else ("L",2) if wall==1 and i==4 else ("W",0)
            slat(k,f"wall-{wall}-slat-{i}",f"wall-{wall}",ink,slot,-690,x1,y,h,z,15)
    for i,y,h in rows:
        plank(k,f"rear-slat-{i}","wall-rear","K" if i==1 else "W",1 if i==1 else 0,-705,15,y,h,-2010,2010)
    for bay,z,top in ((1,-1290,960),(2,0,320),(3,1290,480)):
        plank(k,f"foot-board-{bay}",f"boards-{bay}","K",1,642 if bay==2 else 645,15,80,80,z-600,z+600)
        plank(k,f"panel-{bay}",f"boards-{bay}","W",0,642 if bay==2 else 645,15,(160+top)/2,(top-160)/2,z-600,z+600)
    for j,c in enumerate("cdef",2):
        plank(k,f"board-2{c}",f"board-2{c}","W",0,642,15,80+160*j,80,-600,600)
    stand(k,"heap-1-base","heap-1","D",4,-30,-1350,0,820,640,615)
    dome(k,"heap-1-mound","heap-1","D",4,-30,-1350,800,1100,600,580,((0,1),(.6,.82),(1,.4)))
    stand(k,"heap-2-base","heap-2","L",5,-30,0,0,760,640,670)
    dome(k,"heap-2-mound","heap-2","L",5,-30,0,740,940,600,640,((0,1),(.6,.82),(1,.4)))
    profile(k,"heap-3-rest","heap-3","K","y",M[6],"-30,0,1350,640,615 -30,300,1350,640,615 -560,600,1350,110,615",exp=12)
    slat(k,"stack-block","stack","K",0,770,950,36,36,1290,600)
def sign(k):
    for n,x,z in POSTS:
        stand(k,f"post-{n}",f"post-{n}","K",0,x,z,0,1100,45,45)
    for wall,z,x1 in ((1,-1966.5,690),(2,-645,600),(3,645,600),(4,1966.5,690)):
        slat(k,f"wall-{wall}",f"wall-{wall}","W",0,-690,x1,500,500,z,37.5)
    plank(k,"wall-rear","wall-rear","W",0,-676.5,37.5,500,500,-2004,2004)
    for bay,z,top in ((1,-1290,960),(2,0,320),(3,1290,480)):
        plank(k,f"panel-{bay}",f"boards-{bay}","W",0,619.5 if bay==2 else 645,37.5,top/2,top/2,z-600,z+600)
    for j,c in enumerate("cdef",2):
        plank(k,f"board-2{c}",f"board-2{c}","W",0,619.5,37.5,80+160*j,80,-600,600)
    profile(k,"heap-1","heap-1","L","y",M[4],"0,0,-1290,600,600 0,850,-1290,600,600 0,1100,-1290,330,330",exp=4)
    stand(k,"heap-2","heap-2","K",5,-9,0,0,900,591,600)
    stand(k,"heap-3","heap-3","K",6,0,1290,0,450,600,600)
    slat(k,"stack-block","stack","K",0,770,950,37.5,37.5,1290,600)
def figure(k,s):
    {"50":fine,"100":medium,"200":coarse,"500":sign}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
