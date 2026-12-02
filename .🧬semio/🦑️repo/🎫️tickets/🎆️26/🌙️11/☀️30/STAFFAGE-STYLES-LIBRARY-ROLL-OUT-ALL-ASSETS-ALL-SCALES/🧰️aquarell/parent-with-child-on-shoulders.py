"""🎈 Child high above a parade, in a rose snowsuit above a parent in indigo wool."""
import board
from c_kit import ALL,text
from wash_study import WashStudy

PAINT={"wool":("wool","ultramarine-pale",.79),"fold":("wool","ultramarine",.48),"muffler":("wool","yellow-ochre-pale",.85),"jeans":("denim","neutral-tint-pale",.76),"boot":("leather","sepia",.41),"glove":("leather-glove","burnt-sienna",.52),"flesh":("skin","burnt-sienna-pale",.82),"cap":("knit-hat","sap-green-pale",.8),"rib":("knit-hat","sap-green",.48),"quilt":("padded-suit","alizarin-pale",.81),"rose":("padded-suit","alizarin",.49),"wellies":("rubber","yellow-ochre",.65)}

def people(k,i):
    def stroke(id,bone,paint,z,tiers,*,pair=False,off=0,glaze=False):
        profile=tiers[i]
        if profile:
            tip,end,*rings=profile
            k.put(id,bone,paint,z,[tuple(c/1000 for c in r) for r in rings],(tip/1000,end/1000),pair=pair,off=off/1000,glaze=glaze)
    stroke("long-peacoat","thorax","wool",5,[
        (20,32,(-205,8,121,154),(-113,4,126,159),(-18,1,122,157),(87,-8,129,174),(196,-14,116,176),(252,-8,91,148)),
        (33,42,(-209,7,125,158),(-90,2,122,157),(106,-9,129,175),(239,-8,98,152)),
        (56,58,(-426,10,129,172),(-178,4,124,159),(86,-7,128,175),(226,-7,105,154)),
        (85,79,(-397,8,131,171),(72,-6,131,175),(208,-5,107,154))])
    stroke("peacoat-skirt","pelvis","wool",4,[
        (22,25,(-217,11,126,169),(-115,5,131,174),(-19,2,126,166),(74,1,115,152)),
        (35,38,(-203,9,129,171),(-62,4,131,170),(59,1,119,155)),None,None])
    stroke("blue-wet-edge","thorax","fold",5.5,[
        (22,29,(-147,57,38,48),(-41,72,48,57),(79,69,46,61),(189,50,38,53)),
        (33,39,(-129,54,46,54),(-5,70,51,61),(165,54,41,57)),
        (54,66,(-235,51,48,61),(132,56,52,66)),
        (78,87,(-208,45,57,63),(99,53,56,69))],off=-88,glaze=True)
    stroke("ochre-muffler","thorax","muffler",6,[
        (12,17,(216,-9,105,109),(244,-12,111,105),(277,-6,89,92)),
        (22,25,(219,-10,109,108),(264,-7,96,98)),None,None])
    stroke("jaw-and-throat","head","flesh",6.5,[
        (26,19,(-141,2,51,56),(-79,-18,59,57),(-19,-26,87,73),(53,-10,97,82),(107,0,85,73)),
        (38,31,(-126,-2,55,57),(-36,-21,87,73),(87,-5,95,81)),
        (55,39,(-108,-5,59,60),(13,-19,94,79),(76,-7,93,81)),
        (71,54,(-92,-8,65,63),(51,-11,97,82))])
    stroke("parent-knit-cap","head","cap",7,[
        (8,15,(83,-6,103,87),(107,1,106,89),(143,7,91,77),(158,9,65,57)),
        (16,26,(85,-5,106,88),(123,4,101,86),(147,6,79,69)),
        (25,41,(91,-4,106,90),(133,5,94,81)),
        (37,61,(96,-4,109,91),(111,3,101,86))])
    stroke("denim-thighs","thigh","jeans",2,[
        (26,24,(6,0,98,87),(109,-3,102,89),(253,4,87,76),(402,5,69,62)),
        (38,37,(18,0,101,88),(188,1,95,83),(389,4,73,64)),
        (55,55,(33,0,103,90),(366,4,76,67)),
        (82,81,(49,0,105,91),(341,3,79,69))],pair=True)
    stroke("denim-shins","shank","jeans",2.1,[
        (21,23,(0,1,66,59),(112,-13,74,63),(253,-15,61,55),(419,1,50,49)),
        (31,35,(12,0,69,61),(145,-13,75,64),(403,0,53,51)),
        (45,56,(26,-3,72,63),(153,-12,74,63),(379,0,55,53)),
        (67,81,(45,-6,75,65),(353,0,60,55))],pair=True)
    stroke("leather-boots","toe","boot",2.4,[
        (16,15,(-194,48,43,38),(-141,63,58,48),(-48,47,45,53),(36,33,32,53),(74,23,22,40)),
        (31,27,(-179,49,49,43),(-67,53,52,53),(58,29,28,48)),
        (54,43,(-158,47,49,46),(42,34,34,52)),
        (73,59,(-136,46,47,48),(27,37,37,54))],pair=True)
    stroke("raised-sleeves","upper-arm","wool",4,[
        (33,24,(4,0,68,62),(77,2,72,66),(181,4,61,57),(316,0,52,48)),
        (46,34,(19,0,71,64),(137,2,67,61),(301,0,54,51)),
        (61,52,(33,0,74,66),(281,0,57,52)),
        (79,78,(47,0,75,66),(256,0,60,54))],pair=True)
    stroke("ankle-supports","forearm","wool",4.4,[
        (21,16,(0,0,52,47),(75,4,58,52),(171,2,48,44),(248,0,40,38)),
        (31,29,(13,0,54,49),(103,3,57,52),(234,0,42,40)),
        (45,58,(27,0,57,52),(215,0,45,42),(376,6,43,37)),
        (65,82,(44,0,59,53),(348,5,46,40))],pair=True)
    stroke("ankle-grip","hand","glove",7.5,[
        (15,23,(3,0,35,34),(64,3,46,39),(119,8,41,36),(153,4,31,28)),
        (25,36,(17,0,40,36),(89,5,47,40),(137,5,34,29)),None,None],pair=True)
    stroke("rose-quilt","toddler-torso","quilt",7.3,[
        (24,27,(-74,5,84,96),(-9,6,106,117),(90,0,99,112),(199,-12,96,110),(266,-7,80,95)),
        (38,38,(-59,5,91,104),(28,3,108,116),(166,-8,99,112),(249,-6,86,99)),
        (55,56,(-41,4,98,109),(93,-1,106,115),(234,-6,91,103)),
        (80,80,(-19,3,101,112),(203,-4,97,108))])
    stroke("rose-shadow","toddler-torso","rose",7.6,[
        (21,28,(-29,51,35,46),(79,62,41,49),(176,48,36,45)),
        (33,39,(-6,51,39,47),(153,54,42,52)),
        (48,56,(2,48,44,51),(126,51,45,54)),None],off=-57,glaze=True)
    stroke("child-chin","toddler-head","flesh",8,[
        (24,18,(-57,-2,50,55),(-9,-16,66,66),(52,-21,88,84),(111,-10,94,86),(151,-3,81,76)),
        (35,31,(-43,-3,55,59),(40,-19,87,82),(132,-5,89,81)),
        (52,41,(-25,-8,64,65),(80,-12,94,85),(118,-6,88,82)),
        (65,58,(-9,-9,72,69),(90,-8,92,84))])
    stroke("child-cap","toddler-head","cap",8.5,[
        (12,16,(109,1,96,86),(144,3,97,85),(181,3,78,70)),
        (17,26,(115,0,98,88),(169,4,84,75)),
        (25,39,(123,1,98,88),(156,4,90,80)),
        (34,57,(121,1,99,90),(141,3,93,84))])
    stroke("apple-pompom","toddler-head","rib",8.7,[
        (18,14,(199,10,31,32),(214,12,25,27)),
        (21,17,(201,10,32,33),(213,11,27,28)),None,None])
    stroke("child-arms","toddler-arm","quilt",7,[
        (21,18,(5,0,52,49),(56,1,54,51),(129,0,45,44)),
        (32,29,(17,0,55,51),(117,0,47,45)),
        (42,38,(27,0,57,52),(108,0,49,47)),
        (54,47,(40,0,59,53),(96,0,51,47))],pair=True)
    stroke("waving-wrist","toddler-forearm","quilt",7.2,[
        (15,13,(0,0,42,40),(49,2,45,42),(106,0,35,34)),
        (22,23,(10,0,45,42),(91,0,38,36)),
        (39,46,(26,0,48,44),(159,2,37,34)),
        (50,61,(37,0,49,45),(142,2,40,36))],pair=True)
    stroke("parade-mittens","toddler-hand","muffler",7.5,[
        (13,19,(3,0,32,29),(37,3,37,34),(62,3,28,25)),
        (22,27,(14,0,35,32),(53,3,32,29)),None,None],pair=True)
    stroke("straddling-thighs","toddler-thigh","quilt",6.9,[
        (25,24,(2,0,63,57),(74,-4,69,62),(167,2,54,51)),
        (35,34,(16,0,67,60),(81,-2,69,63),(153,1,57,53)),
        (47,47,(28,0,69,62),(137,1,60,55)),
        (61,62,(42,0,71,63),(121,1,63,57))],pair=True)
    stroke("child-calves","toddler-shank","quilt",7.1,[
        (19,17,(3,0,54,51),(73,-5,56,51),(161,0,43,42)),
        (28,29,(14,0,57,53),(146,0,46,44)),
        (42,43,(27,-1,59,54),(132,0,49,46)),
        (54,62,(41,-2,61,55),(112,0,51,48))],pair=True)
    stroke("ochre-rainboots","toddler-foot","wellies",7.4,[
        (15,14,(-32,8,35,33),(11,9,44,38),(77,3,43,41),(113,2,28,34)),
        (25,25,(-19,7,40,35),(61,5,45,41),(101,3,32,36)),
        (39,41,(-4,7,43,38),(86,4,37,39)),
        (54,57,(9,6,45,39),(67,4,40,40))],pair=True)
    if i<2:
        k.pencil("double-breast","thorax",[(.19,-.101,-.055),(.091,-.13,-.04),(-.029,-.124,-.031)],9)
    if i==0:
        k.pencil("bonnet-rib","toddler-head",[(.132,-.069,-.051),(.159,-.075,-.033),(.176,-.068,-.018)],9)
        k.pencil("yoke-seam","toddler-torso",[(.196,-.072,-.075),(.182,-.104,0),(.199,-.073,.072)],9)
        for side in ("l","r"):
            k.pencil("boot-tongue-"+side,"toe-"+side,[(-.11,.097,-.028),(-.087,.099,0),(-.07,.084,.029)],9)
WORDS=[
 ("A rose-clad child rides high above an indigo coat, with an ochre boot held in each gloved hand.","Ein rosa gekleidetes Kind sitzt hoch über einem indigoblauen Mantel. Zwei behandschuhte Hände halten die ockerfarbenen Stiefel.","The parent's coat and scarf frame the two faces. A green bobble tops the child's cap.","Mantel und Schal rahmen die zwei Gesichter. Ein grüner Bommel sitzt auf der Kindermütze.","Finger joints, eye dots and knit loops dissolve in the washes.","Fingergelenke, Augenpunkte und Strickmaschen gehen in den Lasuren auf."),
 ("The green caps form a vertical pair above the held ankles.","Die grünen Mützen bilden ein senkrechtes Paar über den gehaltenen Knöcheln.","The child has a rose flank wash. The coat is closed with a single pencil stroke.","Eine rosa Lasur formt die Kinderflanke. Ein Bleistiftstrich schliesst den Mantel.","Quilt seams and boot tongues disappear.","Steppnähte und Stiefelzungen entfallen."),
 ("A small rose figure straddles the tall blue wash.","Eine kleine rosa Figur sitzt rittlings auf dem hohen blauen Strich.","Mitts merge into the forearm strokes. Both heads keep broad knit crowns.","Fäustlinge verschmelzen mit den Unterarmstrichen. Beide Köpfe behalten breite Strickkappen.","Scarf, bobble, lapels and stitching disappear.","Schal, Bommel, Revers und Nähte entfallen."),
 ("The two stacked heads and hanging ochre boots identify a child carried on shoulders.","Zwei übereinanderstehende Köpfe und herabhängende ockerfarbene Stiefel kennzeichnen das Kind auf den Schultern.","One blue drop anchors the coat. Knees and elbows pivot during the wave.","Ein blauer Tropfen verankert den Mantel. Knie und Ellbogen drehen sich beim Winken.","The child's rose glaze, separate mittens and scarf disappear.","Die rosa Lasur des Kindes, einzelne Fäustlinge und der Schal entfallen.")]
board.CREATED="2026-12-01"
board.AUTHOR="Semio staffage aquarell modelling artist (Astra)"
for i,n in enumerate((50,100,200,500)):
    k=WashStudy("👤️humans/parent-with-child-on-shoulders",n,PAINT)
    people(k,i)
    for view in ("elevation", "front"):
        for shape in k.s.views[view]:
            if shape["id"] in ("jaw-and-throat", "parent-knit-cap"):
                shape["z"] = 8.15 if shape["id"] == "jaw-and-throat" else 8.2
    x=(.027,.049,.084,.14)[i]
    for view,ring in zip(ALL,([(-.20,-.964),(.03,-.959),(.33,-.963),(.20,-.96-x),(-.13,-.96-x*.74)],[(-.25,-.964),(.025,-.959),(.23,-.963),(.12,-.96-x),(-.17,-.96-x*.77)],[(.015,-.15),(.24,-.24),(.38,-.16),(.23,-.078),(.075,-.09)])):
        k.s.ground(view,"blue-contact","toe-l",ring)
    words=WORDS[i]
    d={"essence":text(*words[:2]),"proportions":text("A 1.80 m parent carries a child with a standing height of 0.92 m.","Ein 1,80 m grosser Elternteil trägt ein Kind mit einer Stehhöhe von 0,92 m."),"simplified":text(*words[2:4]),"omitted":text(*words[4:])}
    v=dict(d,essence=text("Each figure has its own articulated arms. "+words[0],"Beide Figuren haben eigene gegliederte Arme. "+words[1]))
    k.write(d,v,text("Hand-painted parade study with a rose snowsuit, green hats and ochre boots.","Handgemalte Paradestudie mit rosa Schneeanzug, grünen Mützen und ockerfarbenen Stiefeln."))
