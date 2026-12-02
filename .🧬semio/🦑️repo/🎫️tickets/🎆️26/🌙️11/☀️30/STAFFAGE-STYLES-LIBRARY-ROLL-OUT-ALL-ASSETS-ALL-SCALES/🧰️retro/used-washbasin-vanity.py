"""🚿 Palletised bathroom vanity with drawer, ceramic basin and lit mirror cabinet."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-51-study"
def vanity(s,segments,deck,glints,wear):
    f=Fig("used-washbasin-vanity","🪑️objects/used-washbasin-vanity",s,pen={50:.011,100:.008,200:.006,500:.004}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,c,m,order):
        f.stack(tag,b,[(y0,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,16),(y1,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,16)],c,m,order,zc=(z1+z0)/2)
    for i,z in enumerate([-.350,0,.350]):
        box("pallet-skid-"+str(i),"pallet",-.6,.6,0,.022,z-.050,z+.050,"burnt-orange-flat","pallet-spruce",1.01)
        for j,x in enumerate([-.526,0,.526]):
            box(f"pallet-block-{i}-{j}","pallet",x-.072,x+.072,.022,.10,z-.050,z+.050,"mustard-flat","pallet-spruce",1.03)
    for j,x in enumerate([-.525,0,.525]):
        box("crossboard-"+str(j),"pallet",x-.074,x+.074,.100,.122,-.4,.4,"burnt-orange-flat","pallet-spruce",1.05)
    for j in range(deck):
        z=-.40+.8*j/deck
        box("top-plank-"+str(j),"pallet",-.6,.6,.122,.144,z,z+.80/deck-.005,"mustard-flat","pallet-spruce",1.08)
    for i,z in enumerate([-.282,.282]):
        box("vanity-side-"+str(i),"vanity",-.160,.28,.144,.644,z-.008,z+.008,"cream","melamine-chipboard",1.23)
    box("vanity-bottom","vanity",-.160,.28,.144,.161,-.274,.274,"mustard-flat","melamine-chipboard",1.17)
    box("vanity-back","vanity",-.160,-.156,.159,.642,-.276,.276,"burnt-orange-flat","hardboard",1.18)
    for j,x in enumerate([-.139,.25]):
        box("vanity-rail-"+str(j),"vanity",x-.015,x+.015,.613,.643,-.276,.276,"cream","melamine-chipboard",1.23)
    box("drawer-bottom","drawer",-.117,.279,.174,.187,-.261,.261,"mustard-flat","melamine-chipboard",1.21)
    box("drawer-back","drawer",-.120,-.105,.18,.42,-.266,.266,"burnt-orange-flat","melamine-chipboard",1.23)
    for j,z in enumerate([-.259,.259]):
        box("drawer-side-"+str(j),"drawer",-.120,.281,.178,.427,z-.008,z+.008,"cream","melamine-chipboard",1.24)
    box("lacquer-front","drawer",.280,.299,.147,.6425,-.284,.284,"teal-flat","mdf-gloss",1.29)
    for i,z in enumerate([-.078,.078]):
        f.path("handle-post-"+str(i),"drawer",[(.296,.584,z,.006),(.323,.584,z,.006)],"mustard-flat","aluminium-anodised",1.31)
    f.path("replacement-handle","drawer",[(.324,.584,-.090,.006),(.324,.584,.090,.006)],"mustard-flat","aluminium-anodised",1.32)
    center=.110
    for i in range(segments):
        a,b=i*math.tau/segments,(i+1)*math.tau/segments
        def at(t,rx,rz):return (center+rx*math.cos(t),rz*math.sin(t))
        def rim(t):
            dx,dz=math.cos(t),math.sin(t)
            rad=min((.320-center if dx>0 else center+.16)/max(abs(dx),1e-8),.300/max(abs(dz),1e-8))
            return center+dx*rad,dz*rad
        points=[rim(a),rim((a+b)/2),rim(b),at(b,.162,.227),at((a+b)/2,.162,.227),at(a,.162,.227)]
        origin=f.rest["basin"]["o"]
        local=[(x-origin[0],z-origin[2]) for x,z in points]
        f.board("china-deck-"+str(i),"basin",local,.702-origin[1],.714-origin[1],"cream","vitreous-china",1.42)
        sections=[]
        for y,rx,rz in [(.530,.037,.048),(.549,.065,.089),(.606,.112,.150),(.680,.150,.207),(.710,.162,.227)]:
            x,z=at(a,rx,rz);xx,zz=at(b,rx,rz);L=math.hypot(xx-x,zz-z)
            sections.append(f.section("basin",((x+xx)/2,y,(z+zz)/2),L/2+.001,.005,12,((xx-x)/L,0,(zz-z)/L),((z-zz)/L,0,(xx-x)/L)))
        f._loft("bowl-quadrant-"+str(i),"basin",sections,"cream","vitreous-china",1.38,"body",kit.VIEWS,True,{})
    box("china-apron","basin",.311,.320,.645,.704,-.30,.30,"cream","vitreous-china",1.39)
    f.orb("waste","basin",(center,.533,0),(.030,.005,.033),"mustard-flat","chrome-brass",1.40)
    f.stack("mixer","basin",[(.714,-.090,.028,.028,2),(.800,-.09,.025,.025,2)],"mustard-flat","chrome-brass",1.46)
    f.path("tap-spout","basin",[(-.086,.777,0,.011),(.016,.775,0,.011),(.035,.762,0,.009)],"mustard-flat","chrome-brass",1.48)
    f.path("mixer-lever","lever",[(-.103,.806,0,.008),(-.019,.817,0,.006)],"teal-flat","chrome-brass",1.50)
    for j,z in enumerate([-.293,.293]):
        box("mirror-case-side-"+str(j),"mirror",-.4,-.252,.144,.844,z-.007,z+.007,"burnt-orange-flat","melamine-chipboard",1.37)
    for j,y in enumerate([.144,.392,.619,.833]):
        box("mirror-shelf-"+str(j),"mirror",-.400,-.252,y,y+.010,-.287,.287,"cream","float-glass" if j in [1,2] else "melamine-chipboard",1.37)
    for j,z in enumerate([-.150,.150]):
        box("mirror-door-"+str(j),"mirror",-.252,-.244,.144,.844,z-.149,z+.149,"teal-flat","mirror-glass",1.65)
        if glints:
            f.path("reflected-light-"+str(j),"mirror",[(-.243,.62,z-.085,.004),(-.243,.738,z+.034,.004)],"cream","mirror-glass",1.67)
    box("light-bar","mirror",-.40,-.230,.844,.904,-.292,.292,"mustard-flat","opal-acrylic",1.68)
    if wear:f.orb("desilvered-corner","mirror",(-.242,.168,.267),(.002,.011,.016),"burnt-orange-flat","mirror-glass",1.67)
    ch=decisions(("Palletised washbasin vanity with a deep drawer and separate two-door mirror cabinet.","Waschtischunterschrank auf Palette mit tiefem Auszug und separatem zweitürigem Spiegelschrank."),("The cream basin curves to a gold waste below the single lever mixer, with a bright bar above the mirrors.","Das cremefarbene Becken fällt zum goldenen Ablauf unter dem Einhebelmischer ab. Über den Spiegeln sitzt eine helle Lichtleiste."),(f"{segments} curved bowl sections.",f"{segments} gekrümmte Beckensegmente."),("Fine mineral spotting is omitted.","Feine Kalkflecken entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used basin, vanity and mirror cabinet on pallet.","de":"Gebrauchter Waschtisch, Unterschrank und Spiegelschrank auf Palette."} if s==50 else None)
if __name__=="__main__":
    vanity(50,24,5,True,True)
    vanity(100,18,5,True,False)
    vanity(200,14,4,True,False)
    vanity(500,10,3,False,False)
