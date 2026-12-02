"""🥁 Dealer-stored electronic kit with folded boom pads, mesh heads, pedals, module and stool."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-60-study"
def drumset(s,pads,buttons,ribs,wear):
    f=Fig("used-electronic-drum-kit","🔌️appliances/used-electronic-drum-kit",s,pen={50:.0045,100:.0035,200:.0025,500:.0018}[s])
    def tube(tag,b,points,col,mat,z):
        f.path(tag,b,points,col,mat,z)
    for i,z in enumerate([-.400,.400]):
        tube("foot-"+str(i),"rack",[(-.284,.016,z,.016),(.284,.016,z,.016)],"brown-black","steel-black",1.01)
        tube("upright-"+str(i),"rack",[(0,.021,z,.019),(0,.981,z,.019)],"mustard-flat","alu-anodised",1.09)
        for j,y in enumerate([.033,.698,.969]):f.stack("clamp-"+str(i)+str(j),"rack",[(y-.015,0,.026,.026,5),(y+.015,0,.026,.026,5)],"teal-flat","zinc-die-cast",1.11,zc=z)
    tube("crossbar","rack",[(.045,.700,-.416,.018),(.045,.700,.416,.018)],"mustard-flat","alu-anodised",1.10)
    for tag,x,y,z,r,tilt in pads:
        tube(tag+"-arm","rack",[(.045,.700 if tag!="floor-tom" else .485,z,.008),(x+.035,y-.095,z,.008),(x,y-.055,z,.008)],"teal-flat","steel-chrome",1.12)
        def tilted(ident,rings,col,mat,layer):
            loops=[]
            for rise,rad in rings:
                loop=f.section("rack",(x,y+rise,z),rad,rad,2,(0,0,1),(.98,tilt,0))
                loops.append(loop)
            f._loft(tag+"-"+ident,"rack",loops,col,mat,layer,"body",kit.VIEWS,True,{})
        tilted("shell",[(-.052,r*.82),(-.038,r*.95),(-.010,r)],"burnt-orange-flat","abs-shell",1.19)
        tilted("rim",[(-.010,r),(0,r)],"brown-black","rubber-epdm",1.20)
        tilted("mesh",[(0,r*.94),(.003,r*.94)],"cream","mesh-polyester",1.21)
    tube("hihat-arm","rack",[(0,.757,.400,.008),(-.271,.763,.291,.009),(-.282,.854,.290,.008)],"mustard-flat","steel-chrome",1.15)
    f.stack("hihat-pad","rack",[(.843,-.282,.122,.122,2),(.855,-.282,.13,.13,2),(.878,-.282,.026,.026,2)],"brown-black","rubber-epdm",1.23,zc=.290)
    for tag,z,r in [("crash",.600,.150),("ride",-.620,.165)]:
        tube(tag+"-outrigger","rack",[(0,.975,.400 if z>0 else -.400,.010),(0,.975,z,.010)],"mustard-flat","steel-chrome",1.11)
        tube(tag+"-boom",tag+"-boom",[(0,.975,z,.008),(0,.675,z,.009)],"cream","steel-chrome",1.12)
        tube(tag+"-elbow",tag+"-boom",[(0,.675,z,.009),(.051,.675,z,.009)],"cream","steel-chrome",1.12)
        f.run(tag+"-folded-pad",tag,[(.045,.675,.029,.029,2),(.058,.675,r*.96,r*.96,2),(.068,.675,r,r,2),(.076,.675,r*.93,r*.93,2)],"brown-black","rubber-epdm",1.22,zc=z)
        f.run(tag+"-bell",tag,[(.076,.675,.042,.042,2),(.081,.675,.026,.026,2)],"mustard-flat","abs-shell",1.23,zc=z)
    f.slab("trigger-module","rack",[(-.179,.801),(-.131,.766),(-.041,.937),(-.087,.977)],-.566,-.294,"teal-flat","abs-module",1.23)
    f.slab("module-display","rack",[(-.145,.864),(-.140,.860),(-.101,.926),(-.106,.930)],-.506,-.394,"brown-black","display-glass",1.24)
    for i,z in enumerate(buttons):f.orb("control-"+str(i),"rack",(-.157,.839,z),(.008,.010,.009),"mustard-flat","abs-module",1.25)
    for i,z in enumerate([-.168,.168]):
        tube("kick-rail-"+str(i),"kick-tower",[(-.140,.014,z,.013),(.150,.014,z,.013)],"brown-black","steel-black",1.05)
        tube("kick-upright-"+str(i),"kick-tower",[(.043,.017,z,.012),(-.030,.405,z,.012)],"mustard-flat","steel-chrome",1.09)
    tube("kick-top","kick-tower",[(-.030,.406,-.183,.013),(-.030,.406,.183,.013)],"teal-flat","alu-cast",1.11)
    f.run("kick-shell","kick-tower",[(-.063,.241,.145,.145,2),(-.024,.241,.148,.148,2),(.012,.241,.123,.123,2)],"burnt-orange-flat","abs-shell",1.16)
    f.run("kick-face","kick-tower",[(-.068,.241,.143,.143,2),(-.063,.241,.143,.143,2)],"cream","mesh-polyester",1.17)
    for tag,z,high,b in [("kick",0,.119,"kick-footboard"),("hihat",.250,.071,"hihat-footboard")]:
        f.stack(tag+"-base",tag+"-pedal",[(.001,-.355,.166,.054,8),(.014,-.355,.165,.053,8)],"brown-black","steel-black",1.07,zc=z)
        f.slab(tag+"-shoe",b,[(-.511,.026),(-.224,high-.009),(-.220,high),(-.500,.037)],z-.044,z+.044,"teal-flat","alu-cast",1.18)
    tube("beater-shaft","kick-beater",[(-.135,.150,0,.005),(-.213,.316,0,.005)],"cream","steel-chrome",1.20)
    f.orb("beater-felt","kick-beater",(-.213,.317,0),(.030,.030,.025),"mustard-flat","felt",1.21)
    for i,(x,z) in enumerate([(-1.142,0),(-.705,.254),(-.705,-.254)]):
        tube("stool-leg-"+str(i),"throne-base",[(x,.010,z,.010),(-.850,.112,0,.010)],"mustard-flat","steel-chrome",1.08)
        if ribs:tube("stool-brace-"+str(i),"throne-base",[((x-.850)*.5,.060,z*.5,.004),(-.850,.040,0,.004)],"teal-flat","steel-chrome",1.09)
    tube("stool-column","throne-base",[(-.850,.038,0,.013),(-.850,.378,0,.013)],"teal-flat","steel-chrome",1.10)
    f.stack("seat","throne-seat",[(.392,-.850,.107,.107,2),(.402,-.850,.158,.158,2),(.425,-.850,.166,.166,2),(.468,-.850,.160,.160,2),(.480,-.850,.142,.142,2)],"burnt-orange-flat","pvc-vinyl",1.23)
    if wear:f.path("seat-tape","throne-seat",[(-.912,.480,-.046,.005),(-.887,.481,-.069,.005),(-.867,.480,-.078,.005)],"mustard-flat","pvc-vinyl",1.24)
    ch=decisions(("Electronic drum kit with folded crash and ride, rack toms and a separate stool.","Elektronisches Schlagzeug mit eingeklappten Becken, Racktoms und separatem Hocker."),("Mesh heads, rubber pads and two independently hinged pedals have distinct colours.","Meshfelle, Gummipads und zwei separat gelagerte Pedale haben unterschiedliche Farben."),(f"{len(buttons)} module controls.",f"{len(buttons)} Regler am Modul."),("Individual mesh threads are omitted.","Einzelne Gewebefäden entfallen."))
    f.write(ch,ch,{"en":"Used electronic drum kit in storage position.","de":"Gebrauchtes elektronisches Schlagzeug in Lagerstellung."} if s==50 else None)
if __name__=="__main__":
    drumset(50,[("snare",-.301,.617,.080,.150,.087),("tom-one",-.117,.821,.150,.103,.341),("tom-two",-.117,.821,-.150,.103,.341),("floor-tom",-.269,.551,-.360,.103,.146)],[-.535,-.504,-.473,-.442,-.411,-.380,-.349,-.318],True,True)
    drumset(100,[("snare",-.300,.617,.080,.150,.086),("tom-one",-.117,.820,.150,.103,.338),("tom-two",-.117,.820,-.150,.103,.338),("floor-tom",-.269,.551,-.360,.103,.145)],[-.532,-.490,-.448,-.406,-.364,-.322],True,False)
    drumset(200,[("snare",-.300,.616,.080,.150,.083),("tom-one",-.117,.819,.150,.104,.329),("tom-two",-.117,.819,-.150,.104,.329),("floor-tom",-.268,.550,-.360,.103,.140)],[-.525,-.461,-.397,-.333],False,False)
    drumset(500,[("snare",-.299,.615,.080,.151,.078),("tom-one",-.116,.818,.150,.104,.320),("tom-two",-.116,.818,-.150,.104,.320),("floor-tom",-.268,.549,-.360,.104,.135)],[-.517,-.427,-.337],False,False)
