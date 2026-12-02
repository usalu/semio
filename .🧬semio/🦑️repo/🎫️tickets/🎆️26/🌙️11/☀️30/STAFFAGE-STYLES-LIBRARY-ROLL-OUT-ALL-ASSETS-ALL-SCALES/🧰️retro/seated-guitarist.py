"""🎸 Folk-club performer with a sunburst acoustic guitar and tapered stool legs."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-11-study"
SLUG="seated-guitarist"


def folk(s,strings,frets,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    top="burnt-orange" if s==50 else "burnt-orange-flat"
    f.turned("club-stool","stool",[(.573,0),(.573,.157),(.584,.168),(.609,.164),(.609,0)],"mustard-flat","pine",1)
    for i,(x,z) in enumerate([(-1,-1),(-1,1),(1,-1),(1,1)]):
        f.path("stool-leg-"+str(i),"stool",[(x*.185,.018,z*.185,.021),(x*.084,.584,z*.084,.025)],"brown-black","pine",1,slender=True)
    if s<=200:
        f.path("footrest","stool",[(.146,.254,-.149,.016),(.146,.254,.149,.016)],"mustard-flat","pine",1.3,slender=True)
    f.stack("lower-bout","guitar",[(.441,.232,.038,.057,2),(.484,.235,.059,.148,2),(.556,.235,.062,.197,2),(.63,.235,.063,.193,2),(.711,.235,.061,.123,2),(.746,.235,.058,.099,2),(.802,.235,.057,.142,2),(.862,.237,.057,.145,2),(.919,.238,.052,.11,2),(.949,.24,.046,.048,2)],"mustard-flat","spruce",6.4,zc=-.25)
    f.orb("sound-hole","guitar",(.296,.817,-.25),(.009,.051,.052),"brown-black","rosewood",6.6,steps=n+3)
    f.stack("fingerboard","guitar",[(.917,.289,.015,.029,4),(1.314,.286,.018,.024,4)],"brown-black","rosewood",6.5,zc=-.25)
    f.stack("peghead","guitar",[(1.302,.283,.021,.027,4),(1.374,.278,.023,.042,4),(1.469,.261,.021,.035,3)],"burnt-orange-flat","mahogany",6.6,zc=-.25)
    if s<=200:
        f.stack("bridge","guitar",[(.586,.297,.009,.071,4),(.612,.297,.009,.068,4)],"brown-black","rosewood",6.65,zc=-.25)
    for i,z in enumerate(strings):
        f.path("string-"+str(i),"guitar",[(.307,.603,-.25+z,.0028),(.309,1.31,-.25+z*.66,.0028)],"cream","steel",6.8,slender=True)
    for i,y in enumerate(frets):
        f.path("fret-"+str(i),"guitar",[(.305,y,-.274,.0038),(.305,y,-.226,.0038)],"mustard-flat","steel",6.7,slender=True)
    f.limb("jeans-seat","pelvis",[(-.078,.003,.11,.14,3),(.11,.001,.109,.147,3)],"teal-flat","denim",3)
    f.limb("plaid-shirt","torso",[(-.038,0,.12,.155,4),(.353,0,.134,.18,3),(.437,0,.086,.146,3),(.48,0,.055,.081,2)],top,"flannel",4)
    if s<=100:
        f.limb("waist-band","torso",[(.058,0,.127,.164,4),(.086,0,.127,.165,4)],"mustard-flat","flannel",4.2)
    f.turned("neck","neck",taper(.103,.047,.039,n=n),"cream","skin",4,role="detail")
    f.orb("face","head",(.023,1.41,0),(.098,.115,.076),"cream","skin",5,role="detail",steps=n+3)
    f.stack("jazz-pompadour","head",[(1.385,-.047,.051,.078,3),(1.472,.004,.094,.084,3),(1.531,.015,.085,.064,3),(1.536,.055,.024,.033,2)],"brown-black","hair",5.2)
    for side,sign in (("l",1),("r",-1)):
        rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.432,.082,.061,"teal-flat","denim"),("shank",.436,.061,.042,"teal-flat","denim"),("upper-arm",.328,.067,.052,top,"flannel"),("forearm",.256,.048,.032,"cream","skin"),("hand",.168,.041,.023,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),role="detail" if ink=="cream" else "body",flat=.7 if part=="hand" else 1)
        if s<=100:
            f.turned("shirt-cuff-"+side,"upper-arm-"+side,[(.27,0),(.27,.055),(.326,.053),(.326,0)],"mustard-flat","flannel",rank+.15)
        f.limb("boot-"+side,"foot-"+side,[(-.07,-.038,.04,.051,3),(.02,-.029,.05,.055,4),(.14,-.049,.032,.053,3)],"brown-black","leather",rank)
        f.limb("toe-"+side,"toe-"+side,[(-.014,.028,.028,.054,3),(.092,.018,.018,.034,3)],"brown-black","leather",rank+.1)
    ch=decisions(("Folk guitarist on a tapered stool with a broad honey-coloured acoustic guitar.","Folkgitarrist auf konischem Hocker mit breiter honigfarbener Akustikgitarre."),("Two unequal bouts meet at a pinched waist below the dark fingerboard.","Zwei ungleiche Rundungen treffen an der schmalen Taille unter dem dunklen Griffbrett zusammen."),(f"{len(strings)} string marks and {len(frets)} frets remain.",f"{len(strings)} Saitenmarken und {len(frets)} Bünde bleiben sichtbar."),("Individual tuners, shirt checks and finger joints are omitted.","Einzelne Stimmwirbel, Hemdkaros und Fingergelenke entfallen."))
    f.write(ch,ch,{"en":"A small folk-club poster in honey, rust and petrol.","de":"Kleines Folkclub-Plakat in Honiggelb, Rost und Petrol."} if s==50 else None)


if __name__=="__main__":
    folk(50,[-.015,-.005,.005,.015],[1.04,1.107,1.166,1.222,1.273],4)
    folk(100,[-.012,0,.012],[1.09,1.18,1.259],3)
    folk(200,[0],[],2)
    folk(500,[],[],1)
