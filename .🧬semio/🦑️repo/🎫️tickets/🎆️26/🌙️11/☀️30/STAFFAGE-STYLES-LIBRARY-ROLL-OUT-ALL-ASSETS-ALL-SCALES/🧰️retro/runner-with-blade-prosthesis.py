"""🏅 Track athlete on a carbon running blade with a mustard socket and vest."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-10-study"
SLUG="runner-with-blade-prosthesis"


def sprinter(s,width,bands,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.07}[s])
    top="mustard" if s==50 else "mustard-flat"
    f.stack("compression-shorts","pelvis",[(.822,-.015,.113,.155,3),(.91,-.017,.122,.163,3),(1.056,-.009,.105,.147,3)],"teal-flat","compression-shorts",3)
    f.stack("athletics-vest","torso",[(.985,-.012,.108,.154,3),(1.335,.008,.127,.167,3),(1.462,.003,.138,.18,3),(1.532,-.004,.079,.102,2)],top,"running-singlet",4)
    if s<=200:
        f.path("diagonal-sash","torso",[(.077,1.475,-.105,.024),(.129,1.389,-.043,.028),(.122,1.307,.029,.028),(.094,1.237,.109,.024)],"burnt-orange-flat","running-singlet",4.4,slender=True)
    f.turned("neck","neck",taper(.106,.049,.043,n=n),"cream","skin",4,role="detail")
    f.orb("face","head",(.016,1.675,0),(.096,.12,.079),"cream","skin",5,role="detail",steps=n+3)
    f.stack("crop","head",[(1.668,-.041,.051,.075,3),(1.752,.003,.099,.082,3),(1.81,-.014,.066,.059,3)],"brown-black","hair",5.2)
    for side,sign in (("l",1),("r",-1)):
        rank=2 if sign>0 else 6
        for part,end,base,finish in [("thigh",.437,.082,.061),("arm",.333,.055,.041),("forearm",.263,.043,.03),("hand",.164,.036,.023)]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),"cream","skin",(rank,3,5),role="detail",flat=.73 if part=="hand" else 1)
        f.turned("racing-shorts-"+side,"thigh-"+side,taper(.215,.088,.072,n=n),"teal-flat","compression-shorts",rank+.15)
        if s<=100:
            f.orb("eye-"+side,"head",(.101,1.692,sign*.028),(.009,.013,.008),"brown-black","skin",5.4,steps=3)
    f.turned("calf","shank-l",taper(.424,.061,.037,n=n),"cream","skin",2,role="detail")
    f.run("racing-flat","foot-l",[(-.068,.034,.034,.048,3),(.013,.045,.045,.054,3),(.142,.031,.031,.054,3)],"burnt-orange-flat","running-shoe",2,zc=.09)
    f.run("toe","toe-l",[(.13,.031,.031,.053,3),(.22,.017,.017,.034,3)],"burnt-orange-flat","running-shoe",2.1,zc=.09)
    f.turned("socket","shank-r",[(.004,0),(.004,.064),(.076,.061),(.156,.036),(.18,.022),(.18,0)],"mustard-flat","carbon-socket",6)
    for i,at in enumerate(bands):
        f.turned("socket-band-"+str(i),"shank-r",[(at,0),(at,.066-at*.16),(at+.014,.065-at*.16),(at+.014,0)],"burnt-orange-flat","silicone-liner",6.2)
    f.slab("carbon-spring","blade-r",[(.024,.32),(.03,.291),(-.036,.253),(-.088,.212),(-.097,.178),(-.12,.185),(-.115,.217),(-.071,.263),(-.024,.303),(-.019,.32)],-.09-width,-.09+width,"brown-black","carbon-blade",6.3)
    f.slab("rolling-blade","blade-tip-r",[(-.119,.201),(-.097,.197),(-.089,.153),(-.059,.104),(-.018,.063),(.039,.032),(.106,.021),(.158,.018),(.153,.001),(.087,.002),(.026,.015),(-.032,.048),(-.081,.095),(-.112,.153)],-.09-width,-.09+width,"brown-black","carbon-blade",6.3)
    if s<=200:
        f.slab("toe-tread","blade-tip-r",[(.057,.011),(.097,.006),(.155,.006),(.15,0),(.066,0)],-.09-width-.002,-.09+width+.002,"burnt-orange-flat","carbon-blade",6.4)
    ch=decisions(("Track athlete in a gold singlet with a right carbon running blade.","Laufende Person im goldenen Trikot mit rechter Carbon-Lauffeder."),("Two curved blade sections follow the adapter and the flexing toe, meeting under the socket.","Zwei gekrümmte Federteile folgen Adapter und flexibler Spitze und treffen unter dem Schaft zusammen."),(f"{len(bands)} contrast bands mark the socket.",f"{len(bands)} Kontraststreifen kennzeichnen den Schaft."),("Carbon weave, stitch marks and individual fingers are omitted.","Carbongewebe, Nahtpunkte und einzelne Finger entfallen."))
    f.write(ch,ch,{"en":"Athletics poster with an ink-dark crescent spring beneath an ochre socket.","de":"Leichtathletikplakat mit dunkler Sichelfeder unter ockerfarbenem Schaft."} if s==50 else None)


if __name__=="__main__":
    sprinter(50,.031,[.012,.062,.105],4)
    sprinter(100,.032,[.019,.09],3)
    sprinter(200,.035,[.058],2)
    sprinter(500,.041,[],1)
