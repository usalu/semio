"""📦 Depot porter bearing a taped carton with printed transit marks."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-15-study"
SLUG="worker-carrying-box"


def parcel(s,n,marks,stripes):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("work-trousers","pelvis",[(-.135,-.016,.11,.14,4),(.078,-.021,.114,.148,4)],"teal-flat","cotton-clothing",3)
    f.stack("vest","torso",[(.053,-.025,.119,.149,4),(.278,-.029,.132,.167,4),(.489,-.032,.137,.183,3),(.573,-.025,.092,.146,3)],"mustard-flat","hi-vis-polyester",3.3)
    for i,y in enumerate(stripes):
        f.stack("visibility-band-"+str(i),"torso",[(y,-.03,.138,.17,4),(y+.024,-.03,.138,.17,4)],"cream","retroreflective",3.4,role="detail")
    f.turned("neck","neck",taper(.116,.046,.039,n=n),"cream","skin",3.6,role="detail")
    f.orb("face","head",(-.001,.718,0),(.1,.113,.076),"cream","skin",4,role="detail",steps=n+3)
    f.stack("safety-shell","head",[(.748,-.009,.122,.109,4),(.764,-.007,.128,.108,4),(.78,-.017,.107,.095,3),(.842,-.014,.088,.08,3),(.878,-.018,.044,.048,2)],red,"hdpe-shell",4.4)
    for side,sign in (("l",1),("r",-1)):
        rank=2.7 if sign>0 else 6
        for part,end,base,finish,ink,mat in [("thigh",.421,.086,.063,"teal-flat","cotton-clothing"),("shank",.426,.064,.045,"teal-flat","cotton-clothing"),("upper-arm",.315,.069,.055,red,"cotton-clothing"),("forearm",.274,.053,.036,red,"cotton-clothing"),("hand",.176,.041,.025,"brown-black","glove")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,flat=.74 if part=="hand" else 1)
        z=.089*sign
        f.run("safety-boot-"+side,"foot-"+side,[(-.059,-.887,.052,.049,4),(.015,-.869,.071,.055,4),(.142,-.906,.034,.052,3)],"brown-black","leather-shoe",rank,zc=z)
        f.run("boot-toe-"+side,"toe-"+side,[(.13,-.908,.032,.05,4),(.222,-.915,.025,.038,3)],"brown-black","leather-shoe",rank+.15,zc=z)
    f.stack("shipping-box","box-r",[(-.383,-.01,.147,.19,12),(-.084,-.01,.15,.193,12)],"mustard-flat","cardboard",6.4,zc=.037)
    f.stack("packing-tape","box-r",[(-.385,-.01,.021,.194,10),(-.082,-.01,.021,.194,10)],red,"cardboard",6.6,zc=.037)
    if s<=200:
        f.slab("routing-label","box-r",[(.033,-.18),(.116,-.18),(.116,-.108),(.033,-.108)],-.16,-.153,"cream","cardboard",6.7,role="detail")
    for i,x in enumerate(marks):
        f.slab("up-arrow-"+str(i),"box-r",[(x,-.317),(x+.009,-.317),(x+.009,-.277),(x+.021,-.277),(x+.004,-.254),(x-.013,-.277),(x,-.277)],-.161,-.153,"brown-black","cardboard",6.8)
    ch=decisions(("Depot porter in a gold vest bearing a rust-taped carton.","Lagerkraft mit goldener Weste trägt einen Karton mit rostrotem Packband."),("Box corners, tape and transit arrows travel together through lift and carry.","Kartonkanten, Klebeband und Transportsymbole bewegen sich beim Heben gemeinsam."),(f"{len(marks)} transit arrows and {len(stripes)} vest bands remain.",f"{len(marks)} Transportpfeile und {len(stripes)} Westenstreifen bleiben sichtbar."),("Small address text and cardboard fluting are omitted.","Kleiner Adresstext und Wellpappstruktur entfallen."))
    f.write(ch,ch,{"en":"Depot scene in ochre board, rust tape and petrol work trousers.","de":"Lagerszene mit ockerfarbenem Karton, rostfarbenem Band und petrolfarbener Arbeitshose."} if s==50 else None)


if __name__=="__main__":
    parcel(50,4,[-.12,-.079],[.259,.308])
    parcel(100,3,[-.108,-.067],[.271,.318])
    parcel(200,2,[-.097],[.289])
    parcel(500,1,[],[])
