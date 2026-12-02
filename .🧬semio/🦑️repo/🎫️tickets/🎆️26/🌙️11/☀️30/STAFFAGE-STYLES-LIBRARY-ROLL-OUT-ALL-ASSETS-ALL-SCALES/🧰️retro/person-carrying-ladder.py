"""🪜 Municipal maintenance worker from a two-colour industrial safety poster."""
import retro_c_kit as kit
from retro_c_kit import Fig, decisions, taper

kit.STUDY = kit.TICKET / "🗑️generated" / "retro" / "retro-a"
SLUG = "person-carrying-ladder"
NOTES = {"en":"An enamel-orange ladder crosses the worker's teal boiler suit. The helmet has a duckbill brim and the vest is a mustard trapeze.","de":"Eine emaillierte orange Leiter kreuzt den petrolfarbenen Arbeitsanzug. Der Helm hat einen Entenschnabelschirm und die Weste eine senfgelbe Trapezform."}


def painter(scale, rails, rungs, profile_steps, boot_width):
    f = Fig(SLUG, "👤️humans/" + SLUG, scale, pen={50:.18,100:.14,200:.10,500:.07}[scale])
    teal = "teal" if scale == 50 else "teal-flat"
    orange = "burnt-orange" if scale == 50 else "burnt-orange-flat"
    for idx, h in enumerate((.018,.383)):
        f.run("side-rail-"+str(idx),"ladder",[(-1.449,h,rails,.032,5),(1.444,h,rails,.032,5)],orange,"aluminium-rail",(8,3,7),zc=-.17,slender=True)
    for idx, x in enumerate(rungs):
        f.stack("step-"+str(idx),"ladder",[(.025,x,rails,.019,3),(.375,x+.012,rails,.019,3)],"mustard-flat","aluminium-rail",(7.9,2.9,6.9),zc=-.17,slender=True)
    if scale <= 100:
        for idx,x in enumerate((-1.406,1.405)):
            f.run("rubber-tip-"+str(idx),"ladder",[(x-.044,.018,rails+.007,.038,4),(x+.043,.018,rails+.007,.038,4)],"brown-black","pvc-foot",(8.2,3.2,7.2),zc=-.17)
    f.stack("waist","pelvis",[(-.086,-.035,.119,.155,3),(.103,-.039,.109,.145,3)],teal,"cotton-clothing",(3,3,3))
    f.stack("safety-vest","torso",[(.052,-.027,.137,.159,4),(.442,-.022,.145,.186,3),(.555,-.02,.087,.181,3),(.581,-.024,.058,.081,2)],"mustard-flat","hi-vis-polyester",(4,4,4))
    if scale <=200:
        f.stack("reflective-band","torso",[(.20,-.027,.146,.171,4),(.241,-.026,.146,.173,4)],"cream","retroreflective",(4.1,4.1,4.1))
    if scale ==50:
        f.stack("pencil-pocket","torso",[(.356,.112,.014,.042,4),(.428,.109,.015,.042,4)],"brown-black","hi-vis-polyester",(4.2,4.2,4.2),zc=.076)
    for side, sign in (("l",1),("r",-1)):
        z = sign*.0895
        rank = 2 if sign==1 else 6
        for part,end,base,tip,ink,mat in [
            ("thigh",.422,.089,.061,teal,"cotton-clothing"),
            ("shank",.426,.064,.05,teal,"cotton-clothing"),
            ("upper-arm",.316,.074,.054,teal,"cotton-clothing"),
            ("forearm",.275,.055,.038,teal,"cotton-clothing"),
            ("hand",.168,.044,.032,"brown-black","glove")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,tip,n=profile_steps),ink,mat,(rank,5,5),flat=.75 if part=="hand" else 1)
        if scale <= 100:
            f.turned("glove-welt-"+side,"forearm-"+side,[(.239,0),(.239,.047),(.274,.047),(.274,0)],orange,"glove",(rank+.2,5.2,5.2))
        f.run("work-boot-"+side,"foot-"+side,[(-.075,-.887,.0536,.053,3),(.035,-.886,.0546,boot_width,4),(.14,-.906,.0346,boot_width,4)],"brown-black","leather-shoe",(rank,3,2),zc=z)
        f.run("toe-cap-"+side,"toe-"+side,[(.126,-.903,.0376,boot_width,4),(.219,-.918,.0226,.042,3)],"brown-black","leather-shoe",(rank+.1,3.1,2.1),zc=z)
    f.turned("neck","neck",taper(.117,.052,.044,n=profile_steps),"cream","skin",(3,3,4))
    f.orb("chin","head",(.005,.697,0),(.096,.105,.077),"cream","skin",(6,6,6),steps=profile_steps+3)
    if scale <=200:
        f.orb("sideburn","head",(-.045,.713,0),(.064,.061,.079),"brown-black","hair",(6.1,5.9,5.9),steps=profile_steps+2)
    f.stack("duckbill","head",[(.732,.017,.155,.115,3),(.751,.019,.167,.115,3)],orange,"hdpe-shell",(6.5,6.5,6.5))
    f.stack("hard-hat","head",[(.741,-.012,.12,.111,3),(.812,-.015,.104,.099,3),(.874,-.018,.048,.045,2)],"mustard-flat","hdpe-shell",(6.6,6.6,6.6))
    if scale <=100:
        for side, s in (("l",1),("r",-1)):
            f.orb("eye-"+side,"head",(.088,.716,s*.031),(.009,.012,.009),"brown-black","skin",(6.3,6.3,6.3),steps=3)
    if scale==50:
        f.stack("hat-crest","head",[(.813,-.018,.083,.012,3),(.878,-.018,.046,.012,3)],orange,"hdpe-shell",(6.8,6.8,6.8))
    choice=decisions(("Duckbill helmet, gold vest, tapered sleeves and a long portable enamel ladder.","Schnabelhelm, Goldweste, konische Ärmel und eine lange tragbare Emailleleiter."),("Two rails cross the worker at shoulder level in the carrying pose.","Zwei Holme kreuzen den Arbeiter in der Tragehaltung auf Schulterhöhe."),(f"{len(rungs)} rungs and a continuous band of colour define the ladder.",f"{len(rungs)} Sprossen und ein durchgehendes Farbband kennzeichnen die Leiter."),("Rivet heads, seam stitching and glove fingers are omitted.","Nietköpfe, Nahtstiche und Handschuhfinger entfallen."))
    f.write(choice,choice,NOTES if scale==50 else None)


if __name__=="__main__":
    painter(50,.019,[-1.28,-.99,-.70,-.418,-.137,.145,.424,.707,.988,1.274],4,.058)
    painter(100,.024,[-1.25,-.895,-.535,-.176,.181,.537,.899,1.254],3,.059)
    painter(200,.033,[-1.23,-.739,-.246,.248,.741,1.237],2,.062)
    painter(500,.045,[-1.18,-.399,.404,1.188],1,.066)
