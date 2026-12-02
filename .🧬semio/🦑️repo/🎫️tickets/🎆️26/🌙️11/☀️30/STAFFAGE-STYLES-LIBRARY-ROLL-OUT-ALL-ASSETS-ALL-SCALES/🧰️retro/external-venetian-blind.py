"""🪟 Eighteen individually tilting external lamellae inside two guides ahead of insulated fixed glazing."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-63-study"
def blind(s,slatProfile,cordIndices,drawPins,headCuts):
    f=Fig("external-venetian-blind","🧱️components/external-venetian-blind",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for tag,a,b in [("sill",0,1.00),("head",2.25,2.75)]:
        box(tag+"-block","facade",-.255,-.080,a,b,-.600,.600,"burnt-orange-flat","masonry",1.10)
        box(tag+"-plaster","facade",-.270,-.255,a,b,-.600,.600,"cream","masonry",1.11)
        box(tag+"-insulation","facade",-.080,-.010,a,b,-.600,.600,"mustard-flat","eps",1.12)
        box(tag+"-render","facade",-.010,0,a,b,-.600,.600,"cream","masonry",1.14)
    for i,y in enumerate(headCuts):box("mortar-band-"+str(i),"facade",-.255,-.080,y,y+.009,-.601,.601,"cream","masonry",1.13)
    for j,z in enumerate([-.600,.570]):box("frame-jamb-"+str(j),"facade",-.227,-.157,1.0,2.250,z,z+.030,"brown-black","aluminium",1.16)
    for j,y in enumerate([1.00,2.20]):box("frame-rail-"+str(j),"facade",-.227,-.157,y,y+.050,-.570,.570,"brown-black","aluminium",1.16)
    box("inside-lite","facade",-.200,-.196,1.035,2.215,-.565,.565,"teal-flat","glass",1.13)
    box("outside-lite","facade",-.180,-.176,1.035,2.215,-.565,.565,"teal-flat","glass",1.14)
    f.slab("sloped-sill","facade",[(-.157,1.020),(-.157,1.040),(.030,1.006),(.030,.984)],-.60,.60,"mustard-flat","aluminium",1.19)
    for j,z in enumerate([-.600,.570]):
        box("guide-"+str(j),"facade",.075,.095,.940,2.322,z,z+.030,"teal-flat","aluminium",1.24)
    f.slab("pelmet","box",[(0,2.525),(0,2.530),(.150,2.530),(.150,2.320),(.143,2.320),(.143,2.523)],-.600,.600,"burnt-orange-flat","aluminium",1.28)
    for j,z in enumerate([-.600,.586]):box("endcap-"+str(j),"box",.002,.148,2.322,2.528,z,z+.014,"mustard-flat","aluminium",1.29)
    box("headrail","box",.056,.114,2.472,2.528,-.571,.571,"teal-flat","steel",1.21)
    box("motor-casing","box",.063,.107,2.478,2.522,-.150,.150,"brown-black","steel",1.20)
    for i in range(18):
        b="slat-"+str(i)
        y=2.405-i*.080
        f.slab("z-lamella-"+str(i),b,[(x,y+dy) for x,dy in slatProfile],-.565,.565,"mustard-flat","aluminium",1.23)
        if i in cordIndices:
            for j,(pref,x,dy) in enumerate([("cord-out-",.130,-.008),("cord-in-",.040,.008)]):
                for k,z in enumerate([-.338,.338]):
                    f.path("ladder-cord-"+str(i)+str(j)+str(k),pref+str(i),[(x,y+dy,z,.0018),(x,y+dy-.079,z,.0018)],"brown-black","polyamide",1.22)
        if drawPins and i%2:
            f.path("end-pin-"+str(i),b,[(.085,y,.560,.0025),(.085,y,.581,.0025)],"teal-flat","polyamide",1.23)
    f.slab("bottom-bar","bottom-rail",[(.040,.975),(.130,.975),(.130,.989),(.123,.995),(.044,.995)],-.561,.561,"burnt-orange-flat","aluminium",1.25)
    ch=decisions(("Facade-mounted external venetian blind in front of fixed glazing.","Vorgehängter Außenraffstore vor Festverglasung."),("Each Z-shaped blade follows its own tilt and lift, between the side guides.","Jede Z-Lamelle folgt ihrer eigenen Neigung und Hubbewegung zwischen den Führungsschienen."),(f"{len(cordIndices)} ladder-cord intervals.",f"{len(cordIndices)} Leiterkordelabschnitte."),("Individual fastener threads are omitted.","Einzelne Gewindegänge entfallen."))
    f.write(ch,ch,{"en":"External venetian blind with 18 tilting blades.","de":"Außenraffstore mit 18 schwenkbaren Lamellen."} if s==50 else None)
if __name__=="__main__":
    blind(50,[(.038,.008),(.041,.010),(.050,.008),(.120,-.006),(.130,-.010),(.132,-.007),(.121,-.003),(.052,.010),(.040,.012)],list(range(18)),True,[.239,.491,.742,.988,2.363,2.613])
    blind(100,[(.038,.007),(.042,.010),(.121,-.005),(.130,-.010),(.132,-.006),(.122,-.002),(.041,.012)],list(range(18)),False,[.246,.495,.744,2.363,2.613])
    blind(200,[(.038,.008),(.043,.011),(.128,-.009),(.132,-.006),(.122,-.002),(.042,.013)],[0,2,4,6,8,10,12,14,16],False,[.496,2.613])
    blind(500,[(.038,.008),(.043,.012),(.131,-.007),(.127,-.010)],[0,4,8,12,16],False,[])
