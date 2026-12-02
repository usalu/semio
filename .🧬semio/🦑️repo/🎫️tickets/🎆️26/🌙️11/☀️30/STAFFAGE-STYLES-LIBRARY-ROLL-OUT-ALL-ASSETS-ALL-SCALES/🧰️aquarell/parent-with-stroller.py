"""🍼 An adult pushes a mulberry-canopied pram with a child in a sage snowsuit."""
import board
from c_kit import ALL,text
from wash_study import WashStudy

PAINT={"jacket":("winter-jacket","burnt-sienna-pale",.82),"copper":("winter-jacket","burnt-sienna",.52),"pants":("denim","ultramarine-pale",.78),"shoes":("leather-shoe","sepia",.41),"skin":("skin","burnt-sienna-pale",.83),"hair":("hair","neutral-tint",.49),"child":("snowsuit","sap-green-pale",.8),"sage":("snowsuit","sap-green",.5),"canopy":("stroller-textile","alizarin-pale",.8),"wine":("stroller-textile","alizarin",.50),"seat":("stroller-textile","neutral-tint-pale",.77),"rail":("aluminium","shadow-blue",.74),"rubber":("rubber","neutral-tint",.47)}
S=(50,100,200,500)
def portrait(k,i):
    def stain(id,bone,c,z,rows,*,pair=False,off=0,glaze=False):
        if rows[i]:
            a,b,*rings=rows[i]
            k.put(id,bone,c,z,[tuple(v*.001 for v in r) for r in rings],(a*.001,b*.001),pair=pair,off=off*.001,glaze=glaze)
    stain("russet-parka","torso","jacket",5,[
        (22,28,(-82,7,111,145),(-38,3,121,153),(73,-1,118,149),(192,-8,122,158),(294,-14,123,169),(375,-8,99,148)),
        (33,42,(-71,5,116,148),(29,1,122,154),(221,-10,124,166),(358,-8,104,151)),
        (49,59,(-109,6,122,154),(153,-5,121,161),(344,-7,109,153)),
        (78,81,(-142,6,124,157),(124,-4,124,162),(322,-5,112,152))])
    stain("copper-flank","torso","copper",5.5,[
        (23,31,(-36,54,39,49),(67,69,47,56),(177,66,46,61),(291,49,35,53)),
        (35,41,(-17,52,44,55),(93,67,49,62),(265,54,41,56)),
        (55,67,(-5,48,50,59),(225,54,53,64)),
        (80,87,(-38,43,56,63),(191,50,57,67))],off=-85,glaze=True)
    stain("seat","pelvis","pants",4,[
        (23,28,(-86,5,111,144),(-18,1,119,153),(69,1,104,139)),
        (37,39,(-69,4,117,148),(56,1,108,141)),None,None])
    stain("jean-thigh","thigh","pants",2,[
        (26,24,(3,0,94,83),(98,-3,99,86),(241,3,84,72),(407,5,66,59)),
        (39,36,(17,0,97,85),(171,1,94,80),(392,4,69,62)),
        (56,54,(31,0,100,87),(368,4,73,65)),
        (84,79,(46,0,102,88),(343,4,76,67))],pair=True)
    stain("jean-shank","shank","pants",2,[
        (21,24,(-4,1,63,56),(107,-13,70,61),(236,-14,57,51),(402,0,47,47)),
        (32,35,(11,0,66,59),(141,-12,71,61),(383,0,50,49)),
        (45,54,(24,-2,69,62),(145,-11,72,61),(360,0,54,51)),
        (65,81,(43,-5,72,63),(335,0,57,54))],pair=True)
    stain("boots","toe","shoes",2.4,[
        (15,14,(-184,45,43,37),(-132,59,55,47),(-41,43,43,50),(31,31,30,51),(74,21,20,39)),
        (30,26,(-167,45,48,41),(-65,50,50,51),(58,27,26,46)),
        (52,42,(-145,45,47,45),(41,32,32,50)),
        (69,58,(-125,43,45,47),(26,35,36,52))],pair=True)
    stain("pushing-sleeves","upper-arm","jacket",4,[
        (30,25,(4,0,65,58),(72,2,70,62),(169,3,58,54),(294,0,49,46)),
        (43,35,(18,0,68,61),(119,2,64,58),(279,0,52,48)),
        (57,54,(31,0,71,63),(260,0,55,50)),
        (76,77,(46,0,72,64),(235,0,58,52))],pair=True)
    stain("reaching-cuffs","forearm","jacket",4.2,[
        (20,17,(0,0,48,44),(77,4,55,50),(169,3,45,42),(254,1,37,36)),
        (32,30,(13,0,51,47),(104,3,54,49),(238,0,40,38)),
        (45,56,(27,0,55,50),(219,0,43,40),(389,5,39,35)),
        (65,81,(44,0,57,52),(361,4,43,38))],pair=True)
    stain("hands-on-bar","hand","skin",6.4,[
        (14,20,(3,0,34,32),(62,3,43,36),(112,8,40,34),(158,4,29,25)),
        (25,33,(16,0,37,34),(85,6,45,38),(142,5,32,28)),None,None],pair=True)
    stain("head-neck","head","skin",6.5,[
        (30,23,(-128,0,51,55),(-69,-19,59,54),(-15,-24,87,73),(53,-10,95,78),(105,2,83,71)),
        (40,34,(-113,-1,55,57),(-32,-21,87,73),(83,-4,92,78)),
        (55,46,(-99,-5,59,59),(13,-17,93,76),(69,-6,91,78)),
        (71,63,(-81,-8,65,62),(44,-12,96,79))])
    stain("windswept-hair","head","hair",7.1,[
        (12,14,(36,53,37,48),(81,32,68,76),(126,11,88,78),(151,7,66,59)),
        (21,26,(57,42,53,62),(118,14,91,80),(142,8,74,65)),
        (28,42,(77,24,75,73),(127,11,86,75)),
        (41,61,(86,18,86,77),(108,10,89,77))])
    stain("green-snowsuit","child","child",6.2,[
        (18,20,(-65,182,64,73),(-37,134,103,88),(-6,82,126,97),(23,63,109,96),(55,39,73,87)),
        (29,31,(-58,164,88,83),(-12,93,125,98),(41,53,89,91)),
        (39,42,(-47,151,98,87),(0,91,125,99),(31,62,99,92)),
        (51,54,(-39,137,108,90),(23,76,120,99))])
    stain("child-face","child-head","skin",6.8,[
        (17,18,(-27,-13,53,55),(19,-19,76,69),(68,-11,83,74),(122,-2,74,67)),
        (25,28,(-15,-15,63,61),(46,-15,82,75),(111,-4,78,71)),
        (36,42,(-4,-13,69,65),(89,-7,83,75)),
        (49,53,(8,-10,75,69),(75,-6,81,75))])
    stain("hooded-crown","child-head","sage",7,[
        (12,17,(64,22,67,70),(105,13,83,76),(142,4,66,63)),
        (18,27,(79,18,77,73),(129,7,75,70)),
        (24,40,(90,14,79,74),(115,9,78,73)),None])
    stain("child-sleeves","child-upper-arm","child",6.5,[
        (17,15,(2,0,43,41),(46,2,47,43),(98,0,39,38)),
        (25,24,(12,0,46,43),(85,0,41,39)),
        (34,36,(21,0,48,44),(75,0,43,40)),
        (43,48,(28,0,49,44),(64,0,44,41))],pair=True)
    stain("child-cuffs","child-forearm","child",6.6,[
        (14,13,(2,0,35,34),(42,2,39,36),(89,0,30,30)),
        (23,21,(11,0,39,37),(77,0,34,32)),
        (31,37,(18,0,42,38),(108,3,31,29)),
        (43,46,(26,0,43,39),(96,2,33,30))],pair=True)
    stain("small-mitts","child-hand","sage",6.8,[
        (10,12,(0,0,25,24),(21,3,30,26),(33,2,22,21)),
        (16,18,(6,0,27,25),(27,2,25,23)),None,None],pair=True)
    stain("child-thighs","child-thigh","child",6.3,[
        (20,19,(3,0,51,49),(62,-2,56,52),(149,1,45,44)),
        (30,30,(16,0,55,51),(135,0,49,47)),
        (41,44,(27,0,57,52),(119,0,51,48)),
        (54,55,(38,0,59,54),(104,0,54,49))],pair=True)
    stain("child-shins","child-shin","child",6.4,[
        (18,17,(2,0,45,42),(54,-3,49,44),(131,0,37,36)),
        (28,28,(14,0,48,44),(117,0,41,39)),
        (38,39,(23,0,50,45),(104,0,44,41)),
        (48,51,(32,0,52,46),(90,0,46,42))],pair=True)
    stain("bootees","child-foot","sage",6.5,[
        (13,11,(-17,5,24,23),(14,6,33,29),(47,1,25,26)),
        (20,21,(-8,5,28,25),(36,2,30,28)),
        (28,29,(0,4,30,27),(25,3,31,29)),
        (34,38,(5,4,32,28),(16,3,33,30))],pair=True)
    if i<2:
        k.pencil("jacket-closure","torso",[(.345,-.10,.009),(.25,-.138,.004),(.149,-.127,.002)],8)
    if i==0:
        k.pencil("snow-yoke","child",[(-.038,.169,-.067),(-.012,.179,-.001),(.014,.158,.068)],8)
        k.pencil("collar","torso",[(.37,-.087,-.071),(.341,-.113,-.012),(.368,-.088,.065)],8)

def pram(k,i):
    def tube(id,bone,color,z,rings):
        mat,sw,tone=PAINT[color]
        k.tube(id,bone,[(a*.001,b*.001,c*.001,r*.001,s*.001) for a,b,c,r,s in rings],sw,mat,tone,z)
    for axle,rad,hub,near,far in (("rear",(159,159,158,158),(98,86,66,0),-85,469),("front",(80,80,81,81),(48,42,0,0),-23,408)):
        for side,center,sign in (("near",near,-1),("far",far,1)):
            half=(22,23,25,27)[i] if axle=="rear" else (16,17,20,22)[i]
            z=4.7 if sign<0 else 0.7
            k.disc(axle+"-tyre-"+side,"wheel-"+axle,(0,0),(center-half)*.001,(center+half)*.001,(rad[i]*.001,rad[i]*.001),"neutral-tint","rubber",.48,z)
            if hub[i]:
                h=center+sign*half
                k.disc(axle+"-hub-"+side,"wheel-"+axle,(0,.001),(h-3)*.001,(h+3)*.001,(hub[i]*.001,hub[i]*.00098),"shadow-blue","aluminium",.76,z+.2,line=False)
    for name,lane in (("far",437),("near",-52)):
        handle=[
            [(0,-4,lane,13,14),(83,-116,lane,14,15),(194,-269,lane,15,16),(351,-488,lane,16,16)],
            [(7,-12,lane,18,18),(174,-242,lane,19,19),(346,-480,lane,19,19)],
            [(14,-21,lane,24,23),(337,-469,lane,24,24)],
            [(22,-35,lane,31,28),(328,-457,lane,30,29)]][i]
        tube("push-tube-"+name,"stroller","rail",3,handle)
        front=[
            [(351,-491,lane,15,15),(511,-588,lane,16,15),(682,-691,lane,15,15),(809,-748,lane,14,14),(801,-906,lane,13,12)],
            [(352,-494,lane,19,18),(599,-640,lane,19,18),(804,-755,lane,18,17),(801,-898,lane,17,16)],
            [(358,-499,lane,24,22),(789,-756,lane,23,22),(800,-885,lane,22,21)],
            [(368,-508,lane,30,27),(778,-764,lane,29,26),(800,-871,lane,27,25)]][i]
        tube("front-fork-"+name,"stroller","rail",3,front)
        rear=[
            [(358,-501,lane,15,14),(337,-594,lane,16,15),(310,-715,lane,16,15),(283,-832,lane,15,14)],
            [(354,-508,lane,19,18),(322,-656,lane,20,18),(284,-823,lane,19,18)],
            [(349,-519,lane,24,22),(286,-817,lane,24,22)],
            [(346,-533,lane,29,26),(287,-803,lane,29,26)]][i]
        tube("rear-leg-"+name,"stroller","rail",2.6,rear)
    grip=[[(1,0,-13,15,15),(0,1,90,15,16),(1,0,278,15,15),(1,1,393,14,15)],
          [(1,0,-8,19,18),(0,1,191,19,19),(2,0,389,19,18)],
          [(1,0,-4,25,22),(1,1,385,25,22)],[(2,0,5,32,27),(1,1,376,32,27)]][i]
    tube("handle-grip","stroller","rubber",4,grip)
    seat=[
        [(164,-88,193,23,156),(203,-266,193,27,176),(252,-508,193,29,181),(391,-525,193,25,178),(480,-551,193,23,158),(539,-675,193,22,152)],
        [(172,-103,193,29,163),(252,-494,193,33,182),(435,-528,193,30,176),(532,-658,193,27,157)],
        [(183,-121,193,36,167),(257,-485,193,38,183),(429,-529,193,35,174),(522,-646,193,32,159)],
        [(194,-148,193,44,172),(268,-477,193,44,182),(426,-532,193,41,172),(510,-629,193,39,162)]][i]
    tube("fabric-seat","stroller","seat",3.3,seat)
    basket=[((.023,.024),(.324,-.758,.065,.161),(.381,-.758,.074,.19),(.615,-.77,.062,.191),(.714,-.764,.059,.172)),
            ((.037,.038),(.339,-.756,.066,.17),(.529,-.768,.07,.192),(.698,-.765,.064,.175)),
            ((.052,.055),(.354,-.758,.071,.176),(.68,-.765,.07,.182)),
            ((.069,.074),(.373,-.759,.075,.181),(.661,-.765,.074,.184))][i]
    k.put("shopping-basket","stroller","seat",2,basket[1:],basket[0],off=.193)
    canopy=[
        [(-207,70,193,21,126),(-176,159,193,24,157),(-107,237,193,25,179),(-17,275,193,25,187),(79,272,193,25,184),(162,226,193,20,174),(209,179,193,16,158)],
        [(-192,88,193,27,136),(-133,205,193,28,173),(-14,272,193,29,187),(111,256,193,26,181),(201,186,193,22,162)],
        [(-178,104,193,34,145),(-99,229,193,34,179),(40,268,193,33,187),(187,197,193,29,166)],
        [(-159,129,193,41,151),(-54,243,193,42,184),(69,254,193,40,184),(170,208,193,35,168)]][i]
    tube("rose-canopy","stroller-hood","canopy",7.3,canopy)
    stripe=[
        [(-173,145,86,14,46),(-132,208,88,15,55),(-65,255,90,16,59),(12,275,93,14,53)],
        [(-157,167,89,19,52),(-84,242,89,20,60),(2,271,92,18,56)],
        [(-139,181,91,24,55),(-36,254,91,23,62)],
        [(-117,195,94,29,59),(-35,246,94,27,63)]][i]
    tube("canopy-wine-pool","stroller-hood","wine",7.6,stripe)
    if i==0:
        k.pencil("hood-seam","stroller-hood",[(-.082,.262,.064),(-.073,.272,.19),(-.082,.26,.318)],8)
        k.pencil("basket-seam","stroller",[(.351,-.711,.023),(.501,-.736,.005),(.681,-.714,.01)],8)
WORDS=[
 ("A copper-jacketed adult pushes a sage-clad child under a mulberry canopy.","Ein Erwachsener in kupferfarbener Jacke schiebt ein salbeigrün gekleidetes Kind unter einem maulbeerfarbenen Verdeck.","Blue chassis strokes cross between differently sized wheel pairs. A wine wash follows the hood bow.","Blaue Gestellstriche kreuzen sich zwischen unterschiedlich grossen Radpaaren. Eine weinrote Lasur folgt dem Verdeckbogen.","Individual spokes, fasteners and harness stitches dissolve into the washes.","Einzelne Speichen, Verschlüsse und Gurtnähte gehen in den Lasuren auf."),
 ("A deep wine stripe shades the curved canopy above the bright child.","Ein weinroter Strich schattiert das gebogene Verdeck über dem hellen Kind.","The under-seat basket forms a single grey mass. Both wheel pairs retain their blue hubs.","Der Unterkorb bildet eine graue Masse. Beide Radpaare behalten ihre blauen Naben.","The basket seam and canopy stitching disappear.","Korbrandnaht und Verdecksteppung entfallen."),
 ("A rosy arch over a sage bundle distinguishes the stroller from the walking adult.","Ein rosa Bogen über einem salbeigrünen Bündel unterscheidet den Wagen vom gehenden Erwachsenen.","Only the large rear wheels keep hub washes. The front forks are bent blue strokes.","Nur die grossen Hinterräder behalten Nabenlasuren. Die vorderen Gabeln sind gebogene blaue Striche.","Hand and mitten details, jacket closure and the front wheel hubs disappear.","Hand- und Fäustlingdetails, Jackenverschluss und Vorderradnaben entfallen."),
 ("Two dark wheel sizes carry a rose canopy and a small green passenger.","Zwei dunkle Radgrössen tragen ein rosa Verdeck und einen kleinen grünen Fahrgast.","The rear legs, handle and front forks stay on the frame; each wheel pair retains its own pivot.","Hinterbeine, Griff und Vordergabeln bleiben am Gestell. Jedes Radpaar behält seine eigene Achse.","Wheel hubs, hood stitching and separate mittens disappear.","Radnaben, Verdecknähte und einzelne Fäustlinge entfallen.")]
board.CREATED="2026-12-01"
board.AUTHOR="Semio staffage aquarell modelling artist (Astra)"
for i,n in enumerate(S):
    k=WashStudy("👤️humans/parent-with-stroller",n,PAINT)
    portrait(k,i)
    pram(k,i)
    x=(.026,.05,.083,.13)[i]
    for view,ring in zip(ALL,([(-.18,-.925),(.018,-.92),(.29,-.924),(.19,-.922-x),(-.11,-.922-x*.75)],[(-.24,-.925),(.029,-.92),(.21,-.925),(.11,-.922-x),(-.16,-.922-x*.73)],[(.016,-.15),(.22,-.20),(.35,-.15),(.20,-.071),(.081,-.09)])):
        k.s.ground(view,"footfall","toe-r",ring)
    words=WORDS[i]
    d={"essence":text(*words[:2]),"proportions":text("The adult and stroller span 1.81 m in the pushing pose. The wheels measure 0.32 and 0.16 m across.","Erwachsener und Wagen messen in Schiebestellung zusammen 1,81 m. Die Räder haben Durchmesser von 0,32 und 0,16 m."),"simplified":text(*words[2:4]),"omitted":text(*words[4:])}
    v=dict(d,essence=text("The wheels turn on their axles while the canopy pivots on its bow. "+words[0],"Die Räder drehen sich um ihre Achsen, das Verdeck schwenkt an seinem Bogen. "+words[1]))
    k.write(d,v,text("Hand-painted stroller study with a rose canopy, unequal wheels and a small passenger.","Handgemalte Kinderwagenstudie mit rosa Verdeck, ungleich grossen Rädern und kleinem Fahrgast."))
