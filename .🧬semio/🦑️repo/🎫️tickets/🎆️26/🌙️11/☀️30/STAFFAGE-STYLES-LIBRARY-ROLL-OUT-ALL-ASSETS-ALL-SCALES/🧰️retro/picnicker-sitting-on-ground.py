"""🍎 Apple and picnic blanket in the colours of a railway holiday poster."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-10-study"
SLUG="picnicker-sitting-on-ground"


def picnic(s,stripes,apple,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.16,100:.13,200:.1,500:.07}[s])
    coat="teal" if s==50 else "teal-flat"
    f.board("woven-rug","blanket",[(-.501,-.552),(-.447,-.598),(.824,-.598),(.899,-.56),(.899,.543),(.847,.602),(-.451,.602),(-.501,.548)],0,.008,"mustard-flat","wool-blanket",.1)
    for i,x in enumerate(stripes):
        f.board("selvedge-"+str(i),"blanket",[(x,-.595),(x+.027,-.595),(x+.027,.598),(x,.598)],.008,.01,"burnt-orange-flat","wool-blanket",.2)
    f.limb("seat","pelvis",[(-.079,0,.112,.145,3),(.11,0,.11,.147,3)],"brown-black","denim",3)
    f.limb("picnic-shirt","torso",[(-.029,0,.122,.15,4),(.351,0,.132,.179,3),(.429,0,.095,.16,3),(.469,0,.064,.088,3)],coat,"flannel",4)
    if s<=200:
        f.limb("shirt-band","torso",[(.202,0,.134,.172,4),(.246,0,.134,.174,4)],"mustard-flat","flannel",4.2)
    f.turned("neck","neck",taper(.104,.048,.041,n=n),"cream","skin",4,role="detail")
    f.limb("face","head",[(-.066,-.004,.07,.057,2),(.031,-.01,.094,.075,2),(.103,0,.086,.07,2),(.152,.005,.046,.048,2)],"cream","skin",5,role="detail")
    f.limb("windblown-hair","head",[(.01,.048,.047,.061,3),(.092,.018,.089,.079,3),(.149,-.005,.074,.065,3),(.161,.008,.035,.034,2)],"brown-black","hair",5.2)
    f.turned("eating-apple","apple",[(-apple,0),(-apple*.88,apple*.57),(-apple*.45,apple*.96),(apple*.17,apple),(apple*.71,apple*.84),(apple*.86,apple*.43),(apple*.69,0)],"burnt-orange-flat","apple",6.9)
    if s<=100:
        f.turned("apple-stalk","apple",[(apple*.67,0),(apple*.67,.006),(apple*1.14,.005),(apple*1.14,0)],"brown-black","apple",6.95)
    for side,sign in (("l",1),("r",-1)):
        rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.418,.085,.061,"brown-black","denim"),("shank",.422,.063,.044,"brown-black","denim"),
            ("upper-arm",.32,.067,.048,coat,"flannel"),("forearm",.251,.048,.032,"cream","skin"),("hand",.16,.038,.024,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),role="detail" if ink=="cream" else "body",flat=.73 if part=="hand" else 1)
        if s<=100:
            f.turned("rolled-cuff-"+side,"upper-arm-"+side,[(.249,0),(.249,.052),(.308,.05),(.308,0)],"mustard-flat","flannel",rank+.2)
        f.limb("walking-boot-"+side,"foot-"+side,[(-.062,-.037,.039,.049,3),(.017,-.029,.049,.054,3),(.137,-.047,.031,.053,4)],"burnt-orange-flat","leather",rank)
        f.limb("toe-"+side,"toe-"+side,[(-.01,.029,.029,.052,3),(.091,.018,.018,.034,3)],"burnt-orange-flat","leather",rank+.1)
    ch=decisions(("A seated figure eating a red apple on a gold blanket.","Eine sitzende Person isst einen roten Apfel auf einer goldenen Decke."),("Clipped blanket corners frame the crossed jeans and hiking shoes.","Abgeschrägte Deckenecken rahmen die gekreuzten Jeans und Wanderschuhe."),(f"{len(stripes)} woven red bands remain.",f"{len(stripes)} eingewebte rote Streifen bleiben sichtbar."),("Individual fibres, shirt buttons and separate fingers are omitted.","Einzelne Fasern, Hemdknöpfe und Finger entfallen."))
    f.write(ch,ch,{"en":"A rail-holiday picnic with a red apple against a petrol shirt.","de":"Bahnreise-Picknick mit rotem Apfel vor petrolfarbenem Hemd."} if s==50 else None)


if __name__=="__main__":
    picnic(50,[-.415,-.368,.758,.805],.039,4)
    picnic(100,[-.404,.783],.041,3)
    picnic(200,[-.399,.781],.044,2)
    picnic(500,[.764],.051,1)
