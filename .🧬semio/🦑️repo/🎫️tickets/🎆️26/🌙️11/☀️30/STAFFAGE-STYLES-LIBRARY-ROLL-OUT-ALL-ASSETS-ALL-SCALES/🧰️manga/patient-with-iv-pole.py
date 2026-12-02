"""💧 Elderly patient beside a five-castor infusion stand, in a split hospital gown and felt slippers."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())
SCALES=["50","100","200","500"]
AUTHOR="semio manga atelier (Astra)"
CREATED="2026-12-01"
NOTES=text("Hospital gown and infusion stand modelled for the slow walking rig.", "Patientenhemd und Infusionsständer für das langsame Gang-Rig modelliert.")
WORDS={
 "50":("Three pleats break the white robe; the bag, screen and five castors articulate the stand.","Drei Falten gliedern das weiße Hemd. Beutel, Display und fünf Rollen gliedern den Ständer."),
 "100":("Two deep folds, a band of silver hair and a single liquid level remain.","Zwei tiefe Falten, silberner Haarkranz und ein Flüssigkeitsspiegel bleiben."),
 "200":("A triangular cut marks each robe panel. Bag and pump read as bright plates on the black pole.","Ein dreieckiger Einschnitt zeichnet jede Hemdbahn. Beutel und Pumpe bilden helle Flächen am schwarzen Stab."),
 "500":("Two white gown panels, black slippers and a black pole with a white pump face.","Zwei weiße Hemdbahnen, schwarze Pantoffeln und ein schwarzer Stab mit weißer Pumpenfront."),
}
DECISIONS={s:{"essence":text(*w),"proportions":text("The hand reaches sideways to the stand. The split gown covers the knees.","Die Hand greift seitlich an den Ständer. Das geschlitzte Hemd reicht bis zum Knie."),"simplified":text(*w),"omitted":text("Printed dosage labels and manufacturer's lettering.","Gedruckte Dosisangaben und Herstelleraufschrift.")} for s,w in WORDS.items()}
VOLUME_DECISIONS=DECISIONS
YOKE={
 "50":[(-.006,1.153,0,.129,.163),(-.012,1.246,0,.138,.179),(-.008,1.349,0,.145,.197),(-.012,1.455,0,.136,.198),(-.008,1.523,0,.101,.144),(-.005,1.548,0,.073,.089)],
 "100":[(-.009,1.157,0,.128,.165),(-.012,1.28,0,.14,.183),(-.011,1.438,0,.142,.197),(-.006,1.542,0,.075,.092)],
 "200":[(-.008,1.156,0,.129,.165),(-.01,1.421,0,.143,.198),(-.005,1.544,0,.077,.093)],
 "500":[(-.007,1.155,0,.13,.166),(-.012,1.432,0,.143,.198),(-.005,1.544,0,.079,.095)]}
PANELS={
 "50":[(-.003,.564,.084,.144,.105),(.001,.593,.084,.147,.106),(.001,.717,.088,.131,.099),(-.001,.865,.081,.128,.094),(-.005,.982,.076,.121,.092)],
 "100":[(-.003,.563,.084,.145,.107),(.001,.698,.088,.135,.102),(-.004,.86,.081,.128,.095),(-.005,.981,.076,.122,.091)],
 "200":[(-.003,.56,.085,.146,.11),(.001,.766,.086,.129,.099),(-.005,.983,.076,.123,.093)],
 "500":[(-.004,.563,.086,.145,.113),(-.005,.988,.075,.125,.095)]}
HEAD={
 "50":[(.036,1.572,0,.037,.036),(.026,1.591,0,.065,.054),(.016,1.627,0,.083,.066),(.023,1.686,0,.088,.072),(.015,1.742,0,.08,.07),(.005,1.786,0,.049,.051)],
 "100":[(.035,1.573,0,.039,.037),(.019,1.616,0,.082,.065),(.021,1.697,0,.089,.073),(.005,1.785,0,.05,.05)],
 "200":[(.036,1.573,0,.04,.039),(.021,1.675,0,.091,.073),(.006,1.786,0,.051,.052)],
 "500":[(.036,1.574,0,.043,.039),(.019,1.681,0,.092,.074),(.005,1.786,0,.052,.054)]}
CUFF={
 "50":[(-.005,1.111,.195,.057,.058),(-.007,1.135,.194,.064,.061),(-.004,1.294,.196,.073,.063),(-.008,1.411,.19,.076,.065),(-.005,1.463,.183,.058,.055)],
 "100":[(-.004,1.107,.194,.06,.059),(-.005,1.303,.195,.073,.064),(-.005,1.458,.185,.061,.057)],
 "200":[(-.004,1.11,.195,.06,.059),(-.006,1.365,.194,.076,.066),(-.005,1.458,.183,.061,.057)],
 "500":[(-.005,1.106,.196,.063,.06),(-.005,1.452,.19,.072,.07)]}
WHEELS=[(.003,-.172),(.237,-.343),(.147,-.622),(-.147,-.622),(-.237,-.343)]
def figure(k,s):
    fine=s in ("50","100")
    rich=s=="50"
    def slab(id,bone,ink,axis,rows,mat,role="body"):
        z=(max(r[2]+r[4] for r in rows),max(r[0]+r[3] for r in rows),max(r[1] for r in rows))
        k.loft(id,bone,ink,axis,rows,e=3,z=z,role=role,material=mat)
    def taper(id,bone,ink,a,b,w,r,mat):
        k.cone(id,bone,ink,a,b,w,r,z=(max(a[2],b[2])+w,max(a[0],b[0])+w,max(a[1],b[1])+w),material=mat)
    slab("gown-yoke","torso","white","y",YOKE[s],"gown-cotton")
    slab("waist","lumbar","white","y",[(-.004,.932,0,.128,.169),(-.009,1.04,0,.14,.183),(-.01,1.22,0,.13,.167)],"gown-cotton")
    slab("seat","pelvis","white","y",[(-.005,.827,0,.119,.157),(-.006,.958,0,.13,.166)],"gown-cotton")
    slab("chin","head","white","y",HEAD[s],"skin")
    slab("neck","neck","white","y",[(.002,1.487,0,.066,.059),(.009,1.594,0,.054,.047)],"skin")
    slab("silver-crown","head","tone-light" if fine else "black","y",[(-.032,1.666,0,.054,.071),(-.009,1.727,0,.09,.081),(.001,1.769,0,.073,.065),(.002,1.8,0,.034,.038)] if fine else [(-.038,1.671,0,.055,.07),(-.008,1.742,0,.087,.08),(.001,1.8,0,.039,.04)],"hair")
    for suf,sg in (("l",1),("r",-1)):
        def part(id,bone,ink,axis,rows,mat):
            slab(id+"-"+suf,bone+"-"+suf,ink,axis,[(x,y,z*sg,r,t) for x,y,z,r,t in rows],mat)
        part("gown-skirt","thigh","white","y",PANELS[s],"gown-cotton")
        part("knee","thigh","white","y",[(.001,.499,.09,.068,.058),(.009,.584,.09,.081,.069),(.004,.744,.091,.088,.078)],"leg-skin")
        part("calf","shank","white","y",[(.006,.082,.089,.034,.034),(.003,.166,.089,.038,.039),(-.008,.335,.09,.058,.053),(-.006,.44,.09,.061,.052),(.005,.537,.09,.055,.052)] if fine else [(.006,.082,.089,.035,.035),(-.008,.346,.09,.061,.054),(.005,.537,.09,.056,.053)],"leg-skin")
        part("felt-slipper","foot","black","x",[(-.056,.038,.089,.037,.042),(.015,.051,.089,.051,.05),(.111,.043,.089,.043,.054),(.173,.031,.089,.03,.046)],"felt-slipper")
        part("slipper-toe","toe","black","x",[(.145,.032,.089,.031,.047),(.195,.033,.089,.033,.05),(.226,.024,.089,.019,.033)],"felt-slipper")
        part("sleeve","arm","white","y",CUFF[s],"gown-cotton")
        part("forearm","forearm","white","y",[(.003,.85,.219,.034,.034),(-.004,.999,.213,.044,.046),(-.006,1.109,.206,.051,.054),(.001,1.14,.205,.048,.045)],"skin")
        palm=[(.007,.686,.221,.028,.026),(.008,.757,.221,.041,.039),(.002,.867,.22,.031,.03)] if suf=="l" else [(.015,.747,.213,.035,.029),(.009,.791,.211,.047,.034),(.001,.855,.214,.038,.031)]
        part("hand","hand","white","y",palm,"skin")
        if s!="500":
            taper("sideburn-"+suf,"head","black",(-.036,1.722,.067*sg),(-.049,1.638,.069*sg),.018,.001,"hair")
            taper("robe-crease-"+suf,"thigh-"+suf,"tone-light",(.117,.908,.095*sg),(.132,.578,.132*sg),.014,.003,"gown-cotton")
        if fine:
            taper("lapel-"+suf,"torso","black",(.07,1.52,.07*sg),(.134,1.385,.004*sg),.009,.004,"gown-cotton")
            taper("brow-"+suf,"head","black",(.092,1.691,.043*sg),(.081,1.693,.065*sg),.009,.003,"skin")
            taper("slipper-piping-"+suf,"foot-"+suf,"white",(.05,.101,.121*sg),(.085,.075,.049*sg),.006,.003,"felt-slipper")
            if rich:
                taper("silver-lock-"+suf,"head","white",(-.015,1.765,.062*sg),(-.055,1.724,.071*sg),.008,.003,"hair")
                taper("cuff-seam-"+suf,"arm-"+suf,"black",(.044,1.135,.159*sg),(.028,1.127,.247*sg),.007,.003,"gown-cotton")
                taper("thumb-"+suf,"thumb-proximal-"+suf,"white",(.031,.828,.216*sg),(.061,.785,.21*sg),.014,.009,"skin")
    handrail=(.001,.788,-.203)
    taper("side-grip","iv-grip","black",handrail,(.001,.788,-.425),.014,.014,"chromed-steel")
    slab("pole","iv-pole","white" if rich else "black","y",[(0,-.165,-.421,.012,.012),(0,.801,-.421,.011,.011),(0,1.809,-.421,.009,.009)],"chromed-steel")
    for i,(x,z) in enumerate(WHEELS):
        taper("base-leg-"+str(i),"iv-pole","black",(0,-.137,-.421),(x,-.175,z),.015,.012,"chromed-steel")
        slab("caster-"+str(i),"iv-pole","black","z",[(x,-.185,z-.014,.026,.026),(x,-.185,z+.014,.026,.026)],"castor-polymer")
    slab("pump","iv-pole","white","y",[(.058,.936,-.421,.045,.064),(.058,.956,-.421,.052,.071),(.058,1.112,-.421,.05,.071),(.055,1.126,-.421,.045,.063)],"pump-housing")
    if s!="500":
        taper("hanger","iv-pole","black",(0,1.786,-.555),(0,1.786,-.284),.007,.007,"chromed-steel")
        slab("saline-bag","iv-pole","white","y",[(.002,1.575,-.314,.012,.021),(.002,1.61,-.314,.019,.054),(.002,1.746,-.314,.02,.058),(.002,1.781,-.314,.012,.027)],"saline")
        slab("screen","iv-pole","black","y",[(.112,1.031,-.424,.005,.046),(.112,1.088,-.424,.005,.046)],"pump-housing","texture")
    if fine:
        slab("fluid-level","iv-pole","tone-light","y",[(.011,1.611,-.314,.013,.047),(.011,1.69,-.314,.013,.054)],"saline","texture")
        taper("display-glint","iv-pole","white",(.118,1.043,-.446),(.118,1.076,-.407),.005,.003,"pump-housing")
        if rich:
            taper("drip-line","iv-pole","black",(.004,1.577,-.314),(.035,1.127,-.386),.003,.003,"saline")
            slab("control-key","iv-pole","black","y",[(.112,.977,-.42,.006,.012),(.112,1.001,-.42,.006,.012)],"pump-housing")
def draw(a,s):
    figure(Kit("patient-with-iv-pole",a,None),s)
    if s!="500":
        a.el("visible-eye","head",P([(.052,1.686),(.086,1.684),(.081,1.675),(.061,1.676)]),"black",role="texture",z=.102)
        if s=="50":
            a.el("crow-foot","head",P([(.032,1.678),(.053,1.68),(.039,1.674)]),"black",role="texture",z=.102)
def model(m,s):
    figure(Kit("patient-with-iv-pole",None,m),s)
