"""🚲 A step-through bicycle in enamel ochre and a walker with a box jacket."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-f"
SLUG="person-pushing-bicycle"


def scene(s, spokes, tube, tyre, n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.07}[s])
    def rail(name,bone,stations,ink,material,rank):
        f.path(name,bone,stations,ink,material,rank,slender=True)
    for end,cx in (("r",-.58),("f",.56)):
        bone="wheel-"+end
        f.wheel("balloon-tyre-"+end,bone,.345,.345-tyre,-.156,-.114,"brown-black","rubber",2,n=36)
        if s<=200:
            f.wheel("whitewall-"+end,bone,.342-tyre,.326-tyre,-.157,-.113,"cream","rubber",2.05,n=36)
        for i in range(spokes):
            a=math.tau*i/spokes+.17
            rail("wire-"+end+"-"+str(i),bone,[(cx,.345,-.135,.011 if s<=100 else .022),(cx+(.34-tyre)*math.cos(a),.345+(.34-tyre)*math.sin(a),-.135,.009 if s<=100 else .017)],"mustard-flat","spoke-wire",1.9)
        f.wheel("hub-"+end,bone,.052,0,-.179,-.091,"burnt-orange-flat","alloy",2.2,n=16)
    def framebar(name,bone,points,ink="mustard-flat",mat="paint",rank=3):
        rail(name,bone,[(x,y,z,tube) for x,y,z in points],ink,mat,rank)
    framebar("seat-mast","frame",[(-.36,.96,-.135),(-.107,.3,-.135)])
    framebar("swan-neck","frame",[(-.256,.714,-.135),(-.127,.458,-.135),(.011,.465,-.135),(.289,.87,-.135)])
    framebar("lower-rail","frame",[(-.107,.3,-.135),(.337,.762,-.135)])
    framebar("steering-head","frame",[(.337,.762,-.135),(.283,.935,-.135)])
    for side,sign in (("n",1),("f",-1)):
        z=-.135+.052*sign
        framebar("seatstay-"+side,"frame",[(-.33,.873,-.135),(-.58,.345,z)])
        framebar("chainstay-"+side,"frame",[(-.58,.345,z),(-.107,.30,z)])
        framebar("fork-"+side,"steer",[(.333,.773,-.135),(.486,.402,z),(.56,.345,z)])
        framebar("bar-"+side,"steer",[(.285,1.049,-.135),(.243,1.034,-.135+.206*sign),(.088,1.043,-.135+.288*sign)],"cream","chrome",3.3)
        rail("grip-"+side,"steer",[(.152,1.043,-.135+.267*sign,.029),(.081,1.043,-.135+.288*sign,.03)],"brown-black","rubber",3.4)
    framebar("stem","steer",[(.283,.935,-.135),(.253,1.015,-.135),(.285,1.049,-.135)],"cream","chrome")
    f.run("saddle","frame",[(-.492,.982,.026,.067,3),(-.397,.986,.027,.107,3),(-.218,.979,.022,.038,3)],"brown-black","saddle-skin",3.2,zc=-.135)
    f.slab("chainguard","frame",[(-.61,.327),(-.575,.397),(-.112,.396),(-.043,.339),(-.068,.252),(-.179,.247)],-.221,-.201,"teal-flat","paint",3.4)
    for side,x,z in (("n",.07,-.042),("f",-.27,-.23)):
        framebar("crank-"+side,"crank",[(-.1,.30,z),(x,.30,z)],"brown-black","alloy")
        f.run("pedal-"+side,"pedal-"+side,[(x-.042,.3,.018,.048,4),(x+.042,.3,.018,.048,4)],"brown-black","rubber",3.5,zc=z)
    if s<=200:
        for i,(name,cx) in enumerate((("back",-.58),("front",.56))):
            points=[(cx+.37*math.cos(math.radians(a)),.345+.37*math.sin(math.radians(a)),-.135,.022) for a in ((174,145,115,85,55,31) if i==0 else (151,124,94,64,35))]
            rail("rain-guard-"+name,"frame" if i==0 else "steer",points,"teal-flat","paint",2.5)
    if s<=100:
        f.orb("headlamp","steer",(.395,.816,-.135),(.061,.046,.048),"cream","chrome",4.1,steps=5)
        f.orb("tail-lamp","frame",(-.939,.434,-.135),(.024,.043,.039),"burnt-orange-flat","plastic",2.6,steps=5)
    coat="teal" if s==50 else "teal-flat"
    f.stack("walking-seat","pelvis",[(.865,-.257,.118,.145,3),(1.074,-.261,.119,.149,3)],"brown-black","denim",5,zc=.205)
    f.stack("box-jacket","torso",[(1.023,-.247,.138,.178,4),(1.433,-.246,.143,.202,4),(1.514,-.255,.119,.178,3),(1.563,-.255,.075,.09,3)],coat,"winter-jacket",5.2,zc=.205)
    f.stack("muffler","neck",[(1.506,-.255,.097,.106,3),(1.555,-.26,.105,.108,3),(1.618,-.256,.077,.082,3)],"burnt-orange-flat","sweater-wool",5.4,zc=.205)
    for side,sign in (("l",1),("r",-1)):
        rank=4.5 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.437,.086,.061,"brown-black","denim"),("shank",.43,.061,.041,"brown-black","denim"),
            ("upper-arm",.325,.071,.053,coat,"winter-jacket"),("forearm",.279,.055,.04,coat,"winter-jacket"),("hand",.168,.041,.023,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,5,5),flat=.72 if part=="hand" else 1)
        z=.205+sign*.095
        f.run("lace-up-"+side,"foot-"+side,[(-.323,.04,.04,.052,3),(-.201,.05,.05,.056,3),(-.112,.03,.03,.055,4)],"mustard-flat","leather-shoe",rank,zc=z)
        f.run("wingtip-"+side,"toe-"+side,[(-.127,.032,.032,.053,4),(-.032,.02,.02,.036,3)],"mustard-flat","leather-shoe",rank+.1,zc=z)
    f.orb("face","head",(-.253,1.677,.205),(.101,.119,.078),"cream","skin",6,steps=n+3)
    f.stack("windswept-hair","head",[(1.666,-.307,.052,.075,3),(1.748,-.263,.104,.083,3),(1.807,-.284,.069,.061,2)],"brown-black","hair",6.2,zc=.205)
    if s<=100:
        f.orb("ear","head",(-.272,1.69,.13),(.017,.027,.011),"cream","skin",6.4,steps=4)
        f.stack("jacket-pocket","torso",[(1.189,-.119,.022,.047,3),(1.253,-.119,.023,.052,3)],"mustard-flat","winter-jacket",5.6,zc=.285)
    choice=decisions(("Step-through city bicycle with balloon tyres, a gold swan-neck frame and white grips under the traveler's hands.","Stadtrad mit Ballonreifen, goldenem Schwanenhalsrahmen und weissen Lenkerbögen unter den Händen."),("Two equal wheels carry the long low frame beside the walking figure.","Zwei gleich grosse Räder tragen den langen tiefen Rahmen neben der gehenden Person."),(f"Each wheel has {spokes} graphic spokes.",f"Jedes Rad trägt {spokes} grafische Speichen."),("Cable runs, valve stems, laces and individual fingers are omitted.","Bowdenzüge, Ventile, Schnürsenkel und einzelne Finger entfallen."))
    f.write(choice,choice,{"en":"A city-cycling advertisement in three spot colours.","de":"Stadtrad-Reklame in drei Schmuckfarben."} if s==50 else None)


if __name__=="__main__":
    scene(50,10,.019,.032,4)
    scene(100,8,.023,.04,3)
    scene(200,6,.03,.05,2)
    scene(500,3,.041,.068,1)
