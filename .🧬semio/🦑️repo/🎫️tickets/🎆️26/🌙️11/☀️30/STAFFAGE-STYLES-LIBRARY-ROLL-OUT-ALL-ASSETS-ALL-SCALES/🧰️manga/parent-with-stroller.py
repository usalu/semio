"""🛞 Parent pushing a folding stroller with a scalloped rain hood, star hubs and a child in a quilted suit."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())
SCALES=["50","100","200","500"]
AUTHOR="semio manga atelier (Astra)"
CREATED="2026-12-01"
NOTES=text("The two figures, folding chassis and wheels are hand-modelled in the stroller's inclined bind pose.", "Beide Figuren, das Klappgestell und die Räder sind in der geneigten Bindepose des Kinderwagens von Hand modelliert.")
WORDS={
 "50":("A swept fringe, zip jacket and dark jeans above a folding pram with white star hubs and a pleated hood.","Seitlicher Pony, Reißverschlussjacke und dunkle Jeans über einem Klappwagen mit weißen Sternnaben und gefaltetem Verdeck."),
 "100":("Two canopy pleats, one hub ring and broad black chassis bars frame the child's face.","Zwei Falten im Verdeck, ein Nabenring und kräftige schwarze Rahmenstäbe fassen das Kindergesicht ein."),
 "200":("Single folded canopy, bright hub discs and black limbs below the seat.","Ein gefaltetes Verdeck, helle Nabenscheiben und schwarze Streben unter dem Sitz."),
 "500":("Four ink wheels under one canopy wedge, adult and infant still on their own joints.","Vier Tuscheräder unter einem Verdeckkeil, Erwachsene und Kind weiterhin an eigenen Gelenken."),
}
DECISIONS={s:{"essence":text(*w),"proportions":text("Large rear wheels under the handle; swivelling small wheels beneath the footwell.","Große Hinterräder unter dem Schieber und kleine Schwenkräder unter dem Fußraum."),"simplified":text(*w),"omitted":text("Brand names and printed fabric patterns.","Markennamen und aufgedruckte Stoffmuster.")} for s,w in WORDS.items()}
VOLUME_DECISIONS=DECISIONS
JACKET={
 "50":[(-.006,.076,0,.12,.166),(-.003,.104,0,.128,.173),(.002,.239,0,.118,.165),(.003,.394,0,.138,.189),(.002,.491,0,.125,.195),(-.005,.574,0,.084,.114)],
 "100":[(-.005,.075,0,.123,.167),(-.001,.223,0,.119,.168),(.003,.409,0,.138,.191),(.001,.49,0,.125,.193),(-.005,.575,0,.085,.115)],
 "200":[(-.005,.075,0,.124,.168),(.002,.308,0,.129,.179),(.002,.468,0,.13,.194),(-.005,.574,0,.087,.113)],
 "500":[(-.004,.073,0,.125,.17),(.002,.446,0,.136,.195),(-.005,.576,0,.087,.115)]}
HAIR={
 "50":[(-.057,.651,0,.048,.07),(-.031,.699,0,.086,.084),(-.014,.742,0,.095,.089),(-.028,.792,0,.077,.073),(-.046,.826,0,.037,.039)],
 "100":[(-.055,.65,0,.05,.07),(-.018,.727,0,.094,.089),(-.022,.778,0,.087,.081),(-.046,.829,0,.038,.038)],
 "200":[(-.052,.654,0,.053,.07),(-.019,.742,0,.096,.088),(-.045,.834,0,.037,.039)],
 "500":[(-.051,.657,0,.055,.073),(-.022,.752,0,.096,.09),(-.043,.835,0,.038,.04)]}
HOOD={
 "50":[(.05,-.439,0,.041,.19),(.084,-.385,0,.063,.193),(.146,-.328,0,.079,.197),(.227,-.291,0,.078,.199),(.302,-.281,0,.069,.195),(.343,-.293,0,.027,.194)],
 "100":[(.051,-.439,0,.043,.19),(.11,-.361,0,.071,.195),(.213,-.297,0,.082,.199),(.303,-.282,0,.067,.196),(.344,-.294,0,.026,.194)],
 "200":[(.052,-.438,0,.043,.19),(.151,-.327,0,.083,.197),(.272,-.283,0,.071,.197),(.344,-.295,0,.028,.194)],
 "500":[(.05,-.439,0,.045,.19),(.169,-.317,0,.082,.198),(.342,-.289,0,.038,.194)]}
SEAT={
 "50":[(-.101,-.794,0,.079,.173),(-.056,-.745,0,.105,.177),(.046,-.748,0,.081,.177),(.124,-.85,0,.08,.173),(.157,-1.015,0,.043,.164)],
 "100":[(-.102,-.794,0,.08,.173),(-.025,-.738,0,.099,.177),(.109,-.823,0,.084,.174),(.157,-1.016,0,.042,.163)],
 "200":[(-.101,-.797,0,.083,.175),(.028,-.748,0,.083,.176),(.156,-1.015,0,.045,.165)],
 "500":[(-.102,-.795,0,.083,.175),(.042,-.752,0,.084,.176),(.158,-1.015,0,.045,.166)]}
def figure(k,s):
    fine=s in ("50","100")
    rich=s=="50"
    lift=k.lift[1]
    def loft(id,bone,ink,axis,rows,mat,role="body",exp=3):
        q=[(x,y+lift,z,r,t) for x,y,z,r,t in rows]
        depth=(max(z+(0 if axis=="z" else t) for x,y,z,r,t in q),max(x+(0 if axis=="x" else r) for x,y,z,r,t in q),max(y+(0 if axis=="y" else t) for x,y,z,r,t in q))
        k.loft(id,bone,ink,axis,q,e=exp,z=depth,material=mat,role=role)
    def line(id,bone,ink,a,b,w,r,mat):
        x,y,z=a; xx,yy,zz=b
        k.cone(id,bone,ink,(x,y+lift,z),(xx,yy+lift,zz),w,r,z=(max(z,zz)+w,max(x,xx)+w,max(y,yy)+lift+w),material=mat)
    loft("zip-jacket","torso","white","y",JACKET[s],"winter-jacket")
    loft("jacket-hem","pelvis","black","y",[(.001,-.088,0,.104,.146),(.001,.073,0,.124,.166),(-.004,.104,0,.122,.167)],"denim")
    loft("throat","neck","white","y",[(-.012,.525,0,.06,.056),(-.019,.658,0,.049,.048)],"skin")
    loft("parent-face","head","white","y",[(.022,.552,0,.032,.035),(.009,.584,0,.067,.06),(-.002,.671,0,.095,.079),(-.015,.756,0,.081,.075)],"skin")
    loft("tousled-hair","head","black","y",HAIR[s],"hair")
    loft("child-suit","child","white","y",[(.033,-.805,0,.058,.081),(.046,-.737,0,.076,.098),(.082,-.619,0,.079,.097),(.121,-.511,0,.067,.08)],"snowsuit")
    loft("child-collar","child-neck","black","y",[(.112,-.531,0,.046,.048),(.151,-.454,0,.047,.046)],"snowsuit")
    loft("child-face","child-head","white","y",[(.169,-.504,0,.05,.045),(.191,-.458,0,.076,.061),(.199,-.392,0,.076,.067),(.204,-.347,0,.048,.051)],"skin")
    loft("child-cap","child-head","black","y",[(.175,-.421,0,.067,.064),(.192,-.387,0,.079,.072),(.198,-.341,0,.052,.054)],"hair")
    loft("hood","stroller-hood","tone-light" if s!="500" else "white","x",HOOD[s],"stroller-textile")
    loft("seat-pan","stroller","black","x",SEAT[s],"stroller-textile")
    loft("seat-back","stroller","black","y",[(-.052,-.761,0,.059,.172),(.001,-.612,0,.043,.176),(.057,-.386,0,.032,.173)],"stroller-textile")
    loft("basket","stroller","white","y",[(.067,-1.222,0,.14,.164),(.071,-1.176,0,.177,.182),(.076,-1.051,0,.196,.185)],"stroller-textile")
    line("push-handle","stroller","black",(0,-.186,-.22),(0,-.186,.22),.021,.021,"rubber")
    for suf,sg in (("l",1),("r",-1)):
        def part(id,bone,ink,axis,rows,mat):
            loft(id+"-"+suf,bone+"-"+suf,ink,axis,[(x,y,z*sg,r,t) for x,y,z,r,t in rows],mat)
        def stay(id,bone,a,b,w,ink="black",mat="aluminium"):
            line(id+"-"+suf,bone,ink,(a[0],a[1],a[2]*sg),(b[0],b[1],b[2]*sg),w,w,mat)
        part("upper-sleeve","upper-arm","white","y",[(.001,.135,.178,.057,.051),(-.003,.298,.179,.066,.059),(-.001,.439,.18,.073,.067),(-.002,.503,.171,.057,.052)],"winter-jacket")
        part("lower-sleeve","forearm","white","y",[(.001,-.118,.179,.041,.041),(.002,.004,.18,.049,.047),(.001,.171,.18,.057,.054)],"winter-jacket")
        part("gripping-hand","hand","white","y",[(.016,-.228,.182,.027,.032),(.011,-.173,.182,.041,.038),(0,-.105,.18,.032,.032)],"skin")
        ink="black" if s=="500" else "tone-dark"
        part("upper-jean","thigh",ink,"y",[(.002,-.451,.092,.068,.063),(-.007,-.271,.092,.085,.076),(-.009,-.071,.092,.1,.081),(-.002,.041,.092,.092,.079)],"denim")
        part("lower-jean","shank",ink,"y",[(.001,-.855,.092,.05,.046),(-.011,-.661,.092,.064,.057),(.002,-.411,.092,.068,.064)],"denim")
        part("shoe","foot","black","x",[(-.079,-.876,.092,.049,.042),(.009,-.871,.092,.054,.052),(.131,-.886,.092,.039,.052)],"leather-shoe")
        part("shoe-toe","toe","black","x",[(.102,-.887,.092,.037,.052),(.173,-.889,.092,.035,.05),(.216,-.897,.092,.026,.033)],"leather-shoe")
        part("padded-arm","child-upper-arm","white","y",[(.135,-.644,.116,.038,.032),(.133,-.574,.106,.043,.038),(.129,-.523,.095,.043,.039)],"snowsuit")
        part("little-forearm","child-forearm","white","x",[(.121,-.636,.114,.035,.034),(.182,-.677,.096,.035,.032),(.222,-.7,.089,.028,.03)],"snowsuit")
        part("mitten","child-hand","black","x",[(.208,-.695,.091,.029,.026),(.243,-.722,.075,.031,.026)],"snowsuit")
        part("child-thigh","child-thigh","white","x",[(.038,-.74,.049,.052,.046),(.134,-.789,.055,.047,.044),(.212,-.829,.06,.039,.04)],"snowsuit")
        part("child-shin","child-shin","white","y",[(.2,-.972,.061,.031,.033),(.202,-.882,.06,.042,.042),(.199,-.817,.06,.038,.04)],"snowsuit")
        part("child-boot","child-foot","black","x",[(.182,-.974,.061,.03,.034),(.218,-.987,.061,.042,.038),(.274,-1.024,.061,.023,.033)],"rubber")
        for bone,x,y,z,r,half in (("wheel-rear",-.178,-1.054,.277,.158,.027),("wheel-front",.233,-1.383,.215,.079,.017)):
            def disc(id,ink,rad,lo,hi,mat):
                loft(id+"-"+bone+"-"+suf,bone,ink,"z",[(x,y,min(lo*sg,hi*sg),rad,rad),(x,y,max(lo*sg,hi*sg),rad,rad)],mat,exp=2)
            disc("tyre","black",r,z-half,z+half,"rubber")
            if s!="500":
                disc("hub","white",r*(.58 if fine else .33),z+half-.001,z+half+.001,"aluminium")
            if fine:
                disc("axle","black",r*.16,z+half+.001,z+half+.002,"aluminium")
                if rich:
                    for i,(dx,dy) in enumerate(((.042,.002),(-.018,.038),(-.026,-.036))):
                        factor=1 if bone=="wheel-rear" else .48
                        stay("spoke-"+bone+str(i),bone,(x,y,z+half+.003),(x+dx*factor,y+dy*factor,z+half+.003),.005*factor)
        stay("handle-arm","stroller",(0,-.185,.202),(.068,-.801,.246),.014)
        stay("rear-leg","stroller",(.068,-.801,.246),(-.178,-1.053,.255),.013)
        stay("front-leg","stroller",(.068,-.8,.246),(.333,-1.229,.214),.015)
        stay("swivel-fork","stroller",(.333,-1.229,.214),(.233,-1.383,.214),.016)
        if s!="500":
            stay("hood-lip","stroller-hood",(.054,-.447,.191),(.342,-.294,.194),.011)
            line("parent-fringe-"+suf,"head","black",(.019,.739,.064*sg),(.069,.648,.069*sg),.018,.001,"hair")
        if fine:
            stay("hood-crease","stroller-hood",(.056,-.441,.193),(.214,-.239,.193),.007,"black","stroller-textile")
            stay("sleeve-cuff","forearm-"+suf,(.035,-.09,.153),(.035,-.095,.206),.006,"black","winter-jacket")
            if rich:
                stay("hood-second-crease","stroller-hood",(.056,-.443,.192),(.13,-.275,.194),.005,"black","stroller-textile")
                line("child-lash-"+suf,"child-head","black",(.264,-.43,.04*sg),(.254,-.425,.059*sg),.007,.003,"skin")
        if fine:
            line("adult-eye-"+suf,"head","black",(.083,.661,.043*sg),(.07,.667,.064*sg),.008,.003,"skin")
    if fine:
        line("zipper","torso","black",(.112,.13,0),(.137,.461,0),.007,.005,"winter-jacket")
        line("hood-stay","stroller-hood","black",(.335,-.296,-.192),(.335,-.296,.192),.009,.009,"aluminium")
        if rich:
            line("zip-pull","torso","black",(.137,.45,0),(.142,.424,.014),.008,.004,"winter-jacket")
            line("hair-highlight","head","white",(-.06,.788,.059),(.017,.765,.077),.007,.001,"hair")
def draw(a,s):
    figure(Kit("parent-with-stroller",a,None),s)
    if s!="500":
        h=a.lift[1]
        a.el("visible-eye","head",P([(.042,.666+h),(.083,.665+h),(.068,.654+h)]),"black",role="texture",z=.103)
def model(m,s):
    figure(Kit("parent-with-stroller",None,m),s)
