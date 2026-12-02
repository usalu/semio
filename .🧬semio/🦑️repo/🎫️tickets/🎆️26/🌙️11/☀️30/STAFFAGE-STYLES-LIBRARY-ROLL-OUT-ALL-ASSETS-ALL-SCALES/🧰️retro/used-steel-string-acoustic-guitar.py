"""🎸 Fourteen-fret dreadnought, worn strap and capo in a rectangular tolex case."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-50-study"
def dreadnought(s,edge,frets,wires,stickers):
    f=Fig("used-steel-string-acoustic-guitar","🪑️objects/used-steel-string-acoustic-guitar",s,pen={50:.010,100:.008,200:.006,500:.004}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,c,m,order):
        f.stack(tag,b,[(y0,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,15),(y1,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,15)],c,m,order,zc=(z1+z0)/2)
    for k,(b,ylo,yhi,shell) in enumerate([("case",.008,.120,"burnt-orange-flat"),("lid",.120,.183,"teal-flat")]):
        y=ylo if k==0 else yhi-.005
        box(b+"-panel",b,-.221,.221,y,y+.005,-.551,.551,shell,"tolex-ply",1.01 if k==0 else 1.81)
        for j,x in enumerate([-.220,.220]):
            box(b+"-long-wall-"+str(j),b,x-.003,x+.003,ylo,yhi,-.551,.551,shell,"tolex-ply",1.16 if k==0 else 1.83)
        for j,z in enumerate([-.550,.550]):
            box(b+"-end-"+str(j),b,-.220,.220,ylo,yhi,z-.003,z+.003,shell,"tolex-ply",1.16 if k==0 else 1.83)
    box("plush-floor","case",-.213,.213,.013,.020,-.543,.543,"mustard-flat","plush",1.11)
    box("accessory-compartment","case",.065,.205,.021,.078,.043,.224,"burnt-orange-flat","plush",1.19)
    for j,z in enumerate([-.42,-.18,.18,.42]):
        box("clasp-"+str(j),"latch-"+str(j+1),.220,.232,.088,.132,z-.014,z+.014,"mustard-flat","nickel-steel",1.89)
    f.path("carry-handle","handle",[(.223,.096,-.085,.009),(.242,.071,-.081,.010),(.246,.066,.044,.010),(.223,.096,.049,.009)],"brown-black","handle-vinyl",1.90)
    for j,x in enumerate([-.173,.173]):
        for k,z in enumerate([-.46,.46]):
            f.orb(f"case-foot-{j}-{k}","case",(x,.006,z),(.014,.006,.014),"brown-black","handle-vinyl",1.10)
    for j,(x,z) in enumerate(stickers):
        box("old-gig-sticker-"+str(j),"lid",x-.031,x+.031,.183,.1834,z-.052,z+.052,"cream" if j%2==0 else "mustard-flat","paper-label",1.87)
    f.path("spring-capo","capo",[(.092,.086,.120,.005),(.155,.086,.120,.006)],"mustard-flat","capo-brass",1.26)
    f.path("capo-jaw","capo",[(.151,.086,.120,.004),(.115,.092,.120,.004)],"brown-black","capo-brass",1.27)
    outline=[(u,-v) for u,v in edge]+[(u,v) for u,v in reversed(edge)]
    f.board("mahogany-box","guitar",outline,-.119,-.003,"burnt-orange-flat","mahogany",1.31)
    f.board("spruce-face","guitar",outline,-.003,.0005,"mustard-flat","spruce-lacquer",1.34)
    for j,(r,c) in enumerate([(.060,"burnt-orange-flat"),(.048,"brown-black")]):
        profile=[(.366+r*math.cos(k*math.tau/28),r*math.sin(k*math.tau/28)) for k in range(28)]
        f.board("rosette-"+str(j),"guitar",profile,.0005+j*.0006,.0011+j*.0006,c,"rosewood",1.37+j*.01)
    f.board("tortoiseshell-guard","guitar",[(.285,-.062),(.310,-.102),(.379,-.132),(.443,-.111),(.438,-.082),(.401,-.054),(.364,-.062)],.0005,.0012,"burnt-orange-flat","celluloid",1.37)
    f.board("pin-bridge","guitar",[(.198,-.074),(.230,-.076),(.236,.076),(.199,.072)],.001,.010,"brown-black","rosewood",1.41)
    f.board("neck","neck",[(0,-.027),(.361,-.022),(.361,.022),(0,.027)],-.039,-.002,"burnt-orange-flat","mahogany",1.39)
    f.board("fingerboard","neck",[(-.119,-.030),(.361,-.022),(.361,.022),(-.119,.030)],-.001,.005,"brown-black","rosewood",1.41)
    for k in frets:
        u=.359-.648*(1-2**(-k/12))
        f.board("fret-"+str(k),"neck",[(u,-.024),(u+.0016,-.024),(u+.0016,.024),(u,.024)],.005,.006,"cream","nickel-steel",1.43)
    f.board("solid-peghead","head",[(0,-.021),(.045,-.032),(.140,-.039),(.175,-.033),(.167,0),(.175,.033),(.14,.039),(.045,.032),(0,.021)],-.016,.002,"burnt-orange-flat","mahogany",1.43)
    for j,u in enumerate([.057,.095,.134]):
        for k,sign in enumerate([-1,1]):
            f.board(f"machine-button-{j}-{k}","head",[(u-.004,sign*.031),(u+.006,sign*.031),(u+.008,sign*.049),(u-.006,sign*.049)],-.01,.001,"mustard-flat","nickel-steel",1.45)
    for j,w in enumerate(wires):
        f.path("steel-string-"+str(j),"guitar",[(w,.155,-.309,.0008),(w*.79,.153,.345,.0008)],"cream","string-metal",1.47,slender=True)
    for tag,a,b in [("strap-tab",(0,.083,-.523),(0,.146,-.523)),("strap-rear",(0,.146,-.523),(.096,.159,-.178)),("strap-cross",(.096,.159,-.178),(.095,.157,.298)),("strap-front",(.095,.157,.298),(.024,.146,.342))]:
        f.path(tag,tag,[(*a,.008),(*b,.008)],"teal-flat","leather",1.50)
    ch=decisions(("Steel-string dreadnought in a rectangular hard case with old gig stickers.","Stahlsaiten-Dreadnought im rechteckigen Hartschalenkoffer mit alten Konzertaufklebern."),("The spruce top, dark soundhole and tortoiseshell pickguard sit beside a compartment holding the brass capo.","Die Fichtendecke mit dunklem Schallloch und Schildpatt-Schlagbrett liegt neben dem Fach für den Messingkapodaster."),(f"{len(frets)} separate frets at this scale.",f"{len(frets)} einzelne Bünde in diesem Maßstab."),("Fine pick scratches are omitted.","Feine Plektrumkratzer entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used steel-string dreadnought in its case.","de":"Gebrauchte Stahlsaiten-Dreadnought im Koffer."} if s==50 else None)
if __name__=="__main__":
    dreadnought(50,[(0,.072),(.018,.138),(.053,.179),(.095,.195),(.144,.199),(.196,.192),(.248,.168),(.279,.150),(.313,.147),(.352,.153),(.403,.153),(.447,.139),(.486,.085),(.508,.035)],range(1,21),[-.026,-.016,-.005,.005,.016,.026],[(-.10,-.37),(.121,.17),(-.032,.389)])
    dreadnought(100,[(0,.072),(.027,.153),(.080,.192),(.145,.199),(.224,.180),(.296,.147),(.38,.154),(.45,.137),(.508,.035)],range(1,18),[-.026,-.016,-.005,.005,.016,.026],[(-.10,-.37),(.121,.17)])
    dreadnought(200,[(0,.072),(.041,.169),(.126,.199),(.207,.188),(.295,.147),(.403,.153),(.455,.13),(.508,.035)],range(2,19,2),[-.021,0,.021],[(-.10,-.37)])
    dreadnought(500,[(0,.072),(.064,.184),(.144,.199),(.297,.147),(.408,.153),(.508,.035)],range(3,19,4),[-.016,.016],[])
