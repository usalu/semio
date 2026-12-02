"""🪜 Electrician with a D-rung ladder resting on the right shoulder and a white ridged helmet."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())
SCALES=["50","100","200","500"]
AUTHOR="semio manga atelier (Astra)"
CREATED="2026-12-01"
NOTES=text("The electrician and aluminium ladder were drawn on the shoulder-carry rig.", "Elektriker und Aluminiumleiter wurden auf dem Schultertrage-Rig gezeichnet.")
WORDS={
 "50":("White hard hat with raised crown ribs, black gloves, layered reflective vest and ten hollow rungs.","Weißer Schutzhelm mit erhabenen Rippen, schwarze Handschuhe, geschichtete Warnweste und zehn hohle Sprossen."),
 "100":("Two vest flashes and a helmet ridge frame the electrician between two black-edged rails.","Zwei Reflexbänder und ein Helmgrat fassen den Elektriker zwischen den dunkel geränderten Holmen ein."),
 "200":("The vest keeps a single bright stripe. Seven rungs and the white helmet carry the silhouette.","Ein heller Streifen bleibt auf der Weste. Sieben Sprossen und der weiße Helm tragen die Silhouette."),
 "500":("Two ink rails, five heavy rungs, solid boots and a white helmet brim.","Zwei Tuscheholme, fünf kräftige Sprossen, schwarze Stiefel und weißer Helmschirm."),
}
DECISIONS={k:{"essence":text(*v),"simplified":text(*v),"proportions":text("The top and bottom rails run across the right shoulder, with a clear 0.35 m opening.","Die Holme liegen an der rechten Schulter und lassen 0,35 m lichte Höhe frei."),"omitted":text("Lettering and manufacturer stamps.","Beschriftung und Herstellerstempel.")} for k,v in WORDS.items()}
VOLUME_DECISIONS=DECISIONS
VEST={
 "50":[(-.031,.941,0,.123,.155),(-.035,.989,0,.133,.163),(-.043,1.116,0,.122,.152),(-.037,1.296,0,.13,.165),(-.034,1.409,0,.133,.178),(-.035,1.478,0,.083,.162)],
 "100":[(-.032,.94,0,.126,.159),(-.04,1.116,0,.121,.153),(-.038,1.398,0,.132,.179),(-.034,1.477,0,.084,.162)],
 "200":[(-.033,.94,0,.128,.16),(-.039,1.134,0,.122,.154),(-.036,1.43,0,.126,.177),(-.033,1.478,0,.083,.158)],
 "500":[(-.035,.944,0,.132,.161),(-.035,1.41,0,.131,.178),(-.033,1.477,0,.083,.158)]}
HAT={
 "50":[(-.009,1.695,0,.125,.11),(-.012,1.71,0,.126,.111),(-.026,1.727,0,.103,.101),(-.027,1.77,0,.095,.094),(-.028,1.797,0,.074,.073),(-.028,1.81,0,.044,.035)],
 "100":[(-.012,1.695,0,.129,.11),(-.011,1.711,0,.127,.11),(-.027,1.747,0,.101,.1),(-.027,1.792,0,.075,.075),(-.028,1.81,0,.043,.036)],
 "200":[(-.009,1.697,0,.13,.113),(-.011,1.716,0,.124,.108),(-.028,1.781,0,.085,.081),(-.028,1.815,0,.043,.04)],
 "500":[(-.009,1.694,0,.132,.114),(-.017,1.723,0,.112,.104),(-.028,1.812,0,.053,.049)]}
PANTS={
 "50":[(-.004,.49,.089,.073,.065),(.001,.543,.089,.081,.068),(-.009,.677,.089,.09,.078),(-.014,.843,.089,.101,.081),(-.018,.961,.089,.106,.08)],
 "100":[(-.003,.491,.089,.074,.065),(-.006,.595,.089,.082,.073),(-.015,.816,.089,.1,.081),(-.017,.962,.089,.104,.081)],
 "200":[(-.003,.49,.089,.075,.066),(-.011,.685,.089,.09,.078),(-.017,.964,.089,.104,.082)],
 "500":[(-.004,.49,.089,.076,.067),(-.015,.955,.089,.104,.082)]}
JAW={
 "50":[(.009,1.561,0,.045,.045),(.006,1.593,0,.077,.068),(-.01,1.647,0,.092,.084),(-.02,1.71,0,.09,.087)],
 "100":[(.008,1.564,0,.045,.045),(-.007,1.628,0,.088,.08),(-.02,1.713,0,.091,.087)],
 "200":[(.009,1.565,0,.045,.047),(-.014,1.656,0,.091,.085),(-.019,1.711,0,.09,.086)],
 "500":[(.011,1.561,0,.048,.045),(-.019,1.696,0,.095,.087)]}
RUNGS={"50":[-1.29,-1.005,-.716,-.431,-.145,.145,.431,.716,1.005,1.29],"100":[-1.29,-1.005,-.718,-.431,-.144,.144,.431,.718,1.005,1.29],"200":[-1.275,-.852,-.422,0,.422,.852,1.275],"500":[-1.24,-.62,0,.62,1.24]}
def figure(k,scale):
    fine=scale in ("50","100")
    rich=scale=="50"
    def shape(id,bone,ink,axis,rows,mat,role="body"):
        z=(max(r[2]+r[4] for r in rows),max(r[0]+r[3] for r in rows),max(r[1] for r in rows))
        k.loft(id,bone,ink,axis,rows,e=4,z=z,role=role,material=mat)
    def line(id,bone,ink,a,b,w,r,mat):
        k.cone(id,bone,ink,a,b,w,r,material=mat,z=(max(a[2],b[2])+w,max(a[0],b[0])+w,max(a[1],b[1])+w))
    shape("open-vest","torso","white","y",VEST[scale],"hi-vis-polyester")
    shape("jaw","head","white","y",JAW[scale],"skin")
    shape("throat","neck","white","y",[(-.038,1.455,0,.062,.054),(-.014,1.601,0,.051,.047)],"skin")
    shape("hard-hat","head","white","y",HAT[scale],"hdpe-shell")
    shape("helmet-trim","head","black","y",[(-.01,1.688,0,.125,.107),(-.009,1.699,0,.13,.11)],"hdpe-shell")
    shape("clipped-hair","head","black","y",[(-.07,1.611,0,.03,.063),(-.044,1.65,0,.065,.082),(-.026,1.695,0,.086,.088)],"hair")
    shape("seat","pelvis","black" if scale=="500" else "tone-dark","y",[(-.018,.837,0,.105,.15),(-.024,.937,0,.117,.156),(-.027,1.003,0,.117,.15)],"cotton-clothing")
    for suffix,sign in (("l",1),("r",-1)):
        def part(id,bone,ink,axis,rows,mat):
            shape(id+"-"+suffix,bone+"-"+suffix,ink,axis,[(x,y,z*sign,r,t) for x,y,z,r,t in rows],mat)
        shade="black" if scale=="500" else "tone-dark"
        part("work-trouser","thigh",shade,"y",PANTS[scale],"cotton-clothing")
        part("calf","shank",shade,"y",[(.004,.165,.089,.061,.061),(-.008,.284,.089,.071,.065),(-.012,.413,.089,.08,.066),(-.004,.528,.089,.072,.064)] if fine else [(.004,.166,.089,.063,.06),(-.012,.386,.089,.079,.065),(-.004,.528,.089,.074,.064)],"cotton-clothing")
        part("safety-boot","foot","black","x",[(-.092,.07,.089,.068,.052),(-.027,.1,.089,.1,.06),(.065,.067,.089,.067,.064),(.15,.038,.089,.038,.06)],"leather-shoe")
        part("steel-toe","toe","black","x",[(.119,.04,.089,.04,.059),(.181,.042,.089,.042,.064),(.216,.032,.089,.03,.049)],"leather-shoe")
        part("work-sleeve","upper-arm","tone-light" if fine else "white","y",[(-.008,1.125,.19,.054,.054),(-.014,1.201,.192,.06,.062),(-.021,1.377,.19,.073,.067),(-.021,1.452,.18,.061,.061)] if fine else [(-.009,1.121,.192,.056,.055),(-.019,1.392,.19,.073,.067),(-.02,1.452,.18,.06,.06)],"tee-cotton")
        part("rolled-cuff","forearm","white","y",[(-.012,.864,.186,.047,.046),(-.006,.961,.188,.051,.049),(-.01,1.088,.19,.059,.054),(-.008,1.154,.19,.052,.054)] if fine else [(-.009,.861,.186,.046,.048),(-.009,1.084,.19,.06,.055),(-.009,1.152,.19,.051,.053)],"tee-cotton")
        part("gauntlet","hand","black","y",[(.004,.75,.188,.041,.039),(.004,.795,.186,.059,.04),(-.009,.859,.185,.049,.043),(-.011,.895,.185,.049,.044)],"glove")
        if scale!="500":
            line("temple-"+suffix,"head","black",(-.06,1.677,.072*sign),(-.065,1.607,.081*sign),.017,0,"hair")
            line("brow-"+suffix,"head","black",(.07,1.664,.052*sign),(.057,1.674,.078*sign),.009,.003,"skin")
        if fine:
            line("vest-opening-"+suffix,"torso","black",(.061,1.463,.086*sign),(.088,1.315,.025*sign),.011,.005,"hi-vis-polyester")
            line("hat-rib-"+suffix,"head","black",(-.068,1.793,.042*sign),(.039,1.777,.049*sign),.008,.002,"hdpe-shell")
            line("boot-lace-"+suffix,"foot-"+suffix,"white",(.045,.126,.14*sign),(.084,.106,.044*sign),.008,.003,"leather-shoe")
            if rich:
                line("glove-welt-"+suffix,"hand-"+suffix,"white",(.032,.855,.219*sign),(.036,.802,.222*sign),.006,.002,"glove")
                line("trouser-fold-"+suffix,"thigh-"+suffix,"black",(.055,.561,.135*sign),(.052,.524,.116*sign),.009,.001,"cotton-clothing")
    for index,y in enumerate((1.044,1.183) if fine else (1.107,)):
        if scale!="500":
            shape("reflective-band-"+str(index),"torso","tone-dark","y",[(-.039,y,0,.131,.162),(-.039,y+.024,0,.13,.162)],"retroreflective","texture")
    for label,y in (("low",.955),("high",1.33)):
        rows=[(-1.449,y,-.17,.014,.028),(-1.405,y,-.17,.014,.029),(1.397,y,-.17,.013,.029),(1.44,y,-.17,.013,.028)] if fine else [(-1.45,y,-.17,.015,.029),(1.44,y,-.17,.014,.029)]
        shape("rail-"+label,"ladder","white" if fine else "black","x",rows,"aluminium-rail")
        if fine:
            shape("rail-shadow-"+label,"ladder","black","x",[(-1.447,y-.01,-.146,.004,.006),(1.438,y-.01,-.146,.004,.006)],"aluminium-rail","texture")
        if rich:
            for foot,x in (("heel",-1.448),("nose",1.429)):
                shape(label+"-"+foot,"ladder","black","x",[(x,y,-.17,.016,.03),(x+.013,y,-.17,.016,.03)],"pvc-foot")
    for i,x in enumerate(RUNGS[scale]):
        shape("d-rung-"+str(i),"ladder","black" if not fine else "tone-dark","y",[(x,.96,-.17,.014,.017),(x,1.327,-.17,.014,.017)],"aluminium-rail")
        if rich:
            line("rung-glint-"+str(i),"ladder","white",(x+.009,.991,-.156),(x+.009,1.297,-.156),.003,.002,"aluminium-rail")
def draw(a,scale):
    figure(Kit("person-carrying-ladder",a,None),scale)
def model(m,scale):
    figure(Kit("person-carrying-ladder",None,m),scale)
