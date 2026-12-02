"""🩺 Manga ward nurse in a split-neck scrub tunic, cropped trousers, clogs and pinned-up hair."""
import os
import sys

exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())
AUTHOR = "semio manga atelier (Astra)"
CREATED = "2026-12-01"
SCALES = ["50","100","200","500"]
NOTES = text("Hand-modelled for the ward nurse's walking rig.", "Von Hand für das Gang-Rig der Pflegekraft modelliert.")
DETAILS = {
    "50": ("Crossed neckline, breast pocket with two pens, split tunic hem, white socks, raised clog straps and separate locks.", "Gekreuzter Ausschnitt, Brusttasche mit zwei Stiften, geschlitzter Saum, weiße Strümpfe, Clogriemen und einzelne Strähnen."),
    "100": ("One pocket pen and a broad V collar; three shapes carry each clog.", "Ein Taschenstift und breiter V-Kragen. Drei Formen bilden jeden Clog."),
    "200": ("A broad collar mark, black tied hair and dark trouser legs.", "Breites Kragenzeichen, schwarzer Haarknoten und dunkle Hosenbeine."),
    "500": ("White tunic and hands, solid dark trousers and a three-point black hair silhouette.", "Weißer Kasack und Hände, schwarze Hose und dreizackige Haarform."),
}
DECISIONS = {k: {"essence": text(*v), "proportions": text("Hip-length tunic; loose short sleeves end above the elbow.", "Hüftlanger Kasack mit weiten Ärmeln bis oberhalb des Ellbogens."), "simplified": text(*v), "omitted": text("Printed text and stitching.", "Aufdruck und Nähte.")} for k,v in DETAILS.items()}
VOLUME_DECISIONS = DECISIONS

# The four independently placed section lists run from the hem to the shoulders.
TUNIC = {
 "50":[(-.012,.929,0,.135,.158),(-.012,.954,0,.137,.16),(-.005,1.083,0,.122,.147),(-.003,1.258,0,.113,.155),(.005,1.389,0,.122,.177),(.002,1.471,0,.102,.164),(-.001,1.508,0,.066,.094)],
 "100":[(-.011,.928,0,.137,.159),(-.007,1.107,0,.122,.15),(.002,1.373,0,.123,.177),(.001,1.47,0,.103,.16),(0,1.511,0,.066,.096)],
 "200":[(-.01,.929,0,.137,.158),(-.004,1.14,0,.117,.15),(.002,1.428,0,.122,.177),(0,1.508,0,.066,.097)],
 "500":[(-.009,.926,0,.137,.16),(.001,1.411,0,.12,.176),(0,1.509,0,.072,.097)],
}
FACE = {
 "50":[(.049,1.571,0,.029,.035),(.028,1.595,0,.071,.061),(.022,1.645,0,.089,.078),(.014,1.703,0,.098,.085),(.011,1.746,0,.075,.069)],
 "100":[(.047,1.57,0,.033,.036),(.026,1.619,0,.083,.073),(.013,1.704,0,.097,.085),(.01,1.746,0,.074,.068)],
 "200":[(.044,1.572,0,.035,.038),(.018,1.665,0,.098,.085),(.011,1.741,0,.078,.073)],
 "500":[(.048,1.572,0,.032,.037),(.017,1.69,0,.098,.085),(.01,1.744,0,.076,.07)],
}
HAIR = {
 "50":[(-.027,1.668,0,.067,.078),(-.006,1.722,0,.1,.091),(-.014,1.765,0,.081,.077),(-.026,1.791,0,.041,.045)],
 "100":[(-.029,1.673,0,.068,.077),(-.005,1.733,0,.101,.091),(-.021,1.784,0,.047,.051)],
 "200":[(-.033,1.669,0,.065,.076),(-.007,1.738,0,.099,.09),(-.023,1.79,0,.045,.045)],
 "500":[(-.031,1.679,0,.071,.081),(-.01,1.742,0,.1,.09),(-.023,1.79,0,.044,.042)],
}
SLEEVE = {
 "50":[(-.003,1.241,.203,.065,.05),(-.004,1.258,.203,.067,.051),(.001,1.391,.198,.071,.059),(.003,1.459,.185,.054,.049)],
 "100":[(-.002,1.24,.203,.068,.05),(.002,1.398,.198,.072,.059),(.001,1.457,.185,.054,.049)],
 "200":[(-.002,1.241,.203,.066,.052),(.002,1.404,.198,.071,.059),(0,1.458,.185,.052,.049)],
 "500":[(0,1.24,.205,.065,.053),(.001,1.441,.201,.068,.057)],
}
THIGH = {
 "50":[(.002,.502,.089,.065,.065),(.007,.568,.089,.073,.069),(.004,.746,.091,.092,.078),(-.011,.921,.089,.112,.084),(-.006,.975,.086,.092,.079)],
 "100":[(.001,.504,.09,.067,.065),(.007,.603,.089,.078,.073),(-.009,.918,.089,.115,.084),(-.005,.974,.086,.093,.078)],
 "200":[(.002,.502,.089,.067,.066),(-.009,.906,.09,.113,.083),(-.005,.976,.086,.09,.08)],
 "500":[(.002,.504,.089,.067,.065),(-.009,.956,.089,.109,.083)],
}
SHANK = {
 "50":[(.003,.128,.09,.052,.051),(.003,.152,.09,.056,.055),(-.006,.317,.09,.069,.059),(-.012,.404,.089,.073,.061),(.002,.534,.089,.064,.065)],
 "100":[(.002,.129,.09,.053,.051),(-.005,.287,.09,.065,.058),(-.01,.407,.089,.073,.062),(.001,.534,.089,.065,.065)],
 "200":[(.003,.127,.09,.055,.052),(-.011,.395,.089,.073,.062),(.002,.536,.089,.065,.065)],
 "500":[(.004,.112,.09,.054,.05),(-.009,.397,.09,.072,.061),(.002,.535,.089,.066,.066)],
}
CLOG = {
 "50":[(-.079,.054,.09,.05,.043),(-.043,.061,.09,.06,.055),(.036,.065,.09,.063,.056),(.124,.043,.09,.041,.056),(.181,.032,.09,.03,.046)],
 "100":[(-.078,.054,.09,.052,.045),(.015,.065,.09,.063,.055),(.123,.044,.09,.042,.056),(.18,.032,.09,.03,.046)],
 "200":[(-.078,.054,.09,.052,.045),(.021,.065,.09,.063,.055),(.18,.031,.09,.029,.046)],
 "500":[(-.077,.055,.09,.054,.047),(.028,.062,.09,.06,.057),(.18,.032,.09,.03,.046)],
}

def figure(k,scale):
    fine = scale in ("50","100")
    rich = scale == "50"
    mid = scale == "200"
    def loft(id,bone,ink,axis,rows,mat,role="body"):
        z=(max(r[2]+r[4] for r in rows),max(r[0]+r[3] for r in rows),max(r[1] for r in rows))
        k.loft(id,bone,ink,axis,rows,e=3,z=z,role=role,material=mat)
    def mark(id,bone,ink,start,end,base,tip,mat):
        k.cone(id,bone,ink,start,end,base,tip,material=mat,z=(max(start[2],end[2])+base,max(start[0],end[0])+base,max(start[1],end[1])+base))
    loft("scrub-tunic","torso","white","y",TUNIC[scale],"scrub-twill")
    loft("chin","head","white","y",FACE[scale],"skin")
    loft("swept-fringe","head","black","y",HAIR[scale],"hair")
    loft("pinned-knot","head","black","y",[(-.103,1.708,0,.035,.033),(-.115,1.749,0,.034,.051),(-.096,1.789,0,.026,.035)],"hair")
    loft("nape","neck","white","y",[(.001,1.47,0,.061,.056),(.008,1.608,0,.048,.045)],"skin")
    marks=[((-.013,1.77,.013),(-.044,1.804,.023),.03),((.039,1.739,.025),(.097,1.684,.05),.025),((.033,1.744,-.02),(.093,1.671,-.049),.028)]
    if fine:marks.extend([((-.056,1.732,.064),(-.066,1.658,.077),.016),((.022,1.747,.067),(.072,1.674,.071),.016),((.018,1.746,-.064),(.064,1.683,-.078),.016)])
    if rich:marks.extend([((-.056,1.754,-.072),(-.079,1.671,-.071),.014),((-.046,1.743,.07),(-.035,1.666,.085),.012),((.054,1.739,-.051),(.099,1.704,-.012),.013)])
    for i,(a,b,r) in enumerate(marks):mark(f"lock-{i}","head","black",a,b,r,0,"hair")
    for suffix,sign in (("l",1),("r",-1)):
        def part(id,bone,ink,axis,rows,mat,role="body"):
            loft(id+"-"+suffix,bone+"-"+suffix,ink,axis,[(x,y,z*sign,r,t) for x,y,z,r,t in rows],mat,role)
        part("sleeve","arm","white","y",SLEEVE[scale],"scrub-twill")
        part("upper-arm","arm","white","y",[(.002,1.11,.204,.039,.037),(.001,1.192,.203,.047,.045),(0,1.26,.202,.052,.046)],"skin")
        part("bare-forearm","forearm","white","y",[(.002,.846,.22,.031,.028),(.007,.992,.215,.04,.034),(.003,1.09,.205,.049,.043),(0,1.133,.203,.037,.036)] if fine else [(.003,.84,.221,.031,.028),(.002,1.081,.206,.047,.04),(.002,1.134,.203,.037,.036)],"skin")
        palm = [(.008,.711,.221,.03,.02),(.005,.759,.221,.045,.026),(.001,.843,.221,.038,.028),(.001,.868,.221,.03,.026)] if fine else [(.009,.711,.221,.031,.022),(.005,.775,.221,.045,.028),(.001,.866,.221,.03,.026)]
        if suffix == "r":
            palm = [(.014,.76,.223,.034,.024),(.005,.793,.221,.044,.028),(.001,.865,.221,.031,.026)]
        part("palm","hand","white","y",palm,"skin")
        ink="tone-dark" if scale!="500" else "black"
        part("trousers","thigh",ink,"y",THIGH[scale],"scrub-trouser")
        part("trouser-calf","shank",ink,"y",SHANK[scale],"scrub-trouser")
        part("compression-sock","shank","white","y",[(.002,.078,.09,.04,.037),(.001,.143,.09,.049,.044)],"compression-sock")
        part("clog","foot","black","x",CLOG[scale],"clog-eva")
        part("clog-toe","toe","black","x",[(.152,.032,.09,.032,.05),(.195,.033,.09,.033,.056),(.234,.025,.09,.019,.032)],"clog-eva")
        if fine or mid:
            mark("collar-"+suffix,"torso","black",(.078,1.48,.064*sign),(.117,1.37,0),.012 if fine else .015,.011,"scrub-twill")
            mark("lash-"+suffix,"head","black",(.103,1.667,.046*sign),(.089,1.68,.072*sign),.01,.003,"skin")
        if fine:
            mark("sleeve-hem-"+suffix,"arm-"+suffix,"black",(.053,1.25,sign*.172),(.042,1.245,sign*.238),.009,.005,"scrub-twill")
            mark("thumb-"+suffix,"thumb-metacarpal-"+suffix,"white",(.031,.834,sign*.217),(.067,.782,sign*.222),.018,.012,"skin")
            mark("clog-strap-"+suffix,"foot-"+suffix,"white",(.026,.12,.138*sign),(.065,.107,.041*sign),.009,.006,"clog-eva")
            mark("knee-fold-"+suffix,"shank-"+suffix,"black",(.055,.514,.118*sign),(.046,.481,.141*sign),.012,.001,"scrub-trouser")
            if rich:
                for finger,length in [("index",.037),("middle",.043),("ring",.038),("little",.029)]:
                    bone=finger+"-proximal-"+suffix
                    k.limb(finger+"-"+suffix,bone,"white",[(0,0,0,.01,.009),(length,0,0,.008,.007)],z=(.245*sign,.051,.77),material="skin")
                mark("eye-glint-"+suffix,"head","white",(.102,1.674,.049*sign),(.105,1.676,.05*sign),.003,.002,"skin")
    if fine:
        loft("patch-pocket","torso","tone-light","y",[(.11,1.278,.08,.009,.031),(.119,1.294,.08,.009,.043),(.122,1.363,.08,.009,.044)],"scrub-twill","detail")
        mark("pen-clip","torso","black",(.127,1.389,.074),(.13,1.343,.077),.006,.004,"scrub-twill")
        if rich:
            mark("second-pen","torso","black",(.126,1.378,.095),(.13,1.345,.095),.005,.004,"scrub-twill")
            mark("pocket-seam","torso","black",(.13,1.358,.043),(.129,1.356,.119),.004,.003,"scrub-twill")
            mark("hair-gloss","head","white",(-.018,1.771,.061),(.04,1.749,.072),.008,.001,"hair")
            mark("nose","head","white",(.099,1.66,0),(.126,1.638,0),.015,.002,"skin")

def draw(a,scale):
    figure(Kit("nurse-walking",a,None),scale)

    if scale != "500":
        contour = [(0.046,1.677),(0.081,1.68),(0.088,1.669),(0.074,1.656),(0.064,1.664)] if scale=="50" else [(0.047,1.677),(0.087,1.677),(0.075,1.657)]
        a.el("visible-lash","head",P(contour),"black",role="texture",z=.105)
        if scale=="50":
            a.el("eye-spark","head",P([(0.072,1.673),(0.078,1.673),(0.075,1.668)]),"white",role="texture",z=.107)
            a.el("lower-lip","head",P([(0.08,1.609),(0.098,1.612),(0.087,1.606)]),"black",role="texture",z=.1)

def model(m,scale):
    figure(Kit("nurse-walking",None,m),scale)
