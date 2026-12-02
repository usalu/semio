"""📖 Park reader with a turnable cream page and a takeaway cup on a slatted bench."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-11-study"
SLUG="seated-reader"


def reader(s,slats,copy,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.16,100:.13,200:.1,500:.07}[s])
    top="mustard" if s==50 else "mustard-flat"
    for side,z in [("l",.31),("r",-.63)]:
        bone="frame-"+side
        f.path("rear-leg-"+side,bone,[(-.266,.019,z,.022),(-.198,.404,z,.023),(-.207,.843,z,.023)],"brown-black","wood-bench",2,slender=True)
        f.path("front-leg-"+side,bone,[(.232,.019,z,.023),(.20,.402,z,.025)],"brown-black","wood-bench",2,slender=True)
        f.path("seat-rail-"+side,bone,[(-.196,.366,z,.027),(.242,.402,z,.027)],"brown-black","wood-bench",2,slender=True)
    for i,(x,half) in enumerate(slats):
        y=.399+x*.089
        f.stack("seat-slat-"+str(i),"seat",[(y-.022,x,half,.599,6),(y+.021,x,half,.599,6)],"burnt-orange-flat","wood-bench",2.4,zc=-.16)
    for i,(y,x) in enumerate([(.605,-.181),(.71,-.198),(.815,-.213)] if s<=100 else [(.624,-.185),(.799,-.21)]):
        f.stack("back-slat-"+str(i),"backrest",[(y-.042,x,.019,.60,6),(y+.042,x-.012,.019,.60,6)],"burnt-orange-flat","wood-bench",2.5,zc=-.16)
    f.turned("paper-cup","cup",[(0,0),(0,.03),(.108,.045),(.116,.045),(.116,0)],"cream","paper-cup",4.4,role="detail")
    if s<=200:
        f.turned("cup-sleeve","cup",[(.026,0),(.026,.037),(.077,.043),(.077,0)],"teal-flat","paper-cup",4.5)
    f.board("book-cover","pad",[(0,-.076),(.212,-.076),(.212,.076),(0,.076)],-.009,.005,"teal-flat","paper",6.4)
    f.board("page","page",[(.004,-.071),(.206,-.071),(.202,.07),(.005,.072)],.006,.009,"cream","paper",6.5,role="detail")
    for i,y in enumerate(copy):
        f.board("printed-line-"+str(i),"page",[(y,-.051),(y+.005,-.051),(y+.005,.046),(y,.046)],.009,.012,"brown-black","paper",6.6)
    f.limb("jeans-seat","pelvis",[(-.076,0,.112,.14,3),(.101,0,.112,.145,3)],"teal-flat","denim",3)
    f.limb("jumper-waist","lumbar",[(-.03,0,.11,.143,3),(.195,0,.114,.149,3)],top,"knit-wool",4)
    f.limb("jumper","torso",[(-.034,0,.118,.15,3),(.244,0,.128,.177,3),(.318,0,.079,.102,3)],top,"knit-wool",4)
    f.stack("cowl","neck",[(1.064,-.017,.087,.099,3),(1.095,-.014,.098,.105,3),(1.14,-.011,.072,.076,3)],"burnt-orange-flat","knit-wool",4.3)
    f.orb("face","head",(.021,1.193,0),(.095,.111,.072),"cream","skin",5,role="detail",steps=n+3)
    f.orb("hair","head",(-.018,1.238,0),(.08,.075,.078),"brown-black","hair",5.2,steps=n+3)
    f.orb("bun","head",(-.088,1.29,0),(.051,.041,.046),"brown-black","hair",5.3,steps=n+2)
    for side,sign in (("l",1),("r",-1)):
        rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.414,.08,.059,"teal-flat","denim"),("shank",.41,.06,.04,"teal-flat","denim"),("arm",.318,.066,.049,top,"knit-wool"),("forearm",.251,.05,.034,top,"knit-wool"),("hand",.16,.037,.021,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),role="detail" if part=="hand" else "body",flat=.73 if part=="hand" else 1)
        if s<=100:
            f.turned("rib-cuff-"+side,"forearm-"+side,[(.21,0),(.21,.043),(.252,.039),(.252,0)],"burnt-orange-flat","knit-wool",rank+.15)
        f.run("shoe-"+side,"foot-"+side,[(.345,.034,.034,.05,3),(.428,.047,.047,.054,3),(.548,.031,.031,.054,3)],"brown-black","canvas-sneaker",rank,zc=sign*.089)
        f.run("toe-"+side,"toe-"+side,[(.539,.031,.031,.052,3),(.609,.017,.017,.034,3)],"cream","rubber-sole",rank+.1,zc=sign*.089,role="detail")
    ch=decisions(("Reader in a gold cowl-neck jumper with an open teal book and paper cup.","Lesende Person im goldenen Rollkragenpullover mit offenem petrolfarbenem Buch und Pappbecher."),("The book and turning leaf follow separate joints, the cup rests beside the reader.","Buch und bewegliche Seite folgen eigenen Gelenken, der Becher steht neben der lesenden Person."),(f"{len(slats)} seat slats and {len(copy)} print lines remain.",f"{len(slats)} Sitzlatten und {len(copy)} Druckzeilen bleiben sichtbar."),("Lettering, wood grain and individual fingers are omitted.","Buchstaben, Holzmaserung und einzelne Finger entfallen."))
    f.write(ch,ch,{"en":"A quiet park-bench vignette in rust, petrol and gold.","de":"Ruhige Parkbankszene in Rost, Petrol und Gold."} if s==50 else None)


if __name__=="__main__":
    reader(50,[(-.105,.054),(.003,.052),(.111,.052),(.223,.055)],[.052,.078,.104,.13,.166],4)
    reader(100,[(-.085,.073),(.069,.073),(.21,.067)],[.067,.106,.151],3)
    reader(200,[(-.049,.106),(.171,.106)],[.082,.139],2)
    reader(500,[(.062,.216)],[],1)
