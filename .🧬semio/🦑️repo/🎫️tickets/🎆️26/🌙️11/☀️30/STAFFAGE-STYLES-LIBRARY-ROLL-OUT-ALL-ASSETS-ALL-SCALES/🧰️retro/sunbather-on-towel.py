"""🏖️ Riviera sunbather on a woven towel with striped ends."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-13-study"
SLUG="sunbather-on-towel"


def riviera(s,n,stripes,spots):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("beach-towel","towel",[(0,0,.894,.446,15),(.009,0,.9,.45,15)],"teal-flat","cotton-terry",1)
    for i,x in enumerate(stripes):
        for end in (-1,1):
            f.stack("woven-stripe-"+str(i)+("a" if end<0 else "b"),"towel",[(.009,x*end,.012,.444,8),(.012,x*end,.012,.444,8)],"mustard-flat" if i%2 else "cream","cotton-terry",1.3,role="detail")
    f.run("maillot","torso",[(-.571,.134,.05,.106,3),(-.492,.145,.081,.14,3),(-.377,.146,.087,.139,3),(-.257,.13,.075,.105,3),(-.142,.133,.079,.12,3)],red,"lycra-swimsuit",3)
    f.run("waist","lumbar",[(-.278,.129,.072,.11,3),(-.17,.132,.076,.114,3),(-.087,.13,.078,.126,3)],red,"lycra-swimsuit",3)
    f.run("bathing-brief","pelvis",[(-.148,.13,.077,.113,3),(-.072,.128,.081,.139,3),(.027,.124,.072,.137,3)],red,"lycra-swimsuit",3)
    for i,(x,z) in enumerate(spots):
        f.orb("suit-dot-"+str(i),"torso",(x,.218,z),(.019,.007,.018),"cream","lycra-swimsuit",3.3,role="detail",steps=4)
    f.turned("neck","neck",taper(.103,.047,.039,n=n),"cream","skin",3.3,role="detail")
    f.orb("head","head",(-.756,.14,0),(.094,.089,.073),"cream","skin",4,role="detail",steps=n+3)
    f.orb("hair-roll","head",(-.789,.111,0),(.071,.07,.081),"brown-black","hair",4.2,steps=n+4)
    if s<=200:
        f.run("headband","head",[(-.81,.141,.064,.08,3),(-.798,.145,.067,.08,3)],"mustard-flat","lycra-swimsuit",4.3)
    for side,sign in (("l",1),("r",-1)):
        rank=2.7 if sign>0 else 4.5
        for part,end,base,finish in [("arm",.315,.059,.044),("forearm",.25,.046,.032),("hand",.16,.037,.021),("thigh",.414,.078,.056),("shank",.405,.058,.039)]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),"cream","skin",rank,role="detail",flat=.7 if part=="hand" else 1)
        z=.085*sign
        f.run("bare-foot-"+side,"foot-"+side,[(.75,.113,.044,.042,3),(.785,.136,.068,.05,3),(.838,.213,.057,.046,3),(.868,.257,.027,.039,3)],"cream","skin",rank,zc=z,role="detail")
        f.orb("bare-toes-"+side,"toe-"+side,(.864,.268,z),(.034,.026,.043),"cream","skin",rank+.15,role="detail",steps=n+2)
        if s<=100:
            f.orb("sunglass-lens-"+side,"head",(-.744,.224,.034*sign),(.027,.009,.029),"brown-black","lycra-swimsuit",4.5,steps=6)
    ch=decisions(("Sunbather in a rust swimsuit on a striped petrol towel.","Sonnenbadende Person im rostroten Badeanzug auf einem gestreiften petrolfarbenen Tuch."),("The long terry weave frames bare arms and upturned toes.","Das lange Frottiertuch rahmt nackte Arme und aufwärts gerichtete Zehen."),(f"{len(stripes)*2} woven stripes and {len(spots)} swimsuit spots remain.",f"{len(stripes)*2} Webstreifen und {len(spots)} Badeanzugpunkte bleiben sichtbar."),("Loose fibres and fine hair strands are omitted.","Lose Fasern und einzelne Haarsträhnen entfallen."))
    f.write(ch,ch,{"en":"Beachwear study in vermilion and gold, framed by a broad towel.","de":"Strandmodestudie in Zinnober und Gold auf breitem Badetuch."} if s==50 else None)


if __name__=="__main__":
    riviera(50,4,[.665,.71,.752,.808],[(-.476,-.047),(-.44,.023),(-.403,-.03),(-.37,.039)])
    riviera(100,3,[.69,.75,.808],[(-.45,-.04),(-.402,.031)])
    riviera(200,2,[.715,.796],[])
    riviera(500,1,[.774],[])
