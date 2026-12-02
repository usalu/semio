"""🔹 Laminated guard pane in a bolted base shoe with a slotted tubular handrail."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-64-study"
def guard(s,bolts,anchors,glints,pad):
    f=Fig("glass-balustrade","🧱️components/glass-balustrade",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    box("base-plate","shoe",-.150,.150,0,.015,-1,1,"teal-flat","steel",1.10)
    for i,(lo,hi) in enumerate([(-.03575,-.02075),(.02075,.03575)]):
        box("clamp-cheek-"+str(i),"shoe",lo,hi,.015,.125,-1,1,"burnt-orange-flat","steel",1.18)
    for i,(lo,hi) in enumerate([(-.02075,-.01075),(.01075,.02075)]):
        box("rubber-pack-"+str(i),"shoe",lo,hi,.026,.122,-.980,.980,"brown-black","elastomer",1.17)
    box("setting-block","shoe",-.018,.018,.015,.025,-.980,.980,"brown-black","elastomer",1.15)
    for name,lo,hi in [("outer",.00075,.01075),("inner",-.01075,-.00075)]:
        box(name+"-pane","panel",lo,hi,.025,1.080,-.980,.980,"teal-flat","glass",1.14)
    box("safety-film","panel",-.00075,.00075,.025,1.080,-.980,.980,"cream","pvb",1.13)
    for i,z in enumerate(bolts):
        f.run("shoe-bolt-"+str(i),"shoe",[(.036,.075,.0095,.0095,5),(.044,.075,.0095,.0095,5)],"mustard-flat","steel",1.21,zc=z)
    for j,z in enumerate(anchors):
        for i,x in enumerate([-.110,.110]):
            f.stack("base-nut-"+str(j)+str(i),"shoe",[(.015,x,.010,.010,4),(.026,x,.010,.010,4)],"mustard-flat","steel",1.20,zc=z)
    f.path("round-handrail","panel",[(0,1.079,-.981,.0212),(0,1.079,.981,.0212)],"mustard-flat","steel",1.23)
    box("rail-insert","panel",-.012,.012,1.058,1.063,-.992,.992,"brown-black","elastomer",1.22)
    for j,x in enumerate([-.992,.992]):f.orb("rail-end-"+str(j),"panel",(0,1.079,x),(.0212,.0212,.008),"burnt-orange-flat","steel",1.24)
    if pad:
        for i,z in enumerate(glints):f.path("glass-reflection-"+str(i),"panel",[(.011,.741,z,.0025),(.011,.872,z+.098,.0025)],"cream","glass",1.16)
    ch=decisions(("Laminated glass guard in a bolted steel shoe.","Verbundglasbrüstung in verschraubtem Stahlfuß."),("Two glass sheets are held between padded cheeks below a tubular handrail.","Zwei Glasscheiben sind unter dem Rohrhandlauf zwischen gepolsterten Klemmwangen gehalten."),(f"{len(bolts)} clamp bolts.",f"{len(bolts)} Klemmschrauben."),("Bolt threads are omitted.","Schraubengewinde entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Laminated glass balustrade.","de":"Verbundglasbrüstung."} if s==50 else None)
if __name__=="__main__":
    guard(50,[-.900,-.600,-.300,0,.300,.600,.900],[-.800,-.400,0,.400,.800],[.361,.421],True)
    guard(100,[-.900,-.600,-.300,0,.300,.600,.900],[-.800,0,.800],[.395],True)
    guard(200,[-.850,-.425,0,.425,.850],[-.790,.790],[],False)
    guard(500,[-.710,0,.710],[],[],False)
