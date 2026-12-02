"""🛹 Skateboarder in a slouch cap above a kicked-up maple deck."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-12-study"
SLUG="skateboarder"


def cruise(s,wheel,bolts,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.07}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    deck=[(-.404,.132,.007,.046,3),(-.374,.122,.009,.085,3),(-.26,.092,.008,.102,4),(.258,.092,.008,.102,4),(.367,.119,.009,.086,3),(.407,.133,.008,.047,3)]
    f.run("kicktail","board",deck,"mustard-flat","maple",2)
    if s<=200:
        f.run("grip-tape","board",[(x,y+.008,.004,w*.94,q) for x,y,h,w,q in deck],"brown-black","grip-tape",2.1)
    for i,x in enumerate(bolts):
        for j,z in enumerate([-.046,.046]):
            f.orb("bolt-"+str(i)+str(j),"board",(x,.105,z),(.008,.003,.008),"cream","aluminium",2.2,steps=3)
    for end,x in (("f",.20),("r",-.20)):
        if s<=200:
            f.path("truck-"+end,"board",[(x,.033,-.074,.014),(x,.067,0,.019),(x,.033,.074,.014)],"cream","aluminium",1.9,role="detail",slender=True)
        for side,sign in (("l",1),("r",-1)):
            z=sign*.077;bone="wheel-"+end
            f.wheel("wheel-"+end+side,bone,wheel,0,z-.019,z+.019,"burnt-orange-flat","polyurethane",1.85,n=20)
    f.stack("baggy-seat","pelvis",[(.586,-.019,.129,.15,4),(.789,-.017,.12,.155,3)],"teal-flat","twill",3)
    f.stack("pouch-hoodie","torso",[(.722,-.019,.135,.158,4),(.81,-.019,.139,.169,3),(1.174,-.029,.146,.192,3),(1.265,-.038,.106,.157,3)],red,"fleece-cotton",4)
    f.orb("folded-hood","hood-yoke",(-.128,1.215,0),(.09,.102,.127),"mustard-flat","fleece-cotton",3.9,steps=n+3)
    if s<=100:
        f.stack("kangaroo-pocket","torso",[(.823,.105,.032,.093,4),(.936,.103,.034,.061,4)],"mustard-flat","fleece-cotton",4.4)
    f.turned("neck","neck",taper(.103,.048,.041,n=n),"cream","skin",4,role="detail")
    f.orb("face","head",(.005,1.425,0),(.103,.117,.077),"cream","skin",5,role="detail",steps=n+3)
    f.stack("watch-cap","head",[(1.434,.002,.111,.084,3),(1.496,-.006,.108,.089,3),(1.55,-.043,.056,.055,2),(1.558,-.062,.019,.027,2)],"teal-flat","knit",5.5)
    if s<=200:
        f.stack("cap-band","head",[(1.424,.005,.111,.087,3),(1.458,.004,.114,.091,3)],"mustard-flat","knit",5.6)
    for side,sign in (("l",1),("r",-1)):
        z=.09*sign;rank=2.5 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.424,.092,.066,"teal-flat","twill"),("shank",.439,.069,.049,"teal-flat","twill"),
            ("upper-arm",.335,.066,.052,red,"fleece-cotton"),("forearm",.264,.054,.038,red,"fleece-cotton"),("hand",.168,.041,.023,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),role="detail" if part=="hand" else "body",flat=.73 if part=="hand" else 1)
        if s<=100:
            f.orb("eye-"+side,"head",(.103,1.434,.03*sign),(.009,.013,.008),"brown-black","skin",5.4,steps=3)
        f.run("skate-shoe-"+side,"foot-"+side,[(-.064,-.212,.037,.053,3),(.017,-.202,.048,.057,4),(.153,-.219,.034,.055,4)],"brown-black","skate-shoe",rank,zc=z)
        f.run("shoe-cap-"+side,"toe-"+side,[(.142,-.219,.034,.055,4),(.219,-.233,.021,.036,3)],"cream","skate-shoe",rank+.15,zc=z,role="detail")
    ch=decisions(("Skater with a rust hoodie and teal watch cap balances above a gold kicktail.","Skater mit rostfarbenem Kapuzenpullover und petrolfarbener Mütze balanciert über einem goldenen Kicktail."),("The raised deck tips remain visible past the broad skate shoes.","Die aufgebogenen Brettenden bleiben neben den breiten Skateschuhen sichtbar."),(f"{len(bolts)*2} deck bolts remain.",f"{len(bolts)*2} Deckschrauben bleiben sichtbar."),("Wheel bearings, laces and knit loops are omitted.","Radlager, Schnürsenkel und einzelne Maschen entfallen."))
    f.write(ch,ch,{"en":"A board-sport poster with a gold kicktail and rust polyurethane wheels.","de":"Rollbrettplakat mit goldenem Kicktail und rostroten Polyurethanrollen."} if s==50 else None)


if __name__=="__main__":
    cruise(50,.028,[-.227,-.174,.174,.227],4)
    cruise(100,.031,[-.204,.204],3)
    cruise(200,.036,[],2)
    cruise(500,.045,[],1)
