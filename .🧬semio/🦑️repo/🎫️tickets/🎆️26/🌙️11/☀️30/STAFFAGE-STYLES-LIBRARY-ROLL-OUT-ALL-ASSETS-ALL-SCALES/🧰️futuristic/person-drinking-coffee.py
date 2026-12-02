"""☕ A commuter cups a hot drink in an insulated luminous tumbler."""
from repo_figure import figure
from bench_c import box,octa
f=figure("👤️humans/person-drinking-coffee")
f.mats={s:"wool-jacket" for s in ("hull","hull-deep","hull-lift","cyan","glow","holo","visor","magenta")}
f.bone_mat={b["id"]:("paper-cup" if b["id"]=="cup" else "corduroy" if b["id"].startswith(("pelvis","thigh","shank")) else "suede-sneaker" if b["id"].startswith(("foot","toe")) else "wool-jacket") for b in f.asset["rig"]["bones"]}
def commuter(d,lapel,hip,hood,neck,arms,legs,glove,boot,toe):
    for name,color,shape,width in [("torso","hull",lapel,.182),("pelvis","hull-deep",hip,.157),("head","hull",hood,.076),("neck","hull-deep",neck,.054)]:
        d.plate(name,name,color,shape,-width,width,role="body")
    for s in "lr":
        for name,shade,profile,flat in [("arm","hull",arms[0],.99),("forearm","hull-deep",arms[1],.93),("thigh","hull",legs[0],.9),("shank","hull-deep",legs[1],.83)]:
            bone=name+"-"+s
            d.tube(bone,bone,shade,profile,ls=flat,role="body")
        bone="hand-"+s
        d.plate(bone,bone,"hull-lift" if d.scale<200 else "hull",glove,-.035,.035,role="body")
        bone="foot-"+s
        d.plate(bone,bone,"hull-deep",f.sag(bone,boot),-.043,.043,role="body")
        if toe:
            bone="toe-"+s
            d.plate(bone,bone,"hull",toe,-.042,.042,role="body")

def fingers(d,profiles,thickness):
    for s in "lr":
        for name,segments in profiles:
            for segment,length in segments:
                n=name+"-"+segment+"-"+s
                w=thickness*(.75 if segment=="distal" else 1)
                d.plate(n,n,"hull-deep",[(0,-w),(length-.003,-w),(length,w*.2),(length-.003,w),(0,w)],-w,w,role="body")
def insulate(d,tiers):
    for name,swatch,x0,x1,r1,r2 in tiers:
        d.tube("cup",name,swatch,[(x0,r1),(x1,r2)],role="body",mat="coffee" if name=="surface" else "cardboard-sleeve" if name=="sleeve" else "paper-cup")
def notes(d,en,de,omit,omitted):
    d.decide(essence=(en,de),proportions=("The short hot cup is held close to the visor; the long coat narrows behind the knees.","Der kurze Heißbecher liegt dicht am Visier. Der lange Mantel verjüngt sich hinter den Knien."),simplified=("The tilted vessel, grip, forearm and face remain independently articulated.","Gefäß, Griff, Unterarm und Gesicht bleiben getrennt beweglich."),omitted=(omit,omitted))

d=f.at(50)
commuter(d,[(-.264,-.079),(-.203,-.141),(.179,-.147),(.3,-.08),(.284,.069),(.205,.125),(-.177,.124),(-.268,.065)],box(-.099,-.093,.086,.117,.034),[(-.074,-.039),(-.035,-.095),(.089,-.1),(.153,-.046),(.151,.049),(.082,.092),(-.042,.089)],box(-.039,-.067,.111,.044,.019),([(-.025,.046),(.045,.054),(.34,.041)],[(-.021,.044),(.082,.05),(.249,.037)]),([(-.023,.085),(.078,.095),(.444,.067)],[(-.022,.066),(.084,.076),(.425,.047)]),box(-.008,-.041,.103,.044,.018),[(-.063,0),(.154,0),(.165,.025),(.101,.071),(.006,.093),(-.058,.064)],box(-.004,0,.063,.045,.009))
fingers(d,[("thumb",[("metacarpal",.034),("proximal",.032),("distal",.024)]),("index",[("proximal",.038),("middle",.022),("distal",.018)]),("middle",[("proximal",.04),("middle",.025),("distal",.019)]),("ring",[("proximal",.038),("middle",.024),("distal",.018)]),("little",[("proximal",.03),("middle",.019),("distal",.016)])],.007)
insulate(d,[("foot","hull-deep",0,.014,.028,.03),("flask","hull",.014,.104,.03,.046),("sleeve","hull-lift",.028,.081,.036,.044),("heat-band","cyan",.068,.081,.045,.046),("lip","hull-deep",.103,.114,.048,.048),("surface","magenta",.114,.117,.04,.04)])
d.plate("head","visor-band","cyan",[(-.002,-.099),(.084,-.103),(.092,-.069),(.022,-.047)],-.079,.079)
d.plate("torso","funnel-collar","hull-lift",[(.165,-.149),(.258,-.123),(.308,-.046),(.289,.068),(.231,.1),(.211,.045),(.219,-.049)],-.17,.17)
d.plate("torso","lapel-seam","cyan",[(.03,-.138),(.175,-.144),(.171,-.123),(.045,-.116)],-.186,.186)
for s in "lr":
 d.bar("forearm-"+s,"thermal-cuff-"+s,"hull-lift",octa(0,0,.051,.046),.153,.219)
text=("An insulated tumbler with a cyan heat band tips towards the commuter's narrow visor.","Ein isolierter Becher mit cyanfarbenem Wärmeband kippt zum schmalen Visier der pendelnden Person.")
notes(d,*text,"Fabric weave and the printed label.","Stoffgewebe und gedrucktes Etikett.")

d=f.at(100)
commuter(d,box(-.261,-.144,.297,.127,.069),box(-.102,-.094,.088,.117,.04),box(-.074,-.098,.154,.093,.05),box(-.041,-.068,.112,.043,.023),([(-.026,.052),(.334,.042)],[(-.025,.049),(.249,.036)]),([(-.025,.092),(.444,.068)],[(-.024,.075),(.429,.049)]),box(-.009,-.043,.105,.044,.021),[(-.062,0),(.155,0),(.164,.026),(.084,.076),(-.003,.094),(-.058,.061)],box(-.005,0,.061,.045,.012))
fingers(d,[("thumb",[("metacarpal",.034),("proximal",.032),("distal",.024)]),("index",[("proximal",.038),("middle",.022),("distal",.018)]),("middle",[("proximal",.041),("distal",.019)]),("ring",[("proximal",.039),("distal",.018)]),("little",[("proximal",.031),("distal",.016)])],.009)
insulate(d,[("cup-shell","hull",0,.108,.029,.045),("sleeve","hull-lift",.026,.083,.037,.045),("heat-band","cyan",.074,.095,.045,.047),("surface","hull-deep",.108,.115,.046,.044)])
d.plate("head","visor-band","cyan",[(.001,-.097),(.087,-.098),(.1,-.068),(.031,-.04)],-.08,.08)
d.plate("torso","collar","hull-lift",[(.171,-.147),(.263,-.12),(.302,-.039),(.274,.085),(.216,.084),(.225,-.031)],-.17,.17)
notes(d,"A faceted cup with a light ring against the high collar of the coat.","Ein facettierter Becher mit Leuchtring vor dem hohen Mantelkragen.","Separate sole and heat readout.","Separate Sohle und Wärmeanzeige.")

d=f.at(200)
commuter(d,box(-.26,-.144,.298,.128,.081),box(-.099,-.092,.087,.119,.047),box(-.074,-.098,.154,.094,.06),box(-.039,-.066,.113,.044,.03),([(-.024,.052),(.338,.042)],[(-.023,.049),(.25,.039)]),([(-.024,.093),(.443,.068)],[(-.023,.074),(.428,.048)]),box(-.008,-.044,.12,.044,.029),[(-.062,0),(.154,0),(.166,.023),(.083,.075),(-.01,.094),(-.06,.062)],box(-.004,0,.061,.044,.014))
insulate(d,[("tumbler","hull",0,.089,.03,.045),("heat-band","cyan",.087,.115,.047,.048)])
d.plate("head","visor","hull-deep",[(.004,-.099),(.091,-.097),(.091,-.063),(.028,-.043)],-.08,.08)
notes(d,"The light collar of a small tumbler marks the raised drinking hand.","Der Leuchtkragen eines kleinen Bechers markiert die angehobene Trinkhand.","Finger plates, jacket seam and collar trim.","Fingerplatten, Jackennaht und Kragenbesatz.")

d=f.at(500,False)
commuter(d,box(-.258,-.142,.298,.126,.089),box(-.099,-.093,.088,.117,.049),box(-.073,-.097,.154,.092,.066),box(-.039,-.067,.112,.043,.032),([(-.024,.052),(.338,.044)],[(-.023,.05),(.25,.04)]),([(-.024,.093),(.442,.07)],[(-.023,.075),(.427,.049)]),box(-.008,-.043,.121,.043,.031),[(-.063,0),(.202,0),(.215,.023),(.154,.063),(.057,.092),(-.049,.079),(-.064,.05)],None)
insulate(d,[("vessel","hull-deep",0,.066,.032,.045),("hot-rim","cyan",.063,.118,.045,.05)])
notes(d,"A bright cup at the visor breaks the silhouette of the long coat.","Ein heller Becher am Visier unterbricht die Silhouette des langen Mantels.","Secondary lights, gloves' finger divisions and individual toe caps.","Zusatzlichter, Fingerteilung der Handschuhe und einzelne Zehenkappen.")
f.write(("A commuter lifts a cyan-banded coffee tumbler to the face, with independently articulated fingers at the large scales.","Eine pendelnde Person hebt einen Kaffeebecher mit cyanfarbenem Band zum Gesicht, bei großen Maßstäben mit einzeln beweglichen Fingern."))
