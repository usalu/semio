"""🦔 Rust-bellied hedgehog with a low nose and four articulated spiny quarters."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-30-study"

def erinaceus(s,quills,toes,ears):
    f=Fig("hedgehog","🐕️animals/hedgehog",s,pen={50:.006,100:.004,200:.003,500:.002}[s])
    f.run("low-belly","trunk",[(-.062 if s<=100 else -.047,-.017,.010,.018,2),(-.045 if s<=100 else -.039,-.019,.025,.048,2),(.003,-.015,.030,.064,2),(.079,-.014,.033,.062,2),(.125,-.013,.026,.043,2),(.150,-.017,.018,.031,2)],"burnt-orange-flat","belly-fur",1.94)
    f.run("chest-fur","chest",[(.079,-.006,.037,.060,2),(.108,-.004,.036,.059,2),(.138,-.008,.028,.044,2),(.158,-.013,.024,.038,2)],"mustard-flat","belly-fur",2.08)
    for side,sign in [("n",-1),("f",1)]:
        for index,(b,stations) in enumerate([("coat-r"+side,[(-.064,-.007,.010,.011,2),(-.055,.001,.025,.023,2),(-.034,.010,.036,.034,2),(-.004,.018,.041,.039,2),(.033,.019,.042,.041,2),(.055,.016,.039,.037,2)]),("coat-f"+side,[(.023,.018,.039,.040,2),(.047,.021,.042,.041,2),(.076,.019,.042,.040,2),(.102,.014,.040,.038,2),(.128,.005,.033,.031,2),(.148,-.005,.023,.024,2)])]):
            if s>=200:
                stations=[(max(-.048,x) if x<-.055 else max(-.044,x),y-.003,h*.962,w*.95,n) for x,y,h,w,n in stations]
            f.run("spiny-"+b,b,stations,"brown-black","spines",2.10+.02*index,zc=sign*.036)
        for i,(x,y,z,lean) in enumerate(quills):
            b=("coat-r" if x<.040 else "coat-f")+side
            f.slab(f"gold-quill-{side}-{i}",b,[(x+.001,y-.003),(x+lean,y+.007),(x+.009,y-.003)],*sorted((sign*(z-.004),sign*z)),"mustard-flat" if i%3 else "cream","spines",2.41)
        if ears:
            f.orb("round-ear-"+side,"head",(.151,.001,sign*.028),(.009,.012,.005),"burnt-orange-flat","bare-skin",2.47,steps=8)
        f.orb("eye-"+side,"head",(.177,-.003,sign*.021),(.0045,.0044,.0032),"brown-black","bare-skin",2.51,steps=8)
        for lead,chain in [("fore",["fore","forearm","forepaw"]),("hind",["hind","shank","hindpaw"])]:
            for j,part in enumerate(chain):
                b=part+"-"+side;L=f.rest[b]["length"]
                if j==2:
                    x,y,z=f.rest[b]["o"]
                    f.run("pad-"+b,b,[(x-.005,y+.001,.005,.006,2),(x+.004,y,.006,.008,2),(x+.018,y-.003,.003,.006,2)],"burnt-orange-flat","bare-skin",2.17,zc=z)
                    if toes:
                        for k,off in enumerate([-.004,0,.004]):
                            f.path(f"nail-{b}-{k}",b,[(x+.013,y-.003,z+off,.002),(x+.022,y-.004,z+off*1.25,.0008)],"cream","bare-skin",2.24,slender=True)
                else:
                    f.limb("fur-"+b,b,[(-.002,0,.011-j*.004,.009-j*.002,2),(.45*L,.001,.010-j*.003,.008-j*.002,2),(L+.002,0,.006-j*.001,.006-j*.001,2)],"burnt-orange-flat","belly-fur",2.13)
    f.run("wedge-face","head",[(.133,-.011,.023,.029,2),(.155,-.008,.026,.031,2),(.177,-.012,.020,.023,2),(.194,-.019,.013,.017,2),(.213,-.026,.007,.009,2),(.219,-.027,.005,.006,2)],"cream","face-fur",2.32)
    f.orb("black-nose","head",(.220,-.026,0),(.0062,.0061,.0075),"brown-black","bare-skin",2.52,steps=8)
    ch=decisions(("Low foraging hedgehog with a pointed face and four quilled coat panels.","Niedrig laufender Igel mit spitzem Gesicht und vier Stachelfeldern."),("The quill dome sits above a short rust belly and two pairs of small feet.","Das Stachelkleid sitzt über kurzem rostfarbenem Bauch und zwei kleinen Beinpaaren."),(f"{len(quills)} quill flashes per side.",f"{len(quills)} helle Stacheln je Seite."),("Individual underfur fibres are omitted.","Einzelne Fasern des Unterfells entfallen."))
    f.write(ch if s<=100 else None,ch,{"en":"Dark hedgehog with gilded quills.","de":"Dunkler Igel mit goldfarbenen Stacheln."} if s==50 else None)

if __name__=="__main__":
    erinaceus(50,[(-.045,.017,.056,-.004),(-.028,.027,.059,-.006),(-.012,.037,.059,-.005),(.007,.041,.061,-.006),(.025,.027,.072,-.007),(.042,.046,.057,-.007),(.060,.033,.070,-.005),(.080,.041,.061,-.004),(.098,.027,.066,-.004),(.114,.016,.065,-.004),(.128,.009,.054,-.004)],True,True)
    erinaceus(100,[(-.036,.022,.058,-.006),(-.010,.038,.059,-.006),(.024,.031,.069,-.007),(.049,.044,.060,-.007),(.078,.034,.067,-.006),(.107,.020,.064,-.004)],False,True)
    erinaceus(200,[(-.016,.031,.063,-.006),(.042,.043,.061,-.006),(.096,.028,.065,-.005)],False,True)
    erinaceus(500,[(.030,.040,.064,-.008)],False,False)
